//! Your planes:
//! what each carries,
//! crashing,
//! landing,
//! loss and what comes after it.
//!
//! The parts below build on each other in this order:
//! - `what_kind_of_plane_this_is`:
//!   the kinds of plane,
//!   their numbers and whether a plane is flying,
//!   parked or lost.
//! - `what_a_plane_carries_and_burns`:
//!   the plane component,
//!   what it carries,
//!   its hull and the fuel it burns.
//! - `touching_land_and_pads`:
//!   the feelers on the ground,
//!   pads,
//!   landing,
//!   leaving and fuel for the way back.
//! - `flying_a_plane`:
//!   one step of every plane in the air,
//!   from its stick to its wheels.
//! - `what_a_hit_does_and_what_comes_after_a_loss`:
//!   damage,
//!   loss,
//!   warning,
//!   and putting the next plane on a pad or into the air.

/// What:
///     `mod what_kind_of_plane_this_is;` brings the file
///     `src/game/planes/what_kind_of_plane_this_is.rs` into the game.
/// Why:
///     That file holds the kinds of plane and the status of one plane.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as whatKindOfPlaneThisIs from './planes/what_kind_of_plane_this_is';
/// ```
mod what_kind_of_plane_this_is;
/// What:
///     `mod what_a_plane_carries_and_burns;` brings the file
///     `src/game/planes/what_a_plane_carries_and_burns.rs` into the game.
/// Why:
///     That file holds the plane component,
///     its load,
///     its hull and its fuel use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as whatAPlaneCarriesAndBurns from './planes/what_a_plane_carries_and_burns';
/// ```
mod what_a_plane_carries_and_burns;
/// What:
///     `mod touching_land_and_pads;` brings the file
///     `src/game/planes/touching_land_and_pads.rs` into the game.
/// Why:
///     That file holds the feelers,
///     pads,
///     landing,
///     leaving and fuel for the way back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as touchingLandAndPads from './planes/touching_land_and_pads';
/// ```
mod touching_land_and_pads;
/// What:
///     `mod flying_a_plane;` brings the file
///     `src/game/planes/flying_a_plane.rs` into the game.
/// Why:
///     That file holds the one step of every plane in the air.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as flyingAPlane from './planes/flying_a_plane';
/// ```
mod flying_a_plane;
/// What:
///     `mod what_a_hit_does_and_what_comes_after_a_loss;` brings the file
///     `src/game/planes/what_a_hit_does_and_what_comes_after_a_loss.rs` into the game.
/// Why:
///     That file holds damage,
///     loss,
///     warnings and the next plane on a pad or in the air.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as whatAHitDoesAndWhatComesAfterALoss from './planes/what_a_hit_does_and_what_comes_after_a_loss';
/// ```
mod what_a_hit_does_and_what_comes_after_a_loss;

/// What:
///     `pub use ...::{KINDS, Kind, MOST_KINDS, Status}` passes on the kinds of plane,
///     the list of every kind in shop order,
///     how many there are,
///     and the state of one plane.
/// Why:
///     The shop,
///     the HUD and the rest of the game import those names from `game::planes`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { KINDS, Kind, MOST_KINDS, Status } from './planes/what_kind_of_plane_this_is';
/// ```
pub use what_kind_of_plane_this_is::{KINDS, Kind, MOST_KINDS, Status};
/// What:
///     `pub use ...::{Load, Plane, full_hull, leak, thirst}` passes on the plane component,
///     the whole-unit load,
///     the hull with its upgrades,
///     the fuel lost through holes and the fuel burned at a speed.
/// Why:
///     The rules,
///     the shop and the bot ask those questions about your planes and keep that path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { fullHull, leak, Load, Plane, thirst } from './planes/what_a_plane_carries_and_burns';
/// ```
pub use what_a_plane_carries_and_burns::{Load, Plane, full_hull, leak, thirst};
/// What:
///     `pub use ...` passes on the pad and ground helpers:
///     the spheres that test the ground `touches`,
///     the pad below a spot `pad_below`,
///     the pad a dry plane rests on `resting`,
///     the pads a plane may not land on `closed_to`,
///     the stick to set down `touch_down`,
///     taking off `leave`,
///     being stranded `stranded`,
///     and the fuel to reach a pad `fuel_to_pad`.
/// Why:
///     The bot,
///     the wingman and the screen read those names from `game::planes`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { closedTo, fuelToPad, leave, padBelow, resting, stranded, touchDown, touches } from './planes/touching_land_and_pads';
/// ```
pub use touching_land_and_pads::{closed_to, fuel_to_pad, leave, pad_below, resting, stranded, touch_down, touches};
/// What:
///     `pub use ...::{GONE_TIME, Gone, bury, come_back, fly_parked, join, launch, on_pad, plug, start_in, warn}`
///     passes on the wait before the next plane,
///     the functions that handle a lost plane,
///     the shop's moves onto and off a pad,
///     the warning about low fuel and shots,
///     and the systems of the planes.
/// Why:
///     `RulesPlugin`,
///     the shop,
///     the tape and the tests import those names from `game::planes`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { bury, comeBack, flyParked, Gone, GONE_TIME, join, launch, onPad, plug, startIn, warn } from './planes/what_a_hit_does_and_what_comes_after_a_loss';
/// ```
pub use what_a_hit_does_and_what_comes_after_a_loss::{GONE_TIME, Gone, bury, come_back, fly_parked, join, launch, on_pad, plug, start_in, warn};

