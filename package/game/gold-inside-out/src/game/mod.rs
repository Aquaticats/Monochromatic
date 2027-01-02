//! The rules of the game.
//! Nothing here draws;
//! it runs the same with or without a window.
//!
//! What:
//!     The state every rule shares:
//!     the mode and the steps of a flight,
//!     what the pilot asks for,
//!     the numbered bodies,
//!     the gold and what it bought,
//!     the goals and the counts,
//!     the checkpoint and the level,
//!     and the parts that send the rules' messages and run the rules.
//! Why:
//!     Every rule of the game works on one Bevy world,
//!     so the resources and messages they share are declared here once,
//!     and the other files of the folder import them from this module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts: the shared state types of the game rules, re-exported for every rule file.
//! ```
//!
//! The parts beside this file that came out of it,
//! each built on the ones before it:
//! `what_the_rules_send.rs` holds `Fx`,
//! `Hit` and `Short`,
//! the messages the rules send to the effects and to the player;
//! `running_the_rules.rs` holds `RulesPlugin`,
//! `one_thread`,
//! `going`,
//! `count_time` and `new_run`,
//! which put the rules into an app and start a fresh run.

/// What:
///     `pub mod ahead;` declares the module `ahead` beside this file,
///     whose code lives in `src/game/ahead.rs`.
/// Why:
///     Follows every shot,
///     beam,
///     missile and mine a pilot sees coming,
///     moment to moment,
///     so each way to fly on can be judged.
pub mod ahead;
/// What:
///     `pub mod arms;` declares the module `arms` beside this file,
///     whose code lives in `src/game/arms.rs`.
/// Why:
///     Holds what each kind of plane fights with,
///     and how a plane of that kind fights when it flies itself.
pub mod arms;
/// What:
///     `pub mod blaze;` declares the module `blaze` beside this file,
///     whose code lives in `src/game/blaze.rs`.
/// Why:
///     Runs fire that goes on burning by itself on machines,
///     buildings and the ground,
///     eating grass and trees until it runs out.
pub mod blaze;
/// What:
///     `pub mod bot;` declares the module `bot` beside this file,
///     whose code lives in `src/game/bot.rs`.
/// Why:
///     Lets the computer fly your first plane with the same keys a player has and the same view.
pub mod bot;
/// What:
///     `pub mod flight;` declares the module `flight` beside this file,
///     whose code lives in `src/game/flight.rs`.
/// Why:
///     Moves a plane by its engine,
///     its wings and the air,
///     so it answers as slowly as it is heavy.
pub mod flight;
/// What:
///     `pub mod foes;` declares the module `foes` beside this file,
///     whose code lives in `src/game/foes.rs`.
/// Why:
///     Holds the enemy's machines and how each kind thinks and fights.
pub mod foes;
/// What:
///     `pub mod nav;` declares the module `nav` beside this file,
///     whose code lives in `src/game/nav.rs`.
/// Why:
///     Finds the way for tanks and golems across the grid of the land.
pub mod nav;
/// What:
///     `pub mod pilot;` declares the module `pilot` beside this file,
///     whose code lives in `src/game/pilot.rs`.
/// Why:
///     Thinks for a plane that flies itself,
///     bringing buildings down with guns from the front and bombs from above.
pub mod pilot;
/// What:
///     `pub mod plan;` declares the module `plan` beside this file,
///     whose code lives in `src/game/plan.rs`.
/// Why:
///     Finds the order of buildings to wreck that leaves the fewest factories building for the shortest time.
pub mod plan;
/// What:
///     `pub mod planes;` declares the module `planes` beside this file,
///     whose code lives in `src/game/planes.rs`.
/// Why:
///     Holds your planes:
///     what each carries,
///     crashing,
///     landing,
///     loss and what comes after it.
pub mod planes;
/// What:
///     `pub mod scars;` declares the module `scars` beside this file,
///     whose code lives in `src/game/scars.rs`.
/// Why:
///     Makes the marks that shots,
///     bombs,
///     wrecks and falling towers leave on the valley,
///     a few at a time.
pub mod scars;
/// What:
///     `pub mod shop;` declares the module `shop` beside this file,
///     whose code lives in `src/game/shop.rs`.
/// Why:
///     Sells better gear,
///     more planes and loads on a pad,
///     and nothing there is free.
pub mod shop;
/// What:
///     `pub mod sights;` declares the module `sights` beside this file,
///     whose code lives in `src/game/sights.rs`.
/// Why:
///     Turns a plane's guns no farther than its cone,
///     for you and for the computer alike.
pub mod sights;
/// What:
///     `pub mod sites;` declares the module `sites` beside this file,
///     whose code lives in `src/game/sites.rs`.
/// Why:
///     Holds the enemy's buildings:
///     damage,
///     the fall and the gold inside.
pub mod sites;
/// What:
///     `pub mod tape;` declares the module `tape` beside this file,
///     whose code lives in `src/game/tape.rs`.
/// Why:
///     Records the keys of a game and replays them,
///     and sums up the state in one number to prove a recording.
pub mod tape;
/// What:
///     `pub mod think;` declares the module `think` beside this file,
///     whose code lives in `src/game/think.rs`.
/// Why:
///     Gives every machine and the second plane where a shot meets its target,
///     what is in the way and which way to move.
pub mod think;
/// What:
///     `pub mod weapons;` declares the module `weapons` beside this file,
///     whose code lives in `src/game/weapons.rs`.
/// Why:
///     Flies everything that hurts something through the air,
///     and does what it does when it arrives.
pub mod weapons;
/// What:
///     `pub mod wing;` declares the module `wing` beside this file,
///     whose code lives in `src/game/wing.rs`.
/// Why:
///     Flies the plane you are not flying itself,
///     with the same keys as yours.
pub mod wing;
/// What:
///     `pub mod works;` declares the module `works` beside this file,
///     whose code lives in `src/game/works.rs`.
/// Why:
///     Runs the enemy's factories,
///     which build machines from the first second on.
pub mod works;
/// What:
///     `pub mod wrecks;` declares the module `wrecks` beside this file,
///     whose code lives in `src/game/wrecks.rs`.
/// Why:
///     Lets what is shot down keep going,
///     falling and turning over until it meets the land or the water.
pub mod wrecks;
/// What:
///     `mod what_the_rules_send;` declares the part `what_the_rules_send.rs` beside this file under `src/game/`.
/// Why:
///     The messages the rules send out:
///     `Fx`,
///     `Hit` and `Short`.
mod what_the_rules_send;
/// What:
///     `mod running_the_rules;` declares the part `running_the_rules.rs` beside this file under `src/game/`.
/// Why:
///     The plugin that adds the rules to an app,
///     the function that runs them on one thread,
///     the condition that says when they run,
///     the step counter and the fresh run.
mod running_the_rules;

