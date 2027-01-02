//! The enemy's machines and how they think.
//! Each kind fights in its own way,
//! all as well as they
//! can:
//! they pick the plane that is easiest to hit,
//! wait for a clear shot,
//! load out of sight and
//! get out of the way of what is coming.
//! What holds them back is only their machine:
//! slow shots,
//! slow turning,
//! thin armour and time to load.
//! What can move comes for you from anywhere in the valley.
//! Nothing is left to chance.
//!
//! The parts below build on each other in this order:
//! - `what_kind_of_enemy_machine_this_is`:
//!   the kinds of enemy machine and what each one is.
//! - `where_machines_stand_and_turn`:
//!   where a machine sits in the valley and how it eases into a turn.
//! - `what_a_machine_knows_about_the_others`:
//!   what every machine reads of the planes and of its mates in one step.
//! - `lobbed_shells_and_burning_beams`:
//!   the golem's high-arc throw and the prism's burning beam.
//! - `driving_and_sailing_on_the_ground`:
//!   tanks,
//!   golems and gunboats moving over land and river.
//! - `how_a_flyer_hunts_a_plane`:
//!   wraiths,
//!   scarabs,
//!   mantas and rivals choosing where to fly and fire from.
//! - `how_a_mine_drifts_and_a_seeker_chases`:
//!   the mine drifting into a plane's way and the seeker chasing one.
//! - `mustering_the_valley_and_touching_machines`:
//!   putting the machines into the valley,
//!   clearing the air and touching a plane.
//! - `one_step_of_every_machine`:
//!   the one system that moves and fires every machine each step,
//!   and the plugin.

/// What:
///     `mod what_kind_of_enemy_machine_this_is;` brings the file
///     `src/game/foes/what_kind_of_enemy_machine_this_is.rs` into the game.
/// Why:
///     That file holds the enum of enemy kinds and the component of one machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as whatKindOfEnemyMachineThisIs from './foes/what_kind_of_enemy_machine_this_is';
/// ```
mod what_kind_of_enemy_machine_this_is;
/// What:
///     `mod where_machines_stand_and_turn;` brings the file
///     `src/game/foes/where_machines_stand_and_turn.rs` into the game.
/// Why:
///     That file holds where a machine sits,
///     how high its gun is and how a turn eases round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as whereMachinesStandAndTurn from './foes/where_machines_stand_and_turn';
/// ```
mod where_machines_stand_and_turn;
/// What:
///     `mod what_a_machine_knows_about_the_others;` brings the file
///     `src/game/foes/what_a_machine_knows_about_the_others.rs` into the game.
/// Why:
///     That file holds the field every machine reads while it thinks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as whatAMachineKnowsAboutTheOthers from './foes/what_a_machine_knows_about_the_others';
/// ```
mod what_a_machine_knows_about_the_others;
/// What:
///     `mod lobbed_shells_and_burning_beams;` brings the file
///     `src/game/foes/lobbed_shells_and_burning_beams.rs` into the game.
/// Why:
///     That file holds the golem's lobbed shell and the prism's beam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as lobbedShellsAndBurningBeams from './foes/lobbed_shells_and_burning_beams';
/// ```
mod lobbed_shells_and_burning_beams;
/// What:
///     `mod driving_and_sailing_on_the_ground;` brings the file
///     `src/game/foes/driving_and_sailing_on_the_ground.rs` into the game.
/// Why:
///     That file holds how tanks,
///     golems and gunboats move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as drivingAndSailingOnTheGround from './foes/driving_and_sailing_on_the_ground';
/// ```
mod driving_and_sailing_on_the_ground;
/// What:
///     `mod how_a_flyer_hunts_a_plane;` brings the file
///     `src/game/foes/how_a_flyer_hunts_a_plane.rs` into the game.
/// Why:
///     That file holds how the flying machines pick a place to fire from and dodge shots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as howAFlyerHuntsAPlane from './foes/how_a_flyer_hunts_a_plane';
/// ```
mod how_a_flyer_hunts_a_plane;
/// What:
///     `mod how_a_mine_drifts_and_a_seeker_chases;` brings the file
///     `src/game/foes/how_a_mine_drifts_and_a_seeker_chases.rs` into the game.
/// Why:
///     That file holds the mine's drift and the seeker's chase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as howAMineDriftsAndASeekerChases from './foes/how_a_mine_drifts_and_a_seeker_chases';
/// ```
mod how_a_mine_drifts_and_a_seeker_chases;
/// What:
///     `mod mustering_the_valley_and_touching_machines;` brings the file
///     `src/game/foes/mustering_the_valley_and_touching_machines.rs` into the game.
/// Why:
///     That file holds putting the machines into the valley,
///     clearing the air and touching a plane.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as musteringTheValleyAndTouchingMachines from './foes/mustering_the_valley_and_touching_machines';
/// ```
mod mustering_the_valley_and_touching_machines;
/// What:
///     `mod one_step_of_every_machine;` brings the file
///     `src/game/foes/one_step_of_every_machine.rs` into the game.
/// Why:
///     That file holds the system that moves and fires every machine each step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as oneStepOfEveryMachine from './foes/one_step_of_every_machine';
/// ```
mod one_step_of_every_machine;

