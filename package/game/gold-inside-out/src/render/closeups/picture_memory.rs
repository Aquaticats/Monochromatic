//! How much card memory the larger pictures need and how many layers fit.
//!
//! What:
//!     The byte size of one large-picture layer
//!     and the rule that turns a window's size and the card's free memory into a layer count.
//! Why:
//!     The game must pick a safe number of layers before it allocates the textures,
//!     and the same byte count is printed in the startup message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // bytesPerLayer(): number
//! // roomFor(full: UVec2, free: number | undefined): number
//! ```

/// What:
///     `use super::*;` brings the shared names of `src/render/closeups.rs` into scope:
///     the picture sizes `SIDE`,
///     `MIPS`,
///     `SURFACE_MIPS`,
///     `MOST` and `FEWEST` from `picture_grid`,
///     and the Bevy prelude `UVec2` type.
/// Why:
///     The layer size and the layer budget count mip levels and picture sides,
///     and the input window is a `UVec2`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SIDE, MIPS, SURFACE_MIPS, MOST, FEWEST } from './picture_grid';
/// import type { UVec2 } from 'bevy';
/// ```
use super::*;

/// Bytes on the card for one layer:
/// colours,
/// which way it all faces,
/// glow and depth.
pub(super) fn bytes() -> usize {
    let sum = |mips: usize, pixels: usize| return (0..mips).map(|m| return pixels >> (2 * m)).sum::<usize>();
    return sum(MIPS, SIDE * SIDE) + sum(SURFACE_MIPS, SIDE * SIDE / 4) * 7 / 2
}
/// How many layers to take for a picture of the game with this many pixels,
/// when this many megabytes were free before the game took any.
pub(super) fn room_for(full: UVec2, free: Option<u64>) -> usize {
    let most = match full.x {
        2400.. => MOST,
        // A smaller screen needs only the smaller ones.
        1500.. => MOST / 3,
        _ => return 0,
    };
    // The game itself, and some to spare for everything else on the screen.
    let taken = crate::cards::OWN + 95 * full.element_product() as u64 / 1_000_000 + 250;
    let fit = free.map_or(most / 2, |f| return (f.saturating_sub(taken) as usize) * 1_000_000 / bytes());
    if fit < FEWEST { return 0 } else { return fit.min(most) }
}
