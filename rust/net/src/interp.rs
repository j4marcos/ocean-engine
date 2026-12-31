//! Others are shown a little in the past, on a curve through the states received.
use crate::protocol::{State, ABOARD};
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

/// Without news, they carry on at the same speed for `HOLD` ms, then come to rest within `COAST`.
const HOLD: f64 = 300.0;
const COAST: f64 = 250.0;

fn turn(a: f32, b: f32, t: f32) -> f32 { a + ((b - a + PI).rem_euclid(TAU) - PI) * t }

/// The states of one player. How far in the past they are shown follows what their route needs:
/// a neighbour on a good line is shown sooner than someone far away or badly connected.
#[derive(Default)]
pub struct Track { all: VecDeque<(f64, State)>, lag: f64, gap: f64, behind: Option<f64>, last: f64, heard: f64, err: [f32; 3], deck: bool }
impl Track {
    /// `at` = when the state was true, `now` = this moment, both on the host's clock.
    pub fn hear(&mut self, at: f64, s: State, now: f64) {
        if let Some(q) = self.all.back() {
            if at - q.0 < 1.0 { return; }
            // someone who gets far away is heard from less often: wait longer at once, recover slowly
            let g = (at - q.0).min(1000.0);
            self.gap = if g > self.gap { g } else { self.gap + (g - self.gap) * 0.05 };
        } else { (self.gap, self.lag) = (50.0, now - at); }
        let age = now - at;
        // by time and not by packet, or those seldom heard from would never recover
        let ease = 1.0 - (-(now - self.heard).max(0.0) / 4000.0).exp();
        self.heard = now;
        self.lag += (age - self.lag) * if age > self.lag { 0.5 } else { ease };
        // what was already drawn stays true for the eye: the difference to the news fades away
        let t = self.last - self.behind();
        let old = self.at(t);
        self.push(at, s);
        if let (Some(a), Some(b), true) = (old, self.at(t), self.behind.is_some()) {
            // stepping on or off the ship changes what the numbers mean
            if (a.flags ^ b.flags) & ABOARD != 0 { self.err = [0.0; 3]; return; }
            for k in 0..3 { self.err[k] += a.pos[k] - b.pos[k]; }
            if self.err.iter().map(|e| e * e).sum::<f32>() > 80.0 * 80.0 { self.err = [0.0; 3]; }
        }
    }
    /// Where they are to be drawn at `now`.
    pub fn show(&mut self, now: f64) -> Option<State> {
        let want = (self.lag + self.gap + 10.0).clamp(20.0, 1500.0);
        let most = (now - self.last).clamp(0.0, 100.0) * 0.1;
        let fade = (-(most * 10.0 / 250.0) as f32).exp();
        self.last = now;
        // changes of delay are spread out: a tenth faster or slower goes unnoticed
        let b = self.behind.map_or(want, |b| b + (want - b).clamp(-most, most));
        self.behind = Some(b);
        let mut s = self.at(now - b)?;
        if (s.flags & ABOARD != 0) != self.deck { self.deck = !self.deck; self.err = [0.0; 3]; }
        for k in 0..3 { self.err[k] *= fade; s.pos[k] += self.err[k]; }
        Some(s)
    }
    pub fn behind(&self) -> f64 { self.behind.unwrap_or(0.0) }
    fn push(&mut self, at: f64, s: State) {
        let k = self.all.iter().rposition(|q| q.0 <= at).map_or(0, |k| k + 1);
        if k > 0 && at - self.all[k - 1].0 < 1.0 { return; }
        self.all.insert(k, (at, s));
        while self.all.len() > 40 { self.all.pop_front(); }
    }
    fn at(&self, t: f64) -> Option<State> {
        let last = self.all.back()?;
        if t >= last.0 {
            // slows down smoothly instead of stopping dead: the distance is that of a speed fading to nothing
            let u = ((t - last.0 - HOLD) / COAST).clamp(0.0, 1.0) as f32;
            let d = ((t - last.0).min(HOLD) as f32 + COAST as f32 * (u - u * u * 0.5)) * 0.001;
            let mut s = last.1;
            for k in 0..3 { s.pos[k] += s.vel[k] * d; s.vel[k] *= 1.0 - u; }
            return Some(s);
        }
        let k = self.all.iter().rposition(|q| q.0 <= t);
        let Some(k) = k else { return self.all.front().map(|q| q.1) };
        let (a, b) = (self.all[k], self.all[k + 1]);
        let h = ((b.0 - a.0) * 0.001) as f32;
        let u = ((t - a.0) / (b.0 - a.0)) as f32;
        let (a, b) = (a.1, b.1);
        if (a.flags ^ b.flags) & ABOARD != 0 { return Some(a); }
        let mut s = if u < 0.5 { a } else { b };
        // a leap no flight explains is a change of place, not a very fast flight
        let gap = (0..3).map(|k| (b.pos[k] - a.pos[k]).powi(2)).sum::<f32>().sqrt();
        if gap > 320.0 * h + 5.0 { return Some(a); }
        let (u2, u3) = (u * u, u * u * u);
        for k in 0..3 {
            s.pos[k] = (2.0 * u3 - 3.0 * u2 + 1.0) * a.pos[k] + (u3 - 2.0 * u2 + u) * h * a.vel[k] + (3.0 * u2 - 2.0 * u3) * b.pos[k] + (u3 - u2) * h * b.vel[k];
            s.vel[k] = a.vel[k] + (b.vel[k] - a.vel[k]) * u;
        }
        s.yaw = turn(a.yaw, b.yaw, u);
        s.heading = turn(a.heading, b.heading, u);
        s.pitch = turn(a.pitch, b.pitch, u);
        Some(s)
    }
}