/// What:
///     `pub use ...::{Foe, FoeKind}` passes on the component of one enemy machine
///     and the enum of its kinds from the part that defines them.
/// Why:
///     The rest of the game imports both names from `game::foes`,
///     and a caller naming a kind or a component keeps that path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Foe, FoeKind } from './foes/what_kind_of_enemy_machine_this_is';
/// ```
pub use what_kind_of_enemy_machine_this_is::{Foe, FoeKind};
/// What:
///     `pub use ...::{foot, gun_height, mine_spot, perch, turn_to}` passes on
///     where a machine's feet and gun sit,
///     where a mine floats and how a vector turns towards another.
/// Why:
///     Other parts of the game ask those questions about a machine at its place,
///     and their imports keep the path `game::foes`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { foot, gunHeight, mineSpot, perch, turnTo } from './foes/where_machines_stand_and_turn';
/// ```
pub use where_machines_stand_and_turn::{foot, gun_height, mine_spot, perch, turn_to};
/// What:
///     `pub use lobbed_shells_and_burning_beams::lob` passes on the golem's lobbed throw.
/// Why:
///     `lob` was a public name of `game::foes`,
///     so its path stays the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { lob } from './foes/lobbed_shells_and_burning_beams';
/// ```
pub use lobbed_shells_and_burning_beams::lob;
/// What:
///     `pub use ...::{clear_air, muster, touch}` passes on clearing the shots in the air,
///     putting the valley's machines in place and checking a plane against a machine.
/// Why:
///     The rules call those three when a run starts,
///     when another plane takes over and every step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { clearAir, muster, touch } from './foes/mustering_the_valley_and_touching_machines';
/// ```
pub use mustering_the_valley_and_touching_machines::{clear_air, muster, touch};
/// What:
///     `pub use one_step_of_every_machine::plug` passes on the function that adds the enemy's systems to the app.
/// Why:
///     `RulesPlugin` calls `foes::plug`,
///     and that path stays the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { plug } from './foes/one_step_of_every_machine';
/// ```
pub use one_step_of_every_machine::plug;

/// What:
///     `use ...::{around, ease, ease_angle, f_at}` brings four small helpers of one part
///     into this file's namespace so every part sees them alongside the public names.
/// Why:
///     A machine's movement and its floating height call them by their short names in the old code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { around, ease, easeAngle, fAt } from './foes/where_machines_stand_and_turn';
/// ```
use where_machines_stand_and_turn::{around, ease, ease_angle, f_at};
/// What:
///     `use ...::{Field, Mate}` brings the record of what every machine reads and the record of one mate
///     into this file's namespace.
/// Why:
///     The parts that drive,
///     fly and fire take a `Field` and read its `Mate` list by those names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Field, Mate } from './foes/what_a_machine_knows_about_the_others';
/// ```
use what_a_machine_knows_about_the_others::{Field, Mate};
/// What:
///     `use ...::{shine, throw}` brings the prism's beam and the golem's throw into this file's namespace.
/// Why:
///     The one step of every machine calls both by their short names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shine, throw } from './foes/lobbed_shells_and_burning_beams';
/// ```
use lobbed_shells_and_burning_beams::{shine, throw};
/// What:
///     `use ...::{drive, sail}` brings the tank's and golem's drive and the gunboat's sail into this file's namespace.
/// Why:
///     The one step of every machine calls both by their short names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { drive, sail } from './foes/driving_and_sailing_on_the_ground';
/// ```
use driving_and_sailing_on_the_ground::{drive, sail};
/// What:
///     `use ...::hunt` brings the flyer's hunt into this file's namespace.
/// Why:
///     The one step of every machine calls `hunt` by its short name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hunt } from './foes/how_a_flyer_hunts_a_plane';
/// ```
use how_a_flyer_hunts_a_plane::hunt;
/// What:
///     `use ...::{drift, seek}` brings the mine's drift and the seeker's chase into this file's namespace.
/// Why:
///     The one step of every machine calls both by their short names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { drift, seek } from './foes/how_a_mine_drifts_and_a_seeker_chases';
/// ```
use how_a_mine_drifts_and_a_seeker_chases::{drift, seek};

