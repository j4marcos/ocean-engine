//! Everything that travels, byte by byte. Whatever arrives is suspect: decoding never panics and
//! never yields a value the game could not have produced.
use data_encoding::BASE64URL_NOPAD as B64;
use std::f32::consts::{PI, TAU};

pub const ALPN: &[u8] = b"ocean-engine/1";
/// Sent in the greeting. Raise it whenever a message changes.
pub const VERSION: u16 = 3;
/// States per second.
pub const RATE: u32 = 20;
/// Largest reliable message.
pub const FRAME: usize = 2048;
const EDGE: f32 = 6500.0;
const LOW: f32 = -100.0;
const HIGH: f32 = 2600.0;
const FAST: f32 = 300.0;

pub const MOUNTED: u8 = 1;
pub const GROUNDED: u8 = 2;
pub const WITCH: u8 = 4;
/// Coming through a gate: only what is past its surface can be seen.
pub const CROSSING: u8 = 8;
/// On the ship: place, speed and angles are told in her own frame, so that feet stay on the planks
/// however late the news of either arrives.
pub const ABOARD: u8 = 16;
/// Nobody holds the wheel.
pub const NOBODY: u16 = u16::MAX;
const HULL: f32 = 40.0;

/// The circle guests come out of: its middle, the way out of the surface, and its top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate { pub pos: [f32; 3], pub out: [f32; 3], pub up: [f32; 3] }
/// `Open` stays until it is told to go: closed after use, or broken.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Door { Open(Gate), Used, Broken }

impl Gate {
    /// Seconds from the first stir in the circle until both feet are free.
    pub const TIME: f32 = 4.4;
    /// On the ground one rises out of it; out of a wall one walks.
    pub fn flat(&self) -> bool { self.out[1] > 0.6 }
    /// Someone coming through, `t` seconds after setting out.
    pub fn cross(&self, t: f32) -> State {
        // the surface holds on: the way out goes in three pulls
        let way = |t: f32| {
            let k = ((t - 0.9) / (Self::TIME - 0.9)).clamp(0.0, 1.0);
            k - (k * TAU * 3.0).sin() * 0.040
        };
        let (k, v) = (way(t), (way(t + 0.01) - way(t - 0.01)) / 0.02);
        let (dir, from, to, face) = if self.flat() { ([0.0, 1.0, 0.0], -2.45, 0.03, self.up.map(|v| -v)) } else { (self.out, -1.0, 0.95, self.out) };
        let low = if self.flat() { 0.0 } else { 1.15 };
        let at = |i: usize| self.pos[i] + dir[i] * (from + (to - from) * k) - if i == 1 { low } else { 0.0 };
        let heading = (-face[0]).atan2(-face[2]);
        State { pos: [at(0), at(1), at(2)], vel: [0, 1, 2].map(|i| dir[i] * (to - from) * v), yaw: heading, heading, flags: if t < Self::TIME { CROSSING } else { GROUNDED }, ..Default::default() }
    }
}

/// What the others need to draw a player. Cloth, steps and wind are worked out where they are seen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    /// where the eyes look, and where the body faces
    pub yaw: f32,
    pub pitch: f32,
    pub heading: f32,
    /// progress of a ritual, 0..1
    pub ritual: f32,
    pub flags: u8,
}

pub struct Reader<'a>(pub &'a [u8]);
impl<'a> Reader<'a> {
    pub fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.0.len() < n { return None; }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Some(a)
    }
    fn arr<const N: usize>(&mut self) -> Option<[u8; N]> { self.take(N)?.try_into().ok() }
    pub fn u8(&mut self) -> Option<u8> { Some(self.arr::<1>()?[0]) }
    pub fn u16(&mut self) -> Option<u16> { Some(u16::from_le_bytes(self.arr()?)) }
    pub fn u32(&mut self) -> Option<u32> { Some(u32::from_le_bytes(self.arr()?)) }
    pub fn u64(&mut self) -> Option<u64> { Some(u64::from_le_bytes(self.arr()?)) }
    fn i24(&mut self) -> Option<i32> { let b = self.arr::<3>()?; Some(i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8) }
    fn i16(&mut self) -> Option<i16> { Some(i16::from_le_bytes(self.arr()?)) }
    fn text(&mut self) -> Option<String> { let n = self.u8()? as usize; Some(String::from_utf8_lossy(self.take(n)?).into_owned()) }
}
fn text(out: &mut Vec<u8>, s: &str) {
    let mut n = s.len().min(255);
    while !s.is_char_boundary(n) { n -= 1; }
    out.push(n as u8);
    out.extend(&s.as_bytes()[..n]);
}
/// A name others can read: no control characters, no more than 24 letters.
pub fn tidy_name(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_control()).take(24).collect();
    if s.trim().is_empty() { "Fantasma".into() } else { s.trim().into() }
}

