//! What a plane that flies itself knows when it thinks about its weapon.
//!
//! What:
//!     `what_a_self_flying_plane_knows.rs` holds the record `Look` of everything a weapon reads
//!     when the computer picks a shot,
//!     the record `Grip` of where a weapon can touch a building on either side,
//!     and the questions `Look` answers about the ground and the targets.
//! Why:
//!     Every weapon's planning asks the same questions of the plane,
//!     the buildings and the shots already on their way,
//!     so they are answered once here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Look = { p: Plane; at: Vec3; up: Upgrades; terrain: Terrain; sites: Sites; foes: Seen[]; /* ... */ };
//! type Grip = { site: number; kind: Kind; level: [number, number, number]; sides: [Side | undefined, Side | undefined] };
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/arms.rs` holds:
///     `Plane` and `Upgrades` for the plane that thinks and its gear,
///     `Terrain` and `Sites` for the ground and the buildings,
///     and `Seen` for the enemy machines in sight.
/// Why:
///     `Look` holds one of each of those,
///     and `Look::wants` weighs a building with `worth_site` of the part beside this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as arms from './index';
/// ```
use super::*;

/// What a plane that flies itself knows when it thinks about its weapon.
pub struct Look<'a> {
    /// The plane that thinks about its weapon,
    /// with its kind and movement.
    pub p: &'a Plane,
    /// Where the plane is now.
    pub at: Vec3,
    /// How far each of the weapon's three upgrades is.
    pub up: &'a Upgrades,
    /// The ground,
    /// for range and cover.
    pub terrain: &'a Terrain,
    /// The live state of every building site.
    pub sites: &'a Sites,
    /// The enemy machines the plane can see.
    pub foes: &'a [Seen],
    /// This plane's shots that are on their way already:
    /// place,
    /// movement and harm.
    pub flying: Vec<(Vec3, Vec3, f32)>,
    /// Bombs of both planes:
    /// where they will land,
    /// and their harm.
    /// And missiles:
    /// after what,
    /// and theirs.
    pub falling: Vec<(Vec3, f32)>,
    /// Missiles on their way,
    /// with the number of what each follows and its harm.
    pub chased: Vec<(u32, f32)>,
    /// Keep the last shots for machines that are close.
    pub thrifty: bool,
    /// There is more fuel on board than the way to a pad takes.
    pub spare: bool,
    /// The building that is to fall next.
    pub prime: Option<usize>,
    /// Where a weapon that has to touch a building gets at the walls of that one.
    pub grip: Option<Grip>,
    /// The other plane,
    /// which wants a side of its own.
    pub mate: Option<Vec3>,
}
/// How a building can be reached from its left and from its right:
/// how far from its middle the plane
/// has to be,
/// how high,
/// and how much room there is around that height.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Grip {
    /// The building's index in the terrain's site list.
    pub site: usize,
    /// What kind of building it is,
    /// which sets how tall its walls are.
    pub kind: Kind,
    /// How far each of the weapon's three upgrades is,
    /// from 0.
    pub level: [usize; 3],
    /// For the left and the right side:
    /// how far out from the building's middle the plane has to be,
    /// how high,
    /// and the room around that height.
    pub sides: [Option<(f32, f32, f32)>; 2],
}
/// What:
///     `impl Look<'_>` holds the questions a weapon asks the plane and the ground while it plans:
///     which side of a target it is on,
///     how much harm is already on its way to a spot,
///     a gun of this weapon's reach,
///     and how much a building is worth.
/// Why:
///     Every weapon's planning starts from those same questions,
///     so they are answered once here and not in each weapon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Look {
///   side_of(x: Target, away: number): number;
///   vel(): Vec3;
///   coming(at: Vec3, vel: Vec3, size: number): number;
///   gun(speed: number, drop: number, range: number, cone: number): Gun;
///   wants(i: number): number;
///   site(i: number): boolean;
/// }
/// ```
impl Look<'_> {
    /// Left (-1) or right (1) of a target:
    /// the side it is on already,
    /// unless the other plane is
    /// there or the valley ends.
    pub(super) fn side_of(&self, x: &Target, away: f32) -> f32 {
        let room = |s: f32| return (x.at.x + s * away).abs() <= t::EDGE - 4.0;
        let taken = |s: f32| return self.mate.is_some_and(|m| return (m.y - x.at.y).abs() < x.r + 30.0 && (m.x - x.at.x) * s > 0.0);
        let s = if self.at.x < x.at.x { -1.0 } else { 1.0 };
        if !room(s) && room(-s) || room(-s) && taken(s) && !taken(-s) { return -s } else { return s }
    }
    /// How the plane moves and which way.
    pub fn vel(&self) -> Vec3 {
        return self.p.air.vel
    }
    /// Harm that will arrive at something of this size without another shot.
    pub(super) fn coming(&self, at: Vec3, vel: Vec3, size: f32) -> f32 {
        let close = |s: &&(Vec3, Vec3, f32)| {
            let (d, v) = (at - s.0, vel - s.1);
            let time = (-d.dot(v) / v.length_squared().max(1e-3)).max(0.0);
            return time > 0.0 && (d + v * time).length() < size + 1.5
        };
        return self.flying.iter().filter(close).map(|s| return s.2).sum()
    }
    /// A gun straight ahead with this speed,
    /// drop,
    /// range and cone,
    /// and no drag.
    pub(super) fn gun(&self, speed: f32, drop: f32, range: f32, cone: f32) -> Gun {
        return Gun { at: self.at, own: self.vel(), speed, drop, drag: 0.0, range, mid: Vec3::Y, half: cone }
    }
    /// How much a building matters,
    /// most of all the one that is to fall next.
    pub fn wants(&self, i: usize) -> f32 {
        return worth_site(self.terrain.sites[i].kind) * if self.prime == Some(i) { PRIME } else { 1.0 }
    }
    /// Is this building worth a shot?
    pub(super) fn site(&self, i: usize) -> bool {
        return !self.thrifty && worth_site(self.terrain.sites[i].kind) > 0.0 && self.sites.standing(i)
    }
}
