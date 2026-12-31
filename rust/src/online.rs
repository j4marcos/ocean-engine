//! Ties a session (rust/net) to the game: who is here, where they are drawn, one sky for all.
use crate::aura::{Halo, Ink, Role};
use crate::avatar::{self, Avatar, Seen};
use crate::engine::OceanEngine;
use crate::flight::WizardFlight;
use godot::classes::*;
use godot::prelude::*;
use ocean_net::interp::Track;
use ocean_net::link::{Link, News, Options, Relay};
use ocean_net::protocol::{Invite, State, GROUNDED, MOUNTED};
use std::collections::BTreeMap;

/// Real lanterns for this many of the nearest; the others keep the glow painted on the glass.
const LAMPS: usize = 3;

struct Person { name: String, track: Track, body: Option<Avatar>, halo: Option<Halo>, at: Option<Seen> }

fn told(s: &Seen) -> State {
    let a = |v: Vector3| [v.x, v.y, v.z];
    State { pos: a(s.pos), vel: a(s.vel), yaw: s.yaw, pitch: s.pitch, heading: s.heading, ritual: 0.0, flags: s.mounted as u8 * MOUNTED | s.grounded as u8 * GROUNDED }
}
fn seen(s: &State) -> Seen {
    let v = |a: [f32; 3]| Vector3::new(a[0], a[1], a[2]);
    Seen { pos: v(s.pos), vel: v(s.vel), yaw: s.yaw, pitch: s.pitch, heading: s.heading, mounted: s.flags & MOUNTED != 0, grounded: s.flags & GROUNDED != 0 }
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
    /// rings around our own wizard
    own: Option<Halo>,
    /// our own name
    #[var]
    me: GString,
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
        Self { base, engine: None, wizard: None, link: None, guest: false, arriving: false, code: GString::new(), crew: BTreeMap::new(), mesh: None, ink: None, own: None, me: GString::from("Mago"), sky: None, sight: 0.0, cost_ms: 0.0 }
    }
    fn process(&mut self, dt: f64) {
        if self.link.is_none() && self.sight <= 0.0 && self.own.is_none() { return; }
        let t0 = std::time::Instant::now();
        self.exchange();
        self.draw((dt as f32).min(0.1));
        self.reveal((dt as f32).min(0.1));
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
        let Some(i) = Invite::decode(&invite.to_string()) else { return false };
        let Some(o) = self.options(relay, name) else { return false };
        self.leave();
        self.guest = true;
        self.arriving = true;
        self.link = Some(Link::join(o, i));
        true
    }
    #[func]
    fn is_invite(text: GString) -> bool { Invite::decode(&text.to_string()).is_some() }
    #[func]
    fn active(&self) -> bool { self.link.is_some() }
    #[func]
    fn visiting(&self) -> bool { self.link.is_some() && self.guest }
    #[func]
    fn code(&self) -> GString { self.code.clone() }
    /// Others in this world.
    #[func]
    fn others(&self) -> i32 { self.crew.len() as i32 }
    /// Round trip in ms, and whether everybody is reached without the relay.
    #[func]
    fn line(&self) -> Vector2 {
        self.link.as_ref().map_or(Vector2::ZERO, |l| { let h = l.health(); let n = if self.guest { 1 } else { h.players.saturating_sub(1) }; Vector2::new(h.rtt, (h.direct >= n) as i32 as f32) })
    }
    /// Maps with the same number are the same map.
    #[func]
    fn map_number(&self) -> GString { GString::from(&format!("{:016x}", self.engine.as_ref().map_or(0, |e| e.bind().fingerprint()))) }
    #[func]
    fn leave(&mut self) {
        self.link = None;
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
        link.state(told(&wiz.bind().seen()));
        let (news, now) = (link.news(), link.now());
        if let (false, Some(now)) = (self.guest, now) {
            // the world's clock runs along with the session's: only a new light or a slip is worth telling
            let (day, at) = { let e = eng.bind(); (e.time_of_day(), (e.seconds() - now * 0.001).max(0.0)) };
            if self.sky.map_or(true, |s| s.0 != day || (s.1 - at).abs() > 0.15) {
                link.sky(day as u8, at as f32);
                self.sky = Some((day, at));
            }
        }
        for n in news {
            match n {
                News::Invite(c) => { self.code = GString::from(&c); let c = self.code.clone(); self.signals().invited().emit(&c); }
                News::Welcome { day, clock, .. } => {
                    eng.bind_mut().sky_from_afar = true;
                    self.sky = Some((day as i32, clock as f64));
                    eng.bind_mut().shine(day as i32, true);
                }
                News::Sky { day, clock } => { self.sky = Some((day as i32, clock as f64)); eng.bind_mut().shine(day as i32, false); }
                News::Joined { id, name } => {
                    self.say(&if id == 0 { format!("Você está no mundo de {name}") } else { format!("{name} está aqui") });
                    let body = self.mesh.clone().map(|m| { let mut me: Gd<Node> = self.to_gd().upcast(); Avatar::new(&mut me, &m, id) });
                    if let Some(old) = self.crew.insert(id, Person { name, track: Track::default(), body, halo: None, at: None }) { drop_person(old); }
                }
                News::Left { id } => if let Some(p) = self.crew.remove(&id) { self.say(&format!("{} voltou ao próprio mundo", p.name)); drop_person(p); },
                News::Seen(all) => if let Some(now) = now { for (id, at, s) in all { if let Some(p) = self.crew.get_mut(&id) { p.track.hear(at, s, now); } } },
                News::Over(why) => {
                    self.leave();
                    if !why.is_empty() { self.say(&why); }
                    return;
                }
                News::Refused(_) | News::Did { .. } => {}
            }
        }
        if let (true, Some(now), Some((_, at))) = (self.guest, now, self.sky) { eng.bind_mut().follow_clock(at + now * 0.001); }
    }

    fn draw(&mut self, dt: f32) {
        let (Some(eng), Some(mut wiz)) = (self.engine.clone(), self.wizard.clone()) else { return };
        let Some(now) = self.link.as_ref().and_then(|l| l.now()) else { return };
        let Some(cam) = self.base().get_viewport().and_then(|v| v.get_camera_3d()) else { return };
        for p in self.crew.values_mut() { p.at = p.track.show(now).map(|s| seen(&s)); }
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
        let e = eng.bind();
        for (id, p) in &mut self.crew {
            let (Some(s), Some(b)) = (p.at, &mut p.body) else { continue };
            let k = rank.get(id).copied().unwrap_or(usize::MAX);
            let unseen = cam.is_position_behind(s.pos) && s.pos.distance_to(eye) > 12.0;
            b.update(&e, &s, eye, k < LAMPS, if unseen { 0.2 } else if k < 8 { 0.0 } else if k < 24 { 0.03 } else { 0.08 }, dt);
        }
        // heights are asked again on behalf of our own wizard
        e.stand(wiz.get_position());
    }
    /// Rings around everybody, ourselves included, while the sight is open.
    fn reveal(&mut self, dt: f32) {
        let (Some(eng), Some(wiz)) = (self.engine.clone(), self.wizard.clone()) else { return };
        let Some(cam) = self.base().get_viewport().and_then(|v| v.get_camera_3d()) else { return };
        let open = self.sight;
        if open <= 0.0 {
            // names are few and cheap to write again
            if let Some(h) = self.own.take() { h.remove(); }
            for p in self.crew.values_mut() { if let Some(h) = p.halo.take() { h.remove(); } }
            return;
        }
        let mut me: Gd<Node> = self.to_gd().upcast();
        let ink = self.ink.get_or_insert_with(Ink::new);
        let (eye, mine) = (cam.get_global_position(), wiz.bind().seen());
        let mut near: Vec<(f32, u16)> = self.crew.iter().filter_map(|(id, p)| Some((p.at?.pos.distance_squared_to(eye), *id))).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let rank: BTreeMap<u16, usize> = near.iter().enumerate().map(|(k, n)| (n.1, k)).collect();
        let e = eng.bind();
        let role = if self.link.is_none() { Role::Alone } else if self.guest { Role::Guest } else { Role::Host };
        let name = self.me.to_string();
        let own = self.own.get_or_insert_with(|| Halo::new(&mut me, ink, &name, 0));
        let head = wiz.bind().head();
        own.update(&mine, eye, open, role, head, 0, None, e.darkness(mine.pos, 0.0) > 0.3, dt);
        for (id, p) in &mut self.crew {
            let Some(s) = p.at else { if let Some(h) = &mut p.halo { h.hide(); } continue };
            let h = p.halo.get_or_insert_with(|| Halo::new(&mut me, ink, &p.name, *id));
            h.update(&s, eye, open, if *id == 0 { Role::Host } else { Role::Guest }, p.body.as_ref().map_or(Vector3::new(0.0, 1.8, 0.0), |b| b.head()), rank.get(id).copied().unwrap_or(0), Some(mine.pos), e.darkness(s.pos, 0.0) > 0.3, dt);
        }
    }
}
fn drop_person(p: Person) { if let Some(h) = p.halo { h.remove(); } if let Some(b) = p.body { b.remove(); } }
