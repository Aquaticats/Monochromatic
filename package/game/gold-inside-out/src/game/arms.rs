//! What each kind of plane fights with.
//! Everything that differs between them is here:
//! what
//! pulling the trigger does,
//! and how a plane of that kind fights when it flies itself.
//!
//! The parts under `src/game/arms/`,
//! each built on the ones before it:
//! `what_a_weapon_is_given.rs` holds the `Aimed` target record,
//! the `Gunner` a weapon works on and the `Spent` it answers with;
//! `what_is_worth_shooting.rs` holds `Target` and the scores of an enemy or a building;
//! `what_a_self_flying_plane_knows.rs` holds `Look` and `Grip`,
//! what the computer reads about its weapon;
//! `what_every_weapon_does.rs` holds the `Arm` trait every weapon fills in,
//! with what a shot uses up and how a plane flies for a weapon's reach;
//! `where_a_gun_points.rs` holds the sums that point a gun of a cone
//! and follow a bouncing bullet on from its first hit;
//! `what_a_shot_hits_first.rs` holds what a shot of yours meets first;
//! `bolts.rs` holds the Kestrel's twin guns;
//! `lightning.rs` holds the Tempest's lightning that jumps on;
//! `flames.rs` holds the Cinder's flamethrower;
//! `blade.rs` holds the Scythe's blade;
//! `bombs.rs` holds the Anvil's bombs;
//! `cannon.rs` holds the Longbow's cannon;
//! `gunship.rs` holds the Broadside's side guns;
//! `missiles.rs` holds the Falcon's missiles and the missiles' own rules.

/// What:
///     `mod what_a_weapon_is_given;` declares the arms part `what_a_weapon_is_given.rs` under `src/game/arms/`.
/// Why:
///     The `Aimed`,
///     `Gunner` and `Spent` types every weapon works with,
///     and the three steps it takes through a `Gunner`.
mod what_a_weapon_is_given;
/// What:
///     `mod what_is_worth_shooting;` declares the arms part `what_is_worth_shooting.rs` under `src/game/arms/`.
/// Why:
///     The `Target` record and the sums that say how much an enemy or a building is worth.
mod what_is_worth_shooting;
/// What:
///     `mod what_a_self_flying_plane_knows;` declares the arms part `what_a_self_flying_plane_knows.rs` under `src/game/arms/`.
/// Why:
///     The `Look` and `Grip` records the computer's weapon planning reads.
mod what_a_self_flying_plane_knows;
/// What:
///     `mod what_every_weapon_does;` declares the arms part `what_every_weapon_does.rs` under `src/game/arms/`.
/// Why:
///     The `Arm` trait every kind of weapon fills in,
///     with `Feed` and `Stance`.
mod what_every_weapon_does;
/// What:
///     `mod where_a_gun_points;` declares the arms part `where_a_gun_points.rs` under `src/game/arms/`.
/// Why:
///     The sums that point a gun of a cone and follow a bouncing bullet on.
mod where_a_gun_points;
/// What:
///     `mod what_a_shot_hits_first;` declares the arms part `what_a_shot_hits_first.rs` under `src/game/arms/`.
/// Why:
///     `Meets` and `first_hit`,
///     which follow a shot of yours to its first hit.
mod what_a_shot_hits_first;
/// What:
///     `mod bolts;` declares the arms part `bolts.rs` under `src/game/arms/`.
/// Why:
///     The Kestrel's twin guns,
///     whose bullets bounce.
mod bolts;
/// What:
///     `mod lightning;` declares the arms part `lightning.rs` under `src/game/arms/`.
/// Why:
///     The Tempest's lightning that jumps from one enemy to the next.
mod lightning;
/// What:
///     `mod flames;` declares the arms part `flames.rs` under `src/game/arms/`.
/// Why:
///     The Cinder's flamethrower,
///     which burns the plane's own fuel.
mod flames;
/// What:
///     `mod blade;` declares the arms part `blade.rs` under `src/game/arms/`.
/// Why:
///     The Scythe's long blade,
///     and the swing it makes.
mod blade;
/// What:
///     `mod bombs;` declares the arms part `bombs.rs` under `src/game/arms/`.
/// Why:
///     The Anvil's heavy bombs.
mod bombs;
/// What:
///     `mod cannon;` declares the arms part `cannon.rs` under `src/game/arms/`.
/// Why:
///     The Longbow's cannon,
///     whose shell goes through what it hits.
mod cannon;
/// What:
///     `mod gunship;` declares the arms part `gunship.rs` under `src/game/arms/`.
/// Why:
///     The Broadside's side guns.
mod gunship;
/// What:
///     `mod missiles;` declares the arms part `missiles.rs` under `src/game/arms/`.
/// Why:
///     The Falcon's missiles,
///     and the rule that lets them follow a target.
mod missiles;

