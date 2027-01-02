//! Everything that flies through the air to hurt something,
//! and what it does when it arrives.
//! Whatever is fired keeps the movement of whoever fired it.
//!
//! The parts under `src/game/weapons/`,
//! each built on the ones before it:
//! `what_a_shot_carries.rs` holds the component `Shot` and the enum `Sort` of its kinds;
//! `what_a_shot_does_as_it_flies.rs` holds the rules a shot follows in the air,
//! its growth,
//! its bounces,
//! its fall and the hull it hits;
//! `what_pulling_the_trigger_does.rs` holds the system that fires every plane's weapon;
//! `moving_the_shots.rs` holds the system that moves every shot one step and decides what it meets;
//! `hurting_the_foes.rs` holds the system that takes the harm off the enemy's machines.

/// What:
///     `mod what_a_shot_carries;` declares the weapons part `what_a_shot_carries.rs` under `src/game/weapons/`.
/// Why:
///     The `Shot` component and the `Sort` enum of every kind of shot.
mod what_a_shot_carries;
/// What:
///     `mod what_a_shot_does_as_it_flies;` declares the weapons part `what_a_shot_does_as_it_flies.rs` under `src/game/weapons/`.
/// Why:
///     How a shot grows,
///     bounces,
///     goes through and falls,
///     and whether it touches a plane.
mod what_a_shot_does_as_it_flies;
/// What:
///     `mod what_pulling_the_trigger_does;` declares the weapons part `what_pulling_the_trigger_does.rs` under `src/game/weapons/`.
/// Why:
///     The system that fires each plane's weapon when its stick asks.
mod what_pulling_the_trigger_does;
/// What:
///     `mod moving_the_shots;` declares the weapons part `moving_the_shots.rs` under `src/game/weapons/`.
/// Why:
///     The system that moves every shot one step and decides what it meets.
mod moving_the_shots;
/// What:
///     `mod hurting_the_foes;` declares the weapons part `hurting_the_foes.rs` under `src/game/weapons/`.
/// Why:
///     The system that takes the harm off the enemy's machines and pays their gold.
mod hurting_the_foes;

/// What:
///     `pub use what_a_shot_carries::{Gun, Shot, Sort};` passes three names on from the part beside this file:
///     `Shot` is the component of one projectile in the air,
///     `Sort` says how it moves and bursts,
///     and `Gun` says which enemy gun a straight shot came from.
/// Why:
///     Other files of the game ask for these by the path `game::weapons`,
///     such as the look ahead in `src/game/ahead.rs` and the tape in `src/game/tape.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Gun, Shot, Sort } from './weapons/what_a_shot_carries';
/// ```
pub use what_a_shot_carries::{Gun, Shot, Sort};
/// What:
///     `pub use what_a_shot_does_as_it_flies::{bomb_spot, bomb_start, flame_size, glance, hull_near};` passes five names on:
///     `bomb_start` and `bomb_spot` say how a bomb leaves a plane and where it lands,
///     `flame_size` sizes a puff as it ages,
///     `glance` turns a bouncing bullet away from what it hit,
///     and `hull_near` says whether a point touches a plane.
/// Why:
///     The bombs of the Anvil,
///     the look ahead,
///     the enemy's aim in `src/game/foes.rs` and the picture in `src/show.rs` all ask for them by the path `game::weapons`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { bomb_spot, bomb_start, flame_size, glance, hull_near } from './weapons/what_a_shot_does_as_it_flies';
/// ```
pub use what_a_shot_does_as_it_flies::{bomb_spot, bomb_start, flame_size, glance, hull_near};
/// What:
///     `pub use hurting_the_foes::hurt_foes;` passes the system that takes the harm off the enemy's machines on.
/// Why:
///     The fire that spreads in `src/game/blaze.rs` runs its own step before that system,
///     so it names it by the path `game::weapons`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { hurt_foes } from './weapons/hurting_the_foes';
/// ```
pub use hurting_the_foes::hurt_foes;

/// What:
///     `use moving_the_shots::move_shots;` takes the system that moves every shot one step.
/// Why:
///     `plug` below puts it in the `Shoot` step after `fire`,
///     so a shot the trigger made leaves the muzzle in the same step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { move_shots } from './weapons/moving_the_shots';
/// ```
use moving_the_shots::move_shots;
/// What:
///     `use what_pulling_the_trigger_does::fire;` takes the system that fires each plane's weapon.
/// Why:
///     `plug` below puts it first in the `Shoot` step,
///     so a shot the trigger makes is moved by `move_shots` right after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fire } from './weapons/what_pulling_the_trigger_does';
/// ```
use what_pulling_the_trigger_does::fire;
/// What:
///     `use what_a_shot_does_as_it_flies::pierce;` takes the rule that sends a heavy shell through what it hit,
///     visible only inside `src/game/`.
/// Why:
///     `move_shots` in the part beside it asks whether the shell goes on after a hit,
///     so the rule stands once in the module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { pierce } from './weapons/what_a_shot_does_as_it_flies';
/// ```
pub(super) use what_a_shot_does_as_it_flies::pierce;

