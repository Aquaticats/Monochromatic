//! Putting the rules into an app and starting a fresh run.
//!
//! What:
//!     `running_the_rules.rs` holds `Untouched`,
//!     the valley as it was before the first shot,
//!     `RulesPlugin`,
//!     which adds the shared resources,
//!     the messages and the systems of the rules to a Bevy app,
//!     `one_thread`,
//!     which runs every schedule on one thread,
//!     `going`,
//!     which says whether the rules run on this step,
//!     `count_time`,
//!     which counts the steps and the seconds of the run,
//!     and `new_run`,
//!     which puts the valley and the first plane back for a fresh run.
//! Why:
//!     The rules are added to an app with or without a window,
//!     and a lost flight starts again at once from the same valley.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runningTheRules.ts: the plugin that registers the rules and the functions that start and count a run.
//! ```

/// What:
///     `use crate::world::{level::Level, terrain::Terrain};` brings two names from the valley's modules:
///     `Level` describes one stage before it is grown,
///     its ridges,
///     lakes,
///     roads and what stands on it,
///     and `Terrain` is the height map grown from it.
/// Why:
///     `RulesPlugin` grows the stage into a `Terrain`,
///     keeps the untouched one in `Untouched`,
///     and `new_run` grows a fresh `Terrain` from the `Level` in `Stage` when there is no untouched copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Level } from '../world/level';
/// import { Terrain } from '../world/terrain';
/// ```
use crate::world::{level::Level, terrain::Terrain};
/// What:
///     `SingleThreadedExecutor` is Bevy's schedule executor that runs every system of a schedule on the current thread,
///     one after another.
/// Why:
///     The rules are quick and follow each other,
///     so handing them to other threads only costs time;
///     `RulesPlugin` sets it on `FixedUpdate` and `one_thread` sets it on every schedule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SingleThreadedExecutor } from '@bevy/ecs/schedule';
/// ```
use bevy::ecs::schedule::SingleThreadedExecutor;
/// What:
///     `use bevy::prelude::*;` brings Bevy's most used names into this file:
///     `App`,
///     `Plugin`,
///     `World`,
///     `Res`,
///     `ResMut`,
///     `State`,
///     `Time`,
///     `FixedUpdate`,
///     `Startup`,
///     and the `default()` helper.
/// Why:
///     Everything here works on a Bevy `App` or `World`:
///     the plugin inserts resources and systems,
///     and the systems read and write the resources the rules share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { App, Plugin, World, Res, ResMut, State, Time, FixedUpdate, Startup } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     These names come from the parent `src/game/mod.rs`:
///     `Mode` and `Step` say what the player is doing and the order of work in a step,
///     `Pilot`,
///     `Scroll`,
///     `Clock`,
///     `Halt`,
///     `Serial`,
///     `Upgrades`,
///     `Wallet`,
///     `Goals`,
///     `Tally`,
///     `Hangar`,
///     `Checkpoint`,
///     `Stock`,
///     `Stage`,
///     `Body`,
///     `Fx` and `Hit` are the state and messages the rules share.
/// Why:
///     `RulesPlugin` puts each of them into the app or adds its message type,
///     `new_run` puts a fresh copy of each into the world,
///     and `going` and `count_time` read `Mode`,
///     `Halt`,
///     `Goals`,
///     `Time` and `Clock`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Body, Checkpoint, Clock, Fx, Goals, Halt, Hangar, Hit, Mode, Pilot, Scroll, Serial, Stage, Step, Stock, Tally, Upgrades, Wallet } from './index';
/// ```
use super::{Body, Checkpoint, Clock, Fx, Goals, Halt, Hangar, Hit, Mode, Pilot, Scroll, Serial, Stage, Step, Stock, Tally, Upgrades, Wallet};
/// What:
///     These sibling modules hold the parts of the rules:
///     `planes` your planes,
///     `weapons` the shots,
///     `nav` the computer's flying,
///     `works` the factories,
///     `foes` the enemy machines,
///     `sites` the buildings,
///     `shop` the pads' shop,
///     `scars` the marks left on the land,
///     `blaze` the fires,
///     `wing` the other plane that follows you,
///     `wrecks` what is left of what fell,
///     and `tape` the recording and replay of keys.
/// Why:
///     `RulesPlugin` calls each module's `plug` to register its systems,
///     and `new_run` calls `sites::Sites::new`,
///     `scars::forget`,
///     `blaze::forget`,
///     `foes::muster`,
///     `planes::Plane::full` and `planes::on_pad` to set a fresh run up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as blaze from './blaze';
/// import * as foes from './foes';
/// import * as nav from './nav';
/// import * as planes from './planes';
/// import * as scars from './scars';
/// import * as shop from './shop';
/// import * as sites from './sites';
/// import * as tape from './tape';
/// import * as weapons from './weapons';
/// import * as wing from './wing';
/// import * as works from './works';
/// import * as wrecks from './wrecks';
/// ```
use super::{blaze, foes, nav, planes, scars, shop, sites, tape, weapons, wing, works, wrecks};

