//! Temporal noise shaping (TNS) filter parsing (ISO/IEC 14496-3 §4.6.9.3).
//!
//! What:
//!     TNS applies a short all-pole linear filter across the frequency axis of each window to smooth
//!     quantisation noise in time.
//!     This file holds the reflection-coefficient table `TNS_PARCOR`,
//!     the parsed `Tns` and `TnsFilter` records,
//!     the step-up recursion `parcor_to_lpc`
//!     that turns reflection coefficients into filter coefficients,
//!     and `parse_tns`.
//! Why:
//!     The syntax carries quantised reflection coefficients rather than filter taps;
//!     converting them needs a recursion,
//!     and the table of 3- and 4-bit sine values must match the reference
//!     decoders bit for bit to keep the recursive filter sample-exact.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function parseTns(r: BitReader, sx: Syntax, info: IcsInfo): Tns
//! ```

/// What:
///     the bit reader the TNS parser reads fields from.
/// Why:
///     the module is split by role,
///     so each sibling lists the names it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import from ../bits.ts
/// ```
use crate::bits::BitReader;
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use crate::config::aot;
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use crate::ics::{
    IcsInfo,
    WindowSequence,
};
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use crate::{
    Error,
    Result,
};

/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use super::channel::Syntax;

/// Dequantised TNS reflection coefficients `sin(c / iqfac)` (ISO 14496-3 §4.6.9.3),
/// indexed by the raw two's-complement code,
/// for [`coef_compress·2` + `coef_res`]:
/// 3-bit,
/// 4-bit,
/// compressed 3-bit,
/// compressed 4-bit.
/// These are the 8-digit values the reference decoders tabulate (not correctly-rounded sines):
/// matching them keeps the recursive TNS filter sample-exact.
const TNS_PARCOR: [&[f32]; 4] = [
    &[
        0.0,
        0.43388373,
        0.781_831_5,
        0.974_927_9,
        -0.984_807_7,
        -0.866_025_4,
        -0.642_787_6,
        -0.34202015,
    ],
    &[
        0.0,
        0.207_911_7,
        0.40673664,
        0.58778524,
        0.743_144_8,
        0.866_025_4,
        0.95105654,
        0.994_521_9,
        -0.99573416,
        -0.961_825_6,
        -0.895_163_3,
        -0.798_017_2,
        -0.673_695_6,
        -0.52643216,
        -0.36124167,
        -0.18374951,
    ],
    &[0.0, 0.43388373, -0.642_787_6, -0.34202015],
    &[
        0.0,
        0.207_911_7,
        0.40673664,
        0.58778524,
        -0.673_695_6,
        -0.52643216,
        -0.36124167,
        -0.18374951,
    ],
];

/// One TNS filter:
/// band span,
/// order,
/// direction,
/// LPC (lpc[0] = 1).
#[derive(Clone, Default)]
pub struct TnsFilter {
    /// What:
    ///     a field of `length`:
    ///     the struct declared above it.
    /// Why:
    ///     the struct carries it between the functions that read and write that state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// field: T;
    /// ```
    pub length: usize,
    /// What:
    ///     a field of `order`:
    ///     the struct declared above it.
    /// Why:
    ///     the struct carries it between the functions that read and write that state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// field: T;
    /// ```
    pub order: usize,
    /// What:
    ///     a field of `direction`:
    ///     the struct declared above it.
    /// Why:
    ///     the struct carries it between the functions that read and write that state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// field: T;
    /// ```
    pub direction: bool,
    /// What:
    ///     a field of `lpc`:
    ///     the struct declared above it.
    /// Why:
    ///     the struct carries it between the functions that read and write that state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// field: T;
    /// ```
    pub lpc: Vec<f32>,
}

/// What:
///     a record type of this module.
/// Why:
///     several functions pass this record around.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Name = { /* fields */ };
/// ```
#[derive(Clone, Default)]
pub struct Tns {
    /// What:
    ///     a field of `present`:
    ///     the struct declared above it.
    /// Why:
    ///     the struct carries it between the functions that read and write that state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// field: T;
    /// ```
    pub present: bool,
    /// What:
    ///     a field of `windows`:
    ///     the struct declared above it.
    /// Why:
    ///     the struct carries it between the functions that read and write that state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// field: T;
    /// ```
    pub windows: Vec<Vec<TnsFilter>>,
}

/// What:
///     a function of this module.
/// Why:
///     another function here calls it for its step of decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function name(...) { /* ... */ }
/// ```
fn parcor_to_lpc(parcor: &[f32]) -> Vec<f32> {
    let order = parcor.len();
    let mut lpc = vec![0f32; order + 1];
    lpc[0] = 1.0;
    for m in 1..=order {
        let mut tmp = lpc.clone();
        for i in 1..m {
            tmp[i] = lpc[i] + parcor[m - 1] * lpc[m - i];
        }
        lpc[..m].copy_from_slice(&tmp[..m]);
        lpc[m] = parcor[m - 1];
    }
    return lpc;
}

/// What:
///     a function of this module.
/// Why:
///     another function here calls it for its step of decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function name(...) { /* ... */ }
/// ```
pub fn parse_tns(
    r: &mut BitReader,
    sx: &Syntax,
    info: &IcsInfo,
) -> Result<Tns> {
    let short = info.window_sequence == WindowSequence::EightShort;
    let max_order = if short {
        7
    } else if sx.aot == aot::AAC_MAIN {
        20
    } else {
        12
    };
    let (nf_bits, len_bits, ord_bits) = if short { (1, 4, 3) } else { (2, 6, 5) };
    let mut windows = Vec::with_capacity(info.num_windows);
    for _ in 0..info.num_windows {
        let mut filters = Vec::new();
        let n_filt = r.read_bits(nf_bits)?;
        let coef_res = if n_filt > 0 { r.read_bits(1)? } else { 0 };
        for _ in 0..n_filt {
            let length = r.read_bits(len_bits)? as usize;
            let order = r.read_bits(ord_bits)? as usize;
            if order > max_order {
                return Err(Error::invalid("aac: TNS filter order too large"));
            }
            let (mut direction, mut lpc) = (false, Vec::new());
            if order > 0 {
                direction = r.read_bool()?;
                let coef_compress = r.read_bits(1)?;
                let res_bits = 3 + coef_res;
                let coef_bits = res_bits - coef_compress;
                let table = TNS_PARCOR[2 * coef_compress as usize + coef_res as usize];
                let mut parcor = vec![0f32; order];
                for p in &mut parcor {
                    *p = table[r.read_bits(coef_bits)? as usize];
                }
                lpc = parcor_to_lpc(&parcor);
            }
            filters.push(TnsFilter {
                length,
                order,
                direction,
                lpc,
            });
        }
        windows.push(filters);
    }
    return Ok(Tns {
        present: true,
        windows,
    });
}