impl State {
    pub const BYTES: usize = 23;
    pub fn put(&self, out: &mut Vec<u8>) {
        for (v, lo, hi) in [(self.pos[0], -EDGE, EDGE), (self.pos[1], LOW, HIGH), (self.pos[2], -EDGE, EDGE)] {
            out.extend(&((v.clamp(lo, hi) * 100.0).round() as i32).to_le_bytes()[..3]);
        }
        for v in self.vel { out.extend(((v.clamp(-FAST, FAST) * 100.0).round() as i16).to_le_bytes()); }
        for a in [self.yaw, self.heading, self.pitch] { out.extend((((a + PI).rem_euclid(TAU) / TAU * 65535.0) as u16).to_le_bytes()); }
        out.push((self.ritual.clamp(0.0, 1.0) * 255.0) as u8);
        out.push(self.flags);
    }
    pub fn get(r: &mut Reader) -> Option<State> {
        let mut s = State::default();
        for k in 0..3 { s.pos[k] = r.i24()? as f32 * 0.01; }
        for k in 0..3 { s.vel[k] = (r.i16()? as f32 * 0.01).clamp(-FAST, FAST); }
        let mut angle = || Some(r.u16()? as f32 / 65535.0 * TAU - PI);
        (s.yaw, s.heading, s.pitch) = (angle()?, angle()?, angle()?);
        s.ritual = r.u8()? as f32 / 255.0;
        s.flags = r.u8()?;
        if s.flags & ABOARD != 0 { s.pos = s.pos.map(|v| v.clamp(-HULL, HULL)); }
        s.pos = [s.pos[0].clamp(-EDGE, EDGE), s.pos[1].clamp(LOW, HIGH), s.pos[2].clamp(-EDGE, EDGE)];
        Some(s)
    }
}

/// The ship of the host's world: everything needed to draw her elsewhere.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vessel {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub course: f32,
    /// her own clock, from which the wind follows
    pub t: f32,
    /// each -1..1: rudder, sails, yards of the main and of the fore mast, anchor, turn, zigzag
    pub gear: [f32; 7],
    /// what the crew is about; the game gives the bits their meaning
    pub flags: u8,
    /// who holds the wheel; 0 is the host
    pub pilot: u16,
}
impl Vessel {
    pub fn put(&self, at: u32) -> Vec<u8> {
        let mut o = vec![3];
        o.extend(at.to_le_bytes());
        for v in self.pos.iter().chain(&self.vel).chain(&[self.yaw, self.pitch, self.roll, self.course, self.t]) { o.extend(v.to_le_bytes()); }
        for v in self.gear { o.push((v.clamp(-1.0, 1.0) * 127.0).round() as i8 as u8); }
        o.push(self.flags);
        o.extend(self.pilot.to_le_bytes());
        o
    }
    pub fn get(b: &[u8]) -> Option<(u32, Vessel)> {
        let mut r = Reader(b);
        if r.u8()? != 3 { return None; }
        let at = r.u32()?;
        let mut f = |lo: f32, hi: f32| { let v = f32::from_bits(r.u32()?); v.is_finite().then_some(v.clamp(lo, hi)) };
        let mut v = Vessel { pos: [f(-EDGE, EDGE)?, f(-50.0, 50.0)?, f(-EDGE, EDGE)?], vel: [f(-40.0, 40.0)?, f(-40.0, 40.0)?, f(-40.0, 40.0)?], yaw: f(-PI, PI)?, pitch: f(-1.0, 1.0)?, roll: f(-1.0, 1.0)?, course: f(-PI, PI)?, t: f(0.0, 1e7)?, ..Default::default() };
        for g in &mut v.gear { *g = (r.u8()? as i8 as f32 / 127.0).max(-1.0); }
        v.flags = r.u8()?;
        v.pilot = r.u16()?;
        Some((at, v))
    }
}
/// Unreliable: how a guest at the wheel holds the controls: course and sails, each -1..1.
pub fn put_hands(at: u32, h: [f32; 2]) -> Vec<u8> {
    let mut o = vec![4];
    o.extend(at.to_le_bytes());
    for v in h { o.push((v.clamp(-1.0, 1.0) * 127.0).round() as i8 as u8); }
    o
}
pub fn get_hands(b: &[u8]) -> Option<(u32, [f32; 2])> {
    let mut r = Reader(b);
    if r.u8()? != 4 { return None; }
    let at = r.u32()?;
    let mut v = || Some((r.u8()? as i8 as f32 / 127.0).max(-1.0));
    Some((at, [v()?, v()?]))
}

