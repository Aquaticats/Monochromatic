//! Where a plane's guns point.
//! Every kind of plane can turn its guns only so far from the middle:
//! that far reaches its cone,
//! for you and for the computer alike.
use super::arms::{Aimed, Meets, first_hit};
use super::sites::Sites;
use super::*;
use crate::maths::Same;
use crate::tuning as t;

/// The direction for angles in degrees:
/// to the right,
/// and up.
/// Zero is straight ahead.
pub fn way_of(a: Vec2) -> Vec3 {
    let (side, up) = (a.x.to_radians(), a.y.to_radians());
    Vec3::new(side.sine() * up.cosine(), side.cosine() * up.cosine(), up.sine())
}
/// The angles for a direction,
/// in tenths of a degree:
/// that is how a stick or a mouse is written down.
pub fn angles_of(way: Vec3) -> Vec2 {
    let flat = way.truncate().length();
    let a = Vec2::new(way.x.arctan2(way.y), way.z.arctan2(flat));
    (a * (1800.0 / std::f32::consts::PI)).round() / 10.0
}
/// Angle between two directions,
/// in degrees.
pub fn between(a: Vec3, b: Vec3) -> f32 {
    a.cross(b).length().arctan2(a.dot(b)).to_degrees()
}
/// The direction inside the cone that is nearest to the one asked for.
pub fn limit(way: Vec3, mid: Vec3, half: f32) -> Vec3 {
    if between(way, mid) <= half {
        return way;
    }
    let side = (way - mid * way.dot(mid)).normalize_or(mid.any_orthonormal_vector());
    let a = half.to_radians();
    mid * a.cosine() + side * a.sine()
}

/// Everything about a gun that matters for where its shots go.
#[derive(Clone, Copy, Debug)]
pub struct Gun {
    pub at: Vec3,
    /// Movement of the plane,
    /// which the shot keeps.
    pub own: Vec3,
    pub speed: f32,
    pub drop: f32,
    /// The share of its speed that a shot loses to the air in a second.
    /// `range` is then for a shot
    /// that loses none.
    pub drag: f32,
    pub range: f32,
    /// Middle of the cone,
    /// and half its angle in degrees.
    pub mid: Vec3,
    pub half: f32,
}
impl Gun {
    /// Which way to point it so that the shot meets something that moves like that,
    /// and after how long.
    pub fn lead(&self, at: Vec3, vel: Vec3) -> (Vec3, f32) {
        if self.drag > 0.0 {
            return self.lead_slowed(at, vel);
        }
        let (d, v) = (at - self.at, vel - self.own);
        let mut time = d.length() / self.speed;
        let mut to = d;
        for _ in 0..4 {
            to = d + v * time + Vec3::Z * 0.5 * self.drop * time * time;
            time = to.length() / self.speed;
        }
        (to.normalize_or(self.mid), time)
    }
    /// The same for shots that air slows,
    /// step by step as they fly.
    /// The time is endless when they
    /// never get there.
    fn lead_slowed(&self, at: Vec3, vel: Vec3) -> (Vec3, f32) {
        const STEP: f32 = 1.0 / 60.0;
        let d = at - self.at;
        let (mut left, mut far) = (1.0, 0.0);
        for k in 1..=(self.range / self.speed / STEP) as i32 {
            left *= 1.0 - self.drag * STEP;
            far += left * STEP;
            let time = k as f32 * STEP;
            let to = d + vel * time - self.own * far;
            if to.length_squared() <= self.speed * self.speed * far * far {
                return (to.normalize_or(self.mid), time);
            }
        }
        (d.normalize_or(self.mid), f32::INFINITY)
    }
    pub fn reaches(&self, way: Vec3) -> bool {
        between(way, self.mid) <= self.half
    }
    /// Which way a shot leaves when the pilot points there.
    /// It bends a little towards an enemy
    /// close to that line.
    /// Without a mouse or a stick for the guns they look straight ahead,
    /// and
    /// help a little more,
    /// above all up and down.
    pub fn point(&self, want: Option<Vec3>, foes: &[Aimed]) -> Vec3 {
        let line = want.map_or(self.mid, |w| limit(w, self.mid, self.half));
        let mut best: Option<(f32, Vec3)> = None;
        for f in foes {
            let d = f.at - self.at;
            let far = d.length();
            let (way, time) = self.lead(f.at, f.vel);
            if far < 6.0 || time * self.speed > self.range || !self.reaches(way) {
                continue;
            }
            // Close targets fill more of the view, so allow for their size.
            let give = (f.size * 0.6 / far).arctan().to_degrees();
            let off = if want.is_some() {
                between(way, line).min(between(d / far, line)) / (t::AIM_HELP + give)
            } else {
                let a = angles_of(way);
                (a.x.abs() / (t::AIM_SIDE + give)).max(a.y.abs() / (t::AIM_UP + give))
            };
            let score = off + far * 0.002;
            if off <= 1.0 && best.is_none_or(|b| score < b.0) {
                best = Some((score, way));
            }
        }
        best.map_or(line, |b| b.1)
    }
    /// How to point it from here to hit a building's walls,
    /// and after how long it arrives.
    pub fn at_site(&self, terrain: &Terrain, sites: &Sites, i: usize) -> Option<(Vec3, f32)> {
        let s = &terrain.sites[i];
        [0.70, 0.45, 0.88, 0.25].into_iter().find_map(|share| {
            let to = Vec3::new(self.at.x.clamp(s.pos.x - s.r * 0.35, s.pos.x + s.r * 0.35), s.pos.y - s.r * 0.2, s.base + s.tall * share);
            let (way, time) = self.lead(to, Vec3::ZERO);
            // A slowed shot may meet the near side though it would never reach the middle.
            let far = time * self.speed < self.range || self.drag > 0.0;
            (self.reaches(way) && far && first_hit(terrain, sites, self.at, way * self.speed + self.own, self.drop, self.drag, self.range) == Meets::Site(i)).then_some((way, time.min(self.range / self.speed)))
        })
    }
}
