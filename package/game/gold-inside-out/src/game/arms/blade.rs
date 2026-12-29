//! Scythe:
//! a long blade on a jointed arm.
//! It swings in an arc in front of the plane and to both
//! sides,
//! and cuts everything of about the same height.
//! It needs no shots.
use super::*;

/// A swing under way.
#[derive(Clone, Default, Debug)]
pub struct Swing {
    /// Seconds since it began.
    /// It is over after `t::SWING_TIME`.
    pub age: f32,
    /// 1 goes from left to right.
    pub way: f32,
    /// How far up it is tilted,
    /// how far to each side it goes (both in degrees),
    /// and how long it is.
    pub tilt: f32,
    pub half: f32,
    pub long: f32,
    pub harm: f32,
    /// What it has cut already.
    pub done: Vec<u32>,
}
impl Swing {
    pub fn on(&self) -> bool {
        self.way != 0.0 && self.age < t::SWING_TIME
    }
    /// Where the blade points after so long:
    /// degrees to the right of the nose.
    /// Slow at both ends.
    pub fn angle(&self, age: f32) -> f32 {
        let f = (age / t::SWING_TIME).clamp(0.0, 1.0);
        self.way * self.half * (2.0 * f * f * (3.0 - 2.0 * f) - 1.0)
    }
    /// The direction of the blade at that angle.
    pub fn arm(&self, nose: Vec3, angle: f32) -> Vec3 {
        let (s, c) = (angle.to_radians().sine(), angle.to_radians().cosine());
        let right = nose.cross(Vec3::Z).normalize_or(Vec3::X);
        // The tilt lifts the blade in front and leaves it level at the sides.
        let up = self.tilt.to_radians().sine() * c.max(0.0);
        (nose * c + right * s + Vec3::Z * up).normalize()
    }
    /// Swing on for one step,
    /// and cut what is in the way.
    pub fn sweep(&mut self, g: &mut Gunner) {
        let (a, b) = (self.angle(self.age), self.angle(self.age + g.dt));
        self.age += g.dt;
        let (lo, hi) = (a.min(b), a.max(b));
        let list = g.list;
        for f in list.iter().filter(|f| !self.done.contains(&f.id)).copied().collect::<Vec<_>>() {
            let d = f.at - g.at;
            if Self::meets(self, d, f.size, g.mid, lo, hi) {
                self.done.push(f.id);
                let at = g.at + d * (1.0 - (f.size * 0.7 / d.length().max(1.0)).min(0.8));
                g.strike(f.who, self.harm, at);
                g.fx.push(Fx::Cut { at, way: self.arm(g.mid, b).cross(Vec3::Z) * -self.way, foe: g.foe });
                g.struck = true;
            }
        }
        if g.foe {
            return;
        }
        // Walls: the blade scrapes along them.
        for k in 0..6 {
            let p = g.at + self.arm(g.mid, b) * (self.long * (0.45 + 0.11 * k as f32));
            let Some(i) = g.terrain.site_at(p.truncate()).filter(|&i| g.sites.standing(i) && g.terrain.sites[i].kind != Built::Pad && p.z < g.terrain.surface(p.truncate())) else { continue };
            let id = super::missiles::SITES + i as u32;
            if !self.done.contains(&id) {
                self.done.push(id);
                g.struck = true;
                g.hits.push(Hit::Site { site: i, amount: self.harm * t::SWING_WALLS, at: p, way: self.arm(g.mid, b).cross(Vec3::Z) * -self.way, lead: g.lead });
                g.fx.push(Fx::Cut { at: p, way: self.arm(g.mid, b).cross(Vec3::Z) * -self.way, foe: false });
            }
        }
    }
    /// Does the blade cross something this big at `d` from the plane,
    /// between two angles?
    fn meets(&self, d: Vec3, size: f32, nose: Vec3, lo: f32, hi: f32) -> bool {
        let right = nose.cross(Vec3::Z).normalize_or(Vec3::X);
        let (x, y) = (d.dot(right), d.dot(nose));
        let far = (x * x + y * y).sqrt();
        if far - size > self.long || far < 1.0 {
            return false;
        }
        let angle = x.arctan2(y).to_degrees();
        let give = (size / far).min(1.0).arctan().to_degrees();
        let level = far * self.tilt.to_radians().tangent() * (y / far).max(0.0);
        // Behind the plane the angles meet again.
        let hit = |a: f32| a + give >= lo && a - give <= hi;
        (hit(angle) || hit(angle - 360.0) || hit(angle + 360.0)) && (d.z - level).abs() < size * 0.75 + t::SWING_THICK
    }
}

