//! The doorman: tells the invitation page whether a circle is still open. Runs beside the relay.
//!   porteiro RELAY.CONF [127.0.0.1:3350] [ORIGIN OF THE PAGE]
//! POST with the invitation as the body answers `aberto`, `fechado`, `ausente` or `incerto`.
//! It keeps no log and no record beyond a few minutes of memory.
use ocean_net::link::{Circle, Doorman, Relay};
use ocean_net::protocol::Invite;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tokio::time::timeout;

const PAGE: &str = "https://j4marcos.github.io";
const KEPT: usize = 4096;

struct Desk { man: Doorman, known: Mutex<HashMap<String, (Instant, Circle)>>, busy: Semaphore }

/// How long an answer stands. A closed circle never opens again.
fn stands(c: Circle) -> Duration { Duration::from_secs(match c { Circle::Closed => 600, Circle::Unknown => 0, _ => 2 }) }

impl Desk {
    async fn answer(&self, code: &str) -> Circle {
        let Some(i) = Invite::decode(code) else { return Circle::Closed };
        if let Some((t, c)) = self.known.lock().unwrap().get(code) { if t.elapsed() < stands(*c) { return *c; } }
        let Ok(_turn) = self.busy.try_acquire() else { return Circle::Unknown };
        let c = self.man.ask(i).await;
        let mut k = self.known.lock().unwrap();
        if k.len() >= KEPT { k.retain(|_, (t, c)| t.elapsed() < stands(*c)); }
        if k.len() < KEPT { k.insert(code.to_string(), (Instant::now(), c)); }
        c
    }
}

/// The body of a small POST; none = something else.
async fn body(s: &mut TcpStream) -> Option<String> {
    let mut b = Vec::with_capacity(1024);
    let end = loop {
        if let Some(k) = b.windows(4).position(|w| w == b"\r\n\r\n") { break k + 4; }
        if b.len() > 8192 || s.read_buf(&mut b).await.ok()? == 0 { return None; }
    };
    let head = std::str::from_utf8(&b[..end]).ok()?;
    if !head.starts_with("POST ") { return None; }
    let n: usize = head.lines().find_map(|l| { let (k, v) = l.split_once(':')?; k.eq_ignore_ascii_case("content-length").then(|| v.trim().parse().ok())? })?;
    if n > 100 { return None; }
    while b.len() < end + n { if s.read_buf(&mut b).await.ok()? == 0 { return None; } }
    String::from_utf8(b[end..end + n].to_vec()).ok()
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let relay = args.first().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| Relay::parse(&s)).unwrap_or_else(|| { eprintln!("uso: porteiro RELAY.CONF [ENDERECO:PORTA]"); std::process::exit(2) });
    let man = Doorman::new(relay).await.unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
    let door = TcpListener::bind(args.get(1).map_or("127.0.0.1:3350", String::as_str)).await.unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
    let page: Arc<str> = args.get(2).map_or(PAGE, String::as_str).into();
    let desk = Arc::new(Desk { man, known: Default::default(), busy: Semaphore::new(48) });
    let lines = Arc::new(Semaphore::new(256));
    loop {
        let Ok((mut s, _)) = door.accept().await else { tokio::time::sleep(Duration::from_millis(50)).await; continue };
        let Ok(line) = lines.clone().try_acquire_owned() else { continue };
        let (desk, page) = (desk.clone(), page.clone());
        tokio::spawn(async move {
            let _line = line;
            let (code, text) = match timeout(Duration::from_secs(5), body(&mut s)).await {
                Ok(Some(c)) => ("200 OK", match desk.answer(c.trim()).await { Circle::Open => "aberto", Circle::Closed => "fechado", Circle::Away => "ausente", Circle::Unknown => "incerto" }),
                _ => ("400 Bad Request", "convite?"),
            };
            let r = format!("HTTP/1.1 {code}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: {page}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{text}", text.len());
            let _ = timeout(Duration::from_secs(5), s.write_all(r.as_bytes())).await;
        });
    }
}