/// The valley as it was before anybody fought over it,
/// so that the next game starts at once.
#[derive(Resource)]
struct Untouched(/** Terrain as it was grown before the first shot kept to put fallen buildings back up. */ Terrain);

/// Runs the rules.
/// Add it to an app with or without a window.
pub struct RulesPlugin;
/// What:
///     `impl Plugin for RulesPlugin` is Bevy's way to add a set of resources,
///     messages and systems to an app under one name.
///     Its `build` method runs once while the app is put together.
/// Why:
///     The game and the headless runs both add the rules with `app.add_plugins(RulesPlugin)`,
///     so every resource and system the rules need is added in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RulesPlugin implements Plugin {
///   build(app: App): void { /* insert resources, messages and systems */ }
/// }
/// ```
impl Plugin for RulesPlugin {
    /// What:
    ///     `fn build(&self, app: &mut App)` sets the rules up in `app`:
    ///     it grows the stage's valley unless one is there already,
    ///     keeps an untouched copy of it,
    ///     inserts every shared resource,
    ///     adds the `Fx` and `Hit` messages,
    ///     sets the fixed step to sixty a second on one thread,
    ///     chains the six steps of a flight under `going`,
    ///     counts time on the last step,
    ///     and calls `plug` on every module of the rules.
    /// Why:
    ///     Every run,
    ///     the game's own and a headless one,
    ///     needs the same resources and the same order of work;
    ///     the untouched valley lets a lost flight start again without growing a new one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// build(app: App): void {
    ///   const level = Level.stageOne();
    ///   // grow the valley unless the app already has one
    ///   app.initState(Mode).insertResource(Stage(level)); // ...and the rest
    ///   app.configureSets(FixedUpdate, [Step.Think, Step.Move, Step.Shoot, Step.Hit, Step.Settle, Step.Last], going);
    ///   planes.plug(app); weapons.plug(app); // ...every module
    /// }
    /// ```
    fn build(&self, app: &mut App) {
        let level = Level::stage_one();
        if !app.world().contains_resource::<Terrain>() {
            let land = Terrain::grow(&level);
            app.insert_resource(Untouched(land.clone())).insert_resource(land);
        }
        app.init_state::<Mode>()
            .insert_resource(Stage(level))
            .insert_resource(Checkpoint(0))
            .init_resource::<Pilot>()
            .init_resource::<Scroll>()
            .init_resource::<Wallet>()
            .init_resource::<Upgrades>()
            .init_resource::<Goals>()
            .init_resource::<planes::Gone>()
            .init_resource::<Serial>()
            .init_resource::<Clock>()
            .init_resource::<Halt>()
            .init_resource::<Hangar>()
            .init_resource::<Tally>()
            .add_message::<Fx>()
            .add_message::<Hit>()
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            // The rules follow each other and are quick: handing them to other threads only costs time.
            .edit_schedule(FixedUpdate, |s| {
                s.set_executor(SingleThreadedExecutor::new());
            })
            .configure_sets(FixedUpdate, (Step::Think, Step::Move, Step::Shoot, Step::Hit, Step::Settle, Step::Last).chain().run_if(going))
            .add_systems(Startup, new_run)
            .add_systems(OnEnter(Mode::Fly), |mut halt: ResMut<Halt>| halt.0 = false)
            .add_systems(FixedUpdate, count_time.in_set(Step::Last));
        planes::plug(app);
        weapons::plug(app);
        nav::plug(app);
        works::plug(app);
        foes::plug(app);
        sites::plug(app);
        shop::plug(app);
        scars::plug(app);
        blaze::plug(app);
        wing::plug(app);
        wrecks::plug(app);
        tape::plug(app);
    }
}

