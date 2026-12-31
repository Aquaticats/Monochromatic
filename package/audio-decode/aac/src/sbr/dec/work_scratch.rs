//! What:
//!     The scratch arrays one SBR element reuses for every frame it processes.
//!     They hold the windowed low bands (`x_low`),
//!     the raw copied high bands (`x_high`),
//!     the two inverse-filter coefficients per low band (`alpha0`,
//!     `alpha1`),
//!     and the per-envelope,
//!     per-band numbers of the gain stage
//!     (`e_origmapped`,
//!     `q_mapped`,
//!     `s_mapped`,
//!     `e_curr`,
//!     `q_m`,
//!     `s_m`,
//!     `gain`).
//!     For scale:
//!     `x_low` is 32 bands times 40 complex slots (1280 pairs,
//!     about 10 KB),
//!     `x_high` is 64 bands times 40 slots (about 20 KB),
//!     and the seven gain tables are 7 envelopes times 48 bands of `f32` (about 1.3 KB each).
//! Why:
//!     These arrays are overwritten completely every frame,
//!     so one `Work` value per element avoids allocating and zeroing tens of kilobytes every 1024 samples.
//!     It lives on the heap inside `SbrChannelState` and is taken out for the duration of `apply`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Work = {
//!   xLow: Cpx[][];
//!   xLowRows: number;
//!   xHigh: Cpx[][];
//!   alpha0: Cpx[];
//!   alpha1: Cpx[];
//!   eOrigmapped: number[][];
//!   qMapped: number[][];
//!   sMapped: boolean[][];
//!   eCurr: number[][];
//!   qM: number[][];
//!   sM: number[][];
//!   gain: number[][];
//! };
//! ```

/// What:
///     `Cpx` is the parent module's complex-number type `[f32; 2]`
///     (one real and one imaginary 32-bit float),
///     used by `x_low`,
///     `x_high`,
///     `alpha0` and `alpha1`.
/// Why:
///     The low-band window and high-band copies are QMF subband values,
///     which are complex numbers throughout the SBR decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Cpx } from '../dec.ts';
/// ```
use super::Cpx;

/// What:
///     `Work` is the record all scratch arrays of one SBR element in one frame live in.
///     `#[derive(Clone)]` asks the compiler to generate a `clone()` method that copies every field;
///     the clone is used when the whole element state is cloned.
///     `pub(super)` makes the struct visible inside the `dec` module and its submodules,
///     not to the rest of the crate.
/// Why:
///     Keeping all temporaries in one struct means the element state can hold them as one
///     `Option<Box<Work>>` value and lend them to every stage of `apply`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Work { /* fields below */ }
/// ```
#[derive(Clone)]
pub(super) struct Work {
    /// What:
    ///     `x_low` holds the low-band history read by the high-band copy:
    ///     one row per low QMF band (32 entries) and 40 time slots per row,
    ///     each a complex subband value.
    ///     `Vec<[Cpx; 40]>` is a heap-allocated,
    ///     growable array of fixed 40-entry rows;
    ///     its siblings are a flat `Vec<Cpx>` of length 32 * 40 and a fixed `[[Cpx; 40]; 32]`.
    ///     A `Vec` is used because the struct is moved into a `Box` once and the rows are indexed by band,
    ///     which the row type makes direct.
    /// Why:
    ///     The high band copies low bands from this frame and the previous 8 slots,
    ///     40 slots in total,
    ///     so the copy and its inverse filter both read this window.
    pub(super) x_low: Vec<[Cpx; 40]>,
    /// What:
    ///     `x_low_rows` counts the leading rows of `x_low` that may hold nonzero data.
    ///     `usize` is the unsigned index type matching a row count (siblings `u32` and `i32`);
    ///     it is used directly in slice bounds without a cast.
    /// Why:
    ///     `lf_gen` zeroes only the rows that an earlier frame could have written,
    ///     so this count lets it skip rows that were never touched instead of clearing all 32.
    pub(super) x_low_rows: usize,
    /// What:
    ///     `x_high` holds the raw copied high bands before gain adjustment:
    ///     64 band rows (the full synthesis range) of 40 time slots each.
    ///     It is a `Vec` of fixed rows for the same indexing reason as `x_low`.
    /// Why:
    ///     The copy stage writes high bands up to band 63 while the gain stage
    ///     reads only the active high bands `[kx, kx + m)`.
    pub(super) x_high: Vec<[Cpx; 40]>,
    /// What:
    ///     `alpha0` holds one complex inverse-filter coefficient per low band,
    ///     64 entries so no band index check is needed.
    ///     `[Cpx; 64]` is a fixed inline array (siblings `Vec<Cpx>` and a slice `&[Cpx]`);
    ///     it is small enough to live inside `Work` and its length is fixed by the QMF band count.
    /// Why:
    ///     `hf_gen` multiplies the two previous slots of a copied band by `alpha0` and `alpha1`.
    pub(super) alpha0: [Cpx; 64],
    /// What:
    ///     `alpha1` holds the second complex inverse-filter coefficient per low band,
    ///     64 fixed entries,
    ///     the same kind of array as `alpha0`.
    /// Why:
    ///     The two-tap predictor needs both coefficients for each copied band.
    pub(super) alpha1: [Cpx; 64],
    /// What:
    ///     `e_origmapped` is the target energy of each high band:
    ///     7 envelope rows (row 0 is the previous frame's last envelope) times 48 bands of `f32`,
    ///     a 32-bit float (siblings `f64` and an integer).
    ///     `[[f32; 48]; 7]` is two nested fixed inline arrays;
    ///     the siblings `Vec<Vec<f32>>` and a flat `Vec<f32>` would allocate twice or need manual index arithmetic.
    /// Why:
    ///     The payload gives one envelope value per band and envelope;
    ///     mapping writes it here and the gain computation reads it as the target loudness.
    pub(super) e_origmapped: [[f32; 48]; 7],
    /// What:
    ///     `q_mapped` is the target noise level of each high band,
    ///     7 envelope rows of 48 bands,
    ///     an array of the same shape as `e_origmapped`.
    /// Why:
    ///     Noise bands are coded separately from tonal bands;
    ///     the gain stage reads this level to scale the added noise.
    pub(super) q_mapped: [[f32; 48]; 7],
    /// What:
    ///     `s_mapped` is a boolean flag per envelope and band saying whether that band has a sinusoid added;
    ///     `bool` is Rust's one-byte truth value (siblings an integer `0`/`1` or an `Option`),
    ///     chosen because only two states exist.
    ///     The shape matches `e_origmapped`.
    /// Why:
    ///     When the flag is true the gain formula treats the band's energy as sinusoid energy instead of noise energy.
    pub(super) s_mapped: [[bool; 48]; 7],
    /// What:
    ///     `e_curr` is the measured energy of each high band before adjustment,
    ///     7 envelope rows of 48 bands,
    ///     the same shape as `e_origmapped`.
    /// Why:
    ///     The gain is the square root of target energy over this measured energy,
    ///     so the copied high band reaches the loudness the encoder coded.
    pub(super) e_curr: [[f32; 48]; 7],
    /// What:
    ///     `q_m` is the scaled noise energy per envelope and band,
    ///     7 rows of 48 bands,
    ///     same shape.
    /// Why:
    ///     The gain stage computes this noise scale once and the assembly stage reads it
    ///     for every time slot of that envelope.
    pub(super) q_m: [[f32; 48]; 7],
    /// What:
    ///     `s_m` is the scaled sinusoid amplitude per envelope and band,
    ///     7 rows of 48 bands,
    ///     same shape.
    /// Why:
    ///     When a band carries a sinusoid,
    ///     the assembly stage adds this amplitude at the band's center frequency.
    pub(super) s_m: [[f32; 48]; 7],
    /// What:
    ///     `gain` is the linear amplitude gain per envelope and band,
    ///     7 rows of 48 bands,
    ///     same shape.
    /// Why:
    ///     The assembly stage multiplies every copied high subband by this gain,
    ///     which sets its final loudness.
    pub(super) gain: [[f32; 48]; 7],
}

