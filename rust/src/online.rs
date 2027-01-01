//! Ties a session (rust/net) to the game: who is here, where they are drawn, one sky for all.
use crate::aura::{Halo, Ink, Role};
use crate::avatar::{self, Avatar, Seen};
use crate::engine::OceanEngine;
use crate::flight::aboard::Wish;
use crate::flight::WizardFlight;
use crate::ritual::{self, Phase, Ritual, DOOR, FAR};
use crate::ship::{drive::{wrap, Drive}, hull, Ship};
use godot::classes::*;
use godot::prelude::*;
use ocean_net::interp::Track;
use ocean_net::link::{Link, News, Options, Relay};
use ocean_net::protocol::{Ask, Door, Gate, Invite, State, Vessel, ABOARD, CROSSING, GROUNDED, MOUNTED, NOBODY};
use std::collections::BTreeMap;

/// Real lanterns for this many of the nearest; the others keep the glow painted on the glass.
const LAMPS: usize = 3;

struct Person { name: String, track: Track, body: Option<Avatar>, halo: Option<Halo>, at: Option<Seen> }

/// Crew's doings as bits of `Vessel::flags`.
const ANCHORED: u8 = 1;
const CREW: u8 = 2;
const TACK: u8 = 4;
const IRONS: u8 = 8;
const AGROUND: u8 = 16;

fn vessel(d: &Drive, pilot: u16) -> Vessel {
    let (a, bit) = (d.ahead(), |on: bool, b: u8| on as u8 * b);
    Vessel {
        pos: [d.x, d.y, d.z], vel: [a[0] * d.speed - a[1] * d.sway, d.vy, a[1] * d.speed + a[0] * d.sway],
        yaw: d.yaw, pitch: d.pitch, roll: d.roll, course: d.course, t: d.t,
        gear: [d.helm, d.sails, d.brace, d.fore, d.drop, d.way, d.beat],
        flags: bit(d.anchored, ANCHORED) | bit(d.crew, CREW) | bit(d.tack, TACK) | bit(d.irons, IRONS) | bit(d.aground > 0.0, AGROUND), pilot,
    }
}
/// The ship of another world, as she is seen here.
struct Afar { track: Track, word: Vessel, at: f64, gear: [f32; 7] }
impl Afar {
    fn hear(&mut self, v: Vessel, at: f64, now: f64) {
        // the same curve through the news as for people; her roll travels in the place of the body's heading
        self.track.hear(at, State { pos: v.pos, vel: v.vel, yaw: v.yaw, pitch: v.pitch, heading: v.roll, ..Default::default() }, now);
        (self.word, self.at) = (v, at);
    }
    fn show(&mut self, now: f64, dt: f32) -> Option<Drive> {
        let s = self.track.show(now)?;
        let mut d = Drive::new(s.pos[0], s.pos[2], wrap(s.yaw));
        let (w, a) = (&self.word, d.ahead());
        for (g, to) in self.gear.iter_mut().zip(w.gear) { *g += (to - *g) * (1.0 - (-10.0 * dt).exp()); }
        (d.y, d.vy, d.pitch, d.roll, d.course) = (s.pos[1], s.vel[1], wrap(s.pitch), wrap(s.heading), w.course);
        (d.speed, d.sway) = (s.vel[0] * a[0] + s.vel[2] * a[1], s.vel[2] * a[0] - s.vel[0] * a[1]);
        (d.helm, d.sails, d.brace, d.fore, d.drop) = (self.gear[0], self.gear[1], self.gear[2], self.gear[3], self.gear[4]);
        (d.way, d.beat) = (w.gear[5].round(), w.gear[6].round());
        let bit = |b: u8| w.flags & b != 0;
        (d.anchored, d.crew, d.tack, d.irons, d.aground) = (bit(ANCHORED), bit(CREW), bit(TACK), bit(IRONS), bit(AGROUND) as i32 as f32);
        d.t = (w.t as f64 + (now - self.track.behind() - self.at) * 0.001).max(0.0) as f32;
        d.weather();
        Some(d)
    }
}
/// Someone's state as it travels. Aboard, all is told in the ship's frame.
fn told_from(s: &Seen, ship: Option<&Ship>) -> State {
    let Some(h) = ship.filter(|_| s.aboard) else { return told(s) };
    let yaw = h.drive.yaw;
    let q = Seen { pos: h.frame().affine_inverse() * s.pos, vel: Basis::from_axis_angle(Vector3::UP, -yaw) * s.vel, yaw: s.yaw - yaw, heading: s.heading - yaw, ..*s };
    State { flags: told(&q).flags | ABOARD, ..told(&q) }
}
fn seen_from(s: &State, ship: Option<&Ship>) -> Seen {
    let q = seen(s);
    let Some(h) = ship.filter(|_| s.flags & ABOARD != 0) else { return q };
    let yaw = h.drive.yaw;
    Seen { pos: h.frame() * q.pos, vel: Basis::from_axis_angle(Vector3::UP, yaw) * q.vel, yaw: q.yaw + yaw, heading: wrap(q.heading + yaw), aboard: true, below: hull::indoors([q.pos.x, q.pos.y + 0.3, q.pos.z]), ..q }
}