/// What:
///     `pub use what_a_weapon_is_given::{Aimed, Gunner, Spent};` passes three names on from the part beside this file:
///     `Aimed` is one thing a shot may be aimed at,
///     `Gunner` is everything one shot reads and writes,
///     and `Spent` is what firing once took.
/// Why:
///     Other files of the game ask for these by the path `game::arms`,
///     so the part stands behind the path they already use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Aimed, Gunner, Spent } from './arms/what_a_weapon_is_given';
/// ```
pub use what_a_weapon_is_given::{Aimed, Gunner, Spent};
/// What:
///     `pub use what_is_worth_shooting::{PRIME, Target, looms, value, worth, worth_site};` passes six names on:
///     the `Target` record,
///     the `PRIME` share that makes the next building to fall matter most,
///     and the sums that score an enemy machine or a building site.
/// Why:
///     The planning of `src/game/wing.rs` and `src/game/pilot.rs` weighs targets by those names,
///     and the weapons behind this module share them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PRIME, Target, looms, value, worth, worth_site } from './arms/what_is_worth_shooting';
/// ```
pub use what_is_worth_shooting::{PRIME, Target, looms, value, worth, worth_site};
/// What:
///     `pub use what_a_self_flying_plane_knows::{Grip, Look};` passes two names on:
///     `Look` is what a self-flying plane knows when it thinks about its weapon,
///     and `Grip` is where a weapon that touches a building can reach its walls.
/// Why:
///     The computer's planning in `src/game/pilot.rs` builds a `Look` and reads its `Grip`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Grip, Look } from './arms/what_a_self_flying_plane_knows';
/// ```
pub use what_a_self_flying_plane_knows::{Grip, Look};
/// What:
///     `pub use what_every_weapon_does::{Arm, Feed, Stance};` passes three names on:
///     `Arm` is the trait every weapon fills in,
///     `Feed` says what a shot uses up,
///     and `Stance` says how a plane flies for a weapon's reach.
/// Why:
///     A plane asks its kind for an `Arm`,
///     the shop and the computer ask what it feeds on,
///     and `src/show.rs` asks a `Stance` for the middle of a weapon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Arm, Feed, Stance } from './arms/what_every_weapon_does';
/// ```
pub use what_every_weapon_does::{Arm, Feed, Stance};
/// What:
///     `pub use what_a_shot_hits_first::{Meets, first_hit};` passes two names on:
///     `Meets` says what a shot meets first,
///     and `first_hit` follows a shot of yours until it meets the ground.
/// Why:
///     The sight of a weapon in `src/game/sights.rs` draws where a shot would land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Meets, first_hit } from './arms/what_a_shot_hits_first';
/// ```
pub use what_a_shot_hits_first::{Meets, first_hit};
/// What:
///     `pub use bolts::Bolts;` passes the Kestrel's weapon on.
/// Why:
///     `src/game/planes.rs` gives a Kestrel its `Bolts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Bolts } from './arms/bolts';
/// ```
pub use bolts::Bolts;
/// What:
///     `pub use lightning::Lightning;` passes the Tempest's weapon on.
/// Why:
///     `src/game/planes.rs` gives a Tempest its `Lightning`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Lightning } from './arms/lightning';
/// ```
pub use lightning::Lightning;
/// What:
///     `pub use flames::Flames;` passes the Cinder's weapon on.
/// Why:
///     `src/game/planes.rs` gives a Cinder its `Flames`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Flames } from './arms/flames';
/// ```
pub use flames::Flames;
/// What:
///     `pub use blade::{Blade, Swing};` passes the Scythe's blade and the swing it makes on:
///     `Blade` is the weapon itself,
///     and `Swing` is one swing under way.
/// Why:
///     `src/game/planes.rs` gives a Scythe its `Blade`,
///     `src/game/foes.rs` holds a `Swing` on a machine,
///     and `src/show.rs` draws one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Blade, Swing } from './arms/blade';
/// ```
pub use blade::{Blade, Swing};
/// What:
///     `pub use bombs::Bombs;` passes the Anvil's weapon on.
/// Why:
///     `src/game/planes.rs` gives an Anvil its `Bombs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Bombs } from './arms/bombs';
/// ```
pub use bombs::Bombs;
/// What:
///     `pub use cannon::Cannon;` passes the Longbow's weapon on.
/// Why:
///     `src/game/planes.rs` gives a Longbow its `Cannon`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Cannon } from './arms/cannon';
/// ```
pub use cannon::Cannon;
/// What:
///     `pub use gunship::SideGuns;` passes the Broadside's weapon on.
/// Why:
///     `src/game/planes.rs` gives a Broadside its `SideGuns`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { SideGuns } from './arms/gunship';
/// ```
pub use gunship::SideGuns;
/// What:
///     `pub use missiles::{Missiles, SITES, chase};` passes three names on:
///     `Missiles` is the Falcon's weapon,
///     `SITES` is the number a missile's mark of a building starts at,
///     and `chase` turns a missile's way towards its target.
/// Why:
///     `src/game/weapons.rs` follows a missile with `chase` and marks buildings from `SITES`,
///     and `src/game/planes.rs` gives a Falcon its `Missiles`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Missiles, SITES, chase } from './arms/missiles';
/// ```
pub use missiles::{Missiles, SITES, chase};

