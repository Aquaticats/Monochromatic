//! Buildings are not models.
//! Each one is a height above its base,
//! stamped into the height map.
//! The ground shader paints windows,
//! runes and trim onto them from the same numbers.
//!
//! The parts under `src/world/buildings/`,
//! each built on the ones before it:
//! `height_of_a_standing_building.rs` holds the signed-distance helpers and `profile`,
//! which gives the height of a standing building above its base at a point;
//! `height_of_a_fallen_building.rs` holds `rubble`,
//! which gives the low heap a fallen building leaves,
//! and `slabs`,
//! the field of tumbled pieces that roughens it.

/// What:
///     `mod height_of_a_standing_building;` declares the part `src/world/buildings/height_of_a_standing_building.rs`.
/// Why:
///     It holds `profile`,
///     the height of a standing building at a point in its own axes,
///     and the signed-distance helpers it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as heightOfAStandingBuilding from './buildings/height_of_a_standing_building';
/// ```
mod height_of_a_standing_building;
/// What:
///     `mod height_of_a_fallen_building;` declares the part `src/world/buildings/height_of_a_fallen_building.rs`.
/// Why:
///     It holds `rubble`,
///     the low heap a building leaves when it falls,
///     and `slabs`,
///     which breaks the heap into tumbled pieces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as heightOfAFallenBuilding from './buildings/height_of_a_fallen_building';
/// ```
mod height_of_a_fallen_building;
/// What:
///     `pub use height_of_a_standing_building::profile;` re-exports `profile`
///     from `src/world/buildings/height_of_a_standing_building.rs` under the path `crate::world::buildings::profile`.
/// Why:
///     The terrain and the scars import `profile` from this module by that path,
///     and the fallen-building part reaches it through `use super::*;`,
///     so the move of the function into a part changes no caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { profile } from './buildings/height_of_a_standing_building';
/// ```
pub use height_of_a_standing_building::profile;
/// What:
///     `pub use height_of_a_fallen_building::rubble;` re-exports `rubble`
///     from `src/world/buildings/height_of_a_fallen_building.rs` under the path `crate::world::buildings::rubble`.
/// Why:
///     The terrain and the scars import `rubble` from this module by that path,
///     so the move of the function into a part changes no caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { rubble } from './buildings/height_of_a_fallen_building';
/// ```
pub use height_of_a_fallen_building::rubble;
/// What:
///     `use crate::maths::Same;` brings the extension trait `Same` from `src/maths.rs`.
///     It adds `sine`,
///     `cosine`,
///     `tangent` and `arctan` methods to `f32`,
///     which the standard library gives only to values measured in radians through free functions.
/// Why:
///     A building's shapes are built from angles,
///     and calling `angle.cosine()` reads the same in both axes of the building.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import '../maths';
/// // Math.cos(angle), Math.sin(angle) become angle.cosine(), angle.sine()
/// ```
use crate::maths::Same;
/// What:
///     `use super::noise::{lerp, noise, rand2, smoothstep};` brings four helpers from `src/world/noise.rs`:
///     `lerp` blends two numbers by a share from zero to one,
///     `noise` gives a smooth random value that varies with its coordinates,
///     `rand2` gives a repeatable random number for a pair of integer coordinates,
///     and `smoothstep` eases a value between two bounds.
/// Why:
///     Both building parts shape roofs and rubble with these helpers,
///     and the parent keeps the import so each part reaches them through `use super::*;`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lerp, noise, rand2, smoothstep } from '../noise';
/// ```
use super::noise::{lerp, noise, rand2, smoothstep};
/// What:
///     `use bevy::math::{Vec2, vec2};` brings `Vec2`,
///     Bevy's pair of two `f32` coordinates,
///     and the shorthand function `vec2(x, y)` that builds one.
///     The siblings a reader might expect are `Vec3` for three coordinates and a plain `(f32, f32)` tuple.
/// Why:
///     A building is placed and measured on the flat valley floor,
///     where two coordinates are enough,
///     and `Vec2` already has length,
///     distance and absolute-value methods the shapes use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vec2, vec2 } from 'math';
/// // vec2(1, 2) is a two-number point with .length(), .abs() and .maxElement()
/// ```
use bevy::math::{Vec2, vec2};
/// What:
///     `enum Kind` lists the fourteen kinds of building the game knows:
///     the round `Spire`,
///     `Ziggurat`,
///     `Obelisk`,
///     `Dome`,
///     `Wall`,
///     `Stones`,
///     `Pad`,
///     `Vault`,
///     the factories `TankWorks`,
///     `Hangar`,
///     `Shipyard`,
///     `MineWorks`,
///     `Yard`,
///     and the `Turret` a yard raises.
///     Each variant carries its fixed number as its discriminant,
///     so `Spire` is 1 and `Turret` is 14.
///     The siblings a reader might expect are separate structs per kind or plain text names.
/// Why:
///     The terrain,
///     the game rules and the tuning all name a building with one small copyable value,
///     and a match on it must cover every kind,
///     so a new build flag or rule has to be added in every place the compiler reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// enum Kind {
///   Spire = 1, Ziggurat = 2, Obelisk = 3, Dome = 4, Wall = 5, Stones = 6, Pad = 7, Vault = 8,
///   TankWorks = 9, Hangar = 10, Shipyard = 11, MineWorks = 12, Yard = 13, Turret = 14,
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum Kind {
    /// Round,
    /// tiered tower.
    /// Carries a crystal that shoots.
    Spire = 1,
    /// Stepped temple.
    Ziggurat = 2,
    /// Thin,
    /// tall needle.
    Obelisk = 3,
    /// Domed sanctum with four minarets.
    Dome = 4,
    /// Straight fortress wall with a tower at each end.
    Wall = 5,
    /// Circle of standing stones around a glowing basin.
    Stones = 6,
    /// Landing pad.
    Pad = 7,
    /// Gold store:
    /// a small pyramid with a bright cap.
    Vault = 8,
    // Factories. Each keeps building until it is wrecked, and shows what it makes.
    /// A hall with a saw-tooth roof,
    /// two chimneys and a glowing gate for tanks and golems.
    TankWorks = 9,
    /// A long round roof,
    /// open at the front,
    /// that flyers come out of.
    Hangar = 10,
    /// Two quays and two cranes around a boat that is being built.
    Shipyard = 11,
    /// A great spiked ball among small ones.
    MineWorks = 12,
    /// A square of low walls around a tower that is only half built.
    Yard = 13,
    /// The small tower that a yard raises.
    Turret = 14,
}