fn told(s: &Seen) -> State {
    let a = |v: Vector3| [v.x, v.y, v.z];
    State { pos: a(s.pos), vel: a(s.vel), yaw: s.yaw, pitch: s.pitch, heading: s.heading, ritual: 0.0, flags: s.mounted as u8 * MOUNTED | s.grounded as u8 * GROUNDED | s.crossing as u8 * CROSSING }
}
fn seen(s: &State) -> Seen {
    let v = |a: [f32; 3]| Vector3::new(a[0], a[1], a[2]);
    Seen { pos: v(s.pos), vel: v(s.vel), yaw: s.yaw, pitch: s.pitch, heading: s.heading, mounted: s.flags & MOUNTED != 0, grounded: s.flags & GROUNDED != 0, crossing: s.flags & CROSSING != 0, ..Default::default() }
}

#[derive(GodotClass)]
#[class(base=Node)]
pub struct Online {
    base: Base<Node>,
    #[export]
    engine: Option<Gd<OceanEngine>>,
    #[export]
    wizard: Option<Gd<WizardFlight>>,
    link: Option<Link>,
    guest: bool,
    /// still to be put beside the host
    arriving: bool,
    code: GString,
    crew: BTreeMap<u16, Person>,
    mesh: Option<Gd<ArrayMesh>>,
    /// drawn once, when the sight first opens
    ink: Option<Ink>,
    /// who is being read with the arcane sight
    looked: Option<u16>,
    rite: Option<Ritual>,
    /// guest on the way through the circle: seconds since the first stir
    rising: Option<(f32, Gate)>,
    /// host: who is coming through, for how long already, and whether they were seen doing so
    comer: Option<(u16, f32, bool)>,
    /// guest: own number here, the host's ship, and our own as she was left
    me: u16,
    afar: Option<Afar>,
    home: Option<Drive>,
    /// host: the guest at the wheel, and for how long they have been off the deck
    pilot: Option<(u16, f32)>,
    /// the paint filter is on
    #[var]
    painted: bool,
    /// last sky told or heard: time of day, and the world's second at the start of the session
    sky: Option<(i32, f64)>,
    /// arcane sight: 0 closed, 1 open
    #[var]
    sight: f32,
    /// milliseconds the others cost in the last frame
    #[var]
    cost_ms: f32,
}

#[godot_api]
impl INode for Online {
    fn init(base: Base<Node>) -> Self {
        Self { base, engine: None, wizard: None, link: None, guest: false, arriving: false, code: GString::new(), crew: BTreeMap::new(), mesh: None, ink: None, looked: None, rite: None, rising: None, comer: None, me: NOBODY, afar: None, home: None, pilot: None, painted: true, sky: None, sight: 0.0, cost_ms: 0.0 }
    }
    fn process(&mut self, dt: f64) {
        if self.link.is_none() && self.rite.is_none() { return; }
        let t0 = std::time::Instant::now();
        self.exchange();
        self.sail((dt as f32).min(0.1));
        self.cross((dt as f32).min(0.1));
        self.draw((dt as f32).min(0.1));
        self.reveal((dt as f32).min(0.1));
        self.perform((dt as f32).min(0.1));
        self.cost_ms = t0.elapsed().as_secs_f32() * 1000.0;
    }
}

#[godot_api]
impl Online {
    /// The sign is open: this code brings others here.
    #[signal]
    fn invited(code: GString);
    /// Something the player should read.
    #[signal]
    fn told(text: GString);

