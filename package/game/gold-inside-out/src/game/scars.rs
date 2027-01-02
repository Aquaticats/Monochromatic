//! Marks that fights leave on the valley.
//! Shots,
//! bombs,
//! wrecks and falling towers ask for them
//! here,
//! and they are made a few at a time,
//! so a busy moment never holds up a frame.
/// Import everything the game's rules share.
/// What:
///     This brings the shared types of the game module into scope,
///     such as `Vec3`,
///     `App`,
///     `FixedUpdate`,
///     `Step`,
///     `Terrain`,
///     `Fx`,
///     `MessageReader` and `MessageWriter`.
/// Why:
///     The marks are made in the last `Step` of play,
/// and what they set alight is shown as an `Fx`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from './mod';
/// ```
use super::*;
/// Import every number of the game under its short name.
/// What:
///     `t` is the tuning module,
///     which holds the numbers worth changing in one place.
/// Why:
///     A crater's depth is one of those numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// Import the water level of the valley.
/// What:
///     `WATER` is the height under which the ground is a river or a lake.
/// Why:
///     A crater is dug only in dry ground,
///     since water covers its bottom.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WATER } from '../world/terrain';
/// ```
use crate::world::terrain::WATER;
/// Import the growable queue that holds the marks still waiting.
/// What:
///     `VecDeque<T>` is a list that can be pushed at the back and taken from the front in constant time;
///     its siblings are `Vec<T>` (fast only at the back) and `&[T]` (borrowed and fixed in length).
/// Why:
///     Marks arrive faster than they are made and must be done in the order they arrived,
///     so a queue is needed rather than a plain list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an array with a read index, or a deque class from a library.
/// ```
use std::collections::VecDeque;

/// One mark that a fight leaves on the valley.
/// What:
///     `enum Scar` is a closed list of three choices:
///     a burn on the ground,
///     a crater in it,
///     or the dead ground around a fallen building.
/// Why:
///     The land knows how to make each of these,
///     and the rules ask for them from anywhere without touching the land directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Scar =
///   | { kind: 'Burn'; at: Vec3; r: number; heat: number }
///   | { kind: 'Crater'; at: Vec3; r: number; burn: number }
///   | { kind: 'Ash'; site: number };
/// ```
#[derive(Message, Clone, Copy, Debug)]
pub enum Scar {
    /// Black ground out to `r`.
    /// `heat` from 0 to 1;
    /// trees burn from 0.3.
    Burn { /** Centre of the black ground */ at: Vec3, /** Radius in units */ r: f32, /** How hot it still is from 0 to 1 */ heat: f32 },
    /// A crater of radius `r` in ground burnt out to `burn`.
    Crater { /** Centre of the crater */ at: Vec3, /** Radius of the hole in units */ r: f32, /** Radius of the burnt ground around it in units */ burn: f32 },
    /// Dead ground around a building that comes down.
    Ash { /** Number of the building in the level's list of sites. */ site: usize },
}

/// The marks still waiting to be made.
/// What:
///     `Waiting` is a short name for a queue of `Scar` values,
///     held as a Bevy resource,
///     so the system that makes marks can reach it.
/// Why:
///     Marks arrive faster than they are made,
///     so they wait in line here instead of slowing a frame down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Waiting = Scar[]; // a queue, oldest first
/// ```
#[derive(Resource, Default)]
pub struct Waiting(/** The marks in the order they arrived and the oldest at the front */ VecDeque<Scar>);

/// Adds the making of marks to the game.
/// What:
///     `fn plug` registers the `Scar` message,
///     creates the `Waiting` resource,
///     and adds the `mark` system to the last step of a game step.
/// Why:
///     The game's plugin calls every module's `plug` once,
///     and marks must be made after the hits that asked for them were worked out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plug(app: App): void {
///   app.addMessage(Scar);
///   app.initResource(new Waiting());
///   app.addSystems(FixedUpdate, mark, Step.Last);
/// }
/// ```
pub fn plug(app: &mut App) {
    app.add_message::<Scar>().init_resource::<Waiting>().add_systems(FixedUpdate, mark.in_set(Step::Last));
}