/// What:
///     `use super::arms::{Aimed, Gunner, Stance}` brings three names of the weapons module:
///     `Aimed` is a target a weapon may be aimed at,
///     `Gunner` is what a weapon works with when the trigger is pulled,
///     and `Stance` is a plane's place,
///     movement and aim as one weapon sees it.
/// Why:
///     The enemy pulls the trigger of your own weapons in its own copy,
///     and a rival's gun asks where a shot meets a turning plane.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Aimed, Gunner, Stance } from '../arms';
/// ```
use super::arms::{Aimed, Gunner, Stance};
/// What:
///     `use super::planes::{Kind, Plane}` brings the enum of your plane kinds and the component of one plane.
/// Why:
///     A rival is named for the kind of plane it copies,
///     and a prism aims its beam using your planes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind, Plane } from '../planes';
/// ```
use super::planes::{Kind, Plane};
/// What:
///     `use super::sights::{Gun as Barrel, between}` brings the gun-sight calculation under its new name
///     `Barrel` and the angle between two directions.
/// Why:
///     A rival's gun sight uses the same calculation you do,
///     and a wraith's nose compares two angles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Gun as Barrel, between } from '../sights';
/// ```
use super::sights::{Gun as Barrel, between};
/// What:
///     `use super::sites::Sites` brings the resource that says which buildings still stand and which pads are open.
/// Why:
///     A crystal or prism dies with its building,
///     and a ground machine asks which buildings it can drive through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Sites } from '../sites';
/// ```
use super::sites::Sites;
/// What:
///     `use super::think::{...}` brings the thinking that every machine shares:
///     the `think` module itself,
///     the dangers `Danger`,
///     your planes as `Mark` records,
///     the ten `Moves` a plane may make,
///     the line of sight `clear`,
///     the arrival time `in_sights`,
///     the two shot-meeting calculations `meet` and `meet_turning`,
///     and the scoring `prefer` and `risk`.
/// Why:
///     A machine chooses a plane to shoot,
///     a place to stand and a path that dodges what is coming with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as think from '../think';
/// import { clear, Danger, inSights, Mark, meet, meetTurning, Moves, prefer, risk } from '../think';
/// ```
use super::think::{self, Danger, Mark, Moves, clear, in_sights, meet, meet_turning, prefer, risk};
/// What:
///     `use super::weapons::{...}` brings the gun kinds `Gun`,
///     the `Shot` component,
///     the shot `Sort`,
///     the place a bomb comes down `bomb_spot`,
///     and the test `hull_near`.
/// Why:
///     A machine fires its own shots,
///     the prism checks the hull around its beam and the golem lobs shells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bombSpot, Gun, hullNear, Shot, Sort } from '../weapons';
/// ```
use super::weapons::{Gun, Shot, Sort, bomb_spot, hull_near};
/// What:
///     `use super::*;` brings every shared name of `src/game/mod.rs` into this file:
///     the resources `Clock`,
///     `Scroll`,
///     `Upgrades`,
///     `Tally` and `Stage`,
///     the `Body` component,
///     the `Pilot`,
///     `Mode` and `Step` names,
///     the message enums `Fx` and `Hit` with their `Cause` and `Short`,
///     the `in_order` helper,
///     and the names imported there from Bevy's prelude such as `App`,
///     `Commands`,
///     `Entity`,
///     `Query`,
///     `Res` and `Vec3`.
/// Why:
///     The enemy's systems take those resources and write those messages,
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
///     The code compares directions and angles without tripping on the last digit of a float.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has no trait imports; compare with Math.abs(a - b) < epsilon.
/// ```
use crate::maths::Same;
/// What:
///     `use crate::tuning::{self as t, FoeStats}` brings the tuning constants under the short name `t`
///     and the record `FoeStats` of one machine kind's numbers.
/// Why:
///     Every distance,
///     time and damage the enemy uses lives in the tuning table,
///     and `FoeStats` types the table looked up by a kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../../tuning';
/// import type { FoeStats } from '../../tuning';
/// ```
use crate::tuning::{self as t, FoeStats};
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
///     `use crate::world::level::river_x` brings the function giving the river's x at a distance along the valley.
/// Why:
///     Gunboats follow the river,
///     so their places and headings come from its curve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { riverX } from '../../world/level';
/// ```
use crate::world::level::river_x;
/// What:
///     `use crate::world::terrain::WATER` brings the height of the water surface.
/// Why:
///     A gunboat floats a little above it and checks whether a spot is wet enough to sail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WATER } from '../../world/terrain';
/// ```
use crate::world::terrain::WATER;
/// What:
///     `use std::f32::consts::{PI, TAU}` brings the constants pi and two pi.
/// Why:
///     The enemy turns angles in radians and wraps them into the full circle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PI = Math.PI;
/// const TAU = Math.PI * 2;
/// ```
use std::f32::consts::{PI, TAU};