    /// Opens this world to others. `relay` is the text of relay.conf.
    #[func]
    fn summon(&mut self, relay: GString, name: GString) -> bool {
        let Some(o) = self.options(relay, name) else { return false };
        self.leave();
        self.guest = false;
        self.link = Some(Link::host(o));
        true
    }
    /// Goes to the world an invitation leads to.
    #[func]
    fn visit(&mut self, invite: GString, relay: GString, name: GString) -> bool {
        let Some(i) = Invite::decode(invited(&invite.to_string())) else { return false };
        let Some(o) = self.options(relay, name) else { return false };
        self.leave();
        self.guest = true;
        self.arriving = true;
        self.link = Some(Link::join(o, i));
        true
    }
    #[func]
    fn is_invite(text: GString) -> bool { Invite::decode(invited(&text.to_string())).is_some() }
    #[func]
    fn active(&self) -> bool { self.link.is_some() }
    #[func]
    fn visiting(&self) -> bool { self.link.is_some() && self.guest }
    #[func]
    fn code(&self) -> GString { self.code.clone() }
    /// Others in this world.
    #[func]
    fn others(&self) -> i32 { self.crew.len() as i32 }
    /// Feet of whoever is on the ship, in her frame, and how far they are above the planks; for the tests.
    #[func]
    fn others_on_deck(&self) -> PackedVector4Array {
        let Some(s) = self.wizard.as_ref().and_then(|w| w.bind().crew.ship.clone()) else { return PackedVector4Array::new() };
        let (s, i) = { let i = s.bind().frame().affine_inverse(); (s, i) };
        let s = s.bind();
        self.crew.values().filter_map(|p| p.at).filter(|a| a.aboard).map(|a| { let q = i * a.pos; Vector4::new(q.x, q.y, q.z, q.y - s.floor(q + Vector3::UP * 0.2).unwrap_or(-9.0)) }).collect()
    }
    /// Who holds the wheel, if not we ourselves.
    #[func]
    fn helmsman(&self) -> GString { GString::from(&self.wizard.as_ref().and_then(|w| w.bind().crew.pilot.clone()).unwrap_or_default()) }
    /// Round trip in ms, and whether everybody is reached without the relay.
    #[func]
    fn line(&self) -> Vector2 {
        self.link.as_ref().map_or(Vector2::ZERO, |l| { let h = l.health(); let n = if self.guest { 1 } else { h.players.saturating_sub(1) }; Vector2::new(h.rtt, (h.direct >= n) as i32 as f32) })
    }
    /// Maps with the same number are the same map.
    #[func]
    fn map_number(&self) -> GString { GString::from(&format!("{:016x}", self.engine.as_ref().map_or(0, |e| e.bind().fingerprint()))) }
    /// The link that opens the game in this world. Empty while there is no open invitation.
    #[func]
    fn door(&self) -> GString { if self.code.is_empty() { GString::new() } else { GString::from(&format!("{DOOR}{}", self.code)) } }

