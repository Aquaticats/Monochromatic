//! Title,
//! pause,
//! picture settings,
//! the shop on a pad,
//! and the end of the stage.
//! Every page is a short list,
//! worked with the mouse,
//! the keys,
//! a gamepad or a finger.
//!
//! The parts under `src/ui/menu/`,
//! each built on the ones before it:
//! `page_nodes.rs` holds the markers on the nodes of a page;
//! `pages_and_rows.rs` holds the page and action types,
//! the row and its builders,
//! the sheet and its wording;
//! `loading_plan.rs` holds the chosen planes and loads and their cost;
//! `what_the_menu_remembers.rs` holds what the menu keeps between frames and the plan that follows the shop;
//! `press_pages.rs` holds reading the keys,
//! gamepad,
//! mouse and touches;
//! `what_a_picked_row_does.rs` holds carrying out the actions they picked;
//! `what_a_page_shows.rs` holds building the sheet of one page;
//! `drawing_pages.rs` holds drawing the page nodes,
//! the scroll thumb and the picked row.

/// What:
///     `mod page_nodes;` declares the menu part `page_nodes.rs` under `src/ui/menu/`.
/// Why:
///     The marker components on the root,
///     rows,
///     bars,
///     sliding list and thumb of a page.
mod page_nodes;
/// What:
///     `mod pages_and_rows;` declares the menu part `pages_and_rows.rs` under `src/ui/menu/`.
/// Why:
///     The page and action enums,
///     the row and its builders,
///     the sheet and its wording helpers.
mod pages_and_rows;
/// What:
///     `mod loading_plan;` declares the menu part `loading_plan.rs` under `src/ui/menu/`.
/// Why:
///     The loading plan,
///     its cost and the way one part of it changes against the gold.
mod loading_plan;
/// What:
///     `mod what_the_menu_remembers;` declares the menu part `what_the_menu_remembers.rs` under `src/ui/menu/`.
/// Why:
///     The resource that holds the open pages and picked row,
///     and the system that keeps the plan in step with the shop.
mod what_the_menu_remembers;
/// What:
///     `mod press_pages;` declares the menu part `press_pages.rs` under `src/ui/menu/`.
/// Why:
///     The systems that open the page of the mode and read the keys,
///     gamepad,
///     mouse and touches.
mod press_pages;
/// What:
///     `mod what_a_picked_row_does;` declares the menu part `what_a_picked_row_does.rs` under `src/ui/menu/`.
/// Why:
///     The system that carries out the actions the player picked,
///     and the fixed land-detail sizes.
mod what_a_picked_row_does;
/// What:
///     `mod what_a_page_shows;` declares the menu part `what_a_page_shows.rs` under `src/ui/menu/`.
/// Why:
///     The function that builds the sheet of one page from the game state.
mod what_a_page_shows;
/// What:
///     `mod drawing_pages;` declares the menu part `drawing_pages.rs` under `src/ui/menu/`.
/// Why:
///     The systems that draw a page,
///     its scroll thumb and the picked row.
mod drawing_pages;

