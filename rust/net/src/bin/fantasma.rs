//! Robot players without a window, to try the connection and to fill a world without opening more games.
//!   fantasma host [tod=0..4]          hour of the day in its world
//!   fantasma join CONVITE [n=1]        n robots
//!                                    escort: round the host; posa: still, before the host; world=HEX: number of the map
//!                                    portal: comes out of the host's circle and stays there
//!   host gate=x,y,z,ox,oy,oz,ux,uy,uz  opens a circle for whoever comes: middle, way out, top
//!   host fecha=SEGUNDOS                 closes the circle after that long
//!                                    passeia: walks on the ship's deck; piloto: asks for the wheel and sails her
//!   host navio                       has a ship: at anchor, then wherever a guest at the wheel takes her;
//!                                    with piloto it steers her itself, with passeia it walks on her
//! Both: secs=SEGUNDOS (0 = until Ctrl+C), relay=ARQUIVO, only=relay, bind=IP,IP
use ocean_net::interp::Track;
use ocean_net::link::{Health, Link, News, Options, Relay};
use ocean_net::protocol::{Ask, Door, Gate, Invite, State, Vessel, ABOARD, GROUNDED, MOUNTED, NOBODY};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Company for whoever hosts: flies round them, or walks round them when they are on foot.
fn escort(k: usize, t: f32, h: &State) -> State {
    let foot = h.flags & GROUNDED != 0;
    let (r, v) = if foot { (2.2 + 0.9 * (k % 8) as f32, 1.5) } else { (7.0 + 2.5 * (k % 40) as f32, 9.0) };
    let a = t * v / r + k as f32 * 2.4;
    let (s, c) = a.sin_cos();
    let up = if foot { 0.0 } else { 1.5 * (t * 0.5 + k as f32).sin() + 0.4 * (k % 7) as f32 };
    let vel = [h.vel[0] - s * v, h.vel[1], h.vel[2] + c * v];
    let heading = (-vel[0]).atan2(-vel[2]);
    State { pos: [h.pos[0] + c * r, h.pos[1] + up, h.pos[2] + s * r], vel, heading, yaw: heading, flags: if foot { GROUNDED } else { MOUNTED }, ..Default::default() }
}

/// Stands before the host, to be looked at.
fn pose(k: usize, h: &State) -> State {
    let (s, c) = h.heading.sin_cos();
    let side = 1.6 + 5.0 * (k as f32 - 1.0);
    State { pos: [h.pos[0] - s * 7.0 + c * side, h.pos[1], h.pos[2] - c * 7.0 - s * side], heading: h.heading + 2.6, yaw: h.heading + 2.6, flags: h.flags, ..Default::default() }
}

/// Rounds over the castle city, everyone on a circle of their own.
fn flight(k: usize, t: f32) -> State {
    let v = 25.0 + 5.0 * (k % 30) as f32;
    // turns a broom could make
    let r = 60.0 + v * v / 40.0;
    let a = t * v / r + k as f32;
    let (s, c) = a.sin_cos();
    State { pos: [-1700.0 + c * r, 150.0 + 3.0 * (k % 12) as f32, 1500.0 + s * r], vel: [-s * v, 0.0, c * v], heading: s.atan2(-c), yaw: s.atan2(-c), flags: MOUNTED, ..Default::default() }
}

/// Rounds on the main deck, told in the ship's frame.
fn rounds(t: f32) -> State {
    let way = [[1.9f32, 3.0f32], [1.9, -5.6], [-1.9, -5.6], [-1.9, 3.0], [-1.9, -5.6], [1.9, -5.6]];
    let len = |k: usize| { let (a, b) = (way[k], way[(k + 1) % 6]); (b[0] - a[0]).hypot(b[1] - a[1]) };
    let mut s = (t * 1.6) % (0..6).map(len).sum::<f32>();
    let mut k = 0;
    while s > len(k) { s -= len(k); k += 1; }
    let (a, b) = (way[k], way[(k + 1) % 6]);
    let d = [(b[0] - a[0]) / len(k), (b[1] - a[1]) / len(k)];
    let heading = (-d[0]).atan2(-d[1]);
    State { pos: [a[0] + d[0] * s, 2.2, a[1] + d[1] * s], vel: [d[0] * 1.6, 0.0, d[1] * 1.6], heading, yaw: heading, flags: ABOARD | GROUNDED, ..Default::default() }
}
/// Where the helmsman stands.
fn helmsman() -> State { State { pos: [0.0, 4.75, 9.85], flags: ABOARD | GROUNDED, ..Default::default() } }