    /// One key for the whole spell that calls an ally: aim, lay the circle down, let go.
    #[func]
    fn cast(&mut self, relay: GString, name: GString) {
        let Some(wiz) = self.wizard.clone() else { return };
        if self.guest && self.link.is_some() { return self.say(if PHONE { "Você está no mundo de outra pessoa. Use Sair para voltar ao seu" } else { "Você está no mundo de outra pessoa. L volta ao seu" }); }
        let phase = self.rite.as_ref().map(|r| (r.phase, r.spot.is_some()));
        match phase {
            None => {
                if wiz.bind().at_sea() { return self.say("O convés balança demais. Desenhe o círculo em terra firme"); }
                if wiz.bind().seen().mounted { return self.say("Desça da vassoura para desenhar o círculo"); }
                if Relay::parse(&relay.to_string()).is_none() { return self.say("O endereço do intermediário (relay.conf) não foi encontrado"); }
                let mut me: Gd<Node> = self.to_gd().upcast();
                let ink = self.ink.get_or_insert_with(Ink::new);
                self.rite = Some(Ritual::new(&mut me, ink));
                self.say(if PHONE { "Aponte para o chão ou uma parede e toque em Desenhar" } else { "Aponte para o chão ou uma parede. I ou clique desenha o círculo" });
            }
            Some((Phase::Aim, false)) => self.say("Aponte para uma superfície mais perto"),
            Some((Phase::Aim, true)) => {
                self.code = GString::new();
                if let Some(l) = &self.link { l.sign(true); }
                else {
                    let Some(o) = self.options(relay, name) else { return };
                    self.guest = false;
                    self.link = Some(Link::host(o));
                }
                if let (Some(r), Some(e)) = (&mut self.rite, &self.engine) { r.lay(&e.bind()); }
                if let (Some(g), Some(l)) = (self.rite.as_ref().and_then(|r| r.gate()), &self.link) { l.gate(Door::Open(g)); }
                self.say("O círculo está gravado. Longe dele, ele se desmancha");
            }
            Some((Phase::Hold, _)) => self.stop(),
            _ => {}
        }
    }
    /// 0 nothing, 1 aiming, 2 the circle waits for someone.
    #[func]
    fn casting(&self) -> i32 { self.rite.as_ref().map_or(0, |r| match r.phase { Phase::Aim => 1, Phase::Hold => 2, _ => 0 }) }
    /// Is there light on screen that the brush must leave alone?
    #[func]
    fn glowing(&self) -> bool { self.rite.is_some() }
    /// Somebody, or we ourselves, coming through the circle.
    #[func]
    fn crossing(&self) -> bool { self.rising.is_some() || self.comer.is_some_and(|c| c.2) }
    /// The circle's middle, way out and top, for the test robots.
    #[func]
    fn gate_text(&self) -> GString {
        let g = self.rite.as_ref().and_then(|r| r.gate());
        GString::from(&g.map_or(String::new(), |g| [g.pos, g.out, g.up].concat().iter().map(|v| format!("{v:.4}")).collect::<Vec<_>>().join(",")))
    }
    /// Gives up the aim, or undoes the circle: the invitation is void from here on.
    #[func]
    fn stop(&mut self) {
        match self.rite.as_ref().map(|r| r.phase) {
            Some(Phase::Aim) => if let Some(r) = self.rite.take() { r.remove(); },
            Some(Phase::Hold) => {
                if self.crew.is_empty() { self.leave(); }
                self.shut(Phase::Broken);
                self.say("O círculo se desmanchou. O convite não vale mais");
            }
            _ => {}
        }
    }
    /// Ends the circle and the invitation with it; whoever is already here stays.
    fn shut(&mut self, how: Phase) {
        self.code = GString::new();
        if let Some(l) = &self.link { l.sign(false); if how == Phase::Broken { l.gate(Door::Broken); } }
        if let Some(r) = &mut self.rite { if r.phase == Phase::Hold { r.turn(how); } }
    }
    #[func]
    fn leave(&mut self) {
        if let Some(r) = &mut self.rite { if matches!(r.phase, Phase::Hold | Phase::Pass) { r.turn(Phase::Broken); } }
        self.comer = None;
        if self.rising.take().is_some() { if let Some(w) = &mut self.wizard { let mut w = w.bind_mut(); w.carry(None, Vector4::ZERO); w.film_from(Vector3::ZERO, Vector3::ZERO, 0.0); } }
        self.link = None;
        (self.afar, self.pilot, self.me) = (None, None, NOBODY);
        if let Some(w) = &mut self.wizard {
            let mut w = w.bind_mut();
            if let Some(d) = self.home.take() { w.cast_off(); if let Some(s) = &mut w.crew.ship { s.bind_mut().restore(d); } }
            let c = &mut w.crew;
            (c.afar, c.want, c.pilot, c.theirs) = (false, false, None, [0.0; 2]);
            c.wishes.clear();
        }
        self.code = GString::new();
        self.sky = None;
        self.arriving = false;
        for (_, p) in std::mem::take(&mut self.crew) { drop_person(p); }
        if let Some(e) = &mut self.engine { e.bind_mut().sky_from_afar = false; }
    }

    fn options(&mut self, relay: GString, name: GString) -> Option<Options> {
        let relay = Relay::parse(&relay.to_string())?;
        if self.mesh.is_none() { self.mesh = Some(avatar::mesh()); }
        Some(Options { relay, name: name.to_string(), world: self.engine.as_ref()?.bind().fingerprint(), relay_only: false, ask_router: true, bind: vec![] })
    }
    fn say(&mut self, s: &str) { self.signals().told().emit(&GString::from(s)); }

