//! Broadside:
//! rows of guns on both sides that point sideways and a little down.
//! It fights what it
//! flies along,
//! as the old gunships did.
use super::*;

pub struct SideGuns;
impl SideGuns {
    /// Where the guns of one side stand along the hull.
    const PORTS: [f32; 4] = [0.44, 0.27, -0.30, -0.46];
    /// The middle of what the guns on one side reach:
    /// across the flight,
    /// and a little down.
    fn middle(nose: Vec3, side: f32) -> Vec3 {
        let (s, c) = (t::BROAD_DOWN.to_radians().sine(), t::BROAD_DOWN.to_radians().cosine());
        nose.cross(Vec3::Z).normalize_or(Vec3::X) * side * c - Vec3::Z * s
    }
    /// Which side something is on:
    /// 1 is right.
    fn side_of(nose: Vec3, d: Vec3) -> f32 {
        if d.dot(nose.cross(Vec3::Z)) < 0.0 { -1.0 } else { 1.0 }
    }
}
impl Arm for SideGuns {
    fn name(&self) -> &'static str {
        "Side guns"
    }
    fn note(&self) -> &'static str {
        "Rows of guns on both sides, for what you fly along"
    }
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        [("More guns", "More of them in each row"), ("Bursting shells", "They burst, and hurt what is close by too"), ("Swivel mounts", "The guns turn farther")]
    }
    fn fire(&self, g: &mut Gunner) -> Spent {
        let [guns, burst, _] = g.level;
        // The side where the pilot points, or else where the nearest enemy is.
        let near = g.list.iter().map(|f| f.at - g.at).min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
        let side = Self::side_of(g.mid, g.aim.or(near).unwrap_or(Vec3::X));
        let mid = Self::middle(g.mid, side);
        let n = t::BROAD_GUNS[guns];
        // One after the other along the row.
        let port = (g.barrel % n) as usize;
        let row = if n <= 4 { Self::PORTS[port] } else { 0.46 - 0.92 * port as f32 / (n - 1) as f32 };
        let from = g.at + g.turn * (Vec3::new(side * 0.42, row, -0.06) * t::PLANE_SIZE);
        let way = Gun { at: from, own: g.vel, speed: t::BROAD_SPEED, drop: 0.0, drag: 0.0, range: t::BROAD_RANGE, mid, half: g.cone }.point(g.aim, g.list);
        g.shoot(from, way * t::BROAD_SPEED, Sort::Ball { blast: t::BROAD_BLAST[burst], big: burst as u8 }, t::BROAD_DAMAGE, t::BROAD_RANGE / t::BROAD_SPEED, 0.0);
        g.fx.push(Fx::Muzzle { at: from, vel: g.vel, col: if g.foe { Vec3::new(1.2, 0.2, 0.3) } else { Vec3::new(1.1, 0.75, 0.30) } });
        Spent { cool: t::BROAD_GAP / n as f32, shots: 1, kick: -way * t::BROAD_KICK / g.weight, ..default() }
    }
    fn harm(&self) -> f32 {
        t::BROAD_DAMAGE
    }
    fn mid(&self, s: &Stance) -> Vec3 {
        Self::middle(s.nose, Self::side_of(s.nose, s.to.unwrap_or(Vec3::X)))
    }
    fn both(&self) -> bool {
        true
    }
    fn cone(&self, up: &Upgrades) -> f32 {
        let (a, b) = t::BROADSIDE.aim;
        a + (b - a) * up.of(Kind::Broadside)[2] as f32 / 3.0
    }
    fn sight(&self, _: &Upgrades) -> Option<(f32, f32, f32)> {
        Some((t::BROAD_SPEED, 0.0, t::BROAD_RANGE))
    }
    fn reach(&self, _: &Upgrades) -> (f32, f32) {
        (-16.0, 95.0)
    }
    fn stand(&self, _: f32) -> f32 {
        0.0
    }
    fn power(&self, up: &Upgrades) -> f32 {
        let [guns, burst, _] = up.of(Kind::Broadside);
        t::BROAD_DAMAGE * t::BROAD_GUNS[guns] as f32 / t::BROAD_GAP * (1.0 + 0.12 * burst as f32)
    }
    fn siege(&self, l: &Look, i: usize) -> Option<Vec2> {
        Some(self.post(l, &super::super::wing::target_site(&l.terrain.sites[i])))
    }
    fn bears(&self, l: &Look, q: Vec3, x: &Target) -> f32 {
        // Beside it, not too far ahead or behind, and at the height that suits guns that point down.
        let d = x.at - q;
        let far = d.x.abs() - x.r * 0.6;
        if far > t::BROAD_RANGE * 0.9 {
            return 0.0;
        }
        let give = far.max(4.0) * (self.cone(l.up) * 0.75).to_radians().tangent();
        let along = (d.y.abs() - give - x.r * 0.5).max(0.0);
        let down = far.max(4.0) * t::BROAD_DOWN.to_radians().tangent();
        let up = (q.z - down - x.top - give).max(0.0) + (x.low - give - q.z + down).max(0.0);
        let near = (6.0 - far).max(0.0);
        (1.0 - (along + up + near) / 9.0).max(0.0)
    }
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        // Beside it, on the side with room, and high enough for guns that point down.
        let away = x.r + t::BROAD_AWAY;
        let slope = t::BROAD_DOWN.to_radians().tangent();
        let s = l.side_of(x, away);
        let z = if x.building { (x.low + (x.top - x.low) * 0.7) + away * slope * 0.8 } else { x.at.z + away * slope };
        Vec2::new((x.at.x + s * away).clamp(-t::EDGE + 2.0, t::EDGE - 2.0), z)
    }
    fn pick(&self, l: &Look) -> Option<Vec3> {
        let cone = self.cone(l.up);
        // The better of the two sides.
        let side = |s: f32| best_shot(l, &Gun { mid: Self::middle(Vec3::Y, s), ..l.gun(t::BROAD_SPEED, 0.0, t::BROAD_RANGE, cone) }, self.power(l.up), None);
        match (side(1.0), side(-1.0)) {
            (Some(a), Some(b)) => {
                let near = |w: Vec3| l.foes.iter().filter(|f| between(f.at - l.at, w) < 12.0).map(value).sum::<f32>();
                Some(if near(b) > near(a) { b } else { a })
            }
            (a, b) => a.or(b),
        }
    }
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, _: [usize; 3]) -> f32 {
        let d = at - from;
        let mid = Self::middle(Vec3::Y, d.x.signum());
        let far = d.length();
        if far > t::BROAD_RANGE || far < 2.0 { 0.0 } else { (1.0 - (between(d, mid) - cone - (size / far).arctan().to_degrees()) / 8.0).clamp(0.0, 1.0) }
    }
    fn haunt(&self, ready: bool, _: &t::FoeStats) -> Option<Vec3> {
        // Along your side, then out in front to load.
        Some(if ready { Vec3::new(36.0, 7.0, 9.0) } else { Vec3::new(30.0, 74.0, 4.0) })
    }
}