/// What:
///     `use super::*;` brings every name of the parent `ui` module,
///     which is `src/ui/mod.rs`.
///     That holds the shared UI colours `CREAM`,
///     `DIM`,
///     `GOLD`,
///     `TEAL`,
///     `ROSE`,
///     `INK`,
///     `INK_DEEP` and `HAIR`,
///     the helper functions `words`,
///     `plate`,
///     `icon`,
///     `track` and `write`,
///     the `Icons`,
///     `Pic` and `ScreenCamera` names,
///     and the names imported there from Bevy's prelude.
/// Why:
///     The menus match the HUD and the shop because all three use the same palette and helpers.
///     A glob import keeps the page code from repeating those long import lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as ui from './index';
/// import type { Icons, Pic } from '../render';
/// ```
use super::*;
/// What:
///     `Bot` is the Bevy resource that exists while the computer does the shopping and flying.
/// Why:
///     `press` lets the computer's own shopping run without the player's keys,
///     and `keep_plan` lets the computer choose the loads afresh instead of keeping the old plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bot } from '../game/bot';
/// ```
use crate::game::bot::Bot;
/// What:
///     Five names about planes come from `src/game/planes.rs`:
///     `KINDS` lists every plane kind,
///     `Kind` is one plane kind,
///     `Load` is the record of fuel,
///     shots,
///     bombs and hull,
///     `Plane` is the Bevy component with one plane's state,
///     and `Status` says whether it is flying,
///     parked or lost.
/// Why:
///     The shop pages name plane kinds and their pictures,
///     price and change loads,
///     and read the state of each plane on the pad.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KINDS, Load, Plane, Status, type Kind } from '../game/planes';
/// ```
use crate::game::planes::{KINDS, Kind, Load, Plane, Status};
/// What:
///     Seven names about the shop come from `src/game/shop.rs`:
///     `GEAR` lists the common upgrades for sale,
///     `Offer` is one thing the shop sells,
///     `Order` is the message enum of a choice in the shop,
///     `fill` loads planes with what the gold can buy,
///     `here` lists the planes on this pad,
///     `planes_for_sale` lists the plane kinds that can be bought,
///     and `price_of` gives the gold price of an offer.
/// Why:
///     `sheet_of` lists the gear,
///     planes and orders with their prices,
///     `act` sends orders,
///     and `keep_plan` fills or refills the plan when planes or gold change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GEAR, planesForSale, priceOf, fill, here, type Offer, type Order } from '../game/shop';
/// ```
use crate::game::shop::{GEAR, Offer, Order, fill, here, planes_for_sale, price_of};
/// What:
///     `use crate::game::*;` brings the shared game names from `src/game/mod.rs`:
///     the resources `Mode`,
///     `Wallet`,
///     `Upgrades`,
///     `Goals`,
///     `Hangar` and `Tally`,
///     the `Body` component,
///     and the message and state names `Fx`,
///     `Cause`,
///     `NextState` and `AppExit`.
/// Why:
///     The menu pages read those resources directly,
///     send mode changes and shop orders,
///     and change nothing of the rules themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as game from '../game';
/// ```
use crate::game::*;
/// What:
///     `Hand` is the resource that says which controls the player is using:
///     keys and mouse,
///     a gamepad,
///     or a touch screen.
/// Why:
///     The page text names the matching keys or buttons,
///     and a touched page gets larger rows and a sliding list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Hand } from '../input';
/// ```
use crate::input::Hand;
/// What:
///     `Quality` is the Bevy resource of picture settings:
///     the land-detail scale,
///     water reflections,
///     smooth edges,
///     steady ground and glow.
///     `Want` is the three-choice setting of `Auto`,
///     `On` or `Off`.
/// Why:
///     The Settings page shows those settings,
///     and `act` changes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Quality, Want } from '../render';
/// ```
use crate::render::{Quality, Want};
/// What:
///     `Auto` is the Bevy resource holding one Boolean,
///     true when the computer flies your plane too,
///     lands it and does the shopping.
///     `Full` is the Bevy resource holding one Boolean,
///     true when the window is full screen.
/// Why:
///     The Settings page shows and switches both,
///     and the shop hides its rows while the computer shops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Auto, Full } from '../settings';
/// ```
use crate::settings::{Auto, Full};
/// What:
///     `plane_pic` maps a plane kind to the `Pic` name of its side picture,
///     the one used for a card or a plane seen from the side.
/// Why:
///     A row about a plane shows that plane's side picture,
///     so `sheet_of` asks for it by kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planePic } from '../show';
/// ```
use crate::show::plane_pic;
/// What:
///     `t` is the game's tuning module `src/tuning.rs`,
///     renamed to a short alias.
///     It holds every number worth changing:
///     distances,
///     times,
///     speeds and the prices of upgrades,
///     bombs,
///     hull,
///     wings,
///     stores and gold paint.
/// Why:
///     The shop rows show how many upgrade steps there are and what gold paint costs,
///     rather than repeating numbers of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// What:
///     `UiGlobalTransform` is the position,
///     scale and rotation of a UI node after layout,
///     the Bevy component that tells where a row or a bar ended up on the screen.
/// Why:
///     `press` tests a cursor or finger point against the laid-out rows and bars,
///     and `share` turns a point into a place along a bar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type UiGlobalTransform = { translation: Vec2; rotation: number; scale: Vec2 };
/// ```
use bevy::ui::UiGlobalTransform;
/// What:
///     `LetterSpacing` is the Bevy text component that spreads the letters of a text apart.
/// Why:
///     The title page draws its large title with wider letter spacing,
///     so `build` inserts it there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type LetterSpacing = number; // extra pixels between letters
/// ```
use bevy::text::LetterSpacing;
/// What:
///     `Real` is the real-time clock type of `Time<Real>`,
///     which keeps counting while the game is paused,
///     unlike the game clock.
/// Why:
///     `turn` and `press` measure the wait after a page opens and the long hold on a load bar in real seconds,
///     because a paused game has no game seconds to count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Time<Real> reads the wall clock; Time<Virtual> stops when the game pauses.
/// ```
use bevy::time::Real;
/// What:
///     `PrimaryWindow` is the marker component on the main window entity.
/// Why:
///     `press` reads the cursor position from the primary window,
///     so a click lands on the same row the player sees under the pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type PrimaryWindow = Record<string, never>; // marker on the window entity
/// ```
use bevy::window::PrimaryWindow;