    fn exchange(&mut self) {
        let (Some(mut eng), Some(wiz)) = (self.engine.clone(), self.wizard.clone()) else { return };
        let Some(link) = &self.link else { return };
        // until he is put somewhere here, his place is still that of his own world
        if !self.arriving { let w = wiz.bind(); let s = w.crew.ship.as_ref().map(|s| s.bind()); link.state(told_from(&w.seen(), s.as_deref())); }
        let (news, now) = (link.news(), link.now());
        if let (false, Some(now)) = (self.guest, now) {
            // the world's clock runs along with the session's: only a new light or a slip is worth telling
            let (day, at) = { let e = eng.bind(); (e.time_of_day(), (e.clock_now() - now * 0.001).max(0.0)) };
            if self.sky.map_or(true, |s| s.0 != day || (s.1 - at).abs() > 0.15) {
                link.sky(day as u8, at as f32);
                self.sky = Some((day, at));
            }
        }
        for n in news {
            match n {
                News::Invite(c) => {
                    self.code = GString::from(&c);
                    if let Some(r) = &mut self.rite { r.show(&c); }
                    let c = self.code.clone();
                    self.signals().invited().emit(&c);
                }
                News::Welcome { you, day, clock } => {
                    self.me = you;
                    eng.bind_mut().sky_from_afar = true;
                    self.sky = Some((day as i32, clock as f64));
                    eng.bind_mut().shine(day as i32, true);
                }
                News::Sky { day, clock } => { self.sky = Some((day as i32, clock as f64)); eng.bind_mut().shine(day as i32, false); }
                News::Joined { id, name } => {
                    self.say(&if id == 0 { format!("Você está no mundo de {name}") } else { format!("{name} está chegando") });
                    if !self.guest && self.rite.as_ref().is_some_and(|r| r.phase == Phase::Hold) { self.shut(Phase::Pass); self.comer = Some((id, 0.0, false)); }
                    let body = self.mesh.clone().map(|m| { let mut me: Gd<Node> = self.to_gd().upcast(); Avatar::new(&mut me, &m, id) });
                    if let Some(old) = self.crew.insert(id, Person { name, track: Track::default(), body, halo: None, at: None }) { drop_person(old); }
                }
                News::Left { id } => if let Some(p) = self.crew.remove(&id) { self.say(&format!("{} voltou ao próprio mundo", p.name)); drop_person(p); },
                News::Seen(all) => if let Some(now) = now { for (id, at, s) in all { if let Some(p) = self.crew.get_mut(&id) { p.track.hear(at, s, now); } } },
                News::Gate(Door::Open(g)) => {
                    let mut me: Gd<Node> = self.to_gd().upcast();
                    if let Some(r) = self.rite.take() { r.remove(); }
                    let mut r = Ritual::found(&mut me, self.ink.get_or_insert_with(Ink::new), &eng.bind(), &g);
                    if self.arriving { self.arriving = false; r.turn(Phase::Pass); self.rising = Some((0.0, g)); }
                    self.rite = Some(r);
                }
                News::Gate(d) => if let (true, Some(r)) = (self.guest, &mut self.rite) { r.turn(if d == Door::Used { Phase::Done } else { Phase::Broken }); },
                News::Over(why) => {
                    self.leave();
                    if !why.is_empty() { self.say(&why); }
                    return;
                }
                News::Asked { id, what } => self.asked(id, what),
                News::Refused(_) | News::Did { .. } => {}
            }
        }
        if let (true, Some(now), Some((_, at))) = (self.guest, now, self.sky) { eng.bind_mut().follow_clock(at + now * 0.001); }
    }