/// What:
///     `pub use what_the_rules_send::{Fx, Hit, Short};` passes the three names of the part
///     `src/game/what_the_rules_send.rs` on under this module.
/// Why:
///     Every rule file and the effects import `Fx`,
///     `Hit` and `Short` from `crate::game`,
///     so their paths stay as they were before the part was cut out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Fx, Hit, Short } from './what_the_rules_send';
/// ```
pub use what_the_rules_send::{Fx, Hit, Short};
/// What:
///     `pub use running_the_rules::{RulesPlugin, going, new_run, one_thread};` passes the four names
///     of the part `src/game/running_the_rules.rs` on under this module.
/// Why:
///     The game's start-up,
///     the headless runs and the tests import `RulesPlugin`,
///     `going`,
///     `new_run` and `one_thread` from `crate::game`,
///     so their paths stay as they were before the part was cut out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { RulesPlugin, going, new_run, one_thread } from './running_the_rules';
/// ```
pub use running_the_rules::{RulesPlugin, going, new_run, one_thread};

/// What:
///     `use crate::world::{level::Level, terrain::Terrain};` brings two names from the valley's modules:
///     `Level` describes one stage before it is grown,
///     its ridges,
///     lakes,
///     roads and what stands on it,
///     and `Terrain` is the height map grown from it.
/// Why:
///     `Stage` keeps the level's lists to spawn the valley again after a loss,
///     and the other rule files beside this one take `Terrain` from here through their `use super::*`,
///     so the imports the rules share stay in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Level } from '../world/level';
/// import { Terrain } from '../world/terrain';
/// ```
use crate::world::{level::Level, terrain::Terrain};
/// What:
///     `use bevy::ecs::{lifecycle::HookContext, world::DeferredWorld};` brings two names from Bevy:
///     `DeferredWorld` is a handle to the world that can change a resource but not yet spawn or despawn,
///     and `HookContext` says which entity a component hook ran for.
/// Why:
///     `number` runs as a hook when a `Body` is put in,
///     so it takes the world as a `DeferredWorld` and the entity as a `HookContext`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DeferredWorld, HookContext } from '@bevy/ecs';
/// ```
use bevy::ecs::{lifecycle::HookContext, world::DeferredWorld};
/// What:
///     `use bevy::prelude::*;` brings Bevy's most used names into this file:
///     the derives `States`,
///     `SystemSet`,
///     `Resource`,
///     `Component` and `Message`,
///     the types `Vec2`,
///     `Vec3` and `Entity`,
///     and the `default()` helper.
/// Why:
///     Every type here is a Bevy resource,
///     component or message that the rules share,
///     so each carries its derive and names entities and places in the world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Component, Entity, Message, Resource, States, SystemSet, Vec2, Vec3 } from 'bevy';
/// ```
use bevy::prelude::*;

