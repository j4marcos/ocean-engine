//! Robot players without a window, to try the connection and to fill a world without opening more games.
//!   fantasma host
//!   fantasma join CONVITE [n=1]        n robots
//! Both: secs=SEGUNDOS (0 = until Ctrl+C), relay=ARQUIVO, only=relay, bind=IP,IP
use ocean_net::interp::Track;
use ocean_net::link::{Health, Link, News, Options, Relay};
use ocean_net::protocol::{Invite, State, MOUNTED};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Rounds over the castle city, everyone on a circle of their own.
fn flight(k: usize, t: f32) -> State {
    let v = 25.0 + 5.0 * (k % 30) as f32;
    // turns a broom could make
    let r = 60.0 + v * v / 40.0;
    let a = t * v / r + k as f32;
    let (s, c) = a.sin_cos();
    State { pos: [-1700.0 + c * r, 150.0 + 3.0 * (k % 12) as f32, 1500.0 + s * r], vel: [-s * v, 0.0, c * v], heading: s.atan2(-c), yaw: s.atan2(-c), flags: MOUNTED, ..Default::default() }
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[path = "../../../src/portable.rs"]
mod portable;

struct Robot { link: Link, k: usize, tracks: HashMap<u16, Track>, old: HashMap<u16, ([f32; 3], f64)>, jerk: f32, names: usize, over: bool }

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str| args.iter().find_map(|a| a.strip_prefix(k)?.strip_prefix('='));
    let file = opt("relay").map(String::from).unwrap_or_else(|| format!("{}/.config/ocean-engine/relay.conf", std::env::var("HOME").unwrap_or_default()));
    let relay = std::fs::read_to_string(&file).ok().and_then(|s| Relay::parse(&s)).unwrap_or_else(|| { eprintln!("falta o arquivo do intermediário: {file}"); std::process::exit(2) });
    let n: usize = opt("n").and_then(|v| v.parse().ok()).unwrap_or(1);
    let secs: f32 = opt("secs").and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let options = |k: usize| Options { relay: relay.clone(), name: format!("Robô {k}"), world: 1, relay_only: opt("only") == Some("relay"), ask_router: n == 1, bind: opt("bind").map_or(vec![], |v| v.split(',').filter_map(|a| a.parse().ok()).collect()) };
    let robot = |link, k| Robot { link, k, tracks: HashMap::new(), old: HashMap::new(), jerk: 0.0, names: 0, over: false };
    let mut all: Vec<Robot> = match args.first().map(String::as_str) {
        Some("host") => vec![robot(Link::host(options(0)), 0)],
        Some("join") => {
            let i = args.get(1).and_then(|s| Invite::decode(s)).unwrap_or_else(|| { eprintln!("convite inválido"); std::process::exit(2) });
            (1..=n).map(|k| { if k > 1 { std::thread::sleep(Duration::from_millis(30)); } robot(Link::join(options(k), i), k) }).collect()
        }
        _ => { eprintln!("uso: fantasma host | fantasma join CONVITE [n=1] [secs=0] [only=relay]"); std::process::exit(2) }
    };
    let (start, mut told, mut before) = (Instant::now(), 0.0f32, vec![Health::default(); all.len()]);
    loop {
        std::thread::sleep(Duration::from_millis(16));
        let t = start.elapsed().as_secs_f32();
        for r in &mut all {
            r.link.state(flight(r.k, t));
            let now = r.link.now();
            for m in r.link.news() {
                match m {
                    News::Seen(v) => if let Some(now) = now { for (id, at, s) in v { r.tracks.entry(id).or_default().hear(at, s, now); } },
                    News::Joined { name, .. } => { r.names += 1; if n == 1 && r.names < 6 { println!("entrou: {name}"); } }
                    News::Left { id } => { r.names -= 1; r.tracks.remove(&id); r.old.remove(&id); }
                    News::Invite(c) => println!("CONVITE {c}"),
                    News::Over(why) => { println!("robô {}: fim. {why}", r.k); r.over = true; }
                    m => if n == 1 { println!("{m:?}") },
                }
            }
            // how far a drawn step strays from what the speed promises
            if let Some(now) = now { for (id, tr) in &mut r.tracks { if let Some(s) = tr.show(now) {
                if let Some((p, then)) = r.old.insert(*id, (s.pos, now)) {
                    let d = (now - then) as f32 * 0.001;
                    let e = (0..3).map(|k| (s.pos[k] - p[k] - s.vel[k] * d).powi(2)).sum::<f32>().sqrt();
                    if t > 6.0 { r.jerk = r.jerk.max(e); }
                }
            } } }
        }
        if t - told >= 5.0 {
            let d = t - told;
            told = t;
            let h: Vec<Health> = all.iter().map(|r| r.link.health()).collect();
            let sum = |f: &dyn Fn(&Health) -> u64| h.iter().map(f).sum::<u64>();
            let rate = |f: &dyn Fn(&Health) -> u64| (sum(f).saturating_sub(before.iter().map(f).sum::<u64>())) as f32 * 8.0 / d / 1e6;
            let behind = all.iter().flat_map(|r| r.tracks.values().map(|t| t.behind())).fold(0.0, f64::max);
            println!("{t:5.0}s  vistos {:3}  diretos {}/{} ({} em rede privada)  ida e volta {:.0} ms  perdidos {}/{}  envia {:.2} Mbps  recebe {:.2} Mbps  maior atraso {behind:.0} ms  maior tranco {:.2} m",
                all.iter().map(|r| r.tracks.len()).min().unwrap_or(0), sum(&|h| h.direct as u64), if args[0] == "host" { h[0].players.saturating_sub(1) } else { h.len() }, sum(&|h| h.private as u64),
                h.iter().map(|h| h.rtt).fold(0.0, f32::max), sum(&|h| h.lost), sum(&|h| h.lost + h.got), rate(&|h| h.sent_bytes), rate(&|h| h.heard_bytes), all.iter().map(|r| r.jerk).fold(0.0, f32::max));
            all.iter_mut().for_each(|r| r.jerk = 0.0);
            before = h;
        }
        if (secs > 0.0 && t > secs) || all.iter().all(|r| r.over) { break; }
    }
    drop(all);
    std::thread::sleep(Duration::from_millis(800));
}