/// Run everything on one thread.
/// Without a window that is several times as fast.
pub fn one_thread(app: &mut App) {
    for (_, s) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
        s.set_executor(SingleThreadedExecutor::new());
    }
}

/// The rules run while you fly,
/// and stop on the very step that ends the flight.
pub fn going(mode: Res<State<Mode>>, halt: Res<Halt>) -> bool {
    return *mode.get() == Mode::Fly && !halt.0
}

/// What:
///     `fn count_time` adds the seconds of this step to `Goals.seconds`
///     and one to the step counter `Clock.0`.
/// Why:
///     The end screen shows how long the run took and the tape records by step,
///     so both are counted here,
///     on `Step::Last` after everything else of the step has run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countTime(goals: Goals, time: Time, clock: Clock): void {
///   goals.seconds += time.deltaSecs();
///   clock.0 += 1;
/// }
/// ```
fn count_time(mut g: ResMut<Goals>, time: Res<Time>, mut clock: ResMut<Clock>) {
    g.seconds += time.delta_secs();
    clock.0 += 1;
}

/// Set up a fresh run:
/// one plane on the home pad.
pub fn new_run(world: &mut World) {
    /// What:
    ///     `use crate::tuning as t;` gives the short name `t` to the tuning module of all the game's numbers,
    ///     which is `src/tuning.rs`.
    /// Why:
    ///     `new_run` reads the goal worth of each kind of building and the number of wrecks needed to win through `t`,
    ///     and the short name keeps those two lines readable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import * as t from '../tuning';
    /// ```
    use crate::tuning as t;
    let old: Vec<Entity> = world.query_filtered::<Entity, With<Body>>().iter(world).collect();
    for e in old {
        world.despawn(e);
    }
    if !world.resource::<Terrain>().fresh() {
        // Put the fallen buildings back up and let the valley grow over.
        let grown = match world.get_resource::<Untouched>() {
            Some(land) => land.0.clone(),
            None => Terrain::grow(&world.resource::<Stage>().0),
        };
        let rows = grown.rows;
        let mut terrain = world.resource_mut::<Terrain>();
        *terrain = grown;
        terrain.changed.push([0, crate::world::terrain::MAP_W, 0, rows]);
    }
    let level = &world.resource::<Stage>().0;
    let sites = sites::Sites::new(&level.sites);
    let total = level.sites.iter().filter(|s| return t::site_stats(s.kind).goal).count() as u32;
    world.insert_resource(sites);
    world.insert_resource(Goals { total, needed: t::WRECKS_TO_WIN.min(total), ..default() });
    world.insert_resource(Wallet::default());
    world.insert_resource(Upgrades::default());
    world.insert_resource(Checkpoint(0));
    world.insert_resource(planes::Gone::default());
    world.insert_resource(Pilot::default());
    world.insert_resource(Serial::default());
    world.insert_resource(Clock::default());
    world.insert_resource(Halt::default());
    world.insert_resource(Hangar::default());
    world.insert_resource(Tally::default());
    scars::forget(world);
    blaze::forget(world);
    foes::muster(world);
    // The first plane is yours, with everything on board. After that nothing is free.
    let first = planes::Plane::full(planes::Kind::Kestrel, &Upgrades::default());
    world.resource_mut::<Upgrades>().planes[first.kind.number()] = Stock::Yours;
    planes::on_pad(world, first);
}