/// What the player is doing.
#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Mode {
    /// The title screen:
    /// fly,
    /// keys,
    /// settings and quit.
    #[default]
    Title,
    /// Flying a flight over the stage.
    Fly,
    /// Standing on a pad with the shop open.
    Shop,
    /// The pause screen over a flight.
    Paused,
    /// The screen after the valley is broken and a plane has landed.
    Won,
    /// Every plane is gone,
    /// spares and all.
    Lost,
}

/// Order of work inside one step of the game.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Step {
    /// Every machine and pilot decides what to do.
    Think,
    /// Planes,
    /// shots and falling things move.
    Move,
    /// Guns fire and use up what they carry.
    Shoot,
    /// What arrived hurts what it met.
    Hit,
    /// What fell,
    /// landed or ended a flight settles.
    Settle,
    /// Counting and bookkeeping after everything else.
    Last,
}

/// What the player asks for.
/// Keys,
/// a gamepad,
/// the autopilot and the tests all write here.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq)]
pub struct Pilot {
    /// -1 left, 1 right.
    pub steer: f32,
    /// -1 dive, 1 climb.
    pub climb: f32,
    /// -1 slower, 1 faster.
    pub throttle: f32,
    /// The trigger is held.
    pub guns: bool,
    /// A bomb is asked for.
    pub bombs: bool,
    /// Where the guns should point,
    /// in degrees to the right and up.
    /// `None` is straight ahead.
    pub aim: Option<Vec2>,
    /// Set once per press;
    /// the game clears it.
    pub swap: bool,
    /// The building the computer is after while it flies your plane:
    /// its other plane helps there.
    pub prime: Option<u16>,
}

/// How far along the valley the view is.
/// It follows the plane you fly.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct Scroll {
    /// Where the middle of the view is along the valley,
    /// in world units.
    pub y: f32,
    /// The same at the step before,
    /// so drawing can glide from one frame to the next.
    pub prev: f32,
    /// Speed of the plane you fly.
    pub speed: f32,
}

/// Where a thing is now and one step ago,
/// so drawing can glide between the two.
#[derive(Component, Clone, Copy, Debug, Default)]
#[component(on_insert = number)]
pub struct Body {
    /// Where the thing is now,
    /// in world units.
    pub pos: Vec3,
    /// Where it was at the step before,
    /// so drawing can glide between the two.
    pub prev: Vec3,
    /// A number for life,
    /// given in order of arrival.
    /// The rules do their work in this order,
    /// so nothing depends on how things happen to lie in the computer's memory.
    pub id: u32,
}
/// What:
///     `impl Body` holds the two helpers that make a `Body` without naming its number:
///     `at` builds one at a place,
///     and `jump` moves it at once.
/// Why:
///     Things are spawned at a place and some are moved there by a test or the autopilot,
///     and neither wants to write the three fields by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Body {
///   static at(pos: Vec3): Body;
///   jump(pos: Vec3): void;
/// }
/// ```
impl Body {
    /// What:
    ///     `Body::at(pos)` builds a `Body` at `pos` with its previous place the same
    ///     and its arrival number left at 0.
    /// Why:
    ///     A body spawned with `Body::at` starts where it stands and at no step before,
    ///     and its number is 0 until the `number` hook sees it put in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static at(pos: Vec3): Body { return new Body(pos, pos, 0); }
    /// ```
    pub fn at(pos: Vec3) -> Self {
        return Body { pos, prev: pos, id: 0 }
    }
    /// Put it somewhere else at once.
    pub fn jump(&mut self, pos: Vec3) {
        (self.pos, self.prev) = (pos, pos);
    }
}
/// The last number given out.
#[derive(Resource, Default, Debug)]
pub struct Serial(/** The number given to the last body that arrived so far. */ pub u32);
/// What:
///     `fn number` is the hook that gives a newly inserted `Body` its arrival number:
///     it adds one to `Serial.0`,
///     and when the body has no number yet it writes that number into `Body.id`.
/// Why:
///     Every body gets its place in the order of arrival from here,
///     so the rules can sort by `Body.id` and do the same work in the same order on every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function number(world: DeferredWorld, c: HookContext): void {
///   serial.0 += 1;
///   const b = world.getMut(Body, c.entity);
///   if (b !== undefined && b.id === 0) b.id = serial.0;
/// }
/// ```
fn number(mut world: DeferredWorld, c: HookContext) {
    let next = {
        let mut s = world.resource_mut::<Serial>();
        s.0 += 1;
        s.0
    };
    if let Some(mut b) = world.get_mut::<Body>(c.entity)
        && b.id == 0
    {
        b.id = next;
    }
}
/// Everything a query finds,
/// in order of arrival.
pub fn in_order<'a>(list: impl Iterator<Item = (Entity, &'a Body)>) -> Vec<Entity> {
    let mut v: Vec<(u32, Entity)> = list.map(|(e, b)| return (b.id, e)).collect();
    v.sort_unstable_by_key(|x| return x.0);
    return v.into_iter().map(|x| return x.1).collect()
}

