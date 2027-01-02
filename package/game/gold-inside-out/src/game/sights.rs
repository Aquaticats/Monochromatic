//! Where a plane's guns point.
//! Every kind of plane can turn its guns only so far from the middle:
//! that far reaches its cone,
//! for you and for the computer alike.
/// Import the pieces of the arms module that a gun needs to aim.
/// What:
///     `Aimed` is one thing a gun may shoot at,
///     `Meets` says what a shot met first on its way,
///     and `first_hit` walks a shot's way to find that.
/// Why:
///     `Gun::point` looks at the list of things to aim at,
///     and `Gun::at_site` asks `first_hit` whether a shot would reach a building.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Aimed, Meets, firstHit } from './arms';
/// ```
use super::arms::{Aimed, Meets, first_hit};
/// Import the state of the valley's buildings.
/// What:
///     `Sites` holds one `Live` value per building,
///     which says whether it still stands and what is left of its hull.
/// Why:
///     `Gun::at_site` checks that the building it aims at is still standing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sites } from './sites';
/// ```
use super::sites::Sites;
/// Import everything the game's rules share.
/// What:
///     This brings the shared types of the game module into scope,
///     such as `Vec2`,
///     `Vec3` and `default`.
/// Why:
///     Aiming is arithmetic on angles,
/// which are a `Vec2`,
/// and directions,
/// which are a `Vec3`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from './mod';
/// ```
use super::*;
/// Import the angle functions that come out the same on every computer.
/// What:
///     `Same` is a trait that adds `.sine()`,
///     `.cosine()`,
///     `.tangent()`,
///     `.arctan()` and `.arctan2()` to `f32`,
///     built into the program so two computers agree on the last digit.
/// Why:
///     Every angle the guns point at is worked out with these functions,
///     so the rules come out the same on every machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { same } from '../maths';
/// ```
use crate::maths::Same;
/// Import every number of the game under its short name.
/// What:
///     `t` is the tuning module,
///     which holds the aim help and the other numbers worth changing in one place.
/// Why:
///     How much a shot bends towards an enemy is one of those numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;

/// The direction for angles in degrees:
/// to the right,
/// and up.
/// Zero is straight ahead.
/// What:
///     `fn way_of` turns a pair of angles in degrees into a unit vector,
///     where `x` is the angle to the right and `y` the angle up.
/// Why:
///     Keys and the computer steer the guns in degrees,
///     while the world works with directions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wayOf(a: Vec2): Vec3 {
///   const side = rad(a.x), up = rad(a.y);
///   return new Vec3(Math.sin(side) * Math.cos(up), Math.cos(side) * Math.cos(up), Math.sin(up));
/// }
/// ```
pub fn way_of(a: Vec2) -> Vec3 {
    let (side, up) = (a.x.to_radians(), a.y.to_radians());
    return Vec3::new(side.sine() * up.cosine(), side.cosine() * up.cosine(), up.sine())
}
/// The angles for a direction,
/// in tenths of a degree:
/// that is how a stick or a mouse is written down.
/// What:
///     `fn angles_of` turns a direction back into a pair of angles,
///     rounded to a tenth of a degree.
/// Why:
///     The same angles are written to the recording of a game and read back,
///     and rounding keeps two computers on the same numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anglesOf(way: Vec3): Vec2 {
///   const flat = Math.hypot(way.x, way.y);
///   const a = new Vec2(Math.atan2(way.x, way.y), Math.atan2(way.z, flat));
///   return a.scale(1800 / Math.PI).round().scale(1 / 10);
/// }
/// ```
pub fn angles_of(way: Vec3) -> Vec2 {
    let flat = way.truncate().length();
    let a = Vec2::new(way.x.arctan2(way.y), way.z.arctan2(flat));
    return (a * (1800.0 / std::f32::consts::PI)).round() / 10.0
}
/// Angle between two directions,
/// in degrees.
/// What:
///     `fn between` returns the angle between two directions,
///     in degrees,
///     from 0 to 180.
/// Why:
///     Every aiming check asks whether a target is inside a cone,
///     which is a question about this angle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function between(a: Vec3, b: Vec3): number {
///   return Math.atan2(cross(a, b).length(), dot(a, b)) * 180 / Math.PI;
/// }
/// ```
pub fn between(a: Vec3, b: Vec3) -> f32 {
    return a.cross(b).length().arctan2(a.dot(b)).to_degrees()
}
/// The direction inside the cone that is nearest to the one asked for.
/// What:
///     `fn limit` returns `way` when it is inside the cone of half-angle `half` around `mid`,
///     and otherwise the direction on the edge of the cone nearest to `way`.
/// Why:
///     A plane can turn its guns only so far,
///     so a pilot's aim past the edge stops at the edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function limit(way: Vec3, mid: Vec3, half: number): Vec3 {
///   if (between(way, mid) <= half) return way;
///   const side = normalizeOr(sub(way, scale(mid, dot(way, mid))), mid.anyOrthonormalVector());
///   const a = rad(half);
///   return add(scale(mid, Math.cos(a)), scale(side, Math.sin(a)));
/// }
/// ```
pub fn limit(way: Vec3, mid: Vec3, half: f32) -> Vec3 {
    if between(way, mid) <= half {
        return way;
    }
    let side = (way - mid * way.dot(mid)).normalize_or(mid.any_orthonormal_vector());
    let a = half.to_radians();
    return mid * a.cosine() + side * a.sine()
}

