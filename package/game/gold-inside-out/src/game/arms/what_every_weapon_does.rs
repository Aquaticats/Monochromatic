//! The one description every kind of weapon fills in.
//!
//! What:
//!     `what_every_weapon_does.rs` holds the trait `Arm` that every weapon implements,
//!     the enum `Feed` of what a shot uses up,
//!     and the record `Stance` of how a plane flies when a weapon's reach is worked out.
//! Why:
//!     The game keeps one value of each kind of weapon behind `Arm`,
//!     so a plane fires its own kind without knowing which weapon that is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! enum Feed { Shots, Fuel, Bombs, Nothing }
//! type Stance = { terrain: Terrain; at: Vec3; vel: Vec3; nose: Vec3; to?: Vec3 };
//! interface Arm {
//!   name(): string; note(): string; steps(): [string, string][]; feed(): Feed;
//!   fire(g: Gunner): Spent; harm(): number; cone(up: Upgrades): number;
//!   reach(up: Upgrades): [number, number]; power(up: Upgrades): number;
//!   post(l: Look, x: Target): Vec2; pick(l: Look): Vec3 | undefined;
//!   covers(from: Vec3, at: Vec3, size: number, cone: number, level: number[]): number;
//! }
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/arms.rs` holds:
///     `Look`,
///     `Target` and `Gunner` for what the methods of `Arm` read,
///     `FoeKind` for the `fits` question,
///     and the tuning numbers under `t` for the default reach of a shot.
/// Why:
///     Every default method of `Arm` is written in terms of those types,
///     and `siege` takes the post of a building from `crate::game::wing`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './index';
/// ```
use super::*;

/// What a weapon uses up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Feed {
    /// Its own shots,
    /// bought at the pads.
    Shots,
    /// The fuel in the tank.
    Fuel,
    /// The bombs on the rack.
    Bombs,
    /// Nothing at all.
    Nothing,
}

/// How a plane flies,
/// for finding out where its weapon can point.
pub struct Stance<'a> {
    /// The ground,
    /// for judging where a shot would arrive.
    pub terrain: &'a Terrain,
    /// Where the plane is.
    pub at: Vec3,
    /// How fast the plane moves and which way.
    pub vel: Vec3,
    /// Which way is straight ahead,
    /// and where the pilot points.
    pub nose: Vec3,
    /// Where the pilot points,
    /// if anywhere.
    pub to: Option<Vec3>,
}