/// Steps of play since the run began.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Clock(/** How many fixed steps have run since the last fresh run. */ pub u32);
/// Set when a step ends the flight,
/// for a landing or a loss.
/// No further step runs until the next screen is up,
/// however many steps the computer wanted to do for this picture.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct Halt(/** True from the step that ended the flight until the next screen is up. */ pub bool);

/// Planes you own that wait on the ground,
/// first bought first.
#[derive(Resource, Clone, Default, Debug)]
pub struct Hangar(/** The planes waiting on the ground in the order they were bought. */ pub Vec<planes::Plane>);
/// What brought the last plane down.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Cause {
    /// Shot down by the enemy's fire.
    #[default]
    Shots,
    /// Burnt up in a fire.
    Fire,
    /// Flew into the land.
    Land,
    /// Flew into a building.
    Tower,
    /// Fell into the water.
    Water,
    /// Flew into an enemy.
    Ram,
    /// Ran out of fuel.
    Fuel,
    /// Landed too fast on a pad.
    Skid,
    /// On the ground with an empty tank and no gold for fuel.
    Broke,
    /// In need of a pad,
    /// and all of them are used up.
    NoPad,
}

/// What the player's gold is in a run.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct Wallet {
    /// Gold in the purse now,
    /// in coins.
    pub gold: u32,
    /// Everything earned this run.
    pub earned: u32,
}

/// Where the one plane of a kind is.
/// Every kind can be bought once in a game,
/// and never comes back.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Stock {
    /// Can still be bought in the shop.
    #[default]
    ForSale,
    /// Bought and still yours.
    Yours,
    /// Bought,
    /// then lost in a flight.
    Lost,
}

/// What gold bought for the whole game:
/// upgrades,
/// counted from 0,
/// and planes.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Upgrades {
    /// By `Kind::number`.
    pub planes: [Stock; planes::MOST_KINDS],
    /// Every kind of plane has three of its own for its weapon,
    /// by `Kind::number`.
    pub arms: [[usize; 3]; planes::MOST_KINDS],
    /// Bombs upgrade:
    /// bigger blast and ready sooner,
    /// counted from 0.
    pub bombs: usize,
    /// Hull upgrade:
    /// more hull on every plane,
    /// counted from 0.
    pub hull: usize,
    /// Wings upgrade:
    /// turns and climbs quicker,
    /// counted from 0.
    pub wings: usize,
    /// Fuel,
    /// shots and bombs on board.
    pub stores: usize,
}
/// What:
///     `impl Upgrades` holds the two questions every rule asks of the bought upgrades:
///     `of` gives the three steps of a kind's weapon,
///     and `has` says whether a kind of plane is yours.
/// Why:
///     Weapons and the shop read upgrades by plane kind many times,
///     and these two helpers keep the index by `Kind::number` in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Upgrades {
///   of(k: Kind): [number, number, number];
///   has(k: Kind): boolean;
/// }
/// ```
impl Upgrades {
    /// How far the weapon of this kind of plane is.
    pub fn of(&self, k: planes::Kind) -> [usize; 3] {
        return self.arms[k.number()]
    }
    /// What:
    ///     `has(k)` says whether the kind of plane `k` was bought and not lost,
    ///     that is whether its stock is `Stock::Yours`.
    /// Why:
    ///     The shop offers only planes for sale,
    ///     and the rules ask whether a kind is yours to decide which planes can fly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// has(k: Kind): boolean { return this.planes[k.number()] === Stock.Yours; }
    /// ```
    pub fn has(&self, k: planes::Kind) -> bool {
        return self.planes[k.number()] == Stock::Yours
    }
}

