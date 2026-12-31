//! Moves the bytes: a thread of its own, talked to through queues, so it never holds up a frame.
//! The host waits for the others; everyone finds each other through our relay and then, when the
//! networks allow, talks directly.
use crate::interp::Clock;
use crate::protocol::*;
use crate::session::Host;
use iroh::endpoint::{presets, Connection, PortmapperConfig, QuicTransportConfig, RecvStream, SendStream};
use iroh::{Endpoint, EndpointAddr, EndpointId, RelayMode, RelayUrl};
use iroh_relay::{tls::CaTlsConfig, RelayConfig, RelayMap, RelayQuicConfig};
use std::collections::BTreeMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::sync::mpsc as queue;
use tokio::time::timeout;

type Res<T> = Result<T, String>;
fn say(e: impl std::fmt::Display) -> String { format!("{e:#}") }

/// Where players meet. The certificate is our own: only this relay is trusted, no company in between.
#[derive(Clone)]
pub struct Relay { pub url: String, pub token: String, pub cert: Vec<u8>, pub quic: u16 }
impl Relay {
    /// Lines `url=`, `token=`, `cert=` (base64 of the DER) and `quic=` (port).
    pub fn parse(s: &str) -> Option<Relay> {
        let get = |k: &str| s.lines().find_map(|l| l.trim().strip_prefix(k)?.strip_prefix('=').map(|v| v.trim().to_string()));
        Some(Relay { url: get("url")?, token: get("token")?, cert: data_encoding::BASE64.decode(get("cert")?.as_bytes()).ok()?, quic: get("quic")?.parse().ok()? })
    }
}

#[derive(Clone)]
pub struct Options {
    pub relay: Relay,
    pub name: String,
    /// fingerprint of the map
    pub world: u64,
    /// never talk directly, to test the relay
    pub relay_only: bool,
    /// asks the router to help (UPnP)
    pub ask_router: bool,
    /// only through these addresses of this machine; empty = all, as in the game
    pub bind: Vec<std::net::IpAddr>,
}

/// What the game learns.
#[derive(Debug, Clone)]
pub enum News {
    /// the sign is open: this goes into the link
    Invite(String),
    Welcome { you: u16, day: u8, clock: f32 },
    Refused(No),
    Joined { id: u16, name: String },
    Left { id: u16 },
    Did { id: u16, what: u8 },
    Sky { day: u8, clock: f32 },
    /// the circle others come out of
    Gate(Door),
    /// host: a guest asks something of the ship
    Asked { id: u16, what: Ask },
    /// states with the moment they were true, on the host's clock
    Seen(Vec<(u16, f64, State)>),
    /// the session is over
    Over(String),
}
enum Do { Did(u8), Sky { day: u8, clock: f32 }, Sign(bool), Gate(Door), Ask(Ask), Kick(u16) }

/// How the connection is doing. On the host: sums over everyone, and the slowest answer.
#[derive(Clone, Copy, Debug, Default)]
pub struct Health { pub players: usize, pub direct: usize,
    /// of the direct ones, those inside a private network (house, tailnet)
    pub private: usize, pub rtt: f32, pub got: u64, pub lost: u64, pub sent_bytes: u64, pub heard_bytes: u64 }

struct Shared { start: Instant, mine: Mutex<Option<(State, f64)>>, clock: Mutex<Option<Clock>>,
    /// host: the ship as she is; guest: the ship as last told, and when
    ship: Mutex<Option<(Vessel, f64)>>,
    /// guest: own hands on the wheel; host: those of whoever steers
    hands: Mutex<Option<(u16, u32, [f32; 2], Instant)>>, health: Mutex<Health> }
impl Shared {
    fn here(&self) -> f64 { self.start.elapsed().as_secs_f64() * 1000.0 }
    /// The host's clock: without a `Clock` this is the host.
    fn host(&self, here: f64) -> Option<f64> { match &mut *self.clock.lock().unwrap() { Some(c) => c.host(here), None => Some(here) } }
}

/// One session, as host or as guest. Dropping it leaves.
pub struct Link { orders: queue::UnboundedSender<Do>, news: Receiver<News>, shared: Arc<Shared> }

fn runtime() -> &'static tokio::runtime::Runtime {
    static R: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    R.get_or_init(|| tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("rede").enable_all().build().expect("network thread"))
}