/// The host's clock as seen from here: the quickest packets tell it best.
#[derive(Default)]
pub struct Clock { off: Option<f64>, shown: Option<f64>, last: f64 }
impl Clock {
    pub fn hear(&mut self, host: f64, here: f64) {
        let d = host - here;
        // slower packets only drift it, in case the route got longer
        self.off = Some(match self.off { Some(o) if d < o => o + (d - o) * 0.002, _ => d });
    }
    /// Corrections slide in at a twentieth of the speed of time, or everybody would leap at once.
    pub fn host(&mut self, here: f64) -> Option<f64> {
        let o = self.off?;
        let most = (here - self.last).clamp(0.0, 100.0) * 0.05;
        self.last = self.last.max(here);
        let v = match self.shown { Some(v) if (o - v).abs() < 500.0 => v + (o - v).clamp(-most, most), _ => o };
        self.shown = Some(v);
        Some(here + v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A fast turn at 210 m/s, with a tenth of the packets lost and uneven delays.
    #[test]
    fn a_fast_flight_stays_smooth() {
        let truth = |t: f64| { let a = (t * 0.001 * 0.35) as f32; let r = 600.0; State { pos: [a.cos() * r, 100.0, a.sin() * r], vel: [-a.sin() * 210.0, 0.0, a.cos() * 210.0], heading: a, ..Default::default() } };
        let (mut track, mut clock, mut x) = (Track::default(), Clock::default(), 7u32);
        let mut rnd = || { x = x.wrapping_mul(1664525).wrapping_add(1013904223); (x >> 16) as f64 / 65536.0 };
        let mut wire: Vec<(f64, f64)> = (0..400).filter_map(|k| { let t = k as f64 * 50.0; (rnd() > 0.1).then(|| (t + 80.0 + rnd() * 30.0, t)) }).collect();
        wire.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut w, mut worst, mut jump, mut old) = (wire.into_iter().peekable(), 0.0f32, 0.0f32, None::<[f32; 3]>);
        for f in 0..1900 {
            let here = f as f64 * 10.0;
            while w.peek().is_some_and(|q| q.0 <= here) { let q = w.next().unwrap(); clock.hear(q.1, here); track.hear(q.1, truth(q.1), clock.host(here).unwrap()); }
            let Some(now) = clock.host(here) else { continue };
            let s = track.show(now).unwrap();
            if here < 1500.0 { continue; }
            let r = truth(now - track.behind());
            let far = |a: [f32; 3], b: [f32; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt();
            worst = worst.max(far(s.pos, r.pos));
            if let Some(o) = old { jump = jump.max((far(s.pos, o) - 2.1).abs()); }
            old = Some(s.pos);
        }
        assert!(worst < 1.0, "off by {worst} m");
        assert!(jump < 1.0, "a frame moved {jump} m too much or too little");
    }
    /// Someone flies off: suddenly heard twice a second instead of twenty times.
    #[test]
    fn flying_out_of_sight_makes_no_leap() {
        let truth = |t: f64| State { pos: [t as f32 * 0.17, 0.0, (t * 0.0008).sin() as f32 * 60.0], vel: [170.0, 0.0, (t * 0.0008).cos() as f32 * 48.0], ..Default::default() };
        let (mut t, mut old, mut jump) = (Track::default(), None::<[f32; 3]>, 0.0f32);
        for f in 0..1000 {
            let now = f as f64 * 10.0;
            if f % (if f < 400 { 5 } else { 50 }) == 0 { t.hear(now - 60.0, truth(now - 60.0), now); }
            let p = t.show(now).unwrap().pos;
            if let (Some(o), true) = (old, f > 20) { jump = jump.max(((0..3).map(|k| (p[k] - o[k]).powi(2)).sum::<f32>().sqrt() - 1.73).abs()); }
            old = Some(p);
        }
        assert!(jump < 1.8, "{jump} m in one frame");
    }
    #[test]
    fn going_aboard_never_mixes_the_two_frames() {
        let far = State { pos: [-2250.0, 6.0, 1600.0], ..Default::default() };
        let deck = State { pos: [0.5, 4.75, 9.0], flags: ABOARD, ..Default::default() };
        let mut t = Track::default();
        for k in 0..300 {
            let now = k as f64 * 10.0;
            if k % 5 == 0 { t.hear(now - 40.0, if (100..200).contains(&k) { deck } else { far }, now); }
            let s = t.show(now).unwrap();
            let q = if s.flags & ABOARD != 0 { deck.pos } else { far.pos };
            assert!((0..3).all(|k| (s.pos[k] - q[k]).abs() < 0.001), "at {now}: {:?}", s.pos);
        }
    }
    #[test]
    fn silence_and_leaps() {
        let mut t = Track::default();
        t.push(0.0, State { vel: [100.0, 0.0, 0.0], ..Default::default() });
        let (a, b) = (t.at(550.0).unwrap(), t.at(9000.0).unwrap());
        assert!(a.pos[0] > 42.0 && a.pos[0] < 43.0 && a.pos == b.pos && b.vel[0] == 0.0);
        t.push(50.0, State { pos: [3000.0, 0.0, 0.0], ..Default::default() });
        assert!(t.at(25.0).unwrap().pos[0] < 1.0);
    }
}
