//! The computer flies your first plane too.
//! It presses the same keys a player has and sees what a
//! player sees:
//! it wrecks buildings,
//! lands each plane,
//! takes pads,
//! and spends the gold.
//! A setting turns it on,
//! and the tests use it to play from start to win.
//!
//! The parts under `src/game/bot/`,
//! each built on the ones before it:
//! `what_the_bot_buys.rs` holds what it spends its gold on and how it ranks the shop;
//! `the_bot_resource.rs` holds the resource `Bot` with its settings and its two small questions;
//! `flying_your_plane.rs` holds the system that fills the pilot's stick and the questions it asks;
//! `spending_the_gold.rs` holds the system that buys in the shop;
//! `the_bot_plugin.rs` holds the plugin that puts those systems into the game.

/// What:
///     `mod what_the_bot_buys;` declares the bot part `what_the_bot_buys.rs` under `src/game/bot/`.
/// Why:
///     What it spends its gold on,
///     the table of how plane kinds go together,
///     and the numbers that size a load and a landing.
mod what_the_bot_buys;
/// What:
///     `mod the_bot_resource;` declares the bot part `the_bot_resource.rs` under `src/game/bot/`.
/// Why:
///     The resource `Bot` that turns the computer on and holds what it remembers.
mod the_bot_resource;
/// What:
///     `mod flying_your_plane;` declares the bot part `flying_your_plane.rs` under `src/game/bot/`.
/// Why:
///     The system that steers the plane you fly,
///     with the questions about pads and weapons it asks.
mod flying_your_plane;
/// What:
///     `mod spending_the_gold;` declares the bot part `spending_the_gold.rs` under `src/game/bot/`.
/// Why:
///     The system that buys in the shop with the bot's gold.
mod spending_the_gold;
/// What:
///     `mod the_bot_plugin;` declares the bot part `the_bot_plugin.rs` under `src/game/bot/`.
/// Why:
///     The plugin that registers the systems the bot runs.
mod the_bot_plugin;

/// What:
///     `pub use what_the_bot_buys::Spend;` passes on the enum of the two ways the bot may spend its gold:
///     only what the planes need to fly,
///     or what pays for itself.
/// Why:
///     A setting picks the way,
///     and the tests and the trial name it by the path `game::bot`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Spend } from './bot/what_the_bot_buys';
/// ```
pub use what_the_bot_buys::Spend;
/// What:
///     `pub use the_bot_resource::Bot;` passes on the Bevy resource that lets the computer fly your plane.
/// Why:
///     `src/main.rs`,
///     `src/input.rs` and the shop menu add or read the resource by the path `game::bot`,
///     and the trial and the autoplay binary build one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Bot } from './bot/the_bot_resource';
/// ```
pub use the_bot_resource::Bot;
/// What:
///     `pub use the_bot_plugin::BotPlugin;` passes on the plugin that puts the bot's systems into the game.
/// Why:
///     `src/start.rs` adds the plugin beside every other one by the path `game::bot`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { BotPlugin } from './bot/the_bot_plugin';
/// ```
pub use the_bot_plugin::BotPlugin;

/// What:
///     `use what_the_bot_buys::{AT_WORK, DETOUR, FIRST_LOAD, FULL, PER_PAD, TANK_USE, WORTH_IT, goes_with, seems};`
///     takes nine names from the part beside this file:
///     the seven constants that size a first load,
///     a landing and a detour,
///     `goes_with` for how well a plane kind goes with those it has,
///     and `seems` for how much a shop offer does for its price.
/// Why:
///     The steering and the shop both read those numbers and sums,
///     and `Bot::wants` picks the kind that goes best with the fleet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AT_WORK, DETOUR, FIRST_LOAD, FULL, PER_PAD, TANK_USE, WORTH_IT, goes_with, seems } from './bot/what_the_bot_buys';
/// ```
use what_the_bot_buys::{AT_WORK, DETOUR, FIRST_LOAD, FULL, PER_PAD, TANK_USE, WORTH_IT, goes_with, seems};
/// What:
///     `use flying_your_plane::{steer, tell, worn};` takes three names from the part beside this file:
///     `steer` is the system that fills the pilot's stick,
///     `tell` hands what the bot is after to the pilot,
///     and `worn` says whether a visit to a pad would do a plane good.
/// Why:
///     `BotPlugin` puts `steer` and `tell` in their step,
///     and the shop asks `worn` about the other plane.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { steer, tell, worn } from './bot/flying_your_plane';
/// ```
use flying_your_plane::{steer, tell, worn};
/// What:
///     `use spending_the_gold::shop;` takes the system that buys in the shop.
/// Why:
///     `BotPlugin` puts it in `Update` before the player's own shop runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shop } from './bot/spending_the_gold';
/// ```
use spending_the_gold::shop;

