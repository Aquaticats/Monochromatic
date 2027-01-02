//! What every machine and the second plane use to think:
//! where a shot meets its target,
//! what is
//! in the way,
//! what is about to hit,
//! and which way to move.
//! Nothing here is left to chance,
//! and
//! nobody sees what keys you press,
//! only where your planes are and how they move.
//!
//! The parts below build on each other in this order:
//! - `what_an_enemy_sees_of_your_planes`:
//!   one of your planes as the enemy sees it,
//!   the list of them and who to shoot first.
//! - `where_a_shot_meets_and_what_hurts`:
//!   where a shot meets a plane that keeps its course or turns,
//!   the line of sight,
//!   and the dangers around.
//! - `where_a_plane_may_move_next`:
//!   the ten moves a plane may make and how open each one still is.
//! - `how_a_plane_holds_its_stick`:
//!   flying each way out,
//!   scoring it and picking the stick that holds it.
//! - `what_a_side_sees_of_the_other`:
//!   the enemy as a brain of yours sees it,
//!   and what to keep away from.

/// What:
///     `mod what_an_enemy_sees_of_your_planes;` brings the file
///     `src/game/think/what_an_enemy_sees_of_your_planes.rs` into the game.
/// Why:
///     That file holds the record of one plane as the enemy sees it and how much to want to shoot it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as whatAnEnemySeesOfYourPlanes from './think/what_an_enemy_sees_of_your_planes';
/// ```
mod what_an_enemy_sees_of_your_planes;
/// What:
///     `mod where_a_shot_meets_and_what_hurts;` brings the file
///     `src/game/think/where_a_shot_meets_and_what_hurts.rs` into the game.
/// Why:
///     That file holds where a shot meets a plane,
///     the line of sight and the dangers to dodge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as whereAShotMeetsAndWhatHurts from './think/where_a_shot_meets_and_what_hurts';
/// ```
mod where_a_shot_meets_and_what_hurts;
/// What:
///     `mod where_a_plane_may_move_next;` brings the file
///     `src/game/think/where_a_plane_may_move_next.rs` into the game.
/// Why:
///     That file holds the ten moves a plane may make and how open each one is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as whereAPlaneMayMoveNext from './think/where_a_plane_may_move_next';
/// ```
mod where_a_plane_may_move_next;
/// What:
///     `mod how_a_plane_holds_its_stick;` brings the file
///     `src/game/think/how_a_plane_holds_its_stick.rs` into the game.
/// Why:
///     That file holds the flight state of a controlled plane and the search for the best stick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as howAPlaneHoldsItsStick from './think/how_a_plane_holds_its_stick';
/// ```
mod how_a_plane_holds_its_stick;
/// What:
///     `mod what_a_side_sees_of_the_other;` brings the file
///     `src/game/think/what_a_side_sees_of_the_other.rs` into the game.
/// Why:
///     That file holds the enemy as your planes' brain sees it and what to keep away from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as whatASideSeesOfTheOther from './think/what_a_side_sees_of_the_other';
/// ```
mod what_a_side_sees_of_the_other;