/// A weapon.
pub trait Arm: Sync {
    /// Its name on the screen.
    fn name(&self) -> &'static str;
    /// What it does,
    /// in a few words for the shop.
    fn note(&self) -> &'static str;
    /// Its three upgrades:
    /// a name,
    /// and what it changes.
    fn steps(&self) -> [(&'static str, &'static str); 3];
    /// The order in which the computer buys them.
    fn order(&self) -> [u8; 3] {
        return [0, 1, 2]
    }
    /// What a shot uses up:
    /// shots bought at the pads unless the weapon says otherwise.
    fn feed(&self) -> Feed {
        return Feed::Shots
    }
    /// The share of their speed that its shots lose to the air in a second.
    fn drag(&self) -> f32 {
        return 0.0
    }
    /// Fire once.
    /// Asked only when the weapon is ready and has something left to use up.
    fn fire(&self, g: &mut Gunner) -> Spent;
    /// Where its shots start,
    /// for judging what it can hit.
    fn muzzle(&self, _: Quat, at: Vec3) -> Vec3 {
        return at
    }
    /// Harm of one shot of a new weapon.
    fn harm(&self) -> f32;
    /// The middle of what it can reach:
    /// straight ahead for most.
    fn mid(&self, s: &Stance) -> Vec3 {
        return s.nose
    }
    /// It has such a middle on both sides.
    fn both(&self) -> bool {
        return false
    }
    /// For a blade:
    /// how far to each side it swings,
    /// in degrees,
    /// and how long it is.
    fn arc(&self, _: &Upgrades) -> Option<(f32, f32)> {
        return None
    }
    /// Can it hurt this at all?
    fn fits(&self, _: FoeKind) -> bool {
        return true
    }
    /// How far in front of something that stands still it is best used,
    /// when it reaches this far.
    fn stand(&self, reach: f32) -> f32 {
        return (reach * 0.62).min(45.0)
    }
    /// Where an enemy who has it wants to be while it is loaded,
    /// and while it loads:
    /// to the side of
    /// your plane,
    /// ahead of it,
    /// and above it.
    /// Without an answer it stays in front.
    fn haunt(&self, _ready: bool, _: &t::FoeStats) -> Option<Vec3> {
        return None
    }
    /// How far from its middle it can point,
    /// in degrees.
    fn cone(&self, up: &Upgrades) -> f32;
    /// Speed,
    /// drop and range of its shots,
    /// to show where they arrive.
    fn sight(&self, _: &Upgrades) -> Option<(f32, f32, f32)> {
        return None
    }
    /// Nearest and farthest that a target may be in front.
    fn reach(&self, up: &Upgrades) -> (f32, f32);
    /// Harm in a second to something in its sights.
    fn power(&self, up: &Upgrades) -> f32;
    /// How well a target is in its sights from some place,
    /// from 0 to 1.
    /// For planning ahead:
    /// quick,
    /// and
    /// blind to what is in the way.
    fn bears(&self, l: &Look, q: Vec3, x: &Target) -> f32 {
        let (near, far) = self.reach(l.up);
        let d = x.at.y - q.y;
        if d < near + x.r * 0.5 || d > far + x.r * 0.6 {
            return 0.0;
        }
        let give = d * (self.cone(l.up) * 0.8).to_radians().tangent();
        let across = ((x.at.x - q.x).abs() - x.r * 0.5 - give).max(0.0);
        let up = (q.z - x.top - give).max(0.0) + (x.low - give - q.z).max(0.0);
        return (1.0 - (across + up) / 9.0).max(0.0)
    }
    /// Where the plane should be,
    /// across and up,
    /// to have a target in its sights.
    fn post(&self, l: &Look, x: &Target) -> Vec2;
    /// Where to be to bring a building down from here on,
    /// if the weapon can do that at all.
    fn siege(&self, l: &Look, i: usize) -> Option<Vec2> {
        let (speed, drop, range) = self.sight(l.up)?;
        let cone = self.cone(l.up);
        let good = |p: Vec2| return Gun { at: Vec3::new(p.x, l.at.y, p.y), drag: self.drag(), ..l.gun(speed, drop, range, cone) }.at_site(l.terrain, l.sites, i).is_some();
        let here = Vec2::new(l.at.x, l.at.z);
        let post = self.post(l, &super::wing::target_site(&l.terrain.sites[i]));
        if let Some(p) = [here, post].into_iter().find(|&p| return good(p)) {
            return Some(p);
        }
        // Right in front of it, as high as its walls allow.
        let s = &l.terrain.sites[i];
        let x = l.at.x.clamp(s.pos.x - s.r * 0.5, s.pos.x + s.r * 0.5);
        let mut z = s.base + s.tall + 6.0;
        while z > s.base + 3.0 {
            if good(Vec2::new(x, z)) {
                return Some(Vec2::new(x, z));
            }
            z -= 3.0;
        }
        return None
    }
    /// For a weapon that has to touch a building:
    /// where it can,
    /// on both sides.
    fn grip(&self, _: &Terrain, _: &Sites, _: &Upgrades, _: usize) -> Option<[Option<(f32, f32, f32)>; 2]> {
        return None
    }
    /// Where to point it now to hit something worth it,
    /// if there is anything.
    fn pick(&self, l: &Look) -> Option<Vec3>;
    /// How much a spot lies in the way of the weapon,
    /// from 0 to 1.
    /// Enemies keep away from there.
    /// `level` says how far its three upgrades are.
    fn covers(&self, from: Vec3, at: Vec3, size: f32, cone: f32, level: [usize; 3]) -> f32;
}