/// What:
///     `pub(super) use where_a_gun_points::{best_shot, cover, line_up};` passes three names on,
///     visible only inside `src/game/`:
///     `cover` is how much a cone straight ahead covers a spot,
///     `line_up` is the nearest place that puts a target well inside a cone,
///     and `best_shot` is the best target there is from here.
/// Why:
///     The weapons in the parts beside `where_a_gun_points.rs` reach along a cone,
///     so they call these sums instead of repeating them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { best_shot, cover, line_up } from './arms/where_a_gun_points';
/// ```
pub(super) use where_a_gun_points::{best_shot, cover, line_up};

/// What:
///     `use super::foes::FoeKind;` brings the enum of what kind of enemy a machine is,
///     which it is by its own module's rule.
/// Why:
///     `worth` scores a kind of enemy,
///     and `Arm::fits` asks whether a weapon can hurt one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FoeKind } from './foes';
/// ```
use super::foes::FoeKind;
/// What:
///     `use super::planes::{Kind, Plane};` brings two names from `src/game/planes.rs`:
///     `Kind` names which plane a machine is,
///     and `Plane` is the Bevy component with one plane's state.
/// Why:
///     `Grip` and some weapons ask how far a plane kind's upgrades are,
///     and `Look` reads the plane that thinks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Kind, Plane } from './planes';
/// ```
use super::planes::{Kind, Plane};
/// What:
///     `use super::scars::Scar;` brings the message enum of a mark left on the ground:
///     a crater,
///     a burn,
///     or one of the others a bomb or a crash leaves.
/// Why:
///     `Gunner` hands back the scars its shots leave,
///     and the weapons write them there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Scar } from './scars';
/// ```
use super::scars::Scar;
/// What:
///     `use super::sites::Sites;` brings the Bevy resource that holds the live state of every building site:
///     its hull,
///     fall and whether a pad is still open.
/// Why:
///     A weapon reads the state of the sites it shoots at,
///     and `first_hit` asks whether the site under a shot still stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Sites } from './sites';
/// ```
use super::sites::Sites;
/// What:
///     `use super::sights::{Gun, between, limit};` brings three names from `src/game/sights.rs`:
///     `Gun` works out where a shot with a speed,
///     a drop and a range arrives,
///     `between` is the angle in degrees between two directions,
///     and `limit` turns a direction back inside a cone.
/// Why:
///     `Gunner::line` asks a `Gun` for the way to point,
///     and the lightning and the flamethrower keep their shots near the aim with `between` and `limit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Gun, between, limit } from './sights';
/// ```
use super::sights::{Gun, between, limit};
/// What:
///     `use super::think::{Seen, clear};` brings two names from `src/game/think.rs`:
///     `Seen` is one enemy machine as a pilot sees it,
///     with its kind,
///     place,
///     movement,
///     size,
///     number,
///     hull and gold,
///     and `clear` says whether the ground between two points is in view.
/// Why:
///     `Aimed` is built from a `Seen`,
///     and `best_shot` skips a target the ground hides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { clear, type Seen } from './think';
/// ```
use super::think::{Seen, clear};
/// What:
///     `use super::weapons::{Shot, Sort};` brings two names from `src/game/weapons.rs`:
///     `Shot` is the Bevy component of one projectile,
///     and `Sort` says how it moves and bursts.
/// Why:
///     `Gunner::shoot` builds a `Shot` of the sort a weapon asks for,
///     and `after_bounces` follows one of the bouncing sort.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Shot, Sort } from './weapons';
/// ```
use super::weapons::{Shot, Sort};
/// What:
///     `use super::*;` brings the shared rules names of `src/game/mod.rs`:
///     the `Body` component with a thing's place and number,
///     the `Terrain` height map from `src/world/terrain.rs`,
///     the messages `Hit` and `Fx` with their kinds,
///     the `Upgrades` resource,
///     and the names imported there from Bevy's prelude,
///     such as `Entity` and `Vec3`.
/// Why:
///     A weapon reads the place of a plane or a target and writes the hits and effects it makes,
///     and every part of this module names those types directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from '.';
/// ```
use super::*;
/// What:
///     `use crate::maths::Same;` brings the `Same` trait from `src/maths.rs`,
///     which gives `f32` the deterministic `sine`,
///     `cosine` and other curve functions of the game.
/// Why:
///     The flamethrower and the lightning scatter their shots with `sine` and `cosine`,
///     so a shot falls the same way on every computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Same } from '../maths';
/// ```
use crate::maths::Same;
/// What:
///     `use crate::tuning as t;` gives `src/tuning.rs` the short name `t`.
///     It holds every number worth changing:
///     distances in game units (a plane is 15 wide),
///     times in seconds,
///     and speeds in units per second.
/// Why:
///     Every weapon takes its harm,
///     gap,
///     reach and aim cone from those shared numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// What:
///     `use crate::world::buildings::Kind as Built;` brings the enum of what kind of building a site holds,
///     under the short name `Built` so that it does not clash with `Kind` of the planes.
/// Why:
///     `worth_site` scores a building by its kind,
///     and `first_hit` treats a pad unlike every other building.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind as Built } from '../world/buildings';
/// ```
use crate::world::buildings::Kind as Built;
