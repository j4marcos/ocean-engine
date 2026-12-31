//! The host's side of a session, without any network: who is in, and what each one gets to see.
use crate::protocol::*;
use std::collections::BTreeMap;

/// This many of the nearest players are sent at the full rate, the rest once in `SLOW` turns.
pub const NEAR: usize = 20;
const SLOW: u32 = 10;
/// States accepted from one guest per second, with room for bursts.
const FLOOD: f64 = RATE as f64 * 2.0;

struct Player { name: String, state: Option<(State, u64)>, sent: u32, room: f64, last: u64 }

pub struct Host {
    pub world: u64,
    /// password of the open sign; none = nobody new comes in
    pub sign: Option<[u8; 16]>,
    pub day: u8,
    pub clock: f32,
    /// the circle newcomers come out of
    pub gate: Option<Gate>,
    /// where the ship is: places aboard are told from there
    pub ship: [f32; 3],
    /// 0 is the host
    players: BTreeMap<u16, Player>,
    next: u16,
    turn: u32,
}

impl Host {
    pub fn new(name: &str, world: u64, pass: [u8; 16]) -> Host {
        let me = Player { name: tidy_name(name), state: None, sent: 0, room: FLOOD, last: 0 };
        Host { world, sign: Some(pass), day: 0, clock: 0.0, gate: None, ship: [0.0; 3], players: BTreeMap::from([(0, me)]), next: 1, turn: 0 }
    }
    pub fn count(&self) -> usize { self.players.len() }

    /// Lets someone in. Answers with their number and all they must be told; the others hear `Joined`.
    pub fn enter(&mut self, m: &Msg) -> Result<(u16, Vec<Msg>), No> {
        let Msg::Hello { version, world, pass, name } = m else { return Err(No::Unclear) };
        // compared as a whole, so the time taken tells nothing about the password.
        // It comes first: whoever asks if an invitation is still good need not be of this version
        if self.sign.map_or(true, |p| p.iter().zip(pass).fold(0, |d, (a, b)| d | (a ^ b)) != 0) { return Err(No::Closed); }
        if *version != VERSION { return Err(No::Update); }
        if *world != self.world { return Err(No::OtherWorld); }
        if self.players.len() >= u16::MAX as usize { return Err(No::Full); }
        while self.next == 0 || self.players.contains_key(&self.next) { self.next = self.next.wrapping_add(1); }
        let id = self.next;
        self.next = id.wrapping_add(1);
        let mut tell = vec![Msg::Welcome { you: id, day: self.day, clock: self.clock }];
        // before the names: whoever arrives knows at once where from
        if let Some(g) = self.gate { tell.push(Msg::Gate(Door::Open(g))); }
        tell.extend(self.players.iter().map(|(id, p)| Msg::Joined { id: *id, name: p.name.clone() }));
        self.players.insert(id, Player { name: name.clone(), state: None, sent: 0, room: FLOOD, last: 0 });
        Ok((id, tell))
    }
    pub fn name(&self, id: u16) -> Option<&str> { self.players.get(&id).map(|p| p.name.as_str()) }
    pub fn leave(&mut self, id: u16) -> bool { id != 0 && self.players.remove(&id).is_some() }
    pub fn mine(&mut self, s: State, now: u64) { if let Some(p) = self.players.get_mut(&0) { p.state = Some((s, now)); } }

    /// A guest's packet. Late, repeated, broken or too frequent ones are dropped.
    pub fn hear(&mut self, id: u16, b: &[u8], now: u64) -> bool {
        let Some(p) = self.players.get_mut(&id) else { return false };
        p.room = (p.room + now.saturating_sub(p.last) as f64 * FLOOD / 1000.0).min(FLOOD);
        p.last = now;
        if p.room < 1.0 { return false; }
        p.room -= 1.0;
        let Some((at, s)) = get_mine(b) else { return false };
        // nobody speaks from the future, nor from long ago
        let at = at as u64;
        if at > now + 100 || at + 3000 < now || p.state.is_some_and(|q| at <= q.1) { return false; }
        p.state = Some((s, at));
        true
    }
    pub fn turn(&mut self) { self.turn = self.turn.wrapping_add(1); }