/// Everything about a gun that matters for where its shots go.
/// What:
///     `struct Gun` is a record of the facts a shot's way depends on:
///     where the gun is,
///     how the plane carrying it moves,
///     how fast its shots fly,
///     how much gravity and air slow or bend them,
///     how far they reach,
///     and the cone they can be pointed in.
/// Why:
///     Every weapon that fires a shot builds one of these,
///     and the aiming,
///     the leading and the sight line all work from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Gun = {
///   at: Vec3;
///   own: Vec3;
///   speed: number;
///   drop: number;
///   drag: number;
///   range: number;
///   mid: Vec3;
///   half: number;
/// };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Gun {
    /// Where the gun stands in the world,
    /// in units.
    pub at: Vec3,
    /// Movement of the plane,
    /// which the shot keeps.
    pub own: Vec3,
    /// Speed of the shot leaving the gun,
    /// in units per second.
    pub speed: f32,
    /// How fast gravity pulls the shot down,
    /// in units per second per second,
    /// and zero for shots that fly flat.
    pub drop: f32,
    /// The share of its speed that a shot loses to the air in a second.
    /// `range` is then for a shot
    /// that loses none.
    pub drag: f32,
    /// How far the shot flies before it is gone,
    /// in units.
    pub range: f32,
    /// Middle of the cone,
    /// and half its angle in degrees.
    pub mid: Vec3,
    /// Half the cone's angle from its middle in degrees.
    pub half: f32,
}
/// The aiming arithmetic of a gun.
/// What:
///     The `impl Gun` block holds what a gun does with the facts it carries:
///     leading a moving target,
///     checking whether a way is inside its cone,
///     pointing with the pilot's help,
///     and checking a building.
/// Why:
///     Every weapon points its shots through this one type,
///     so all of them lead and bend their shots the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Gun {
///   lead(at: Vec3, vel: Vec3): [Vec3, number];
///   reaches(way: Vec3): boolean;
///   point(want: Vec3 | undefined, foes: Aimed[]): Vec3;
///   atSite(terrain: Terrain, sites: Sites, i: number): [Vec3, number] | undefined;
/// }
/// ```
impl Gun {
    /// Which way to point it so that the shot meets something that moves like that,
    /// and after how long.
    /// What:
    ///     `fn lead` works out where a target that moves with `vel` will be after the shot arrives,
    ///     and returns the direction to fire in and the time of flight.
    /// Why:
    ///     A shot takes time to cross the distance,
    ///     so aiming straight at where the target is now would miss a moving one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lead(at: Vec3, vel: Vec3): [Vec3, number] {
    ///   if (this.drag > 0) return this.leadSlowed(at, vel);
    ///   const d = sub(at, this.at), v = sub(vel, this.own);
    ///   let time = length(d) / this.speed;
    ///   let to = d;
    ///   for (let i = 0; i < 4; i++) {
    ///     to = add(add(d, scale(v, time)), scale(Vec3.Z, 0.5 * this.drop * time * time));
    ///     time = length(to) / this.speed;
    ///   }
    ///   return [normalizeOr(to, this.mid), time];
    /// }
    /// ```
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
        return (to.normalize_or(self.mid), time)
    }
    /// The same for shots that air slows,
    /// step by step as they fly.
    /// The time is endless when they never get there.
    /// What:
    ///     `fn lead_slowed` walks the shot forward one game step at a time,
    ///     lessening its speed by the drag each step,
    ///     until it reaches the moving target or runs out of range.
    /// Why:
    ///     A shot that loses speed to the air does not fly a straight line of constant speed,
    ///     so the four-step estimate of `lead` is not enough.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// leadSlowed(at: Vec3, vel: Vec3): [Vec3, number] {
    ///   const STEP = 1 / 60;
    ///   const d = sub(at, this.at);
    ///   let left = 1, far = 0;
    ///   for (let k = 1; k <= Math.trunc(this.range / this.speed / STEP); k++) {
    ///     left *= 1 - this.drag * STEP;
    ///     far += left * STEP;
    ///     const time = k * STEP;
    ///     const to = sub(add(d, scale(vel, time)), scale(this.own, far));
    ///     if (length2(to) <= this.speed * this.speed * far * far) return [normalizeOr(to, this.mid), time];
    ///   }
    ///   return [normalizeOr(d, this.mid), Infinity];
    /// }
    /// ```
    fn lead_slowed(&self, at: Vec3, vel: Vec3) -> (Vec3, f32) {
        /// How long one step of the game is,
        /// in seconds,
        /// which is the step the slowed shot is walked in.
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
        return (d.normalize_or(self.mid), f32::INFINITY)
    }
    /// Is this way inside the gun's cone?
    /// What:
    ///     `fn reaches` returns true when the angle between `way` and the cone's middle is no more than its half-angle.
    /// Why:
    ///     A plane can turn its guns only so far,
    ///     so a way outside the cone is not one the gun can shoot along.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reaches(way: Vec3): boolean {
    ///   return between(way, this.mid) <= this.half;
    /// }
    /// ```
    pub fn reaches(&self, way: Vec3) -> bool {
        return between(way, self.mid) <= self.half
    }
    /// Which way a shot leaves when the pilot points there.
    /// It bends a little towards an enemy close to that line.
    /// Without a mouse or a stick for the guns they look straight ahead,
    /// and help a little more,
    /// above all up and down.
    /// What:
    ///     `fn point` takes the direction the pilot asked for,
    ///     limits it to the cone,
    ///     and then bends it towards the nearest enemy whose lead way lies within the cone and inside the aim help.
    /// Why:
    ///     Aiming with a mouse or a stick is coarse,
    ///     so a shot bends a little towards an enemy the pilot is clearly aiming at.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// point(want: Vec3 | undefined, foes: Aimed[]): Vec3
    /// ```
    pub fn point(&self, want: Option<Vec3>, foes: &[Aimed]) -> Vec3 {
        let line = want.map_or(self.mid, |w| return limit(w, self.mid, self.half));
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
            if off <= 1.0 && best.is_none_or(|b| return score < b.0) {
                best = Some((score, way));
            }
        }
        return best.map_or(line, |b| return b.1)
    }
    /// How to point it from here to hit a building's walls,
    /// and after how long it arrives.
    /// What:
    ///     `fn at_site` tries a few heights on the front of building `i`,
    ///     takes the first one the gun can reach and whose shot meets the building first,
    ///     and returns the way to fire in and the time of flight.
    /// Why:
    ///     A building is a box,
    ///     so a shot that would pass over the middle can still meet its front wall.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// atSite(terrain: Terrain, sites: Sites, i: number): [Vec3, number] | undefined
    /// ```
    pub fn at_site(&self, terrain: &Terrain, sites: &Sites, i: usize) -> Option<(Vec3, f32)> {
        let s = &terrain.sites[i];
        return [0.70, 0.45, 0.88, 0.25].into_iter().find_map(|share| {
            let to = Vec3::new(self.at.x.clamp(s.pos.x - s.r * 0.35, s.pos.x + s.r * 0.35), s.pos.y - s.r * 0.2, s.base + s.tall * share);
            let (way, time) = self.lead(to, Vec3::ZERO);
            // A slowed shot may meet the near side though it would never reach the middle.
            let far = time * self.speed < self.range || self.drag > 0.0;
            return (self.reaches(way) && far && first_hit(terrain, sites, self.at, way * self.speed + self.own, self.drop, self.drag, self.range) == Meets::Site(i)).then_some((way, time.min(self.range / self.speed)))
        })
    }
}
