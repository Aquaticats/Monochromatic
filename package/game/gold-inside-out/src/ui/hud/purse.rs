//! The gold number,
//! the wrecked-building bar and the line of open pads.
//!
//! What:
//!     `purse.rs` holds `purse`,
//!     which eases the shown gold toward the wallet total,
//!     sets the wreck bar width and colour,
//!     and writes the gold,
//!     wreck and pad words.
//! Why:
//!     The player must see gold add up and know when landing on the goal is all that remains,
//!     or when a landing option is running out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function purse(time, wallet, goals, sites, terrain, planes, shown, bar, text): void;
//! ```

/// What:
///     `use super::*;` brings three names from the parent `src/ui/hud.rs`:
///     `Word`,
///     `WreckBar` and `write`.
/// Why:
///     `purse` writes the gold,
///     wreck and pad words by `Word` with `write`,
///     and stretches the `WreckBar`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Word, WreckBar, write } from './index';
/// ```
use super::*;

/// What:
///     `purse` refreshes the gold number,
///     the wrecked-building bar and text,
///     and the open-pads line.
///     The shown gold eases toward the wallet total at a rate of 7 per second,
///     with a 0.4 gold nudge each call,
///     and snaps to the total within one gold.
///     while the wreck bar shows the wrecked share of the goal,
///     turning teal once the goal is met.
///     The pad line turns rose when fewer pads are open than planes in the air,
///     gold when they match,
///     and cream when there are spare pads.
/// Why:
///     The player must see gold add up and know when landing on the goal is all that remains,
///     or when a landing option is running out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function purse(time, wallet, goals, sites, terrain, planes, shown, bar, text): void {
///   // ease shown toward wallet.gold, update the wreck bar and the gold, wrecks and pads words.
/// }
/// ```
#[allow(clippy::too_many_arguments)]
pub(super) fn purse(time: Res<Time>, wallet: Res<Wallet>, goals: Res<Goals>, sites: Res<Sites>, terrain: Res<Terrain>, planes: Query<&Plane>, mut shown: Local<f32>, mut bar: Query<(&mut Node, &mut BackgroundColor), With<WreckBar>>, mut text: Query<(&Word, &mut Text, &mut TextColor)>) {
    // The number runs up to what you have.
    let want = wallet.gold as f32;
    let d = want - *shown;
    *shown = if d.abs() < 1.0 { want } else { *shown + d * (1.0 - (-time.delta_secs() * 7.0).exp()) + d.signum() * 0.4 };
    let k = (goals.wrecked as f32 / goals.needed.max(1) as f32).min(1.0);
    for (mut n, mut c) in &mut bar {
        let w = percent(k * 100.0);
        if n.width != w {
            n.width = w;
            c.0 = if goals.met() { TEAL } else { ROSE };
        }
    }
    for (w, mut t, mut c) in &mut text {
        match w {
            Word::Gold => write(&mut t, &format!("{}", shown.round() as u32)),
            Word::Wrecks => {
                write(&mut t, &if goals.met() { "All wrecked, now land".to_string() } else { format!("Wrecked {} of {}", goals.wrecked, goals.needed) });
                c.0 = if goals.met() { TEAL } else { CREAM };
            }
            Word::Pads => {
                // One is needed for every plane in the air.
                let (open, air) = (sites.open_pads(&terrain), planes.iter().filter(|p| return p.flying()).count());
                write(&mut t, &if open == 1 { "1 pad open".to_string() } else { format!("{open} pads open") });
                c.0 = if open < air { ROSE } else if open == air { GOLD } else { CREAM };
            }
            _ => {}
        }
    }
}