impl Link {
    pub fn host(o: Options) -> Link { Self::start(o, None) }
    pub fn join(o: Options, i: Invite) -> Link { Self::start(o, Some(i)) }
    fn start(o: Options, i: Option<Invite>) -> Link {
        let (tx, news) = channel();
        let (orders, rx) = queue::unbounded_channel();
        let shared = Arc::new(Shared { start: Instant::now(), mine: Default::default(), clock: Mutex::new(i.map(|_| Clock::default())), ship: Default::default(), hands: Default::default(), health: Default::default() });
        let s = shared.clone();
        runtime().spawn(async move {
            let out = tx.clone();
            let r = match i { None => host(o, s, tx, rx).await, Some(i) => join(o, i, s, tx, rx).await };
            let _ = out.send(News::Over(r.err().unwrap_or_default()));
        });
        Link { orders, news, shared }
    }
    /// Everything that happened since the last call.
    pub fn news(&self) -> Vec<News> { self.news.try_iter().collect() }
    /// My state right now. Call it every frame; the newest one travels.
    pub fn state(&self, s: State) { *self.shared.mine.lock().unwrap() = Some((s, self.shared.here())); }
    /// The host's clock in ms, once known.
    pub fn now(&self) -> Option<f64> { self.shared.host(self.shared.here()) }
    pub fn did(&self, what: u8) { let _ = self.orders.send(Do::Did(what)); }
    pub fn health(&self) -> Health { *self.shared.health.lock().unwrap() }
    // only the host's word counts for these
    pub fn sky(&self, day: u8, clock: f32) { let _ = self.orders.send(Do::Sky { day, clock }); }
    /// Closes the door to newcomers, or opens it with a fresh invitation (`News::Invite`).
    pub fn sign(&self, open: bool) { let _ = self.orders.send(Do::Sign(open)); }
    /// Tells everybody, and all who come later, about the circle.
    pub fn gate(&self, d: Door) { let _ = self.orders.send(Do::Gate(d)); }
    /// Host: the ship right now, every frame.
    pub fn ship(&self, v: Vessel) { *self.shared.ship.lock().unwrap() = Some((v, self.shared.here())); }
    /// Guest: the newest word of the ship, once, with the moment it was true.
    pub fn ship_news(&self) -> Option<(Vessel, f64)> { self.shared.ship.lock().unwrap().take() }
    /// Guest: something the ship should do.
    pub fn ask(&self, a: Ask) { let _ = self.orders.send(Do::Ask(a)); }
    /// Guest: how the controls are held at the wheel; none = not at the wheel.
    pub fn hold(&self, h: Option<[f32; 2]>) { *self.shared.hands.lock().unwrap() = h.map(|h| (0, 0, h, Instant::now())); }
    /// Host: how this guest holds them. Old news lets go.
    pub fn held(&self, id: u16) -> [f32; 2] { self.shared.hands.lock().unwrap().filter(|h| h.0 == id && h.3.elapsed() < Duration::from_millis(600)).map_or([0.0; 2], |h| h.2) }
    /// Host: whose hands count.
    pub fn steers(&self, id: u16) { *self.shared.hands.lock().unwrap() = Some((id, 0, [0.0; 2], Instant::now())); }
    pub fn kick(&self, id: u16) { let _ = self.orders.send(Do::Kick(id)); }
}

async fn endpoint(o: &Options) -> Res<(Endpoint, RelayUrl)> {
    let url: RelayUrl = o.relay.url.parse().map_err(say)?;
    let relay = RelayConfig::new(url.clone(), Some(RelayQuicConfig::new(o.relay.quic))).with_auth_token(o.relay.token.clone());
    let quic = QuicTransportConfig::builder().max_idle_timeout(Some(Duration::from_secs(15).try_into().map_err(say)?)).build();
    // the minimal preset announces nobody on public directories
    let mut b = Endpoint::builder(presets::Minimal)
        .alpns(vec![ALPN.to_vec()])
        .relay_mode(RelayMode::Custom(RelayMap::from_iter([relay])))
        .ca_tls_config(CaTlsConfig::custom_roots([o.relay.cert.clone().into()]))
        .transport_config(quic);
    if !o.ask_router { b = b.portmapper_config(PortmapperConfig::Disabled); }
    if o.relay_only || !o.bind.is_empty() { b = b.clear_ip_transports(); }
    if !o.relay_only { for a in &o.bind { b = b.bind_addr(std::net::SocketAddr::new(*a, 0)).map_err(say)?; } }
    let e = b.bind().await.map_err(say)?;
    if timeout(Duration::from_secs(12), e.online()).await.is_err() { e.close().await; return Err("O intermediário não respondeu.".into()); }
    Ok((e, url))
}