/// A plain ship for the robot host: no wind, no bottom, but the same words as the game's.
fn sail(v: &mut Vessel, h: [f32; 2], dt: f32) {
    v.t += dt;
    v.gear[1] = (v.gear[1] + h[1] * 0.42 * dt).clamp(0.0, 1.0);
    v.course -= h[0] * 0.7 * dt;
    v.gear[4] += ((v.flags & 1) as f32 - v.gear[4]).clamp(-dt / 5.0, dt / 1.6);
    let speed = v.vel[0].hypot(v.vel[2]);
    let speed = speed + (12.0 * v.gear[1] * (1.0 - v.gear[4]) - speed) * (1.0 - (-0.25 * dt).exp());
    let turn = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    v.course = turn(v.course);
    let spin = turn(v.course - v.yaw).clamp(-1.0, 1.0) * 0.12 * (speed / 6.0).min(1.0);
    v.yaw = turn(v.yaw + spin * dt);
    v.gear[0] = (-spin * 8.0).clamp(-1.0, 1.0);
    v.vel = [-v.yaw.sin() * speed, 0.4 * (v.t * 0.9).cos() * 0.9, -v.yaw.cos() * speed];
    for k in [0, 2] { v.pos[k] += v.vel[k] * dt; }
    v.pos[1] = 0.4 * (v.t * 0.9).sin();
    (v.pitch, v.roll) = (0.03 * (v.t * 1.05).sin(), 0.05 * (v.t * 0.77).sin());
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[path = "../../../src/portable.rs"]
mod portable;

struct Robot { link: Link, k: usize, tracks: HashMap<u16, Track>, old: HashMap<u16, ([f32; 3], f64)>, jerk: f32, names: usize, over: bool, gate: Option<(Gate, f32)> }

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str| args.iter().find_map(|a| a.strip_prefix(k)?.strip_prefix('='));
    let file = opt("relay").map(String::from).unwrap_or_else(|| format!("{}/.config/ocean-engine/relay.conf", std::env::var("HOME").unwrap_or_default()));
    let relay = std::fs::read_to_string(&file).ok().and_then(|s| Relay::parse(&s)).unwrap_or_else(|| { eprintln!("falta o arquivo do intermediário: {file}"); std::process::exit(2) });
    let n: usize = opt("n").and_then(|v| v.parse().ok()).unwrap_or(1);
    let secs: f32 = opt("secs").and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let options = |k: usize| Options { relay: relay.clone(), name: format!("Robô {k}"), world: opt("world").and_then(|v| u64::from_str_radix(v, 16).ok()).unwrap_or(1), relay_only: opt("only") == Some("relay"), ask_router: n == 1, bind: opt("bind").map_or(vec![], |v| v.split(',').filter_map(|a| a.parse().ok()).collect()) };
    let robot = |link, k| Robot { link, k, tracks: HashMap::new(), old: HashMap::new(), jerk: 0.0, names: 0, over: false, gate: None };
    let mut all: Vec<Robot> = match args.first().map(String::as_str) {
        Some("host") => vec![robot(Link::host(options(0)), 0)],
        Some("join") => {
            let i = args.get(1).and_then(|s| Invite::decode(s.rsplit(['/', '#']).next().unwrap_or(s))).unwrap_or_else(|| { eprintln!("convite inválido"); std::process::exit(2) });
            (1..=n).map(|k| { if k > 1 { std::thread::sleep(Duration::from_millis(30)); } robot(Link::join(options(k), i), k) }).collect()
        }
        _ => { eprintln!("uso: fantasma host | fantasma join CONVITE [n=1] [secs=0] [only=relay]"); std::process::exit(2) }
    };
    let has = |k: &str| args.iter().any(|a| a == k);
    let (walks, pilots, owns) = (has("passeia"), has("piloto"), has("navio"));
    let mut ship = Vessel { pos: [-2370.0, 0.0, 1560.0], yaw: 1.94, course: 1.94, gear: [0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0], flags: 3, pilot: NOBODY, ..Default::default() };
    // guest at sea: when the ship was first heard of, what was asked so far, and whether the wheel is ours
    let (mut boarded, mut step, mut me, mut mine, mut before_ship) = (None::<f32>, 0, NOBODY, false, 0.0f32);
    let mut shuts: Option<f32> = opt("fecha").and_then(|v| v.parse().ok());
    let (start, mut told, mut before) = (Instant::now(), 0.0f32, vec![Health::default(); all.len()]);
    loop {
        std::thread::sleep(Duration::from_millis(16));
        let t = start.elapsed().as_secs_f32();
        if shuts.is_some_and(|s| t > s) { shuts = None; all[0].link.sign(false); println!("círculo fechado"); }
        if owns {
            let l = &all[0].link;
            // its own hands: sails up, then a slow turn
            let h = if pilots { [if t > 8.0 && t < 12.0 { 0.6 } else { 0.0 }, if t > 2.0 { 1.0 } else { 0.0 }] } else if ship.pilot != NOBODY { l.held(ship.pilot) } else { [0.0; 2] };
            if pilots { ship.pilot = 0; if t > 2.0 { ship.flags &= !1; } }
            sail(&mut ship, h, t - before_ship);
            before_ship = t;
            l.ship(ship);
            l.state(if pilots { helmsman() } else if walks { rounds(t) } else { State { pos: [ship.pos[0], 40.0, ship.pos[2]], flags: MOUNTED, ..Default::default() } });
        } else if (walks || pilots) && args[0] == "join" {
            let l = &all[0].link;
            if let Some((v, _)) = l.ship_news() {
                if boarded.is_none() { println!("[mar] navio em {:.0?}", v.pos); boarded = Some(t); }
                if (v.pilot == me) != mine { mine = !mine; println!("[mar] {:.1}s leme {}", t, if mine { "é meu" } else { "não é mais meu" }); }
                ship = v;
            }
            if let Some(b) = boarded {
                l.state(if pilots { helmsman() } else { rounds(t) });
                // asks for the wheel, hauls the anchor, sets sail, turns, orders a course, and lets go at the end
                let at = t - b;
                if pilots {
                    if step == 0 && at > 3.0 { l.ask(Ask::Helm(true)); step = 1; }
                    if step == 1 && mine { l.ask(Ask::Anchor(false)); step = 2; }
                    if step == 2 && at > 20.0 { l.ask(Ask::Course(ship.yaw + 0.6)); step = 3; println!("[mar] rumo pedido {:.2}", ship.yaw + 0.6); }
                    if step == 3 && at > 26.0 { println!("[mar] rumo do navio {:.2}, velas {:.2}, {:.1} m/s", ship.course, ship.gear[1], ship.vel[0].hypot(ship.vel[2])); step = 4; }
                    if step == 4 && opt("solta").and_then(|v| v.parse::<f32>().ok()).is_some_and(|s| at > s) { l.ask(Ask::Helm(false)); step = 5; }
                    l.hold(mine.then_some([if at > 10.0 && at < 12.0 { 0.5 } else { 0.0 }, if at > 4.0 && at < 8.0 { 1.0 } else { 0.0 }]));
                }
            }
        }
        for r in &mut all {
            let now = r.link.now();
            let host = if args.iter().any(|a| a == "escort" || a == "posa") { now.and_then(|n| r.tracks.get_mut(&0)?.show(n)) } else { None };
            let through = r.gate.filter(|_| args.iter().any(|a| a == "portal")).map(|(g, at)| g.cross(t - at));
            // whoever is to come out of a circle is nowhere before
            if let Some(s) = through { r.link.state(s); } else if owns || walks || pilots {} else if !args.iter().any(|a| a == "portal") { r.link.state(host.map_or_else(|| flight(r.k, t), |h| if args.iter().any(|a| a == "posa") { pose(r.k, &h) } else { escort(r.k, t, &h) })); }
            for m in r.link.news() {
                match m {
                    News::Seen(v) => if let Some(now) = now { for (id, at, s) in v { r.tracks.entry(id).or_default().hear(at, s, now); } },
                    News::Joined { name, .. } => { r.names += 1; if n == 1 && r.names < 6 { println!("entrou: {name}"); } }
                    News::Left { id } => { r.names -= 1; r.tracks.remove(&id); r.old.remove(&id); }
                    News::Invite(c) => {
                        println!("CONVITE {c}");
                        if let Some(v) = opt("gate").map(|v| v.split(',').filter_map(|a| a.parse().ok()).collect::<Vec<f32>>()).filter(|v| v.len() == 9) {
                            r.link.gate(Door::Open(Gate { pos: [v[0], v[1], v[2]], out: [v[3], v[4], v[5]], up: [v[6], v[7], v[8]] }));
                        }
                        if let Some(d) = opt("tod").and_then(|v| v.parse().ok()) { r.link.sky(d, 300.0); }
                    }
                    News::Welcome { you, .. } => { me = you; println!("sou o {you}"); }
                    News::Asked { id, what } if owns => {
                        println!("[mar] {id} pede {what:?}");
                        match what {
                            Ask::Helm(true) if ship.pilot == NOBODY => { ship.pilot = id; r.link.steers(id); }
                            Ask::Helm(false) if ship.pilot == id => ship.pilot = NOBODY,
                            Ask::Anchor(d) => ship.flags = ship.flags & !1 | d as u8,
                            Ask::Course(y) if ship.pilot == id => ship.course = y,
                            _ => {}
                        }
                    }
                    News::Gate(Door::Open(g)) => { println!("porta em {:?}", g.pos); r.gate = Some((g, t)); }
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