/// What:
///     `pub use ...::{Mark, marks, prefer}` passes on one of your planes as the enemy sees it,
///     the list of your planes in the air,
///     and the score of shooting a mark first.
/// Why:
///     The enemy,
///     the wingman and the bot import those names from `game::think`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Mark, marks, prefer } from './think/what_an_enemy_sees_of_your_planes';
/// ```
pub use what_an_enemy_sees_of_your_planes::{Mark, marks, prefer};
/// What:
///     `pub use ...` passes on the shot geometry and dangers:
///     `meet` and `meet_turning` for when a shot meets a plane,
///     `clear` for the line of sight,
///     `Danger` for something that hurts,
///     `risk` for how near a course comes to a danger,
///     `dangers` for the shots of one side as dangers to the other,
///     and `in_sights` for how much a spot lies in a plane's weapon.
/// Why:
///     Every weapon,
///     bot and machine asks those questions and imports them from `game::think`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { clear, Danger, dangers, inSights, meet, meetTurning, risk } from './think/where_a_shot_meets_and_what_hurts';
/// ```
pub use where_a_shot_meets_and_what_hurts::{Danger, clear, dangers, in_sights, meet, meet_turning, risk};
/// What:
///     `pub use ...::{MOVES, Moves}` passes on the count of moves a plane may make
///     and the record of those moves and how open each one is.
/// Why:
///     The enemy reads the moves of a plane to cover its shots,
///     and its path stays `game::think`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { MOVES, Moves } from './think/where_a_plane_may_move_next';
/// ```
pub use where_a_plane_may_move_next::{MOVES, Moves};
/// What:
///     `pub use ...` passes on holding a plane's stick:
///     the flight state `Flight`,
///     the least height `ROOM`,
///     the throttle `throttle` and `throttle_to`,
///     the stick search `steer`,
///     the braking speed `stop_at`,
///     and the best spot for a ground machine `best_spot`.
/// Why:
///     The bot,
///     the wingman,
///     the arms and the enemy machines import those names from `game::think`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { bestSpot, Flight, ROOM, steer, stopAt, throttle, throttleTo } from './think/how_a_plane_holds_its_stick';
/// ```
pub use how_a_plane_holds_its_stick::{Flight, ROOM, best_spot, steer, stop_at, throttle, throttle_to};
/// What:
///     `pub use ...::{Seen, bodies, glare, seen}` passes on the enemy as a brain of yours sees it,
///     the list of those enemies,
///     the dangers of their bodies and the cost of standing where a rival reaches.
/// Why:
///     The bot,
///     the wingman,
///     the arms and the weapons read the enemy with those names from `game::think`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { bodies, glare, Seen, seen } from './think/what_a_side_sees_of_the_other';
/// ```
pub use what_a_side_sees_of_the_other::{Seen, bodies, glare, seen};

/// What:
///     `use ...::RAM` brings the harm of flying into something into this file's namespace.
/// Why:
///     The stick search and the danger list of bodies both compare against that whole-plane harm by its short name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RAM } from './think/where_a_shot_meets_and_what_hurts';
/// ```
use where_a_shot_meets_and_what_hurts::RAM;

/// What:
///     `use super::ahead::{Ahead, LOOK, Path}` brings the record of what is ahead `Ahead`,
///     the number of points a way looks ahead `LOOK`,
///     and the type of one sampled path `Path`.
/// Why:
///     The stick search tries ways along a path and scores them against what is coming.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Ahead, LOOK, Path } from '../ahead';
/// ```
use super::ahead::{Ahead, LOOK, Path};
/// What:
///     `use super::flight::{Air, Frame}` brings the air state of a plane and the flight numbers of one step.
/// Why:
///     A controlled plane keeps its air state in `Flight`,
///     and its stick search steps a copy of the flight frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Air, Frame } from '../flight';
/// ```
use super::flight::{Air, Frame};
/// What:
///     `use super::foes::Foe` brings the component of one enemy machine.
/// Why:
///     The enemy as a brain of yours sees it is built from the machine's component and body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Foe } from '../foes';
/// ```
use super::foes::Foe;
/// What:
///     `use super::planes::{Kind, Plane}` brings the enum of your plane kinds and the component of one plane.
/// Why:
///     A mark records the kind of plane it is,
///     and the list of marks is built from your planes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind, Plane } from '../planes';
/// ```
use super::planes::{Kind, Plane};
/// What:
///     `use super::weapons::{Shot, Sort}` brings the component of a shot and the enum of what kind of shot it is.
/// Why:
///     The dangers on their way are read from the shots in the air and the sort of each one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shot, Sort } from '../weapons';
/// ```
use super::weapons::{Shot, Sort};
/// What:
///     `use super::*;` brings every shared name of `src/game/mod.rs` into this file:
///     the resources `Upgrades`,
///     `Pilot`,
///     `Body`,
///     the `Kind` of weapon,
///     `Entity`,
///     `Vec3`,
///     `Vec2`,
///     `Quat`,
///     and the names imported there from Bevy's prelude.
/// Why:
///     The thinking code uses those shared types everywhere,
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
///     The search compares nearness and angles without tripping on the last digit of a float.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has no trait imports; compare with Math.abs(a - b) < epsilon.
/// ```
use crate::maths::Same;
/// What:
///     `use crate::tuning as t` brings the tuning constants under the short name `t`.
/// Why:
///     Every speed,
///     size and reach the thinking uses lives in the tuning table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../../tuning';
/// ```
use crate::tuning as t;
