//! The plugin that puts the autopilot into the game.
//!
//! What:
//!     `the_bot_plugin.rs` holds `BotPlugin`,
//!     whose build adds the bot's systems:
//!     `steer` and `tell` before the think step,
//!     and `shop` before the shop serves the player.
//! Why:
//!     Both systems run only while a `Bot` resource exists and the game is in the mode they belong to,
//!     so their conditions are set together here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class BotPlugin implements Plugin {
//!   build(app: App) {
//!     app.addSystems(FixedUpdate, [steer, tell]).before(Step.Think);
//!     app.addSystems(Update, shop).before(shop.serve);
//!   }
//! }
//! ```

/// What:
///     `use super::*;` takes the names the parent `src/game/bot.rs` holds:
///     `Bot` for the resource the systems wait for,
///     `steer` and `tell` for the flying,
///     and `shop` for the buying.
/// Why:
///     `BotPlugin::build` names those three systems and puts them in their steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bot from './index';
/// ```
use super::*;

/// The Bevy plugin that runs the autopilot:
/// it adds the systems that steer and shop.
pub struct BotPlugin;
/// What:
///     `impl Plugin for BotPlugin` registers the bot's systems:
///     `steer` and `tell` in `FixedUpdate` before the think step,
///     and `shop` in `Update` before the shop serves the player.
/// Why:
///     The bot's flying must be decided before the planes think,
///     and its buying before the player's own shop runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BotPlugin implements Plugin {
///   build(app: App) { /* add the systems with their conditions */ }
/// }
/// ```
impl Plugin for BotPlugin {
    /// Adds the bot's systems with the conditions they run under:
    /// a `Bot` resource and the mode.
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, (steer, tell).chain().before(Step::Think).before(super::tape::play).before(super::tape::record).run_if(going.and_then(resource_exists::<Bot>)))
            .add_systems(Update, shop.before(super::shop::serve).run_if(in_state(Mode::Shop).and_then(resource_exists::<Bot>)));
    }
}
