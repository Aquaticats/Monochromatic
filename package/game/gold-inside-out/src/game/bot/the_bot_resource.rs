//! The resource that lets the computer fly your plane,
//! and what it remembers.
//!
//! What:
//!     `the_bot_resource.rs` holds the Bevy resource `Bot`:
//!     its settings,
//!     what it is after,
//!     its timers,
//!     and the shop orders it still has to press,
//!     with `Default`,
//!     `Bot::new`,
//!     `Bot::with`,
//!     `Bot::wants` and `Bot::says`.
//! Why:
//!     The plugin,
//!     the steering and the shop all read and write this one resource,
//!     and the settings and the tests build it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Bot {
//!   fleet?: Kind[]; spend: Spend; dodge: boolean; pause: number; late: number;
//!   mind: Mind; think: number; wait: number; out: number; home: boolean;
//!   asked?: [Offer, number]; todo: Order[];
//! }
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/bot.rs` holds:
///     `Kind`,
///     `KINDS` and `MOST_KINDS` for the planes it may buy,
///     `Offer` and `price_of` for what the shop sells,
///     `Mind` for what it is after,
///     `Order` for what it presses,
///     and `goes_with` of the part beside this file.
/// Why:
///     `Bot::wants` asks what the shop sells with `price_of`,
///     and picks the kind that goes best with the planes it has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bot from './index';
/// ```
use super::*;

/// Add this to let the computer fly your plane.
#[derive(Resource, Clone, Debug)]
pub struct Bot {
    /// The planes it buys,
    /// in this order.
    /// Without one it takes whatever goes best with those it has.
    pub fleet: Option<Vec<Kind>>,
    /// What it spends its gold on:
    /// only what the planes need to fly,
    /// or what pays for itself.
    pub spend: Spend,
    /// Slip away from shots.
    /// Without it the autopilot flies like somebody who never looks up.
    pub dodge: bool,
    /// Frames between two choices in the shop,
    /// so that whoever watches can follow.
    pub pause: u32,
    /// Seconds to wait before the first take-off.
    /// Only for trying out many games.
    pub late: f32,
    /// What it is after,
    /// and the seconds until it thinks over which building comes next.
    pub mind: Mind,
    /// Seconds until it thinks over which building comes next.
    pub(super) think: f32,
    /// Seconds it has waited on a pad for the first take-off.
    pub(super) wait: f32,
    /// Seconds since it took off.
    pub(super) out: f32,
    /// On the way to a pad for fuel,
    /// shots or repairs.
    pub(super) home: bool,
    /// The last thing it bought,
    /// and the gold it had before.
    pub(super) asked: Option<(Offer, u32)>,
    /// What is left to press in the shop.
    pub(super) todo: VecDeque<Order>,
}
/// What:
///     `impl Default for Bot` builds the bot `Bot::new` gives.
/// Why:
///     A Bevy resource needs a `Default`,
///     and the one bot it starts as is the one `Bot::new` describes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultBot = () => new Bot();
/// ```
impl Default for Bot {
    /// The bot `Bot::new` gives:
    /// sensible spending and dodging shots on.
    fn default() -> Self {
        return Bot::new()
    }
}
/// What:
///     `impl Bot` builds a bot:
///     `new` with the defaults,
///     and `with` that buys a chosen list of planes in order.
/// Why:
///     The resource starts as `Bot::new`,
///     and the tests and the trial play a game with a chosen fleet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Bot {
///   export function new(): Bot;
///   export function with(fleet: Kind[]): Bot;
/// }
/// ```
impl Bot {
    /// A bot with no chosen fleet,
    /// sensible spending,
    /// dodging on and six frames between shop choices.
    pub fn new() -> Self {
        return Bot { fleet: None, spend: Spend::Sensible, dodge: true, pause: 6, late: 0.0, mind: Mind::default(), think: 0.0, wait: 0.0, out: 0.0, home: false, asked: None, todo: VecDeque::new() }
    }
    /// One that buys these planes,
    /// in this order.
    /// With none it goes on alone for as long as that one lasts.
    pub fn with(fleet: &[Kind]) -> Self {
        return Bot { fleet: Some(fleet.to_vec()), ..Bot::new() }
    }
}

/// What:
///     `impl Bot` holds the two small questions about the bot:
///     `wants` gives the plane it buys next,
///     and `says` writes what it is up to in a few words.
/// Why:
///     The shop asks `wants` for the next plane,
///     and the screen and the trial read `says` to look over its shoulder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Bot {
///   export function wants(bot: Bot, mine: Kind[], up: Upgrades): Kind | undefined;
///   export function says(bot: Bot): string;
/// }
/// ```
impl Bot {
    /// The plane that it buys next,
    /// beside those it has.
    pub(super) fn wants(&self, mine: &[Kind], up: &Upgrades) -> Option<Kind> {
        let for_sale = |k: &Kind| return price_of(up, Offer::Plane(*k)).is_some();
        match &self.fleet {
            Some(l) => return l.iter().copied().find(for_sale),
            None => return KINDS.into_iter().filter(for_sale).rev().max_by_key(|&k| return goes_with(k, mine)),
        }
    }
    /// What it is up to,
    /// in a few words.
    /// For looking over its shoulder.
    pub fn says(&self) -> String {
        return format!("{}site={:?} after={} back={:.0}", if self.home { "HOME " } else { "" }, self.mind.site.unwrap_or(99), self.mind.after, self.mind.back_to.unwrap_or(0.0)).replace(' ', "_")
    }
}