    /// Host: a guest wants something of the ship. Being on deck was checked at the door.
    fn asked(&mut self, id: u16, what: Ask) {
        let Some(mut wiz) = self.wizard.clone() else { return };
        let mut w = wiz.bind_mut();
        let free = self.pilot.is_none() && !w.crew.helm;
        match what {
            Ask::Helm(true) => if let (true, Some(l)) = (free && self.crew.contains_key(&id), &self.link) { l.steers(id); self.pilot = Some((id, 0.0)); w.crew.auto = None; },
            Ask::Helm(false) => if self.pilot.is_some_and(|p| p.0 == id) { self.pilot = None; },
            Ask::Anchor(down) => if let Some(s) = &mut w.crew.ship { s.bind_mut().drive.anchored = down; },
            Ask::Course(yaw) => if let (true, Some(s)) = (self.pilot.is_some_and(|p| p.0 == id), &mut w.crew.ship) { s.bind_mut().drive.order(yaw); },
        }
    }
    /// One ship for all: the host's. Guests see her where she is told to be, and whoever has the wheel steers her there.
    fn sail(&mut self, dt: f32) {
        let Some(mut wiz) = self.wizard.clone() else { return };
        let Some(link) = &self.link else { return };
        let mut w = wiz.bind_mut();
        let Some(mut ship) = w.crew.ship.clone() else { return };
        if !self.guest {
            if let Some((id, off)) = &mut self.pilot {
                // whoever leaves the deck or the world leaves the wheel too
                *off = if self.crew.get(id).and_then(|p| p.at).is_some_and(|s| s.aboard) { 0.0 } else { *off + dt };
                if *off > 1.5 || !self.crew.contains_key(id) { self.pilot = None; }
            }
            let id = self.pilot.map(|p| p.0);
            w.crew.pilot = id.and_then(|id| self.crew.get(&id)).map(|p| p.name.clone());
            w.crew.theirs = id.map_or([0.0; 2], |id| link.held(id));
            link.ship(vessel(&ship.bind().drive, id.unwrap_or(if w.crew.helm { 0 } else { NOBODY })));
            return;
        }
        let Some(now) = link.now() else { return };
        if let Some((v, at)) = link.ship_news() {
            if self.afar.is_none() {
                // hers from now on; our own waits where it is
                w.cast_off();
                self.home = Some(ship.bind().drive);
                w.crew.afar = true;
                self.afar = Some(Afar { track: Track::default(), word: v, at, gear: v.gear });
            }
            if let Some(a) = &mut self.afar { a.hear(v, at, now); }
        }
        let Some(a) = &mut self.afar else { return };
        if let Some(d) = a.show(now, dt) { ship.bind_mut().afar = Some(d); }
        let at = a.word.pilot;
        w.crew.pilot = (at != self.me).then(|| self.crew.get(&at).map(|p| p.name.clone())).flatten();
        if at == self.me && w.crew.want && w.crew.on { w.take_wheel(); }
        else if at != self.me && w.crew.helm { w.let_go(); }
        else if w.crew.want && w.crew.pilot.is_some() { w.crew.want = false; }
        for q in std::mem::take(&mut w.crew.wishes) { link.ask(match q { Wish::Helm(b) => Ask::Helm(b), Wish::Anchor(b) => Ask::Anchor(b), Wish::Course(y) => Ask::Course(y) }); }
        link.hold(w.crew.helm.then_some(w.crew.hands));
    }

    /// Our own way out of the circle, filmed from beside it.
    fn cross(&mut self, dt: f32) {
        let (Some(eng), Some(mut wiz)) = (self.engine.clone(), self.wizard.clone()) else { return };
        let Some((t, g)) = &mut self.rising else { return };
        let (t, g) = ({ if *t == 0.0 { let s = seen(&g.cross(0.0)); wiz.bind_mut().place(s.pos, s.heading, -0.12, 6.0); } *t += dt; *t }, *g);
        let s = seen(&g.cross(t));
        let f = ritual::frame(&g);
        let v = &mut wiz.bind_mut();
        if t >= Gate::TIME {
            self.rising = None;
            v.carry(None, Vector4::ZERO);
            v.film_from(Vector3::ZERO, Vector3::ZERO, 0.0);
            return;
        }
        v.carry(Some((s.pos, s.vel, s.heading)), cut(&f));
        // behind his shoulder on the ground, before him at a wall; it comes round as he rises
        let k = t / Gate::TIME;
        let ahead = Vector3::new(-s.heading.sin(), 0.0, -s.heading.cos());
        let side = ahead.cross(Vector3::UP);
        let (way, at) = if g.flat() { ((side * (1.15 - 0.7 * k) - ahead * (0.35 + 0.65 * k) + Vector3::UP * (0.75 - 0.25 * k)).normalized(), f.origin + Vector3::UP * (0.2 + 0.9 * k)) }
            else { ((ahead + side * (0.75 - 0.3 * k) + Vector3::UP * 0.12).normalized(), f.origin - Vector3::UP * 0.1) };
        let e = eng.bind();
        let mut d = 1.6;
        while d < 5.6 - 0.8 * k && !e.solid(at + way * (d + 0.5)) { d += 0.2; }
        v.film_from(at + way * d, at, 52.0 + 8.0 * k);
    }

