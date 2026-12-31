//! What:
//!     The two type aliases that name the intermediate arrays a frame's subband samples are read into:
//!     `SbSamples` for one Layer I frame and `Halves` for one Layer II frame.
//!     Both hold `f32` values already scaled by `2^-23` into the synthesis filterbank's range.
//! Why:
//!     The Layer I reader,
//!     the Layer II reader and the decoder all name these two shapes;
//!     keeping them in one small file avoids repeating the nested array types and keeps the
//!     readers from importing the decoder module just for a type.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type SbSamples = number[][][]; // [channel][block][subband]
//! type Halves = number[][][]; // [half][channel][subband * 18 + line]
//! ```

/// What:
///     `GRANULE_LINES` (576 = 32 subbands * 18 time lines) and `SUBBANDS` (32) are the two
///     shape constants from the frame module that the type aliases below use.
///     Their sibling `SUBBAND_LINES` (18) is used by the readers for the per-subband stride.
/// Why:
///     Naming the constants instead of the numbers 576 and 32 keeps the buffer shapes tied to
///     the rest of the decoder's geometry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GRANULE_LINES, SUBBANDS } from '../frame.ts';
/// ```
use crate::frame::{
    GRANULE_LINES,
    SUBBANDS,
};

/// What:
///     `SbSamples` is the sample buffer of one Layer I frame:
///     `[channel][time_slot][subband]`,
///     with 2 channels,
///     12 time slots and 32 subbands.
///     Each value is an `f32` subband sample already multiplied by `2^-23` from its Q23 integer.
///     `f32` is the synthesis filterbank's working type (siblings `f64` and `i32`);
///     it is `[[[f32; 32]; 12]; 2]` because it is a fixed-size stack array of 768 floats,
///     not a growable `Vec`,
///     since the frame size is constant.
/// Why:
///     Layer I has no intensity sharing outside `bound`,
///     and the synthesis block interface reads
///     this `[slot][subband]` layout directly for its 12 passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SbSamples = Float32Array[][]; // 2 x 12 x 32
/// ```
pub(super) type SbSamples = [[[f32; SUBBANDS]; 12]; 2];

/// What:
///     `Halves` is the sample buffer of one Layer II frame:
///     `[half][channel][subband * 18 + time_line]`,
///     with 2 halves (two 18-line granules),
///     2 channels and 576 values per channel-half.
///     Each value is an `f32` subband sample already scaled by `2^-23`.
///     `GRANULE_LINES` (576) is the length of one half-channel;
///     the `[half][channel]` order puts
///     the two channels of one granule together so the stereo synthesis kernel reads them as a pair.
/// Why:
///     Layer II's 36 time slots are split into two 18-line granules so they can use the same
///     polyphase synthesis entry points as Layer III,
///     and this layout matches what those entries read:
///     subband-major within each 18-line granule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Halves = Float32Array[][]; // 2 x 2 x 576
/// ```
pub(super) type Halves = [[[f32; GRANULE_LINES]; 2]; 2];