/// What the run has wrecked and what it still needs.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct Goals {
    /// Buildings wrecked so far.
    pub wrecked: u32,
    /// Buildings that can be wrecked in the level.
    pub total: u32,
    /// Wrecked buildings the win needs,
    /// no more than `total`.
    pub needed: u32,
    /// Enemy machines destroyed so far.
    pub foes: u32,
    /// Your planes lost so far.
    pub planes_lost: u32,
    /// Seconds of flight the rules have counted.
    pub seconds: f32,
    /// The plane lost last,
    /// and why.
    pub last: Option<(planes::Kind, Cause)>,
}

/// Counts for the end screen,
/// and for checking how well both sides think.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq)]
pub struct Tally {
    /// Enemy shots:
    /// fired,
    /// stopped by land or walls,
    /// and those that hit a plane.
    pub foe_shots: u32,
    /// Enemy shots that stopped in land or walls.
    pub foe_blocked: u32,
    /// Enemy shots that hit a plane.
    pub foe_hits: u32,
    /// Enemy flyers that are gone,
    /// and how long they lasted in all.
    pub flyers: u32,
    /// Seconds the enemy's flyers lasted in all.
    pub flyer_seconds: f32,
    /// What the plane you fly did,
    /// and what the other one did by itself.
    pub lead: Side,
    /// What the other plane did by itself.
    pub wing: Side,
}
/// What:
///     `Side` holds what one of your two planes did in a run:
///     its shots,
///     hits,
///     bombs,
///     what it wrecked,
///     its time in the air and the damage it took.
/// Why:
///     The end screen shows both planes side by side,
///     and the trial counts compare the plane you fly with the one that flies itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Side = { shots: number; hits: number; bombs: number; bombHits: number;
///   machines: number; buildings: number; air: number; hurt: number };
/// ```
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Side {
    /// Shots fired.
    pub shots: u32,
    /// Shots that hit something.
    pub hits: u32,
    /// Bombs dropped.
    pub bombs: u32,
    /// Bombs that hit something.
    pub bomb_hits: u32,
    /// Enemy machines destroyed.
    pub machines: u32,
    /// Buildings wrecked.
    pub buildings: u32,
    /// Seconds in the air and damage taken.
    pub air: f32,
    /// Damage taken,
    /// in hull.
    pub hurt: f32,
}
/// What:
///     `impl Tally` holds `side`,
///     which picks one of the two `Side` records of the tally.
/// Why:
///     A hit knows only whether the plane you fly did it,
///     and `side` turns that into the record that has to count it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Tally {
///   side(lead: boolean): Side { return lead ? this.lead : this.wing; }
/// }
/// ```
impl Tally {
    /// What:
    ///     `side(lead)` hands back the `Side` of the plane you fly when `lead` is true,
    ///     and the `Side` of the other plane when it is false.
    /// Why:
    ///     Whoever did the hit says it in one flag,
    ///     so one call picks the record to add the count to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// side(lead: boolean): Side { return lead ? this.lead : this.wing; }
    /// ```
    pub fn side(&mut self, lead: bool) -> &mut Side {
        if lead { return &mut self.lead } else { return &mut self.wing }
    }
}
/// What:
///     `impl Goals` holds `met`,
///     which says whether the run has wrecked enough buildings to win.
/// Why:
///     Several systems ask whether the valley is broken,
///     and they must all compare the same two counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Goals {
///   met(): boolean { return this.wrecked >= this.needed; }
/// }
/// ```
impl Goals {
    /// What:
    ///     `met()` is true when the number of buildings wrecked has reached the number the win needs.
    /// Why:
    ///     The news line,
    ///     the end of the stage and the computer's plan all stop at the same moment,
    ///     and they read it here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// met(): boolean { return this.wrecked >= this.needed; }
    /// ```
    pub fn met(&self) -> bool {
        return self.wrecked >= self.needed
    }
}

/// The last pad taken:
/// where a lost flight starts again.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Checkpoint(/** Number of the pad in the level's list of sites that the next flight starts on. */ pub usize);

/// The level's lists,
/// kept for spawning again after a loss.
#[derive(Resource)]
pub struct Stage(/** The stage's level with all its sites. */ pub Level);