async fn send(s: &mut SendStream, m: &Msg) -> Res<()> {
    let b = m.encode();
    let mut f = (b.len() as u16).to_le_bytes().to_vec();
    f.extend(b);
    s.write_all(&f).await.map_err(say)
}
async fn recv(s: &mut RecvStream) -> Res<Msg> {
    let mut n = [0u8; 2];
    s.read_exact(&mut n).await.map_err(say)?;
    let n = u16::from_le_bytes(n) as usize;
    if n > FRAME { return Err("message too long".into()); }
    let mut b = vec![0; n];
    s.read_exact(&mut b).await.map_err(say)?;
    Msg::decode(&b).ok_or("message not understood".into())
}
/// Direct or not, inside a private network or not, and the round trip in ms.
fn path(c: &Connection) -> (bool, bool, f32) {
    let private = |a: &iroh::TransportAddr| match a {
        iroh::TransportAddr::Ip(a) => match a.ip().to_canonical() {
            std::net::IpAddr::V4(v) => v.is_private() || v.is_loopback() || v.is_link_local() || v.octets()[0] == 100 && v.octets()[1] & 0xc0 == 64,
            std::net::IpAddr::V6(v) => v.is_loopback() || v.is_unique_local() || v.is_unicast_link_local(),
        },
        _ => false,
    };
    c.paths().iter().find(|p| p.is_selected()).map_or((false, false, 0.0), |p| (p.is_ip(), private(p.remote_addr()), p.rtt().as_secs_f32() * 1000.0))
}
fn room(c: &Connection) -> usize { c.max_datagram_size().unwrap_or(1100).min(1200) }

// ---------------------------------------------------------------- host

struct Guest { conn: Connection, tell: queue::Sender<Msg> }
struct Hall { host: Host, guests: BTreeMap<u16, Guest> }
impl Hall {
    fn all(&self, m: &Msg, but: u16) {
        for (id, g) in &self.guests {
            // whoever cannot keep up with a queue this long is gone already
            if *id != but && g.tell.try_send(m.clone()).is_err() { g.conn.close(1u32.into(), b"slow"); }
        }
    }
}
type Shown = Arc<Mutex<Hall>>;

