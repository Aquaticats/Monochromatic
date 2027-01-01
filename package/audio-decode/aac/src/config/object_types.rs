//! What:
//!     The AAC object types,
//!     sampling-rate table and channel-count table of ISO/IEC 14496-3,
//!     with the lookups the parser and decoder share.
//!     For example sampling-frequency index 4 names 44100 Hz and channel configuration 2 names two channels.
//! Why:
//!     ADTS headers,
//!     config bytes and decoder setup all name rates and channel layouts by these small numbers,
//!     so one module owns the mappings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const aot = { AAC_MAIN: 1, /* ... */ } as const;
//! export const SAMPLE_RATES = [96000, /* ... */, 7350];
//! export function channelsForConfig(cc: number): number { /* ... */ }
//! ```

/// What:
///     The Audio Object Type numbers of ISO/IEC 14496-3 Table 1.17 that this decoder names,
///     from AAC Main and LC through HE-AAC SBR and PS up to ELD and USAC.
/// Why:
///     Bitstream fields store these numbers,
///     and naming them here lets the parser match object types without magic digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const aot = { AAC_MAIN: 1, AAC_LC: 2, /* ... */ } as const;
/// ```
pub mod aot {
    /// What:
    ///     AAC Main is object type 1 with backward prediction.
    /// Why:
    ///      It is the oldest AAC profile and this decoder rejects its predictor bit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const AAC_MAIN = 1;;
    /// ```
    pub const AAC_MAIN: u8 = 1;
    /// What:
    ///     AAC Low Complexity is object type 2 with no prediction,
    /// the ordinary music profile.
    /// Why:
    ///      Most songs and both players use AAC-LC.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const AAC_LC = 2;;
    /// ```
    pub const AAC_LC: u8 = 2;
    /// What:
    ///     AAC Scaleable Sample Rate is object type 3.
    /// Why:
    ///      It is recognised so an unsupported stream gets a clear error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const AAC_SSR = 3;;
    /// ```
    pub const AAC_SSR: u8 = 3;
    /// What:
    ///     AAC Long Term Prediction is object type 4,
    /// adding a pitch predictor.
    /// Why:
    ///      The decoder recognises it but does not reconstruct prediction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const AAC_LTP = 4;;
    /// ```
    pub const AAC_LTP: u8 = 4;
    /// What:
    ///     Spectral Band Replication is object type 5,
    /// an extension that rebuilds high frequencies.
    /// Why:
    ///      HE-AAC signals it hierarchically with this number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const SBR = 5;;
    /// ```
    pub const SBR: u8 = 5;
    /// What:
    ///     AAC Scalable is object type 6,
    /// a layered profile.
    /// Why:
    ///      It is parsed in the GA family but its layers are not decoded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const AAC_SCALABLE = 6;;
    /// ```
    pub const AAC_SCALABLE: u8 = 6;
    /// What:
    ///     Error-Resilient AAC-LC is object type 17,
    /// adding resilience flags and error protection.
    /// Why:
    ///      Low-delay-family configs name it in the GA match.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ER_AAC_LC = 17;;
    /// ```
    pub const ER_AAC_LC: u8 = 17;
    /// What:
    ///     Error-Resilient AAC-LTP is object type 19.
    /// Why:
    ///      It has the LTP predictor plus resilience flags.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ER_AAC_LTP = 19;;
    /// ```
    pub const ER_AAC_LTP: u8 = 19;
    /// What:
    ///     Error-Resilient AAC Scalable is object type 20.
    /// Why:
    ///      It shares the scalable layer field in the GA config.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ER_AAC_SCALABLE = 20;;
    /// ```
    pub const ER_AAC_SCALABLE: u8 = 20;
    /// What:
    ///     Bit-Sliced Arithmetic Coding is object type 22.
    /// Why:
    ///      An ER object type that shares the GA config fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ER_BSAC = 22;;
    /// ```
    pub const ER_BSAC: u8 = 22;
    /// What:
    ///     Error-Resilient AAC Low Delay is object type 23 with 512 or 480-sample frames.
    /// Why:
    ///      The low-delay decoder path needs its own frame length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ER_AAC_LD = 23;;
    /// ```
    pub const ER_AAC_LD: u8 = 23;
    /// What:
    ///     Parametric Stereo is object type 29,
    /// signalling SBR plus a stereo reconstruction tool.
    /// Why:
    ///      HE-AAC v2 configs wrap a mono core in PS.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const PS = 29;;
    /// ```
    pub const PS: u8 = 29;
    /// What:
    ///     Error-Resilient AAC Enhanced Low Delay is object type 39,
    /// with 512 or 480-sample frames and its own ELD config.
    /// Why:
    ///      Its low-delay SBR headers live in the ELD config block.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ER_AAC_ELD = 39;;
    /// ```
    pub const ER_AAC_ELD: u8 = 39;
    /// What:
    ///     Unified Speech and Audio Coding is object type 42,
    /// the xHE-AAC codec.
    /// Why:
    ///      It is recognised to return a clear unsupported error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const USAC = 42;;
    /// ```
    pub const USAC: u8 = 42;
}