/// Drop what still waits,
/// for a new game.
///
/// What:
///     `fn forget` puts an empty queue into the resource and clears the `Scar` messages not yet read.
/// Why:
///     A new game must not start with the marks of the last one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forget(world: World): void {
///   world.insertResource(new Waiting());
///   world.getResource(Messages<Scar>)?.clear();
/// }
/// ```
pub fn forget(world: &mut World) {
    world.insert_resource(Waiting::default());
    if let Some(mut m) = world.get_resource_mut::<Messages<Scar>>() {
        m.clear();
    }
}

/// Makes the waiting marks a few at a time,
/// and starts trees burning down.
/// What:
///     `fn mark` is a Bevy system that takes the `Scar` messages,
///     makes as many as its budget allows,
///     and hands burning trees to the effects.
///     `asks.read()` takes each message once,
///     so nothing is made twice.
/// Why:
///     A crater costs the land far more work than a burn,
///     so a fixed budget each step keeps a busy moment from holding up a frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mark(asks: MessageReader<Scar>, waiting: ResMut<Waiting>, terrain: ResMut<Terrain>, blaze: ResMut<Blaze>, fx: MessageWriter<Fx>): void
/// ```
pub fn mark(mut asks: MessageReader<Scar>, mut waiting: ResMut<Waiting>, mut terrain: ResMut<Terrain>, mut blaze: ResMut<super::blaze::Blaze>, mut fx: MessageWriter<Fx>) {
    waiting.0.extend(asks.read().copied());
    // Work done this step: a crater costs far more than a burn.
    let mut left = 5;
    while left > 0 {
        // What: `let Some(s) = ... else { break }` takes the front mark out of the queue,
        //       and leaves the loop when the queue is empty.
        // Why:  Each mark costs some of the budget,
        //       and the rest wait for the next step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s = waiting.shift();
        // if (s === undefined) break;
        // ```
        let Some(s) = waiting.0.pop_front() else { break };
        // What: `match s` is the switch on the tag of the `Scar` enum,
        //       and each arm names the fields the chosen shape carries.
        // Why:  Each kind of mark asks the land for a different piece of work
        //       and costs a different share of the budget.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (s.kind) {
        //   case 'Burn': {
        //     left -= s.r > 9.0 ? 4 : 1;
        //     if (s.at.z > terrain.surface(s.at.truncate()) + s.r + 4.0) continue;
        //     terrain.burn(s.at.truncate(), s.r, s.heat);
        //     if (s.heat >= 0.5) blaze.spend(s.at.truncate(), s.r * 0.75);
        //     break;
        //   }
        //   ...
        // }
        // ```
        match s {
            Scar::Burn { at, r, heat } => {
                left -= if r > 9.0 { 4 } else { 1 };
                if at.z > terrain.surface(at.truncate()) + r + 4.0 {
                    continue;
                }
                terrain.burn(at.truncate(), r, heat);
                if heat >= 0.5 {
                    blaze.spend(at.truncate(), r * 0.75);
                }
            }
            Scar::Crater { at, r, burn } => {
                left -= 5;
                blaze.spend(at.truncate(), burn * 0.75);
                let ground = terrain.surface(at.truncate());
                if ground <= WATER || at.z > ground + r * 1.5 {
                    // Over water, or too high to dig.
                    terrain.burn(at.truncate(), burn, 0.9)
                } else {
                    terrain.blast(at.truncate(), r, r * t::CRATER_DEEP, burn)
                }
            }
            Scar::Ash { site } => {
                left -= 2;
                // What: `for (p, r) in terrain.ash(site)` walks a list of `(Vec3, f32)` pairs,
                //       and the loop body asks for one new burn at each of them.
                // Why:  The dead ground of a fallen building is laid down as many burns,
                //       so it waits in the same queue as every other mark.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (const [p, r] of terrain.ash(site)) {
                //   waiting.push({ kind: 'Burn', at: p.extend(0.0), r, heat: 0.95 });
                // }
                // ```
                for (p, r) in terrain.ash(site) {
                    waiting.0.push_back(Scar::Burn { at: p.extend(0.0), r, heat: 0.95 });
                }
            }
        }
    }
    // Trees burn down one after the other.
    if terrain.scars.kindling() {
        for _ in 0..2 {
            if let Some(l) = terrain.burn_down() {
                fx.write(Fx::Burn { at: l.at, tall: l.tall });
            }
        }
    }
}
