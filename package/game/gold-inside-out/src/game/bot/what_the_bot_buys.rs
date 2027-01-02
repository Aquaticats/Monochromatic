//! What the autopilot spends its gold on,
//! and how it ranks it.
//!
//! What:
//!     `what_the_bot_buys.rs` holds the enum `Spend` of the two ways the bot may spend,
//!     the table `PAIRS` of how well two plane kinds do together,
//!     `goes_with` that sums a row of it,
//!     `seems` that weighs a shop offer against its price,
//!     and the constants that size a first load,
//!     a landing and a detour.
//! Why:
//!     The steering and the shop both ask what a thing is worth for its price,
//!     and they share the numbers that say when a plane is worth landing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! enum Spend { Loads, Sensible }
//! function goesWith(k: Kind, mates: Kind[]): number;
//! function seems(o: Offer, price: number, more: number, flies: Kind, styles: Styles): number;
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/bot.rs` holds:
///     `Offer` and `Kind` for the shop and the planes,
///     `Styles` for the computer's own habits with each kind,
///     and `MOST_KINDS` for how many kinds there are.
/// Why:
///     `seems` weighs a shop offer by the style of the plane that flies it,
///     and `PAIRS` is square because there are `MOST_KINDS` kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bot from './index';
/// ```
use super::*;

/// What the autopilot spends its gold on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spend {
    /// Only what the planes need to fly on.
    Loads,
    /// What pays for itself:
    /// plates,
    /// gear and a second plane once the gold allows.
    Sensible,
}

/// How well two kinds do together,
/// by `Kind::number`:
/// about a hundred for a pair that wins every whole
/// game.
/// Alone all kinds are as strong as each other,
/// but one that is quick with buildings and falls to flyers
/// wants another beside it that shoots them down.
/// Found by playing twelve games or more with each pair.
#[rustfmt::skip]
const PAIRS: [[u8; MOST_KINDS]; MOST_KINDS] = [
    [0, 103, 106, 80, 100, 93, 104, 88],
    [103, 0, 106, 85, 110, 93, 111, 51],
    [106, 106, 0, 108, 106, 107, 110, 108],
    [80, 85, 108, 0, 100, 94, 86, 67],
    [100, 110, 106, 100, 0, 103, 95, 105],
    [93, 93, 107, 94, 103, 0, 98, 88],
    [104, 111, 110, 86, 95, 98, 0, 95],
    [88, 51, 108, 67, 105, 88, 95, 0],
];
/// How well a kind goes with those you have already.
pub(super) fn goes_with(k: Kind, mates: &[Kind]) -> u32 {
    return mates.iter().map(|m| return PAIRS[k.number()][m.number()] as u32).sum()
}
/// How much each thing in the shop does for its price:
/// the less,
/// the sooner it is bought.
/// Two planes in the air
/// get far more done than one with better gear,
/// and each takes the fire off the other,
/// so the second plane
/// comes first of all.
/// After it come plates,
/// which help every plane there is or will be;
/// then a spare.
pub(super) fn seems(o: Offer, price: u32, more: usize, flies: Kind, styles: &Styles) -> f32 {
    return price as f32
        * match o {
            Offer::Plane(_) => [0.05, 0.6][more.min(1)],
            Offer::Hull => 0.4,
            Offer::Arm(k, _) => styles.0[k.number()].gear,
            Offer::Stores => styles.0[flies.number()].tanks,
            Offer::Bombs | Offer::Wings => 1.0,
        }
}
/// Fuel,
/// shots and bombs for a new plane,
/// about.
pub(super) const FIRST_LOAD: u32 = 70;
/// Gold that makes it land though nothing is missing,
/// seconds in the air before that,
/// and buildings that it
/// wants to bring down between two landings:
/// each pad takes only one.
pub(super) const WORTH_IT: u32 = 140;
/// Seconds in the air that make landing for a little gold worth it.
pub(super) const AT_WORK: f32 = 15.0;
/// Buildings it wants to bring down between two landings,
/// for each pad it has.
pub(super) const PER_PAD: u32 = 3;
/// The share of a full tank that it counts on for its work:
/// the rest takes it to the next pad.
pub(super) const TANK_USE: f32 = 0.75;
/// How far it goes out of its way for a second plane.
pub(super) const DETOUR: f32 = 400.0;
/// How full it loads before it buys a plane.
/// With a third of a load it had the second one sooner and won as often,
/// 239 of 288 games against 243,
/// but it lost more planes on the way.
pub(super) const FULL: f32 = 0.92;