    fn draw(&mut self, dt: f32) {
        let (Some(eng), Some(mut wiz)) = (self.engine.clone(), self.wizard.clone()) else { return };
        let Some(now) = self.link.as_ref().and_then(|l| l.now()) else { return };
        let Some(cam) = self.base().get_viewport().and_then(|v| v.get_camera_3d()) else { return };
        let deck = wiz.bind().crew.ship.clone();
        let deck = deck.as_ref().map(|s| s.bind());
        for p in self.crew.values_mut() { p.at = p.track.show(now).map(|s| seen_from(&s, deck.as_deref())); }
        if self.arriving {
            // to the host's right, facing the same way
            if let Some(h) = self.crew.get(&0).and_then(|p| p.at) {
                self.arriving = false;
                let right = Basis::from_axis_angle(Vector3::UP, h.heading) * Vector3::new(2.4, 0.0, 0.0);
                wiz.bind_mut().place(h.pos + right + Vector3::new(0.0, if h.mounted { 0.5 } else { 0.1 }, 0.0), h.heading, -0.08, 6.5);
            }
        }
        let eye = cam.get_global_position();
        let mut near: Vec<(f32, u16)> = self.crew.iter().filter_map(|(id, p)| Some((p.at?.pos.distance_squared_to(eye), *id))).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        // place in the queue, nearest first: a crowd costs about as much as a group
        let rank: BTreeMap<u16, usize> = near.iter().enumerate().map(|(k, n)| (n.1, k)).collect();
        let plane = self.rite.as_ref().and_then(|r| r.spot).map_or(Vector4::ZERO, |t| cut(&t));
        let e = eng.bind();
        let way = deck.as_ref().map(|s| (s.frame(), s.frame().affine_inverse()));
        let planks = |q: Vector3| { let (s, (f, i)) = (deck.as_ref()?, way?); let p = i * q; Some((f * Vector3::new(p.x, s.floor(p + Vector3::UP * 0.2)?, p.z)).y) };
        for (id, p) in &mut self.crew {
            let (Some(s), Some(b)) = (p.at, &mut p.body) else { continue };
            let k = rank.get(id).copied().unwrap_or(usize::MAX);
            let unseen = cam.is_position_behind(s.pos) && s.pos.distance_to(eye) > 12.0;
            b.cut(if s.crossing { plane } else { Vector4::ZERO });
            let floor = |q: Vector3| if s.aboard { planks(q).unwrap_or(s.pos.y) } else { e.floor(q) };
            b.update(&e, &floor, &s, eye, k < LAMPS, if unseen { 0.2 } else if k < 8 { 0.0 } else if k < 24 { 0.03 } else { 0.08 }, dt);
        }
        // heights are asked again on behalf of our own wizard
        e.stand(wiz.get_position());
    }
    /// The circle of whoever is looked at straight. Held long enough, the look reads them to the last layer.
    fn reveal(&mut self, dt: f32) {
        let (Some(eng), Some(wiz)) = (self.engine.clone(), self.wizard.clone()) else { return };
        let Some(cam) = self.base().get_viewport().and_then(|v| v.get_camera_3d()) else { return };
        let (eye, fwd, mine) = (cam.get_global_position(), -cam.get_global_transform().basis.col_c(), wiz.bind().seen());
        // how far off the middle of the view, less the room the body itself takes up
        let off = |s: &Seen| { let to = s.pos + Vector3::new(0.0, 1.0, 0.0) - eye; fwd.angle_to(to) - (1.0 / to.length().max(1.0)).atan() };
        let held = self.looked.and_then(|id| Some((id, off(&self.crew.get(&id)?.at?)))).filter(|(_, d)| *d < 0.075);
        let best = self.crew.iter().filter_map(|(id, p)| Some((*id, off(&p.at?)))).filter(|(_, d)| *d < 0.035).min_by(|a, b| a.1.total_cmp(&b.1));
        // the eye stays with someone until another is clearly closer to the middle
        self.looked = if self.sight < 0.6 { None } else { match (held, best) { (Some(h), Some(b)) if b.1 < h.1 - 0.05 => Some(b.0), (Some(h), _) => Some(h.0), (None, b) => b.map(|b| b.0) } };
        let mut me: Gd<Node> = self.to_gd().upcast();
        let ink = self.ink.get_or_insert_with(Ink::new);
        let e = eng.bind();
        for (id, p) in &mut self.crew {
            let looked = self.looked == Some(*id);
            if !looked && p.halo.is_none() { continue; }
            let kept = p.at.is_some_and(|s| {
                let h = p.halo.get_or_insert_with(|| Halo::new(&mut me, ink, &p.name, *id));
                h.update(&s, eye, looked, if *id == 0 { Role::Host } else { Role::Guest }, mine.pos, e.darkness(s.pos, 0.0) > 0.3, dt)
            });
            if !kept { if let Some(h) = p.halo.take() { h.remove(); } }
        }
    }