pub struct Blade;
impl Blade {
    /// What is known about getting at this building.
    fn known(l: &Look, x: &Target) -> Option<(usize, [Option<(f32, f32, f32)>; 2])> {
        l.grip.filter(|g| x.building && l.terrain.sites[g.site].pos == x.at.truncate()).map(|g| (g.site, g.sides))
    }
    /// Would a level swing from there meet the walls of a building,
    /// or of this one?
    fn scrapes(terrain: &Terrain, sites: &Sites, up: &Upgrades, at: Vec3, long: f32, want: Option<usize>) -> bool {
        let half = t::SWING_HALF[up.of(Kind::Scythe)[2]].min(170.0);
        (-7..8).any(|a| {
            let a = (a as f32 / 7.0 * half).to_radians();
            let way = Vec2::new(a.sine(), a.cosine());
            (0..6).any(|k| {
                let q = at.truncate() + way * (long * (0.45 + 0.11 * k as f32));
                at.z < terrain.surface(q) && terrain.site_at(q).is_some_and(|i| sites.standing(i) && want.is_none_or(|w| w == i))
            })
        })
    }
}
impl Arm for Blade {
    fn name(&self) -> &'static str {
        "Long blade"
    }
    fn note(&self) -> &'static str {
        "A blade that swings around you, for what is close and as high as you"
    }
    fn steps(&self) -> [(&'static str, &'static str); 3] {
        [("Longer arm", "It reaches farther and hits harder"), ("Faster swing", "Less time between two swings"), ("Wider swing", "It goes farther around, at last in a full circle")]
    }
    fn feed(&self) -> Feed {
        Feed::Nothing
    }
    fn fire(&self, g: &mut Gunner) -> Spent {
        let [long, fast, wide] = g.level;
        let aim = g.aim.map_or(Vec2::ZERO, |a| {
            let right = g.mid.cross(Vec3::Z).normalize_or(Vec3::X);
            Vec2::new(a.dot(right), a.z.arctan2(a.truncate().length()).to_degrees())
        });
        // It swings back from where it is.
        let way = if g.barrel % 2 == 0 { 1.0 } else { -1.0 };
        g.swing = Some(Swing { age: 0.0, way, tilt: aim.y.clamp(-g.cone, g.cone), half: t::SWING_HALF[wide], long: t::SWING_LONG[long], harm: t::SWING_HARM[long], done: Vec::new() });
        // The blade goes one way, and the plane a little the other.
        let right = g.mid.cross(Vec3::Z).normalize_or(Vec3::X);
        Spent { cool: t::SWING_GAP[fast], kick: -right * way * t::SWING_KICK / g.weight, ..default() }
    }
    fn harm(&self) -> f32 {
        t::SWING_HARM[0]
    }
    fn arc(&self, up: &Upgrades) -> Option<(f32, f32)> {
        let [long, _, wide] = up.of(Kind::Scythe);
        Some((t::SWING_HALF[wide], t::SWING_LONG[long]))
    }
    fn cone(&self, _: &Upgrades) -> f32 {
        t::SCYTHE.aim.0
    }
    fn reach(&self, _: &Upgrades) -> (f32, f32) {
        (-14.0, 100.0)
    }
    fn stand(&self, _: f32) -> f32 {
        4.0
    }
    fn power(&self, up: &Upgrades) -> f32 {
        let [long, fast, _] = up.of(Kind::Scythe);
        t::SWING_HARM[long] / t::SWING_GAP[fast]
    }
    fn siege(&self, l: &Look, i: usize) -> Option<Vec2> {
        let g = l.grip.filter(|g| g.site == i)?;
        g.sides.iter().any(Option::is_some).then(|| self.post(l, &super::super::wing::target_site(&l.terrain.sites[i])))
    }
    fn grip(&self, terrain: &Terrain, sites: &Sites, up: &Upgrades, i: usize) -> Option<[Option<(f32, f32, f32)>; 2]> {
        let s = &terrain.sites[i];
        let long = t::SWING_LONG[up.of(Kind::Scythe)[0]];
        Some([-1.0, 1.0].map(|side| {
            // The higher it is, the less is left of the walls; the lower and closer, the less room for the
            // wings. So: from where there is most room between the two.
            let x = |away: f32| s.pos.x + side * away;
            let cuts = |a: f32, z: f32| [-4.0, 0.0, 4.0].iter().all(|dy| Self::scrapes(terrain, sites, up, Vec3::new(x(a), s.pos.y + dy, z), long, Some(i)));
            let mut best: Option<(f32, f32, f32)> = None;
            for a in (0..24).map(|k| s.r * 0.5 + 5.0 + k as f32).filter(|&a| x(a).abs() < t::EDGE - 2.0) {
                let low = terrain.top(x(a), s.pos.y) + super::super::think::ROOM + 1.5;
                let mut z = s.base + s.tall;
                while z > low && z - low > best.map_or(0.0, |b| b.2) && !cuts(a, z) {
                    z -= 1.0;
                }
                if z - low > best.map_or(1.0, |b| b.2) {
                    best = Some((a, (z + low) * 0.5, z - low));
                }
            }
            best
        }))
    }
    fn bears(&self, l: &Look, q: Vec3, x: &Target) -> f32 {
        let [long, _, wide] = l.up.of(Kind::Scythe);
        let d = x.at - q;
        if let Some((_, g)) = Self::known(l, x) {
            let Some((away, mid, room)) = g[(d.x < 0.0) as usize] else { return 0.0 };
            let off = (d.x.abs() - away - 0.5).max(0.0) + (d.y.abs() - 4.0).max(0.0) + ((q.z - mid).abs() - room * 0.4).max(0.0);
            return (1.0 - off / 5.0).max(0.0);
        }
        let far = (d.truncate().length() - x.r * 0.7 - t::SWING_LONG[long] * 0.85).max(0.0);
        let back = if d.x.arctan2(d.y).to_degrees().abs() > t::SWING_HALF[wide] { 5.0 } else { 0.0 };
        let up = if x.building { (q.z + 1.0 - x.top - 3.0).max(0.0) + (x.low - q.z).max(0.0) } else { (d.z.abs() - x.r * 0.7 - t::SWING_THICK).max(0.0) };
        (1.0 - (far + up + back) / 9.0).max(0.0)
    }
    fn post(&self, l: &Look, x: &Target) -> Vec2 {
        if let Some((_, g)) = Self::known(l, x) {
            let s = l.side_of(x, x.r + 12.0);
            let s = if g[(s > 0.0) as usize].is_some() { s } else { -s };
            if let Some((away, mid, _)) = g[(s > 0.0) as usize] {
                return Vec2::new(x.at.x + s * away, mid);
            }
        }
        // In from the side, as high as it is. While the arm comes back: away again.
        let long = t::SWING_LONG[l.up.of(Kind::Scythe)[0]];
        let close = x.r + if l.p.cool > 0.35 && !x.building { long + 6.0 } else { (long * 0.55).max(t::PLANE_SIZE + 5.0) };
        let s = l.side_of(x, close);
        let side = x.at.x + s * close;
        let z = if x.building {
            // As high as its walls stand where the blade meets them.
            let mut z = x.top;
            while z > x.low + 6.0 && !Self::scrapes(l.terrain, l.sites, l.up, Vec3::new(side, x.at.y, z + 1.0), long, None) {
                z -= 1.5;
            }
            z
        } else {
            x.at.z
        };
        Vec2::new(side, z)
    }
    fn pick(&self, l: &Look) -> Option<Vec3> {
        let [long, _, wide] = l.up.of(Kind::Scythe);
        let s = Swing { way: 1.0, tilt: 0.0, half: t::SWING_HALF[wide], long: t::SWING_LONG[long], ..default() };
        // Half way through the swing, where will they be?
        let soon = t::SWING_TIME * 0.5;
        for f in l.foes {
            let d = f.at + f.vel * soon - l.at - l.vel() * soon;
            let up = d.z.arctan2(d.truncate().length()).to_degrees().clamp(-self.cone(l.up), self.cone(l.up));
            // A little inside its reach, to be sure.
            let s = Swing { tilt: up, long: s.long - 2.0, ..s.clone() };
            if s.meets(d, f.size * 0.6, Vec3::Y, -s.half, s.half) {
                return Some(Vec3::new(0.0, up.to_radians().cosine(), up.to_radians().sine()));
            }
        }
        for (i, site) in l.terrain.sites.iter().enumerate().filter(|(i, _)| l.site(*i)) {
            let d = site.pos - l.at.truncate();
            let far = d.length() - site.r * 0.8;
            if far < s.long * 1.1 && d.x.arctan2(d.y).to_degrees().abs() < s.half && Self::scrapes(l.terrain, l.sites, l.up, l.at + l.vel() * soon, s.long, Some(i)) {
                return Some(Vec3::Y);
            }
        }
        None
    }
    fn covers(&self, from: Vec3, at: Vec3, size: f32, _: f32, level: [usize; 3]) -> f32 {
        let d = at - from;
        let far = d.truncate().length();
        let long = t::SWING_LONG[level[0]] + size;
        if d.x.arctan2(d.y).to_degrees().abs() > t::SWING_HALF[level[2]] + 10.0 { 0.0 } else { (1.0 - (far - long) / 8.0).clamp(0.0, 1.0) * (1.0 - (d.z.abs() - size - 4.0) / 6.0).clamp(0.0, 1.0) }
    }
    fn haunt(&self, ready: bool, _: &t::FoeStats) -> Option<Vec3> {
        Some(if ready { Vec3::new(19.0, 5.0, 0.0) } else { Vec3::new(42.0, 66.0, 3.0) })
    }
}
