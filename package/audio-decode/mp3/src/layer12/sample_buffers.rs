use crate::frame::{
    GRANULE_LINES,
    SUBBANDS,
};

/// Subband samples of one Layer I frame,
/// `[channel][block][subband]` (Q23 integers
/// already scaled by 2^-23).
pub(super) type SbSamples = [[[f32; SUBBANDS]; 12]; 2];

/// Subband samples of one Layer II frame,
/// `[half][channel]`:
/// each half is a granule of
/// 18 blocks as the filterbank reads it,
/// the 18 samples of a subband together.
pub(super) type Halves = [[[f32; GRANULE_LINES]; 2]; 2];