/// Unreliable: a guest's own state and when it was true, in ms of the host's clock. Stamped on
/// leaving: a stamp on arrival would turn every unevenness of the network into a jerk.
pub fn put_mine(at: u32, s: &State) -> Vec<u8> {
    let mut o = vec![1];
    o.extend(at.to_le_bytes());
    s.put(&mut o);
    o
}
pub fn get_mine(b: &[u8]) -> Option<(u32, State)> {
    let mut r = Reader(b);
    if r.u8()? != 1 { return None; }
    Some((r.u32()?, State::get(&mut r)?))
}

/// One player inside a snapshot: who, how old the state already was when sent (ms), the state.
pub type Seen = (u16, u16, State);
pub const HEAD: usize = 10;
pub const EACH: usize = State::BYTES + 4;
/// Unreliable: what the host tells a guest. `seq` counts packets of that guest, `at` is the host's clock in ms.
pub fn put_seen(seq: u32, at: u32, all: &[Seen]) -> Vec<u8> {
    let mut o = Vec::with_capacity(HEAD + EACH * all.len());
    o.push(2);
    o.extend(seq.to_le_bytes());
    o.extend(at.to_le_bytes());
    o.push(all.len() as u8);
    for (id, age, s) in all { o.extend(id.to_le_bytes()); o.extend(age.to_le_bytes()); s.put(&mut o); }
    o
}
pub fn get_seen(b: &[u8]) -> Option<(u32, u32, Vec<Seen>)> {
    let mut r = Reader(b);
    if r.u8()? != 2 { return None; }
    let (seq, at, n) = (r.u32()?, r.u32()?, r.u8()?);
    let all = (0..n).map(|_| Some((r.u16()?, r.u16()?, State::get(&mut r)?))).collect::<Option<_>>()?;
    Some((seq, at, all))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum No { Update, OtherWorld, Closed, Full, Unclear }
impl No {
    pub const ALL: [No; 5] = [No::Update, No::OtherWorld, No::Closed, No::Full, No::Unclear];
    pub fn say(self) -> &'static str {
        match self {
            No::Update => "As versões do jogo são diferentes. Atualizem os dois.",
            No::OtherWorld => "O mapa deste jogo é diferente do mapa do anfitrião.",
            No::Closed => "O sinal foi fechado ou o convite não vale mais.",
            No::Full => "O mundo não aceita mais ninguém agora.",
            No::Unclear => "O convite não foi entendido.",
        }
    }
}

/// What a guest asks of the ship. The host decides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask { Helm(bool), Anchor(bool), Course(f32) }