async fn host(o: Options, sh: Arc<Shared>, news: Sender<News>, mut orders: queue::UnboundedReceiver<Do>) -> Res<()> {
    let (ep, _) = endpoint(&o).await?;
    let mut pass = [0u8; 16];
    getrandom::fill(&mut pass).map_err(say)?;
    let hall: Shown = Arc::new(Mutex::new(Hall { host: Host::new(&o.name, o.world, pass), guests: BTreeMap::new() }));
    let me = *ep.id().as_bytes();
    let _ = news.send(News::Invite(Invite { host: me, pass }.encode()));

    let (e, h, s, n) = (ep.clone(), hall.clone(), sh.clone(), news.clone());
    let door = tokio::spawn(async move {
        // strangers knocking all at once wait outside
        let knocking = Arc::new(tokio::sync::Semaphore::new(64));
        while let Some(inc) = e.accept().await {
            let Ok(turn) = knocking.clone().try_acquire_owned() else { inc.refuse(); continue };
            let (h, s, n) = (h.clone(), s.clone(), n.clone());
            tokio::spawn(async move {
                let Ok(Ok((conn, tx, rx, m))) = timeout(Duration::from_secs(10), async {
                    let c = inc.await.map_err(say)?;
                    let (tx, mut rx) = c.accept_bi().await.map_err(say)?;
                    let m = recv(&mut rx).await?;
                    Res::Ok((c, tx, rx, m))
                }).await else { return };
                drop(turn);
                guest(h, s, n, conn, tx, rx, m).await;
            });
        }
    });

    let mut beat = tokio::time::interval(Duration::from_millis(1000 / RATE as u64));
    beat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        tokio::select! {
            _ = beat.tick() => {
                let now = sh.here() as u64;
                let (mut out, mut health) = (vec![], Health::default());
                let mine = *sh.mine.lock().unwrap();
                {
                    let mut l = hall.lock().unwrap();
                    let l = &mut *l;
                    if let Some((s, t)) = mine { l.host.mine(s, t as u64); }
                    l.host.turn();
                    if let Some((v, t)) = *sh.ship.lock().unwrap() {
                        l.host.ship = v.pos;
                        let p = v.put(t as u32);
                        out.extend(l.guests.values().map(|g| (g.conn.clone(), p.clone())));
                    }
                    for (id, g) in &l.guests {
                        for p in l.host.view(*id, now, room(&g.conn)) { out.push((g.conn.clone(), p)); }
                    }
                    let seen: Vec<_> = l.host.everyone(now).into_iter().map(|(id, age, s)| (id, now as f64 - age as f64, s)).collect();
                    if !seen.is_empty() { let _ = news.send(News::Seen(seen)); }
                    health.players = l.host.count();
                    for g in l.guests.values() {
                        let (d, private, rtt) = path(&g.conn);
                        let s = g.conn.stats();
                        health.direct += d as usize;
                        health.private += private as usize;
                        health.rtt = health.rtt.max(rtt);
                        health.sent_bytes += s.udp_tx.bytes;
                        health.heard_bytes += s.udp_rx.bytes;
                    }
                }
                for (c, p) in out { let _ = c.send_datagram(p.into()); }
                *sh.health.lock().unwrap() = health;
            }
            d = orders.recv() => {
                let Some(d) = d else { break };
                let mut l = hall.lock().unwrap();
                match d {
                    Do::Did(what) => l.all(&Msg::Did { id: 0, what }, 0),
                    Do::Sky { day, clock } => { l.host.day = day; l.host.clock = clock; l.all(&Msg::Sky { day, clock }, 0); }
                    Do::Gate(d) => { l.host.gate = if let Door::Open(g) = d { Some(g) } else { None }; l.all(&Msg::Gate(d), 0); }
                    // a new sign has a new password: old invitations stay dead
                    Do::Sign(open) => {
                        l.host.sign = None;
                        if open && getrandom::fill(&mut pass).is_ok() {
                            l.host.sign = Some(pass);
                            let _ = news.send(News::Invite(Invite { host: me, pass }.encode()));
                        }
                    }
                    Do::Ask(_) => {}
                    Do::Kick(id) => if let Some(g) = l.guests.get(&id) { g.conn.close(2u32.into(), b"kick"); },
                }
            }
        }
    }
    door.abort();
    for g in hall.lock().unwrap().guests.values() { g.conn.close(0u32.into(), b"bye"); }
    let _ = timeout(Duration::from_secs(3), ep.close()).await;
    Ok(())
}

async fn guest(hall: Shown, sh: Arc<Shared>, news: Sender<News>, conn: Connection, mut tx: SendStream, mut rx: RecvStream, m: Msg) {
    let (tell, mut said) = queue::channel::<Msg>(1024);
    // in one go: whoever enters next is announced after the list of those already here
    let entered = {
        let mut l = hall.lock().unwrap();
        l.host.enter(&m).map(|(id, first)| {
            let name = l.host.name(id).unwrap_or_default().to_string();
            l.all(&Msg::Joined { id, name: name.clone() }, id);
            l.guests.insert(id, Guest { conn: conn.clone(), tell });
            (id, name, first)
        })
    };
    let (id, name, first) = match entered {
        Ok(v) => v,
        Err(no) => {
            let _ = send(&mut tx, &Msg::Refused(no)).await;
            let _ = tx.finish();
            let _ = timeout(Duration::from_secs(3), conn.closed()).await;
            return;
        }
    };
    let _ = news.send(News::Joined { id, name });
    let c = conn.clone();
    let voice = tokio::spawn(async move {
        for m in first { if send(&mut tx, &m).await.is_err() { return; } }
        while let Some(m) = said.recv().await { if send(&mut tx, &m).await.is_err() { break; } }
        c.close(1u32.into(), b"");
    });
    let (c, h, s) = (conn.clone(), hall.clone(), sh.clone());
    let ear = tokio::spawn(async move { while let Ok(b) = c.read_datagram().await {
        if let Some((at, v)) = get_hands(&b) {
            if let Some(q) = &mut *s.hands.lock().unwrap() { if q.0 == id && at > q.1 { *q = (id, at, v, Instant::now()); } }
        } else { h.lock().unwrap().host.hear(id, &b, s.here() as u64); }
    } });
    let (mut left, mut since) = (20.0f64, Instant::now());
    while let Ok(m) = recv(&mut rx).await {
        // at most twenty deeds in a burst, ten a second
        left = (left + since.elapsed().as_secs_f64() * 10.0).min(20.0);
        since = Instant::now();
        if left < 1.0 { continue; }
        left -= 1.0;
        match m {
            Msg::Did { what, .. } => { hall.lock().unwrap().all(&Msg::Did { id, what }, id); let _ = news.send(News::Did { id, what }); }
            // only from the deck, and letting go always counts
            Msg::Ask(what) => if what == Ask::Helm(false) || hall.lock().unwrap().host.aboard(id) { let _ = news.send(News::Asked { id, what }); },
            _ => {}
        }
    }
    conn.close(0u32.into(), b"");
    ear.abort();
    voice.abort();
    let mut l = hall.lock().unwrap();
    l.guests.remove(&id);
    if l.host.leave(id) { l.all(&Msg::Left { id }, id); let _ = news.send(News::Left { id }); }
}

