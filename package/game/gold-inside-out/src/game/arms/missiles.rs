//! Falcon:
//! a few heavy missiles that follow their target,
//! as long as the plane keeps it in front.
use super::*;

/// Buildings have numbers too,
/// above those of anything that moves.
pub const SITES: u32 = 1_000_000;

pub struct Missiles;
impl Missiles {
    /// The four rails:
    /// two under each wing.
    const RAILS: [Vec3; 4] = [Vec3::new(0.34, 0.10, -0.12), Vec3::new(-0.34, 0.10, -0.12), Vec3::new(0.54, -0.08, -0.12), Vec3::new(-0.54, -0.08, -0.12)];
    /// The part of a building that a missile flies at.
    pub fn wall(s: &crate::world::buildings::Site) -> Vec3 {
        s.pos.extend(s.base + s.tall * 0.62) - Vec3::Y * s.r * 0.5
    }
}
impl Arm for Missiles {
    fn name(&self) -> &'static str {
        "Homing missiles"
    }
    fn note(&self) -> &'static str {
        "Heavy missiles that follow what you keep in front of you"
    }
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        [("More at once", "One more missile each time, each after its own target"), ("Bigger warhead", "More harm, and a wider blast"), ("Sharper fins", "They turn harder and fly faster")]
    }
    fn order(&self) -> [u8; 3] {
        [2, 1, 0]
    }
    fn fire(&self, g: &mut Gunner) -> Spent {
        let [more, big, fins] = g.level;
        let damage = t::MISSILE_DAMAGE[big] * g.force;
        // What is in front, the nearest to where the pilot points first. Things that move, then walls.
        let line = g.aim.map_or(g.mid, |a| limit(a, g.mid, g.cone));
        let mut marks: Vec<(f32, u32, Vec3, f32)> = Vec::new();
        for f in g.list {
            let d = f.at - g.at;
            if d.length() < t::MISSILE_RANGE && between(d, g.mid) <= g.cone && clear(g.terrain, g.at, f.at, 6.0) {
                let give = (f.size / d.length().max(1.0)).arctan().to_degrees();
                marks.push(((between(d, line) - give).max(0.0) + d.length() * 0.02, f.id, f.at, f.hull));
            }
        }
        for (i, s) in g.terrain.sites.iter().enumerate().filter(|(i, s)| !g.foe && s.kind != Built::Pad && g.sites.standing(*i)) {
            let to = Self::wall(s);
            let d = to - g.at;
            if d.length() < t::MISSILE_RANGE && between(d, g.mid) <= g.cone && first_hit(g.terrain, g.sites, g.at, d.normalize() * 100.0, 0.0, 0.0, t::MISSILE_RANGE) == Meets::Site(i) {
                let give = (s.r / d.length().max(1.0)).arctan().to_degrees();
                marks.push(((between(d, line) - give).max(0.0) + d.length() * 0.02 + 1.5, SITES + i as u32, to, g.sites.list[i].hull));
            }
        }
        marks.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = t::MISSILES[more].min(g.left).max(1);
        let mut used = 0;
        for k in 0..n as usize {
            // Each after its own target. The rest after the first ones again, while they need more.
            let mark = if marks.is_empty() {
                None
            } else if k < marks.len() {
                Some(marks[k])
            } else {
                marks.iter().copied().find(|m| m.3 > damage * (1 + k / marks.len()) as f32)
            };
            if k > 0 && mark.is_none() {
                break;
            }
            let from = g.at + g.turn * (Self::RAILS[(g.barrel as usize + k) % 4] * t::PLANE_SIZE);
            let way = mark.map_or(line, |m| limit((m.2 - from).normalize_or(line), g.mid, g.cone));
            let sort = Sort::Missile { mark: mark.map_or(0, |m| m.1), by: g.id, cone: g.cone, fins: t::MISSILE_TURN[fins], top: t::MISSILE_SPEED[fins], blast: t::MISSILE_BLAST[big], big: big as u8 };
            // It drops off the rail with the plane's movement, and its own engine does the rest.
            g.shoot(from, way * t::MISSILE_START, sort, t::MISSILE_DAMAGE[big], t::MISSILE_LIFE, 0.0);
            g.fx.push(Fx::Launch { at: from, way, vel: g.vel, foe: g.foe });
            used += 1;
        }
        Spent { cool: t::MISSILE_GAP, shots: used, ..default() }
    }
    fn harm(&self) -> f32 {
        t::MISSILE_DAMAGE[0]
    }
    fn cone(&self, _: &Upgrades) -> f32 {
        t::FALCON.aim.0
    }
    fn reach(&self, _: &Upgrades) -> (f32, f32) {
        (18.0, t::MISSILE_RANGE)
    }
    fn power(&self, up: &Upgrades) -> f32 {
        let [more, big, _] = up.of(Kind::Falcon);
        t::MISSILE_DAMAGE[big] * t::MISSILES[more] as f32 / t::MISSILE_GAP * 0.8
    }
    fn siege(&self, l: &Look, i: usize) -> Option<Vec2> {
        let s = &l.terrain.sites[i];
        let post = self.post(l, &super::super::wing::target_site(s));
        let sees = |p: &Vec2| {
            let at = Vec3::new(p.x, l.at.y, p.y);
            let d = Self::wall(s) - at;
            between(d, Vec3::Y) < self.cone(l.up) * 0.7 && first_hit(l.terrain, l.sites, at, d.normalize_or(Vec3::Y) * 100.0, 0.0, 0.0, t::MISSILE_RANGE) == Meets::Site(i)
        };
        // From where it is, from the nearest place that has it in front, or from higher and higher up.
        [Vec2::new(l.at.x, l.at.z), post].into_iter().chain((0..6).map(|k| Vec2::new(post.x, (s.base + s.tall * 0.6 + k as f32 * 7.0).min(t::CEILING - 1.0)))).find(sees)
    }
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        // Well inside its cone: it has to stay there until the missile arrives.
        line_up(l.at, x, self.cone(l.up) * 0.75)
    }
    fn pick(&self, l: &Look) -> Option<Vec3> {
        if !l.p.gun_ready() {
            return None;
        }
        // Every missile costs a lot: only on something worth it, that no other missile will finish.
        let (cone, damage) = (self.cone(l.up), t::MISSILE_DAMAGE[l.up.of(Kind::Falcon)[1]]);
        let least = 3.0;
        let coming = |id: u32| l.chased.iter().filter(|c| c.0 == id).map(|c| c.1).sum::<f32>();
        let mut best: Option<(f32, Vec3)> = None;
        let mut offer = |to: Vec3, worth: f32| {
            let d = to - l.at;
            let score = worth / (1.0 + d.length() * 0.004 + between(d, Vec3::Y) / cone * 0.4);
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, d.normalize_or(Vec3::Y)));
            }
        };
        for f in l.foes.iter().filter(|f| !f.doomed && !matches!(f.kind, FoeKind::Mine | FoeKind::Seeker)) {
            let (d, left) = (f.at - l.at, f.hull - coming(f.id));
            // With room to keep it in front until the missile arrives.
            if left > 0.0 && (16.0..t::MISSILE_RANGE * 0.9).contains(&d.length()) && between(d, Vec3::Y) < cone * 0.8 && value(f) >= least && clear(l.terrain, l.at, f.at, 6.0) {
                offer(f.at, value(f) * (damage / left.max(damage * 0.35)).min(1.4));
            }
        }
        for (i, s) in l.terrain.sites.iter().enumerate().filter(|(i, _)| l.site(*i)) {
            let (to, left) = (Self::wall(s), l.sites.list[i].hull - l.sites.list[i].burns.rest() - coming(SITES + i as u32));
            let d = to - l.at;
            if left > 0.0
                && worth_site(s.kind) > 0.6
                && (24.0..t::MISSILE_RANGE * 0.8).contains(&d.length())
                && between(d, Vec3::Y) < cone * 0.7
                && first_hit(l.terrain, l.sites, l.at, d.normalize() * 100.0, 0.0, 0.0, t::MISSILE_RANGE) == Meets::Site(i)
            {
                offer(to, l.wants(i) * 0.8);
            }
        }
        best.map(|b| b.1)
    }
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, _: [usize; 3]) -> f32 {
        // It follows wherever you go inside the cone, so only the middle of it is worth fearing.
        cover(at - from, t::MISSILE_RANGE * 0.8, size, cone * 0.35) * 0.6
    }
    fn haunt(&self, ready: bool, _: &t::FoeStats) -> Option<Vec3> {
        Some(if ready { Vec3::new(14.0, 88.0, 2.0) } else { Vec3::new(38.0, 98.0, 4.0) })
    }
}

/// Which way a missile turns to meet something:
/// ahead of it,
/// as far as it moves until then.
pub fn chase(at: Vec3, vel: Vec3, to: Vec3, own: Vec3) -> Vec3 {
    let speed = vel.length().max(30.0);
    let time = (to.distance(at) / speed).min(1.6);
    (to + own * time - at).normalize_or(vel.normalize_or(Vec3::Y))
}