/// What:
///     `use page_nodes::*;` brings the markers `MenuRoot`,
///     `RowMark`,
///     `BarMark`,
///     `Slide` and `Thumb` from `src/ui/menu/page_nodes.rs`.
/// Why:
///     The parts that press and draw a page find its nodes by these markers,
///     and each part's `use super::*;` finds them here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './menu/page_nodes';
/// ```
use page_nodes::*;
/// What:
///     `use pages_and_rows::{Act, Page, Row, Sheet, Side, clock, pads, pinned, side_of};` brings `Page`,
///     `Act`,
///     `Row`,
///     `Side`,
///     `Sheet`,
///     `pads`,
///     `clock`,
///     `pinned`
///     and `side_of` from `src/ui/menu/pages_and_rows.rs`.
/// Why:
///     Every later menu part builds,
///     reads or draws a sheet,
///     and finds these names through `super::*`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './menu/pages_and_rows';
/// ```
use pages_and_rows::{Act, Page, Row, Sheet, Side, clock, pads, pinned, side_of};
/// What:
///     `use loading_plan::*;` brings `Plan`,
///     `PARTS` and `part` from `src/ui/menu/loading_plan.rs`.
/// Why:
///     `what_the_menu_remembers` keeps a plan,
///     and the page and action parts price and change its loads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './menu/loading_plan';
/// ```
use loading_plan::*;
/// What:
///     `use what_the_menu_remembers::*;` brings `Desk`,
///     `Finger` and `keep_plan` from `src/ui/menu/what_the_menu_remembers.rs`.
/// Why:
///     `plug` makes the `Desk` resource and chains `keep_plan`,
///     and the parts that read input or draw a page find `Desk` and `Finger` through `super::*`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './menu/what_the_menu_remembers';
/// ```
use what_the_menu_remembers::*;
/// What:
///     `use press_pages::*;` brings `turn` and `press` from `src/ui/menu/press_pages.rs`.
/// Why:
///     `plug` chains `turn` and `press` in the menu update systems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './menu/press_pages';
/// ```
use press_pages::*;
/// What:
///     `use what_a_picked_row_does::*;` brings the `act` system from `src/ui/menu/what_a_picked_row_does.rs`.
/// Why:
///     `plug` chains `act` in the menu update systems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './menu/what_a_picked_row_does';
/// ```
use what_a_picked_row_does::*;
/// What:
///     `use what_a_page_shows::*;` brings the `sheet_of` function from `src/ui/menu/what_a_page_shows.rs`.
/// Why:
///     `drawing_pages` builds the sheet of a page with `sheet_of` through `super::*`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './menu/what_a_page_shows';
/// ```
use what_a_page_shows::*;
/// What:
///     `use drawing_pages::*;` brings `build`,
///     `paint` and `thumb` from `src/ui/menu/drawing_pages.rs`.
/// Why:
///     `plug` chains `build`,
///     `paint` and `thumb` in the menu update systems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './menu/drawing_pages';
/// ```
use drawing_pages::*;

/// What:
///     `plug` registers the menus with a Bevy app.
///     It adds the `Desk` resource and a chain of update systems that run in order each frame:
///     `turn` opens the page of the mode,
///     `press` reads the input,
///     `act` carries out what was pressed,
///     `keep_plan` follows the shop,
///     then `build`,
///     `paint` and `thumb` draw the page.
/// Why:
///     The game needs one place that attaches all menu systems,
///     and the chain fixes their order so each frame draws from the current state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function plug(app: App): void {
///   app.resource(Desk);
///   app.update([turn, press, act, keepPlan, build, paint, thumb]);
/// }
/// ```
pub fn plug(app: &mut App) {
    app.init_resource::<Desk>().add_systems(Update, (turn, press, act, keep_plan, build, paint, thumb).chain());
}