    /// Where everyone is, for the host's own screen.
    pub fn everyone(&self, now: u64) -> Vec<Seen> {
        self.players.iter().filter(|(id, _)| **id != 0).filter_map(|(id, p)| p.state.map(|(s, t)| (*id, now.saturating_sub(t).min(65535) as u16, s))).collect()
    }
    /// Roughly where in the world, wherever it was told from.
    fn place(&self, s: &State) -> [f32; 3] { if s.flags & ABOARD != 0 { [0, 1, 2].map(|k| s.pos[k] + self.ship[k]) } else { s.pos } }
    pub fn aboard(&self, id: u16) -> bool { self.players.get(&id).and_then(|p| p.state).is_some_and(|s| s.0.flags & ABOARD != 0) }
    /// Packets for one guest this turn, none larger than `most` bytes.
    pub fn view(&mut self, to: u16, now: u64, most: usize) -> Vec<Vec<u8>> {
        let Some(eye) = self.players.get(&to).map(|p| p.state.map(|s| self.place(&s.0))) else { return vec![] };
        let mut all: Vec<(f32, Seen)> = self.players.iter().filter(|(id, _)| **id != to).filter_map(|(id, p)| {
            let (s, t) = p.state?;
            let q = self.place(&s);
            let d = eye.map_or(0.0, |e| (0..3).map(|k| (e[k] - q[k]).powi(2)).sum());
            Some((d, (*id, now.saturating_sub(t).min(65535) as u16, s)))
        }).collect();
        if all.len() > NEAR { all.select_nth_unstable_by(NEAR - 1, |a, b| a.0.total_cmp(&b.0)); }
        let turn = self.turn;
        let pick: Vec<Seen> = all.iter().enumerate().filter(|(k, (_, s))| *k < NEAR || (s.0 as u32).wrapping_add(turn) % SLOW == 0).map(|(_, s)| s.1).collect();
        let per = (most.saturating_sub(HEAD) / EACH).clamp(1, 255);
        let p = self.players.get_mut(&to).expect("checked above");
        pick.chunks(per).map(|c| { p.sent = p.sent.wrapping_add(1); put_seen(p.sent, now as u32, c) }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hello(pass: [u8; 16], world: u64) -> Msg { Msg::Hello { version: VERSION, world, pass, name: "Ana".into() } }
    fn at(x: f32) -> State { State { pos: [x, 50.0, 0.0], ..Default::default() } }

    #[test]
    fn the_door() {
        let mut h = Host::new("Mago", 5, [1; 16]);
        assert_eq!(h.enter(&hello([2; 16], 5)), Err(No::Closed));
        assert_eq!(h.enter(&hello([1; 16], 6)), Err(No::OtherWorld));
        assert_eq!(h.enter(&Msg::Hello { version: 99, world: 5, pass: [1; 16], name: "x".into() }), Err(No::Update));
        let (id, tell) = h.enter(&hello([1; 16], 5)).unwrap();
        assert_eq!(id, 1);
        assert!(matches!(&tell[1], Msg::Joined { id: 0, name } if name == "Mago"));
        let g = Gate { pos: [1.0, 2.0, 3.0], out: [0.0, 1.0, 0.0], up: [1.0, 0.0, 0.0] };
        h.gate = Some(g);
        let (late, tell) = h.enter(&hello([1; 16], 5)).unwrap();
        assert_eq!(tell[1], Msg::Gate(Door::Open(g)));
        h.leave(late);
        h.sign = None;
        assert_eq!(h.enter(&hello([1; 16], 5)), Err(No::Closed));
        assert!(h.leave(id) && !h.leave(id) && !h.leave(0));
    }
    #[test]
    fn old_and_flooding_packets_are_dropped() {
        let mut h = Host::new("Mago", 5, [1; 16]);
        let (id, _) = h.enter(&hello([1; 16], 5)).unwrap();
        assert!(h.hear(id, &put_mine(950, &at(1.0)), 1000));
        assert!(!h.hear(id, &put_mine(940, &at(9.0)), 1050), "older");
        assert!(!h.hear(id, &put_mine(950, &at(9.0)), 1100), "twice");
        assert!(!h.hear(id, &put_mine(5000, &at(9.0)), 1150), "from the future");
        assert_eq!(h.everyone(1100)[0].2.pos[0], 1.0);
        let passed = (0..1000).filter(|k| h.hear(id, &put_mine(1000 + k, &at(2.0)), 2000)).count();
        assert!(passed <= FLOOD as usize, "{passed}");
    }
    #[test]
    fn a_crowd_costs_little() {
        let mut h = Host::new("Mago", 5, [1; 16]);
        h.mine(at(0.0), 0);
        for k in 1..100u32 { let (id, _) = h.enter(&hello([1; 16], 5)).unwrap(); assert!(h.hear(id, &put_mine(1, &at(k as f32 * 10.0)), 0)); }
        let (mut bytes, mut seen) = (0, std::collections::HashMap::new());
        for _ in 0..RATE {
            h.turn();
            for p in h.view(1, 0, 1150) { assert!(p.len() <= 1150); bytes += p.len() + 60; for s in get_seen(&p).unwrap().2 { *seen.entry(s.0).or_insert(0) += 1; } }
        }
        assert_eq!(seen.len(), 99, "everyone is seen at least once a second");
        assert_eq!(seen[&2], RATE, "neighbours at the full rate");
        assert_eq!(seen[&99], RATE / SLOW, "far ones seldom");
        assert!(bytes < 22_000, "{bytes} bytes a second");
    }
}