// ---------------------------------------------------------------- guest

async fn join(o: Options, i: Invite, sh: Arc<Shared>, news: Sender<News>, mut orders: queue::UnboundedReceiver<Do>) -> Res<()> {
    let id = EndpointId::from_bytes(&i.host).map_err(|_| No::Unclear.say().to_string())?;
    let (ep, url) = endpoint(&o).await?;
    let r = visit(&o, &ep, EndpointAddr::new(id).with_relay_url(url), i.pass, sh, news, &mut orders).await;
    let _ = timeout(Duration::from_secs(3), ep.close()).await;
    r
}
async fn visit(o: &Options, ep: &Endpoint, to: EndpointAddr, pass: [u8; 16], sh: Arc<Shared>, news: Sender<News>, orders: &mut queue::UnboundedReceiver<Do>) -> Res<()> {
    let gone = || "O anfitrião não foi encontrado. Ele ainda está jogando?".to_string();
    let conn = timeout(Duration::from_secs(20), ep.connect(to, ALPN)).await.map_err(|_| gone())?.map_err(|_| gone())?;
    let (mut tx, mut rx) = conn.open_bi().await.map_err(say)?;
    send(&mut tx, &Msg::Hello { version: VERSION, world: o.world, pass, name: tidy_name(&o.name) }).await?;
    match timeout(Duration::from_secs(10), recv(&mut rx)).await.map_err(|_| gone())?? {
        Msg::Welcome { you, day, clock } => { let _ = news.send(News::Welcome { you, day, clock }); }
        Msg::Refused(no) => { let _ = news.send(News::Refused(no)); conn.close(0u32.into(), b""); return Err(no.say().into()); }
        _ => return Err(No::Unclear.say().into()),
    }
    let n = news.clone();
    let words = tokio::spawn(async move {
        while let Ok(m) = recv(&mut rx).await {
            let _ = n.send(match m {
                Msg::Joined { id, name } => News::Joined { id, name },
                Msg::Left { id } => News::Left { id },
                Msg::Did { id, what } => News::Did { id, what },
                Msg::Sky { day, clock } => News::Sky { day, clock },
                Msg::Gate(d) => News::Gate(d),
                _ => continue,
            });
        }
    });
    let mut beat = tokio::time::interval(Duration::from_millis(1000 / RATE as u64));
    beat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let (mut top, mut first) = (0u32, None::<u32>);
    let mut got = 0u64;
    let (mut sent, mut ship) = (0u32, 0u32);
    let end = loop {
        tokio::select! {
            d = conn.read_datagram() => {
                let Ok(d) = d else { break Err(match conn.close_reason() {
                    Some(iroh::endpoint::ConnectionError::ApplicationClosed(c)) if c.error_code == 2u32.into() => "O anfitrião pediu que você saísse.".into(),
                    Some(iroh::endpoint::ConnectionError::ApplicationClosed(_)) => "O anfitrião encerrou a sessão.".into(),
                    _ => "A conexão com o anfitrião caiu.".to_string(),
                }) };
                if let Some((at, v)) = Vessel::get(&d) {
                    if at > ship { ship = at; *sh.ship.lock().unwrap() = Some((v, at as f64)); }
                    continue;
                }
                let Some((seq, at, all)) = get_seen(&d) else { continue };
                if let Some(c) = &mut *sh.clock.lock().unwrap() { c.hear(at as f64, sh.here()); }
                got += 1;
                top = top.max(seq);
                let f = *first.get_or_insert(seq);
                { let mut h = sh.health.lock().unwrap(); h.got = got; h.lost = (top.saturating_sub(f) as u64 + 1).saturating_sub(got); }
                let _ = news.send(News::Seen(all.into_iter().map(|(id, age, s)| (id, at as f64 - age as f64, s)).collect()));
            }
            _ = beat.tick() => {
                let mine = *sh.mine.lock().unwrap();
                if let Some((s, t)) = mine {
                    // before the first word of the host there is no common clock to stamp with
                    if let Some(at) = sh.host(t).filter(|t| *t >= 0.0) {
                        let at = at as u32;
                        if at > sent {
                            sent = at;
                            let _ = conn.send_datagram(put_mine(at, &s).into());
                            if let Some(h) = *sh.hands.lock().unwrap() { let _ = conn.send_datagram(put_hands(at, h.2).into()); }
                        }
                    }
                }
                let ((d, private, rtt), s) = (path(&conn), conn.stats());
                let mut h = sh.health.lock().unwrap();
                (h.players, h.direct, h.private, h.rtt, h.sent_bytes, h.heard_bytes) = (1, d as usize, private as usize, rtt, s.udp_tx.bytes, s.udp_rx.bytes);
            }
            d = orders.recv() => match d {
                None => { conn.close(0u32.into(), b"bye"); break Ok(()); }
                Some(Do::Did(what)) => send(&mut tx, &Msg::Did { id: 0, what }).await?,
                Some(Do::Ask(a)) => send(&mut tx, &Msg::Ask(a)).await?,
                Some(_) => {}
            },
        }
    };
    words.abort();
    end
}