    /// The circle: follows the aim, waits, lets someone through, or falls apart.
    fn perform(&mut self, dt: f32) {
        let (Some(eng), Some(wiz)) = (self.engine.clone(), self.wizard.clone()) else { return };
        let Some(cam) = self.base().get_viewport().and_then(|v| v.get_camera_3d()) else { return };
        let him = wiz.bind().seen();
        // who is halfway through right now?
        let spot = self.rite.as_ref().and_then(|r| r.spot);
        let halfway = |s: &Seen| spot.is_some_and(|t| { let q = (s.pos + if t.basis.col_c().y > 0.6 { Vector3::UP * 1.0 } else { Vector3::ZERO } - t.origin).dot(t.basis.col_c()); q.abs() < if t.basis.col_c().y > 0.6 { 1.12 } else { 0.42 } });
        let through = std::iter::once(him).chain(self.crew.values().filter_map(|p| p.at)).filter(|s| s.crossing && halfway(s)).map(|s| s.pos + Vector3::UP * if spot.is_some_and(|t| t.basis.col_c().y > 0.6) { 0.0 } else { 1.15 }).next();
        if let Some((id, t, seen)) = &mut self.comer {
            *t += dt;
            let now = self.crew.get(id).and_then(|p| p.at);
            let crossing = now.is_some_and(|s| s.crossing);
            // out with both feet, gone again, or never seen: the circle has done its work
            let end = *seen && !crossing || !self.crew.contains_key(id) || *t > 12.0;
            *seen |= crossing;
            if end {
                self.comer = None;
                if let Some(l) = &self.link { l.gate(Door::Used); }
                if let Some(r) = &mut self.rite { if r.phase == Phase::Pass { r.turn(Phase::Done); } }
            }
        }
        let (guest, painted) = (self.guest, self.painted);
        let Some(r) = &mut self.rite else { return };
        // a guest looks at a circle that is not theirs: only its mage's distance counts
        let weak = if r.phase != Phase::Hold { 0.0 } else if guest { self.crew.get(&0).and_then(|p| p.at).map_or(0.0, |s| r.weak(s.pos)) } else { r.weak(him.pos) };
        let lost = match r.phase { Phase::Aim => him.mounted || wiz.bind().at_sea(), Phase::Hold => !guest && weak >= 1.0, _ => false };
        // nothing half transparent may walk over the code
        let near = r.phase != Phase::Aim && r.spot.is_some_and(|t| t.origin.distance_to(him.pos) < FAR * 0.25);
        if near { wiz.clone().bind_mut().hush(); }
        let kept = r.update(&eng.bind(), &cam, him.pos, weak, through, painted, dt);
        if !kept { if let Some(r) = self.rite.take() { r.remove(); } return; }
        if lost { self.stop(); }
    }
}
/// The surface of a circle as a plane: way out, and how far from the origin.
fn cut(t: &Transform3D) -> Vector4 { let n = t.basis.col_c(); Vector4::new(n.x, n.y, n.z, n.dot(t.origin)) }
/// The code at the end of a link, or the code itself.
const PHONE: bool = cfg!(any(target_os = "android", target_os = "ios"));
fn invited(text: &str) -> &str { text.trim().trim_end_matches('/').rsplit(['/', '#', '=']).next().unwrap_or("") }
fn drop_person(p: Person) { if let Some(h) = p.halo { h.remove(); } if let Some(b) = p.body { b.remove(); } }