/// What:
///     `Work` has one method,
///     `new`,
///     which builds the struct with every array zeroed.
///     `Self` means the type the `impl` block is for,
///     here `Work`;
///     naming it avoids repeating the struct name in the constructor signature.
/// Why:
///     The decoder creates one fresh scratch value per element and never needs a parameter to build it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // constructor with no arguments, inside class Work
/// ```
impl Work {
    /// What:
    ///     `new` returns a zero-filled `Work`.
    ///     `pub(super)` keeps the constructor visible inside the `dec` module,
    ///     matching the struct's visibility.
    /// Why:
    ///     `apply` creates it lazily on the element's first SBR frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): Work
    /// ```
    pub(super) fn new() -> Self {
        // What:     `Self { ... }` constructs a `Work` struct literal with every field given.
        //           `vec![[[0.0; 2]; 40]; 32]` is the `vec!` macro: it allocates a growable array
        //           of 32 rows, each row 40 copies of the two-float array `[0.0, 0.0]`.
        //           `[[0.0; 48]; 7]` is a fixed inline array of 7 rows of 48 zeros.
        //           `false` is the boolean zero value for the flag table.
        //           `return` hands the constructed value back; the struct is `Self` because this
        //           is the constructor.
        // Why:      Every stage reads before writing only the entries it writes itself, but a
        //           fresh element starts before any stage has run, and zeros are the neutral state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   xLow: zeroRows(32, 40), xLowRows: 0, xHigh: zeroRows(64, 40),
        //   alpha0: zeroCpx(64), alpha1: zeroCpx(64),
        //   eOrigmapped: zeroTable(7, 48), qMapped: zeroTable(7, 48),
        //   sMapped: zeroFlags(7, 48), eCurr: zeroTable(7, 48),
        //   qM: zeroTable(7, 48), sM: zeroTable(7, 48), gain: zeroTable(7, 48),
        // };
        // ```
        return Self {
            x_low: vec![[[0.0; 2]; 40]; 32],
            x_low_rows: 0,
            x_high: vec![[[0.0; 2]; 40]; 64],
            alpha0: [[0.0; 2]; 64],
            alpha1: [[0.0; 2]; 64],
            e_origmapped: [[0.0; 48]; 7],
            q_mapped: [[0.0; 48]; 7],
            s_mapped: [[false; 48]; 7],
            e_curr: [[0.0; 48]; 7],
            q_m: [[0.0; 48]; 7],
            s_m: [[0.0; 48]; 7],
            gain: [[0.0; 48]; 7],
        };
    }
}