/// What:
///     `impl Kind` holds two questions every building kind answers:
///     `reach`,
///     how far its footprint sticks out as a multiple of its radius,
///     and `factory`,
///     whether it keeps building machines or turrets while it stands.
/// Why:
///     Placement asks `reach` before touching the height map,
///     and the rules ask `factory` to know which buildings keep producing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Kind {
///   export function reach(self: Kind): number;
///   export function factory(self: Kind): boolean;
/// }
/// ```
impl Kind {
    /// The corner of the footprint that is farthest from the centre,
    /// as a multiple of `r`.
    pub fn reach(self) -> f32 {
        match self {
            Kind::Ziggurat => return 1.5,
            Kind::Vault | Kind::Obelisk => return 1.75,
            Kind::Dome => return 1.3,
            Kind::Wall => return 1.12,
            Kind::Pad => return 1.12,
            Kind::TankWorks | Kind::Hangar | Kind::Shipyard => return 1.42,
            Kind::Yard => return 1.45,
            _ => return 1.06,
        }
    }
    /// Keeps building machines or towers while it stands.
    pub fn factory(self) -> bool {
        return matches!(self, Kind::TankWorks | Kind::Hangar | Kind::Shipyard | Kind::MineWorks | Kind::Yard)
    }
}

/// One building as placed in the level.
#[derive(Clone, Copy, Debug)]
pub struct Site {
/// What:
///     `kind: Kind` is which kind of building stands at this site.
///     The siblings a reader might expect are a number or a text name.
/// Why:
///     The height formula of `profile`,
///     the rubble formula and the game rules all switch on this single enum value,
///     so every rule for a building kind follows from the same field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// kind: Kind;
/// ```
    pub kind: Kind,
/// What:
///     `pos: Vec2` is the middle of the site on the valley floor,
///     in game units:
///     x across the valley and y along it.
///     The siblings a reader might expect are two separate `x` and `y` fields or a `Vec3` with a height.
/// Why:
///     The level places a building with one point,
///     and the terrain keeps its height separately in `base`,
///     so a two-coordinate vector is the exact shape needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pos: Vec2;
/// ```
    pub pos: Vec2,
    /// Radius,
    /// half width or half length,
    /// depending on the kind.
    pub r: f32,
    /// Height of the highest point above the base.
    pub tall: f32,
/// What:
///     `rot: f32` is how far the building is turned about its middle,
///     in radians,
///     where zero means its front faces along the valley.
///     The siblings a reader might expect are degrees as an `f32` or a `Quat` rotation.
/// Why:
///     `to_local` turns a valley point into the building's own axes using this angle,
///     so every shape in `profile` can be written as though the building stood square to the valley.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rot: number; // radians
/// ```
    pub rot: f32,
    /// Height of the ground it stands on.
    /// Worked out while the land is grown.
    pub base: f32,
}

/// What:
///     `impl Site` holds the two methods a placed building answers:
///     `reach`,
///     the farthest any point of its footprint can be from its middle,
///     and `to_local`,
///     which turns a valley point into the building's own turned axes.
/// Why:
///     The terrain uses `reach` to skip sites that are too far away,
///     and the height formulas use `to_local` so they do not each repeat the rotation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Site {
///   export function reach(self: Site): number;
///   export function toLocal(self: Site, p: Vec2): Vec2;
/// }
/// ```
impl Site {
/// What:
///     `reach` returns `r * kind.reach() + 1.5`,
///     how far the building's footprint can reach from its middle in game units.
///     The extra 1.5 leaves room for the soft edge of the height stamp.
/// Why:
///     The terrain asks `reach` to decide which sites can affect a point without running every shape formula,
///     which keeps the height-map build cheap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reach(): number { return this.r * this.kind.reach() + 1.5; }
/// ```
    pub fn reach(&self) -> f32 {
        return self.r * self.kind.reach() + 1.5
    }
/// What:
///     `to_local` takes a point in valley coordinates,
///     subtracts the site's middle and turns it by `rot` the other way,
///     giving a point in the building's own axes,
///     where x is across the building and y is along it.
/// Why:
///     `profile` and `rubble` are written as though every building stands square to the valley,
///     so one rotation here saves each shape formula from repeating it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toLocal(p: Vec2): Vec2 {
///   const d = p.sub(this.pos);
///   const [s, c] = [Math.sin(this.rot), Math.cos(this.rot)];
///   return vec2(d.x * c + d.y * s, -d.x * s + d.y * c);
/// }
/// ```
    pub fn to_local(&self, p: Vec2) -> Vec2 {
        let d = p - self.pos;
        let (s, c) = (self.rot.sine(), self.rot.cosine());
        return vec2(d.x * c + d.y * s, -d.x * s + d.y * c)
    }
}