/// What:
///     `use super::arms::{Aimed, Gunner, Missiles, SITES, Swing, chase};` brings six names from `src/game/arms.rs`:
///     `Aimed` is one thing a shot may be aimed at and `Gunner` everything one shot reads,
///     `Swing` is a blade's swing under way,
///     `Missiles` and `SITES` name the Falcon's missiles and where a building's mark starts,
///     and `chase` turns a missile's way towards its target.
/// Why:
///     `fire` builds a `Gunner` and asks the plane's weapon to fill it,
///     and `move_shots` turns each missile's way with `chase`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Aimed, Gunner, Missiles, SITES, Swing, chase } from './arms';
/// ```
use super::arms::{Aimed, Gunner, Missiles, SITES, Swing, chase};
/// What:
///     `use super::blaze::{Light, Lit};` brings two names from `src/game/blaze.rs`:
///     `Lit` says what a fire is burning,
///     and `Light` is the message that starts or feeds it.
/// Why:
///     A flame in `move_shots` writes a `Light` for each thing it lights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Light, Lit } from './blaze';
/// ```
use super::blaze::{Light, Lit};
/// What:
///     `use super::foes::{Foe, turn_to};` brings two names from `src/game/foes.rs`:
///     `Foe` is the Bevy component of one enemy machine,
///     and `turn_to` turns one direction towards another by at most an angle.
/// Why:
///     `hurt_foes` takes the harm off a `Foe`,
///     and `move_shots` turns a missile with `turn_to`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Foe, turn_to } from './foes';
/// ```
use super::foes::{Foe, turn_to};
/// What:
///     `use super::planes::Plane;` brings the Bevy component with one plane's state:
///     its kind,
///     air,
///     hull,
///     fuel and what it carries.
/// Why:
///     `fire` reads each plane's kind and movement,
///     and `hull_near` and `move_shots` ask a plane how it is turned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Plane } from './planes';
/// ```
use super::planes::Plane;
/// What:
///     `use super::scars::Scar;` brings the message enum of a mark left on the ground:
///     a crater,
///     a burn,
///     or one of the others a burst or a crash leaves.
/// Why:
///     A burst on the ground,
///     a flame on the ground and a wreck that falls there write a `Scar`.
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
///     `fire` hands the state of the sites to each weapon,
///     and `move_shots` asks whether the site a shot meets still stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Sites } from './sites';
/// ```
use super::sites::Sites;
/// What:
///     `use super::sights::between;` brings the angle in degrees between two directions.
/// Why:
///     `move_shots` lets a missile follow its mark only while the plane that fired it keeps the mark within its cone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { between } from './sights';
/// ```
use super::sights::between;
/// What:
///     `use super::think::seen;` brings the list of the enemy machines a plane can see,
///     sorted in the order their numbers fall in.
/// Why:
///     `fire` hands every plane the same list of what a weapon may be aimed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { seen } from './think';
/// ```
use super::think::seen;
/// What:
///     `use super::wing::Wingman;` brings the Bevy resource that holds the second plane's stick,
///     which the computer or the player sets when the other plane does not lead.
/// Why:
///     `fire` reads the stick of the plane that does not lead from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Wingman } from './wing';
/// ```
use super::wing::Wingman;
/// What:
///     `use super::*;` brings the shared rules names of `src/game/mod.rs`:
///     the `Body` component with a thing's place and number,
///     the `Terrain` height map from `src/world/terrain.rs`,
///     the messages `Hit` and `Fx` with their kinds,
///     the resources `Pilot`,
///     `Upgrades`,
///     `Tally`,
///     `Goals` and `Wallet`,
///     the step names `Step::Shoot` and `Step::Hit`,
///     and the names imported there from Bevy's prelude,
///     such as `Entity` and `Vec3`.
/// Why:
///     The three systems here read and write those resources and messages,
///     and every part of this module names those types directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from '.';
/// ```
use super::*;
/// What:
///     `use super::wrecks::{What, Wreck};` brings two names from `src/game/wrecks.rs`:
///     `What` says what a wreck was,
///     and `Wreck` is the component of a machine that falls burning.
/// Why:
///     `hurt_foes` leaves a `Wreck` behind for every flying enemy it shoots down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Wreck, What } from './wrecks';
/// ```
use super::wrecks::{What, Wreck};
/// What:
///     `use crate::tuning as t;` gives `src/tuning.rs` the short name `t`.
///     It holds every number worth changing:
///     distances in game units (a plane is 15 wide),
///     times in seconds,
///     and speeds in units per second.
/// Why:
///     `fire` and `move_shots` take every gap,
///     speed,
///     range and harm from those shared numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// What:
///     `use crate::world::buildings::Kind as Built;` brings the enum of what kind of building a site holds,
///     under the short name `Built`.
/// Why:
///     A shot that lands on a pad does not count as a hit on a building,
///     so `move_shots` and `fire` name the pad kind of `Built`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind as Built } from '../world/buildings';
/// ```
use crate::world::buildings::Kind as Built;
/// What:
///     `use crate::world::terrain::WATER;` brings the height of the water in the valley.
/// Why:
///     A flame that comes down on water is put out,
///     and a shot that lands at or below that height makes a splash instead of a burn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WATER } from '../world/terrain';
/// ```
use crate::world::terrain::WATER;

/// What:
///     `fn plug(app: &mut App)` adds the weapon systems to the game:
///     `fire` and `move_shots` in the `Shoot` step,
///     and `hurt_foes` in the `Hit` step.
/// Why:
///     The game registers each module's systems through one function of its own,
///     and the order of the steps is set here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// app.addSystems(FixedUpdate, fire, moveShots) // in Step.Shoot
/// app.addSystems(FixedUpdate, hurtFoes)        // in Step.Hit
/// ```
pub fn plug(app: &mut App) {
    app.add_systems(FixedUpdate, (fire, move_shots).chain().in_set(Step::Shoot)).add_systems(FixedUpdate, hurt_foes.in_set(Step::Hit));
}