// ---------------------------------------------------------------- asking from outside

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Circle { Open, Closed,
    /// nobody answers: the game was closed or lost its connection
    Away,
    /// it cannot be known now
    Unknown }

/// Tells whether an invitation is still good, without using it up and without entering.
pub struct Doorman { ep: Endpoint, url: RelayUrl }
impl Doorman {
    pub async fn new(relay: Relay) -> Res<Doorman> {
        // through the relay only: players' addresses are none of its business
        let o = Options { relay, name: String::new(), world: 0, relay_only: true, ask_router: false, bind: vec![] };
        let (ep, url) = endpoint(&o).await?;
        Ok(Doorman { ep, url })
    }
    pub async fn ask(&self, i: Invite) -> Circle {
        let Ok(id) = EndpointId::from_bytes(&i.host) else { return Circle::Closed };
        if timeout(Duration::from_secs(1), self.ep.online()).await.is_err() { return Circle::Unknown; }
        let to = EndpointAddr::new(id).with_relay_url(self.url.clone());
        // Hosts up to version 2 look at the version before the password, later ones after it:
        // whoever still says "update" to the old greeting has found the password good
        for version in [VERSION, 2] {
            match self.greet(&to, i.pass, version).await {
                Ok(Msg::Refused(No::Closed)) => return Circle::Closed,
                Ok(Msg::Refused(No::OtherWorld | No::Full)) => return Circle::Open,
                Ok(Msg::Refused(No::Update)) => {}
                Ok(_) => return Circle::Unknown,
                Err(true) => return Circle::Away,
                Err(false) => return Circle::Unknown,
            }
        }
        Circle::Open
    }
    /// One greeting and its answer. No map has the number 0, so a good password is answered with "another world".
    /// An error tells whether nobody was there at all.
    async fn greet(&self, to: &EndpointAddr, pass: [u8; 16], version: u16) -> Result<Msg, bool> {
        let Ok(Ok(conn)) = timeout(Duration::from_secs(6), self.ep.connect(to.clone(), ALPN)).await else { return Err(true) };
        let r = timeout(Duration::from_secs(4), async {
            let (mut tx, mut rx) = conn.open_bi().await.map_err(say)?;
            send(&mut tx, &Msg::Hello { version, world: 0, pass, name: String::new() }).await?;
            recv(&mut rx).await
        }).await;
        conn.close(0u32.into(), b"");
        r.ok().and_then(|r| r.ok()).ok_or(false)
    }
}