/// Reliable and in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Hello { version: u16, world: u64, pass: [u8; 16], name: String },
    /// `day` = time of day, `clock` = seconds of the world, so waves are the same for all
    Welcome { you: u16, day: u8, clock: f32 },
    Refused(No),
    Joined { id: u16, name: String },
    Left { id: u16 },
    /// something a player did; the game gives `what` its meaning
    Did { id: u16, what: u8 },
    Sky { day: u8, clock: f32 },
    Gate(Door),
    Ask(Ask),
}
impl Msg {
    pub fn encode(&self) -> Vec<u8> {
        let mut o = vec![];
        match self {
            Msg::Hello { version, world, pass, name } => { o.push(1); o.extend(version.to_le_bytes()); o.extend(world.to_le_bytes()); o.extend(pass); text(&mut o, name); }
            Msg::Welcome { you, day, clock } => { o.push(2); o.extend(you.to_le_bytes()); o.push(*day); o.extend(clock.to_le_bytes()); }
            Msg::Refused(n) => o.extend([3, No::ALL.iter().position(|q| q == n).unwrap_or(4) as u8]),
            Msg::Joined { id, name } => { o.push(4); o.extend(id.to_le_bytes()); text(&mut o, name); }
            Msg::Left { id } => { o.push(5); o.extend(id.to_le_bytes()); }
            Msg::Did { id, what } => { o.push(6); o.extend(id.to_le_bytes()); o.push(*what); }
            Msg::Sky { day, clock } => { o.push(7); o.push(*day); o.extend(clock.to_le_bytes()); }
            Msg::Gate(d) => {
                o.extend([8, match d { Door::Open(_) => 0, Door::Used => 1, Door::Broken => 2 }]);
                if let Door::Open(g) = d { for v in [g.pos, g.out, g.up].concat() { o.extend(v.to_le_bytes()); } }
            }
            Msg::Ask(a) => {
                let (k, v) = match *a { Ask::Helm(b) => (0, b as u8 as f32), Ask::Anchor(b) => (1, b as u8 as f32), Ask::Course(y) => (2, y) };
                o.extend([9, k]);
                o.extend(v.to_le_bytes());
            }
        }
        o
    }
    pub fn decode(b: &[u8]) -> Option<Msg> {
        let mut r = Reader(b);
        let clock = |r: &mut Reader| { let v = f32::from_bits(r.u32()?); (v.is_finite() && v >= 0.0).then_some(v) };
        Some(match r.u8()? {
            1 => Msg::Hello { version: r.u16()?, world: r.u64()?, pass: r.arr()?, name: tidy_name(&r.text()?) },
            2 => Msg::Welcome { you: r.u16()?, day: r.u8()?, clock: clock(&mut r)? },
            3 => Msg::Refused(*No::ALL.get(r.u8()? as usize)?),
            4 => Msg::Joined { id: r.u16()?, name: tidy_name(&r.text()?) },
            5 => Msg::Left { id: r.u16()? },
            6 => Msg::Did { id: r.u16()?, what: r.u8()? },
            7 => Msg::Sky { day: r.u8()?, clock: clock(&mut r)? },
            8 => Msg::Gate(match r.u8()? {
                0 => {
                    let mut three = || { let v = [f32::from_bits(r.u32()?), f32::from_bits(r.u32()?), f32::from_bits(r.u32()?)]; v.iter().all(|v| v.is_finite()).then_some(v) };
                    let g = Gate { pos: three()?, out: three()?, up: three()? };
                    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
                    // a frame that could not lie on any surface would throw people about
                    let inside = g.pos[0].abs() <= EDGE && g.pos[2].abs() <= EDGE && (LOW..=HIGH).contains(&g.pos[1]);
                    if !inside || (dot(g.out, g.out) - 1.0).abs() > 0.01 || (dot(g.up, g.up) - 1.0).abs() > 0.01 || dot(g.out, g.up).abs() > 0.01 { return None; }
                    Door::Open(g)
                }
                1 => Door::Used,
                2 => Door::Broken,
                _ => return None,
            }),
            9 => {
                let (k, v) = (r.u8()?, f32::from_bits(r.u32()?));
                if !v.is_finite() { return None; }
                Msg::Ask(match k { 0 => Ask::Helm(v > 0.5), 1 => Ask::Anchor(v > 0.5), 2 => Ask::Course(v.clamp(-PI, PI)), _ => return None })
            }
            _ => return None,
        })
    }
}