/// What:
///     `SAMPLE_RATES` is the ISO/IEC 14496-3 sampling-frequency table for indices 0 through 12,
/// 96000 Hz down to 7350 Hz.
/// Why:
///     Every config rate index maps through this table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAMPLE_RATES = [96000, /* ... */, 7350];
/// ```
pub const SAMPLE_RATES: [u32; 13] = [
    96000, 88200, 64000, 48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000, 7350,
];

/// What:
///     `SF_INDEX_EDGES` lists the eleven rate thresholds of ISO/IEC 14496-3 Table 4.82,
///     from 92017 Hz down to 9391 Hz.
/// Why:
///     An explicit non-standard rate still needs a band-table index,
///     and the first threshold it reaches picks the nearest row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SF_INDEX_EDGES = [92017, 75132, 55426, 46009, 37566, 27713, 23004, 18783, 13856, 11502, 9391];
/// ```
const SF_INDEX_EDGES: [u32; 11] = [
    92017, 75132, 55426, 46009, 37566, 27713, 23004, 18783, 13856, 11502, 9391,
];

/// What:
///     `sf_index_for_any_rate(rate)` maps an exact standard rate to its table index,
/// and any other rate to the nearest edge group from Table 4.82.
/// Why:
///     Escaped non-standard rates still need a band-table index,
/// and this picks the closest standard grouping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sfIndexForAnyRate(rate: number): number { /* exact or nearest edge */ }
/// ```
#[must_use]
pub fn sf_index_for_any_rate(rate: u32) -> u8 {
    // What:     The `for` loop walks the thirteen standard rates, comparing each with `rate`, and returns the index narrowed to `u8` on a match.
    // Why:      A standard rate has a direct index, and the loop keeps the linear cost of `position` with no captured closure.
    // In TS you'd write (pseudocode):
    // ```ts
    // const i = SAMPLE_RATES.indexOf(rate); if (i >= 0) return i;
    // ```
    for (index, &candidate) in SAMPLE_RATES.iter().enumerate() {
        if candidate == rate {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "an index into the 13-entry rate table"
            )]
            let idx = index as u8;
            return idx;
        }
    }
    #[allow(
        clippy::cast_possible_truncation,
        reason = "an index into the 11-entry edge table, or 11"
    )]
    // What:     The `for` loop finds the first edge the rate reaches and returns its index as `u8`; falling past all edges returns 11, the lowest group.
    // Why:      Every rate maps to a table row, and the loop keeps the linear scan with no captured closure.
    // In TS you'd write (pseudocode):
    // ```ts
    // const i = SF_INDEX_EDGES.findIndex((e) => rate >= e);
    // return i === -1 ? 11 : i;
    // ```
    for (index, &edge) in SF_INDEX_EDGES.iter().enumerate() {
        if rate >= edge {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "an index into the 11-entry edge table"
            )]
            let idx = index as u8;
            return idx;
        }
    }
    return 11;
}

/// What:
///     `channels_for_config(cc)` maps a channel configuration number to its channel count per ISO/IEC 14496-3 Table 1.19 and the MPEG-H additions 11 through 14.
/// Why:
///     ADTS and simple configs name channels by this number,
/// with 0 meaning unknown or a PCE supplies them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function channelsForConfig(cc: number): number { /* 1..6,7,11..14 */ }
/// ```
#[must_use]
pub fn channels_for_config(cc: u8) -> usize {
    match cc {
        1..=6 => return cc as usize,
        7 => return 8,
        11 => return 7,
        12 | 14 => return 8,
        13 => return 24,
        _ => return 0,
    }
}
