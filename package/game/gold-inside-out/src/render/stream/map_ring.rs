//! The ring of map strip slots and the bookkeeping of which strip fills each slot.
//!
//! What:
//!     The strip and slot counts,
//!     the `Ring` resource that records which map strip each slot holds,
//!     where the next strip is and how much of it is already packed,
//!     and `holds`,
//!     which answers whether a strip is on the card.
//! Why:
//!     New map rows overwrite rows that have scrolled away,
//!     so the game must know which strips are present and which slot each one occupies.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const STRIP = 64; const SLOTS = RING / STRIP; const PIECES = 8;
//! // class Ring { ... }
//! ```

/// What:
///     `use super::*;` brings the shared names of `src/render/stream.rs` into scope:
///     the map ring height `RING` from the terrain module
///     and the Bevy resource derive.
/// Why:
///     The slot count is the ring height divided by the strip height,
///     and `Ring` is a Bevy `Resource`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RING } from '../world/terrain';
/// import type { Resource } from 'bevy';
/// ```
use super::*;

/// Rows per strip.
pub(super) const STRIP: usize = 64;
/// What:
///     `SLOTS` is how many strips fit around the ring of map rows.
/// Why:
///     A slot index is always taken modulo this count to address the ring.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOTS = Math.floor(RING / STRIP);
/// ```
pub(super) const SLOTS: usize = RING / STRIP;

/// Which strip of the map each slot of the ring holds.
#[derive(Resource)]
pub struct Ring {
    /// What:
    ///     `slots` stores the strip number in each ring slot,
    ///     or `None` while that slot is being prepared or holds a strip out of view.
    /// Why:
    ///     Packing and the upload check read this array to avoid repacking strips that are already there.
    pub(super) slots: [Option<usize>; SLOTS],
    /// The strip that comes into view next,
    /// and how many of its pieces are on the card already.
    pub(super) next: Option<(usize, usize)>,
    /// Frames until the open sky is worked out again.
    pub(super) rest: u32,
    /// Where the camera was,
    /// and which way it went last.
    pub(super) y: f32,
    /// What:
    ///     `ahead` is true when the camera last moved toward higher row numbers,
    ///     so the next strip to prepare lies above the view.
    /// Why:
    ///     The ring prepares the strip the camera is moving toward first.
    pub(super) ahead: bool,
}
/// What:
///     `impl Default for Ring` creates an empty ring with no strips in view and the camera considered moving ahead.
/// Why:
///     Bevy inserts the resource before the first frame and before any map strip is packed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultRing(): Ring {
///   return { slots: Array(SLOTS).fill(undefined), next: undefined, rest: 0, y: 0, ahead: true };
/// }
/// ```
impl Default for Ring {
    /// What:
    ///     `fn default` fills every slot with `None`,
    ///     clears the pending strip and rest counter,
    ///     and sets the camera row and direction to their starting values.
    /// Why:
    ///     The first frame must see an empty ring so it packs every strip in view.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function defaultRing(): Ring { return { slots: Array(SLOTS).fill(undefined), next: undefined, rest: 0, y: 0, ahead: true }; }
    /// ```
    fn default() -> Self {
        return Self { slots: [None; SLOTS], next: None, rest: 0, y: 0.0, ahead: true }
    }
}
/// A strip is made ready in this many pieces,
/// one a frame,
/// so that no frame has to wait for a whole one.
pub(super) const PIECES: usize = 8;
/// What:
///     `impl Ring` answers questions about which strips the ring currently holds.
/// Why:
///     Packing changed terrain and open sky only into strips that are on the card,
///     because strips out of view are rebuilt when they come back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Ring {
///   holds(s: number): boolean { ... }
/// }
/// ```
impl Ring {
    /// Is this strip on the card,
    /// all of it or a part?
    pub(super) fn holds(&self, s: usize) -> bool {
        return self.slots[s % SLOTS] == Some(s) || self.next.is_some_and(|n| return n.0 == s)
    }
}