/// What the link carries: who the host is and the password of the sign. No address of anyone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Invite { pub host: [u8; 32], pub pass: [u8; 16] }
impl Invite {
    pub fn encode(&self) -> String {
        let mut b = vec![1u8];
        b.extend(self.host);
        b.extend(self.pass);
        B64.encode(&b)
    }
    /// Accepts the bare code or the whole link.
    pub fn decode(s: &str) -> Option<Invite> {
        let s = s.trim();
        let s = s.rsplit(['#', '/']).next()?;
        if s.len() != 66 { return None; }
        let b = B64.decode(s.as_bytes()).ok()?;
        if b[0] != 1 { return None; }
        Some(Invite { host: b[1..33].try_into().ok()?, pass: b[33..49].try_into().ok()? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn state_survives_the_trip() {
        let s = State { pos: [-6123.45, 1890.12, 42.0], vel: [-150.0, 33.3, 149.9], yaw: 3.0, pitch: -1.2, heading: -3.1, ritual: 0.5, flags: MOUNTED | WITCH };
        let mut b = vec![];
        s.put(&mut b);
        assert_eq!(b.len(), State::BYTES);
        let q = State::get(&mut Reader(&b)).unwrap();
        for k in 0..3 { assert!((q.pos[k] - s.pos[k]).abs() < 0.011 && (q.vel[k] - s.vel[k]).abs() < 0.011, "{q:?}"); }
        assert!((q.yaw - s.yaw).abs() < 2e-4 && (q.pitch - s.pitch).abs() < 2e-4 && (q.heading - s.heading).abs() < 2e-4);
        assert_eq!(q.flags, s.flags);
    }
    #[test]
    fn the_ship_survives_the_trip() {
        let v = Vessel { pos: [-2250.5, 0.3, 1600.25], vel: [7.0, 0.1, -3.0], yaw: 1.94, pitch: 0.02, roll: -0.1, course: -2.0, t: 812.5, gear: [1.0, 0.0, -1.0, 0.0, 1.0, 1.0, -1.0], flags: 5, pilot: 3 };
        assert_eq!(Vessel::get(&v.put(77)), Some((77, v)));
        assert_eq!(Vessel::get(&Vessel { pos: [f32::NAN; 3], ..v }.put(1)), None);
        assert_eq!(get_hands(&put_hands(9, [1.0, -1.0])), Some((9, [1.0, -1.0])));
        let mut b = vec![];
        State { pos: [900.0, 4.75, 9.85], flags: ABOARD, ..Default::default() }.put(&mut b);
        assert_eq!(State::get(&mut Reader(&b)).unwrap().pos[0], HULL, "nobody is aboard far from the ship");
    }
    #[test]
    fn nonsense_never_breaks_it() {
        let mut x = 0x9e3779b97f4a7c15u64;
        for n in 0..200_000usize {
            let b: Vec<u8> = (0..n % 90).map(|k| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; if k == 0 { x as u8 % 10 } else { x as u8 } }).collect();
            if let Some((_, s)) = get_mine(&b) { assert!(s.pos.iter().chain(&s.vel).all(|v| v.is_finite()) && s.pos[0].abs() <= EDGE); }
            let _ = (get_seen(&b), Vessel::get(&b), get_hands(&b), Msg::decode(&b), Invite::decode(&String::from_utf8_lossy(&b)));
        }
        let bad = State { pos: [f32::NAN, f32::INFINITY, 0.0], ..Default::default() };
        let mut b = vec![];
        bad.put(&mut b);
        assert!(State::get(&mut Reader(&b)).unwrap().pos.iter().all(|v| v.is_finite()));
    }
    #[test]
    fn messages_and_invites() {
        for m in [Msg::Hello { version: 1, world: 7, pass: [3; 16], name: "João".into() }, Msg::Welcome { you: 9, day: 3, clock: 12.5 }, Msg::Refused(No::Closed), Msg::Joined { id: 2, name: "Bruxa".into() }, Msg::Left { id: 2 }, Msg::Did { id: 1, what: 4 }, Msg::Sky { day: 1, clock: 0.0 }] {
            assert_eq!(Msg::decode(&m.encode()), Some(m));
        }
        let i = Invite { host: [200; 32], pass: [17; 16] };
        assert_eq!(Invite::decode(&i.encode()), Some(i));
        assert_eq!(Invite::decode(&format!(" https://exemplo.org/entrar/#{}\n", i.encode())), Some(i));
        assert_eq!(Invite::decode(&format!("ocean-engine://entrar/{}", i.encode())), Some(i));
    }
    #[test]
    fn a_gate_brings_everyone_out() {
        let ground = Gate { pos: [10.0, 50.0, -7.0], out: [0.0, 1.0, 0.0], up: [0.0, 0.0, -1.0] };
        let wall = Gate { pos: [10.0, 50.0, -7.0], out: [1.0, 0.0, 0.0], up: [0.0, 1.0, 0.0] };
        for g in [ground, wall] {
            assert_eq!(Msg::decode(&Msg::Gate(Door::Open(g)).encode()), Some(Msg::Gate(Door::Open(g))));
            let past = |s: State| (0..3).map(|k| (s.pos[k] - g.pos[k]) * g.out[k]).sum::<f32>();
            assert!(past(g.cross(0.0)) < -0.9 && past(g.cross(Gate::TIME)) > 0.0);
            let mut last = past(g.cross(0.0));
            for i in 0..=200 {
                let s = g.cross(i as f32 * Gate::TIME / 200.0);
                assert!(past(s) >= last - 1e-3, "never pulled back");
                assert_eq!(s.flags == CROSSING, i < 200);
                last = past(s);
            }
        }
        for a in [Ask::Helm(true), Ask::Helm(false), Ask::Anchor(true), Ask::Course(-2.5)] { assert_eq!(Msg::decode(&Msg::Ask(a).encode()), Some(Msg::Ask(a))); }
        for d in [Door::Used, Door::Broken] { assert_eq!(Msg::decode(&Msg::Gate(d).encode()), Some(Msg::Gate(d))); }
        for bad in [Gate { out: [0.0; 3], ..ground }, Gate { up: ground.out, ..ground }, Gate { pos: [f32::NAN, 0.0, 0.0], ..ground }, Gate { pos: [9e9, 0.0, 0.0], ..ground }] { assert_eq!(Msg::decode(&Msg::Gate(Door::Open(bad)).encode()), None); }
    }
}