/// What:
///     `use ...::{ease, use_up}` brings the value that eases towards a target
///     and the function that closes a pad for good into this file's namespace.
/// Why:
///     The step of every plane uses both by their short names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ease, useUp } from './planes/touching_land_and_pads';
/// ```
use touching_land_and_pads::{ease, use_up};
/// What:
///     `use ...::fly` brings the one step of every plane in the air into this file's namespace.
/// Why:
///     The plugin registers `fly` in the move step under that short name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fly } from './planes/flying_a_plane';
/// ```
use flying_a_plane::fly;

/// What:
///     `use super::arms::{Arm, Feed, Swing}` brings three names of the weapons module:
///     `Arm` is what a plant's weapon does,
///     `Feed` says what the weapon spends to fire,
///     and `Swing` is the state of one swing of a blade.
/// Why:
///     A plane asks its kind's arm for its feed and carries the swing of a Scythe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arm, Feed, Swing } from '../arms';
/// ```
use super::arms::{Arm, Feed, Swing};
/// What:
///     `use super::flight::{Air, Frame, carry, weight}` brings the plane's air state `Air`,
///     the current step's flight numbers `Frame`,
///     the share of its weight the wings carry `carry`,
///     and the plane's weight `weight`.
/// Why:
///     A plane keeps its air state,
///     steps it through a frame,
///     and its fuel use and weight ask the flight rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Air, carry, Frame, weight } from '../flight';
/// ```
use super::flight::{Air, Frame, carry, weight};
/// What:
///     `use super::wing::Wingman` brings the resource that holds the other plane's stick.
/// Why:
///     The step of every plane reads the wingman's stick when it moves the plane that is not yours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Wingman } from '../wing';
/// ```
use super::wing::Wingman;
/// What:
///     `use super::wrecks::{What, Wreck}` brings what a wreck is made of and the wreck component.
/// Why:
///     A plane broken in the air leaves a wreck that keeps falling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Wreck, What } from '../wrecks';
/// ```
use super::wrecks::{What, Wreck};
/// What:
///     `use super::*;` brings every shared name of `src/game/mod.rs` into this file:
///     the resources `Mode`,
///     `Pilot`,
///     `Scroll`,
///     `Upgrades`,
///     `Goals`,
///     `Hangar`,
///     `Wallet`,
///     `Stage`,
///     `Checkpoint`,
///     `Halt`,
///     `Serial` and `Tally`,
///     the `Body` component,
///     the `Step`,
///     `Stock`,
///     `Cause` and `Short` enums,
///     the message enums `Fx` and `Hit`,
///     the `in_order` helper,
///     and the names imported there from Bevy's prelude such as `App`,
///     `Commands`,
///     `Entity`,
///     `Query`,
///     `Res`,
///     `Time`,
///     `Vec3` and `default`.
/// Why:
///     The systems of your planes read those resources and write those messages,
///     and every part takes them through its glob import of this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from '../index';
/// ```
use super::*;
/// What:
///     `use crate::maths::Same` brings the `Same` trait that compares floats with a small allowed gap.
/// Why:
///     The code compares movement and directions without tripping on the last digit of a float.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has no trait imports; compare with Math.abs(a - b) < epsilon.
/// ```
use crate::maths::Same;
/// What:
///     `use crate::tuning::{self as t, Craft}` brings the tuning constants under the short name `t`
///     and the record `Craft` of one plane kind's numbers.
/// Why:
///     Every speed,
///     price and hull the planes use lives in the tuning table,
///     and `Craft` types the table looked up by a kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../../tuning';
/// import type { Craft } from '../../tuning';
/// ```
use crate::tuning::{self as t, Craft};
/// What:
///     `use crate::world::buildings::Kind as Built` brings the enum of building kinds under the name `Built`.
/// Why:
///     `Kind` here already names the kinds of your planes,
///     so the buildings take the shorter name `Built`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind as Built } from '../../world/buildings';
/// ```
use crate::world::buildings::Kind as Built;
/// What:
///     `use crate::world::terrain::WATER` brings the height of the water surface.
/// Why:
///     A plane joining the fight beside a pad stays at least above the water,
///     and a crash there is a water crash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WATER } from '../../world/terrain';
/// ```
use crate::world::terrain::WATER;
