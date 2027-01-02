//! Showing and hiding the instruments with the game mode.
//!
//! What:
//!     `show_hide.rs` holds `show_hide`,
//!     which hides the plane cards and the map in the shop
//!     and hides the whole HUD on the title,
//!     won and lost screens.
//! Why:
//!     The shop covers the same screen area as the plane cards and the map,
//!     and the title and end screens hide every instrument.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function showHide(mode, root, left): void;
//! ```

/// What:
///     `use super::*;` brings three names from the parent `src/ui/hud.rs`:
///     `HudRoot`,
///     `AirOnly` and `Mode`.
/// Why:
///     `show_hide` hides the `AirOnly` nodes in the shop,
///     and the `HudRoot` node on the title and end screens,
///     according to `Mode`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AirOnly, HudRoot, Mode } from './index';
/// ```
use super::*;

/// What:
///     `show_hide` sets the visibility of the HUD root and the `AirOnly` nodes from the current game mode.
///     The root shows in `Fly`,
///     `Shop` and `Paused`,
///     and hides on the title,
///     won and lost screens.
///     `AirOnly` nodes hide in the shop and show in every other mode.
/// Why:
///     The shop covers the same screen area as the plane cards and the map,
///     so those hide while shopping,
///     while the title and end screens hide every instrument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showHide(mode: Mode, root: Query<Visibility, HudRoot>, left: Query<Visibility, AirOnly>): void {
///   // set Visibility.Hidden or Visibility.Inherited from the mode.
/// }
/// ```
pub(super) fn show_hide(mode: Res<State<Mode>>, mut root: Query<&mut Visibility, With<HudRoot>>, mut left: Query<&mut Visibility, (With<AirOnly>, Without<HudRoot>)>) {
    for mut v in &mut left {
        v.set_if_neq(if *mode.get() == Mode::Shop { Visibility::Hidden } else { Visibility::Inherited });
    }
    let on = !matches!(mode.get(), Mode::Title | Mode::Won | Mode::Lost);
    for mut v in &mut root {
        v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
}