/// What:
///     `use super::arms::{Feed, Look};` brings two names from `src/game/arms.rs`:
///     `Feed` says what a shot uses up,
///     and `Look` is what a self-flying plane knows when it thinks about its weapon.
/// Why:
///     The steering builds a `Look` before it asks the weapon what to shoot,
///     and asks `Feed::Fuel` whether the weapon burns the plane's own tank.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Feed, Look } from './arms';
/// ```
use super::arms::{Feed, Look};
/// What:
///     `use super::foes::Foe;` brings the Bevy component of one enemy machine:
///     its kind,
///     hull,
///     place,
///     aim and the rest of what the rules track for it.
/// Why:
///     The steering reads the enemies in sight to know what to dodge and what to hunt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Foe } from './foes';
/// ```
use super::foes::Foe;
/// What:
///     `use super::pilot::{Mind, Styles, Wish, fall_back, heavy_bomb, hunt, keeps, left, raid};` brings nine names from `src/game/pilot.rs`:
///     `Mind` is what the computer is after and what it has tried,
///     `Styles` holds its habits with each plane kind,
///     `Wish` is where it would like to be,
///     `fall_back` steers it out of trouble,
///     `heavy_bomb` sizes its bombs,
///     `hunt` picks an enemy to chase,
///     `keeps` weighs what it should keep its distance from,
///     `left` says how much of a building stands,
///     and `raid` flies it against a building.
/// Why:
///     The steering builds the pilot's wish out of those steps,
///     and the shop compares the gold it has against what a building still needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mind, Styles, Wish, fall_back, heavy_bomb, hunt, keeps, left, raid } from './pilot';
/// ```
use super::pilot::{Mind, Styles, Wish, fall_back, heavy_bomb, hunt, keeps, left, raid};
/// What:
///     `use super::planes::{KINDS, Kind, Load, MOST_KINDS, Plane, Status, closed_to, fuel_to_pad, full_hull, leak, touch_down};`
///     brings eleven names from `src/game/planes.rs`:
///     `KINDS` is every kind of plane and `Kind` the enum of them,
///     `MOST_KINDS` is how many there are,
///     `Plane` is the Bevy component of one plane and `Status` says whether it flies or is parked,
///     `Load` is a record of whole hull,
///     fuel,
///     ammo and bomb counts,
///     `closed_to` lists the pads already taken,
///     `fuel_to_pad` says how much fuel the way to the nearest pad takes,
///     `full_hull` is the hull of a kind with its hull upgrades,
///     `leak` is the fuel a plane loses in a second,
///     and `touch_down` is the stick that sets a plane down on a pad.
/// Why:
///     The bot chooses kinds to buy,
///     loads them,
///     measures whether they want a pad,
///     and sets them down with `touch_down`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KINDS, Kind, Load, MOST_KINDS, Plane, Status, closed_to, fuel_to_pad, full_hull, leak, touch_down } from './planes';
/// ```
use super::planes::{KINDS, Kind, Load, MOST_KINDS, Plane, Status, closed_to, fuel_to_pad, full_hull, leak, touch_down};
/// What:
///     `use super::shop::{Offer, Order, fill, price_of};` brings four names from `src/game/shop.rs`:
///     `Offer` is one thing the shop sells,
///     `Order` is one choice the player may make there,
///     `fill` works out the loads a list of planes can afford,
///     and `price_of` is what an offer costs.
/// Why:
///     The bot buys by writing `Order` messages,
///     and it ranks the offers by `price_of` and loads the planes with `fill`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Offer, Order, fill, price_of } from './shop';
/// ```
use super::shop::{Offer, Order, fill, price_of};
/// What:
///     `use super::sights::angles_of;` brings the sum that turns a direction into the pilot's aim angles.
/// Why:
///     The bot sets the pilot's aim where its weapon says to shoot,
///     so the same gun rules point its shots as yours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { angles_of } from './sights';
/// ```
use super::sights::angles_of;
/// What:
///     `use super::sites::Sites;` brings the Bevy resource that holds the live state of every building site:
///     its hull,
///     fall and whether a pad is still open.
/// Why:
///     The bot chooses pads that are still open and buildings that still stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Sites } from './sites';
/// ```
use super::sites::Sites;
/// What:
///     `use super::ahead::Ahead;` brings the look ahead that records what a pilot who looks sees coming:
///     the shots,
///     beams and missiles that will pass near a place.
/// Why:
///     The bot dodges shots only when a setting turns its looking up on,
///     and `Ahead::see` is what it then sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Ahead } from './ahead';
/// ```
use super::ahead::Ahead;
/// What:
///     `use super::think::{Flight, bodies, glare, seen, steer as hold, stop_at};` brings six names from `src/game/think.rs`:
///     `Flight` is how a plane flies now,
///     `bodies` is the list of moving things a pilot keeps in view,
///     `glare` is how much an enemy is in the way ahead,
///     `seen` is the list of the enemies the plane can see,
///     `steer` (under the short name `hold`) turns a wish into a stick,
///     and `stop_at` gives the speed to stop over a place.
/// Why:
///     The steering asks `Flight::of` for its plane,
///     `seen` for the enemy list,
///     and turns its wish into a stick with `hold`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Flight, bodies, glare, seen, steer as hold, stop_at } from './think';
/// ```
use super::think::{Flight, bodies, glare, seen, steer as hold, stop_at};
/// What:
///     `use super::weapons::Shot;` brings the Bevy component of one projectile in the air:
///     its sort,
///     movement,
///     harm and lifetime.
/// Why:
///     The look ahead reads every shot on its way to judge where it will be,
///     and the bot's own weapon planning is handed the shots already flying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Shot } from './weapons';
/// ```
use super::weapons::Shot;
/// What:
///     `use super::wing::{Coming, glide_home, good_bomb, on_the_way, spare_fuel};` brings five names from `src/game/wing.rs`:
///     `Coming` is the record of what is flying and falling towards a plane,
///     `glide_home` is the stick that glides a plane with a dead engine to a pad,
///     `good_bomb` says whether dropping a bomb now would do good,
///     `on_the_way` collects the shots and bombs on their way,
///     and `spare_fuel` says whether the tank has more than the way to a pad takes.
/// Why:
///     The steering glides home when the engine is out,
///     reads what is on its way into a `Look`,
///     and drops bombs only when `good_bomb` says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Coming, glide_home, good_bomb, on_the_way, spare_fuel } from './wing';
/// ```
use super::wing::{Coming, glide_home, good_bomb, on_the_way, spare_fuel};
/// What:
///     `use super::*;` brings the shared rules names of `src/game/mod.rs`:
///     the `Body` component with a thing's place and number,
///     the `Terrain` height map from `src/world/terrain.rs`,
///     the resources `Pilot`,
///     `Scroll`,
///     `Wallet`,
///     `Hangar`,
///     `Goals` and `Upgrades`,
///     the modes `Mode::Shop` and the step names `Step::Think`,
///     and the names imported there from Bevy's prelude,
///     such as `Entity`,
///     `Res` and `FixedUpdate`.
/// Why:
///     The bot's systems read and write those resources,
///     and every part of this module names those types directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from '.';
/// ```
use super::*;
/// What:
///     `use crate::tuning as t;` gives `src/tuning.rs` the short name `t`.
///     It holds every number worth changing:
///     distances in game units (a plane is 15 wide),
///     times in seconds,
///     and speeds in units per second.
/// Why:
///     The bot lands,
///     takes off,
///     buys and flies by those shared numbers,
///     such as the hull share it counts as worn.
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
///     The bot looks for pads by their building kind,
///     and names the goal buildings it wants to wreck.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind as Built } from '../world/buildings';
/// ```
use crate::world::buildings::Kind as Built;
/// What:
///     `use std::collections::VecDeque;` brings the double-ended queue of Rust's standard library,
///     which is a list that pushes and pops at either end in constant time.
/// Why:
///     The bot keeps the shop orders it still has to press in a `VecDeque`,
///     and presses them from the front while the shop adds to the back.
///     `Vec` was not chosen because removing from its front moves every other order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const todo: Order[] = []; // with shift() for the front
/// ```
use std::collections::VecDeque;
