//! What goes into the play log: where the player is every two seconds, and what they look at, go into and do. Other files add lines with `gl::note`.
use crate::{game::*, gl, m::*, ui::Tgt};
#[derive(Default)] pub struct Dia { t: f64, last: f64, n: u32, worst: f64, mode: String, tgt: Option<Tgt>, gaze: f64, at: String }
impl Game {
    /// a name for what is under the crosshair
    pub fn what(&self, t: Tgt) -> String { match t { Tgt::Mob(i) => self.mobs.iter().find(|m| m.id == i).map_or(String::new(), |m| format!("{:?} {}{}", m.k, m.name, if m.dead() { " (dead)" } else { "" })), Tgt::Drop(i) => self.drops.get(i).map_or(String::new(), |d| crate::item::it(d.0).name.to_string()), Tgt::Thing(k, i) => self.thing(k, i).map_or(String::new(), |t| self.kind(t)) } }
    /// settlement, house or street the player is in
    fn whereabouts(&self) -> String { let p = self.p.pos; if self.bank.inside(p) { return "hvelfing".into() } if let Some(k) = self.stad.on.filter(|_| self.stad.inside(p)) { return crate::stad::sites()[k].id.into() } let m = &self.w.map; let c = self.camps.iter().filter(|c| !c.name.is_empty()).map(|c| (c.c.dist(p) - c.r, c)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|c| c.0 < 8.).map(|c| c.1.name.to_string()); let b = m.bld_at(p.xz()).map(|b| { let b = &m.b[b]; format!("{} {} ({:?})", b.name, b.adr, b.kind) }); let r = m.near_road(p.xz(), 6).map(|r| m.roads[r.3].name.to_string()); [c, b, r].into_iter().flatten().filter(|s| !s.trim().is_empty()).collect::<Vec<_>>().join(" / ") }
    pub fn diary(&mut self) {
        let now = gl::now(); let mut d = std::mem::take(&mut self.dia); if d.last > 0. { let f = now - d.last; if f < 1000. { d.n += 1; d.worst = d.worst.max(f) } } d.last = now;
        let mode = if self.mode == Mode::Menu { format!("Menu {:?}", self.kub.pg) } else { format!("{:?}", self.mode) }; if mode != d.mode { gl::note(&format!("mode {mode}")); d.mode = mode }
        if self.mode == Mode::Play { if self.tgt != d.tgt { d.tgt = self.tgt; d.gaze = now } else if d.gaze > 0. && now - d.gaze > 900. { d.gaze = 0.; if let Some(t) = d.tgt { gl::note(&format!("look {}", self.what(t))); } } }
        if now - d.t >= 2000. { let sec = (now - d.t) / 1000.; d.t = now; if gl::note("") && !matches!(self.mode, Mode::Title | Mode::Intro) { let p = &self.p; let fl: String = [(p.sneak, 's'), (p.out, 'w'), (p.inside > 0.5, 'i'), (p.ride.is_some(), 'r'), (self.fly.is_some(), 'f'), (self.god, 'g')].iter().filter(|x| x.0).map(|x| x.1).collect();
            let s = format!("p {:.1} {:.1} {:.1} {:.0} {:.0} hp {:.0} rad {:.0} hung {:.0} thir {:.0} tir {:.0} sick {:.0} lvl {} xp {} pts {} h {:.2} d {:.0} fl {} wep {} mat {} fps {:.0} worst {:.0}", p.pos.x, p.pos.y, p.pos.z, self.heading(), p.pitch.to_degrees(), p.hp, p.rad, p.hunger, p.thirst, p.tired, p.sick, p.lvl, p.xp, p.pts, self.hour, self.day, if fl.is_empty() { "-".into() } else { fl }, p.wep.map_or("-", |w| crate::save::key(w.i)), p.mat, d.n as f64 / sec, d.worst); gl::note(&s); let at = self.whereabouts(); if at != d.at { gl::note(&format!("at {at}")); d.at = at } } d.n = 0; d.worst = 0. }
        self.dia = d
    }
}
