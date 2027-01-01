//! Anvil:
//! no gun at all,
//! but more and heavier bombs than any other plane,
//! with fins that steer them.
use super::super::weapons::{bomb_spot, bomb_start};
use super::*;

pub struct Bombs;
impl Bombs {
    /// Where the next bomb leaves the plane,
    /// and where it comes down if nothing steers it.
    fn natural(terrain: &Terrain, at: Vec3, vel: Vec3) -> (Vec3, Vec3) {
        let from = at - Vec3::Z * t::RACK;
        (from, bomb_spot(terrain, from, bomb_start(vel), Vec2::ZERO))
    }
    /// Seconds until a bomb has fallen this far.
    fn fall(from: Vec3, to: Vec3, vel: Vec3) -> f32 {
        let (v, h) = (bomb_start(vel).z, (from.z - to.z).max(1.0));
        ((v * v + 2.0 * t::GRAVITY * h).sqrt() + v) / t::GRAVITY
    }
    /// The place where a line from the plane meets the land.
    fn ground(terrain: &Terrain, from: Vec3, way: Vec3) -> Vec3 {
        let mut far = 4.0;
        while far < 160.0 {
            let p = from + way * far;
            let over = p.z - terrain.surface(p.truncate());
            if over <= 0.0 {
                return p;
            }
            far += (over * 0.5).clamp(0.5, 6.0);
        }
        from + way * far
    }
}
impl Arm for Bombs {
    fn name(&self) -> &'static str {
        "Bomb bay"
    }
    fn note(&self) -> &'static str {
        "No gun, but heavy bombs one after the other"
    }
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        [("Quicker racks", "Less time between two bombs"), ("Heavier bombs", "More harm, and a wider blast"), ("Bigger fins", "Bombs steer farther to where you point")]
    }
    fn feed(&self) -> Feed {
        Feed::Bombs
    }
    fn fire(&self, g: &mut Gunner) -> Spent {
        let [quick, heavy, _] = g.level;
        let (from, spot) = Self::natural(g.terrain, g.at, g.vel);
        let mid = (spot - from).normalize_or(-Vec3::Z);
        // The fins take it to where the pilot points, as far as they can.
        let pull = g.aim.map_or(Vec2::ZERO, |a| {
            let to = Self::ground(g.terrain, from, limit(a, mid, g.cone));
            let time = Self::fall(from, to, g.vel);
            (to - spot).truncate() * 2.0 / (time * time)
        });
        let sort = Sort::Bomb { blast: t::BOMB_BLAST[g.racks] * t::HEAVY_BLAST[heavy], pull, big: 1 + heavy as u8 };
        g.shots.push((Shot { sort, vel: bomb_start(g.vel), damage: t::BOMB_DAMAGE[g.racks] * t::HEAVY_HARM[heavy] * g.force, life: 6.0, drop: t::GRAVITY, lead: g.lead, foe: g.foe }, from));
        Spent { cool: t::RACK_GAP[quick], bombs: 1, ..default() }
    }
    fn harm(&self) -> f32 {
        t::BOMB_DAMAGE[0]
    }
    fn mid(&self, s: &Stance) -> Vec3 {
        let (from, spot) = Self::natural(s.terrain, s.at, s.vel);
        (spot - from).normalize_or(-Vec3::Z)
    }
    fn fits(&self, k: FoeKind) -> bool {
        k.grounded()
    }
    fn cone(&self, up: &Upgrades) -> f32 {
        let (a, b) = t::ANVIL.aim;
        a + (b - a) * up.of(Kind::Anvil)[2] as f32 / 3.0
    }
    fn reach(&self, _: &Upgrades) -> (f32, f32) {
        (4.0, 130.0)
    }
    fn stand(&self, _: f32) -> f32 {
        0.0
    }
    fn power(&self, up: &Upgrades) -> f32 {
        let [quick, heavy, _] = up.of(Kind::Anvil);
        t::BOMB_DAMAGE[up.bombs] * t::HEAVY_HARM[heavy] / t::RACK_GAP[quick] * 0.6
    }
    fn siege(&self, l: &Look, i: usize) -> Option<Vec2> {
        Some(self.post(l, &super::super::wing::target_site(&l.terrain.sites[i])))
    }
    fn bears(&self, l: &Look, q: Vec3, x: &Target) -> f32 {
        // Over it, as far before it as a bomb still flies on.
        let time = ((2.0 * (q.z - x.top).max(1.0)) / t::GRAVITY).sqrt() * 0.8;
        let spot = Vec2::new(q.x + l.vel().x * time, q.y + l.vel().y * time);
        if q.z < x.top { 0.0 } else { (1.0 - (spot.distance(x.at.truncate()) - x.r * 0.7).max(0.0) / 9.0).max(0.0) }
    }
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        // Over it, a little to the side at most, with room for its walls.
        let w = x.r * 0.4;
        Vec2::new(l.at.x.clamp(x.at.x - w, x.at.x + w), l.at.z.clamp(x.top + 11.0, x.top + 27.0))
    }
    fn pick(&self, l: &Look) -> Option<Vec3> {
        if !l.p.gun_ready() {
            return None;
        }
        let [_, heavy, _] = l.up.of(Kind::Anvil);
        let (from, spot) = Self::natural(l.terrain, l.at, l.vel());
        let mid = (spot - from).normalize_or(-Vec3::Z);
        let cone = self.cone(l.up);
        let (blast, harm) = (t::BOMB_BLAST[l.up.bombs] * t::HEAVY_BLAST[heavy], t::BOMB_DAMAGE[l.up.bombs] * t::HEAVY_HARM[heavy]);
        let falling = |to: Vec3, r: f32| l.falling.iter().filter(|b| b.0.truncate().distance(to.truncate()) < r).map(|b| b.1 * 0.85).sum::<f32>();
        let time = Self::fall(from, spot, l.vel());
        let mut best: Option<(f32, Vec3)> = None;
        let mut offer = |to: Vec3, worth: f32| {
            let way = (to - from).normalize_or(mid);
            if between(way, mid) <= cone && best.is_none_or(|b| worth > b.0) {
                best = Some((worth, way));
            }
        };
        // What one bomb there does to everything around it.
        let around = |to: Vec3| {
            let mut sum = 0.0;
            for f in l.foes.iter().filter(|f| f.kind.grounded()) {
                let at = f.at + f.vel * time;
                let d = (at.distance(to) - f.size * 0.6).max(0.0);
                if d < blast && falling(at, blast * 0.7) < f.hull {
                    sum += value(f) * (harm * (1.0 - 0.55 * d / blast) / f.hull).min(1.0);
                }
            }
            for (i, s) in l.terrain.sites.iter().enumerate().filter(|(i, _)| l.sites.standing(*i)) {
                let d = (s.pos.distance(to.truncate()) - s.r).max(0.0);
                if d < blast * 0.5 && falling(s.pos.extend(0.0), s.r + blast * 0.4) < l.sites.list[i].hull {
                    sum += l.wants(i) * (harm * (1.0 - 0.6 * d / blast) / l.sites.list[i].hull).min(1.0) * 1.6;
                }
            }
            sum
        };
        for f in l.foes.iter().filter(|f| f.kind.grounded() && (-10.0..90.0).contains(&(f.at.y - l.at.y))) {
            let to = f.at + f.vel * time;
            offer(to, around(to));
        }
        for (i, s) in l.terrain.sites.iter().enumerate().filter(|(i, s)| l.sites.standing(*i) && worth_site(s.kind) > 0.4 && (-20.0..100.0).contains(&(s.pos.y - l.at.y))) {
            // The nearest part of its roof, or its middle.
            let near = spot.truncate().clamp(s.pos - Vec2::splat(s.r * 0.6), s.pos + Vec2::splat(s.r * 0.6));
            for q in [near, s.pos] {
                let to = q.extend(l.terrain.surface(q));
                if l.terrain.site_at(q) == Some(i) {
                    offer(to, around(to));
                }
            }
        }
        best.filter(|b| b.0 > if l.p.bombs < 8 { 0.55 } else { 0.22 }).map(|b| b.1)
    }
    fn covers(&self, from: Vec3, at: Vec3, _: f32, _: f32, _: [usize; 3]) -> f32 {
        // Below it and a little ahead.
        let d = at - from;
        if d.z > -4.0 { 0.0 } else { (1.0 - (d - Vec3::new(0.0, 18.0, d.z)).length() / 34.0).max(0.0) }
    }
}
