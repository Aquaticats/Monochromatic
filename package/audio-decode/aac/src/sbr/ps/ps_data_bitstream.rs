//! What:
//!     Reading of the `ps_data()` bitstream syntax (ISO/IEC 14496-3 section 8.4.2,
//!     the section
//!     the original file cites):
//!     the optional header with the IID and ICC modes and extension flag,
//!     the envelope count and border positions,
//!     the delta-coded IID and ICC parameters,
//!     the extension-byte walk that calls the phase-extension reader,
//!     and the check that adds
//!     a repeated last envelope when the final border stops before the frame end.
//!     A worked example:
//!     a frame with header IID mode 0 (10 bands,
//!     coarse quantization),
//!     no ICC,
//!     fixed borders
//!     with 1 envelope and 32 slots has `frame_class = 0`,
//!     `log2 = 0`,
//!     so its single border
//!     is `32 - 1 = 31`;
//!     the reader then decodes 10 IID deltas for that envelope.
//!     Since the
//!     final border already equals `slots - 1`,
//!     no repeated envelope is appended and the
//!     function reports the bits consumed.
//! Why:
//!     Every later stage reads the rows and flags this parser fills;
//!     on a malformed or excessive payload `read_data` disables PS and consumes exactly the
//!     caller's bit budget so SBR can continue decoding the rest of the element.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! enum Par { Iid, Icc, Ipd, Opd }
//! // methods of PsState
//! readData(bits: BitReader, bitsLeft: number, slots: number): number;
//! ```

/// What:
///     `SbrBook` is the SBR decoder's Huffman lookup type from `sbr::dec`:
///     it maps the next
///     bits to one decoded integer delta using its canonical entries and 9-bit fast table.
///     This file only borrows it (`&SbrBook`) to call `decode`.
/// Why:
///     PS parameters are Huffman-coded with the same canonical-code machinery as SBR,
///     so `read_par` takes a borrowed book instead of owning one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SbrBook } from '../dec.ts';
/// ```
use super::super::dec::SbrBook;

/// What:
///     `books` from the sibling `cached_codebooks` file returns the shared record of eight
///     built PS Huffman books that this file selects from by parameter kind and differential
///     direction.
/// Why:
///     The reader needs the coarse/fine IID books,
///     the ICC books and (through extensions) the
///     phase books without rebuilding them per frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { books } from './cached_codebooks.ts';
/// ```
use super::cached_codebooks::books;

/// What:
///     From the parent `ps` module this file imports the fixed shape limits `MAX_ENV` and
///     `MAX_PAR`,
///     the mode-to-band-count tables `NR_IIDICC_PAR` and `NR_IPDOPD_PAR`,
///     the
///     envelope-count table `NUM_ENV_TAB`,
///     the state type `PsState`,
///     and the three checked
///     conversions `sx32`,
///     `sx64` and `ux` that move syntax counts between `usize`,
///     `i32` and
///     `i64`.
/// Why:
///     The parser writes `PsState` rows and needs the same limits and mode tables the state
///     and mixer use,
///     so importing them keeps one source of truth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_ENV, MAX_PAR, NR_IIDICC_PAR, NR_IPDOPD_PAR, NUM_ENV_TAB, PsState,
///          sx32, sx64, ux } from '../ps.ts';
/// ```
use super::{
    MAX_ENV,
    MAX_PAR,
    NR_IIDICC_PAR,
    NR_IPDOPD_PAR,
    NUM_ENV_TAB,
    PsState,
    sx32,
    sx64,
    ux,
};

/// What:
///     `Result` is the crate's result alias `Result<T, crate::Error>`,
///     used by the two
///     methods that read bits so a truncated payload can propagate an error with `?`.
/// Why:
///     The bit reader and Huffman decoder both return this `Result`,
///     so the parser's own
///     reads compose with them without unwrapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: TypeScript throws Error instead of returning a Result.
/// ```
use crate::Result;

/// What:
///     `BitReader` is this crate's bit reservoir reader from `crate::bits`;
///     it tracks the
///     bit position and returns fields (`read_bool`,
///     `read_bits`,
///     `read_i32`,
///     `skip`).
///     The methods here take `&mut BitReader` so reading advances the caller's position.
/// Why:
///     `ps_data` arrives as a packed bit stream;
///     the reader supplies checked bit reads and
///     the position arithmetic used to report consumed bits and restore the start on error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BitReader } from '../../bits.ts';
/// ```
use crate::bits::BitReader;

/// What:
///     `Par` names the four kinds of stereo parameter this decoder stores:
///     `Iid` intensity difference,
///     `Icc` coherence,
///     `Ipd` inter-channel phase difference and
///     `Opd` overall phase difference.
///     `#[derive(Clone, Copy)]` asks the compiler to make values copyable so passing `p` by
///     value does not move state;
///     the siblings `PartialEq` or `Debug` are not needed because
///     the code only matches on the variants.
/// Why:
///     One generic `read_par` and one accessor `par` handle all four kinds;
///     the enum selects
///     which field array and which validity rule applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// enum Par { Iid, Icc, Ipd, Opd }
/// ```
#[derive(Clone, Copy)]
pub(super) enum Par {
    /// What:
    ///               `Iid` selects the intensity-difference row (`iid_par`),
    ///           limited to the
    ///           stream's `nr_iid_par` bands and checked against the quantization limit.
    /// Why:
    ///                IID carries the loudness ratio between channels.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Iid,
    /// ```
    Iid,
    /// What:
    ///               `Icc` selects the coherence row (`icc_par`),
    ///           limited to `nr_icc_par` bands and
    ///           checked to stay in 0 through 7.
    /// Why:
    ///                ICC carries how alike the two channels are.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Icc,
    /// ```
    Icc,
    /// What:
    ///               `Ipd` selects the inter-channel phase row (`ipd_par`),
    ///           limited to
    ///           `nr_ipdopd_par` bands and masked to 3 bits.
    /// Why:
    ///                IPD carries the phase difference between the two ears.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Ipd,
    /// ```
    Ipd,
    /// What:
    ///               `Opd` selects the overall phase row (`opd_par`) with the same band count and
    ///           3-bit mask as `Ipd`.
    /// Why:
    ///                OPD carries the overall phase offset that combines with IPD.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Opd,
    /// ```
    Opd,
}

/// What:
///     This `impl PsState` block adds the parameter accessor `par` and the delta-decoding
///     routine `read_par` used by both the main `ps_data` reader and the phase extension
///     reader.
/// Why:
///     All four parameter kinds share the same decoding loop;
///     one implementation selected by
///     `Par` avoids four near-identical copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods of PsState
/// par(p: Par): Int8Array[];
/// readPar(r: BitReader, p: Par, book: SbrBook, e: number, dt: boolean): boolean;
/// ```
impl PsState {
    /// What:
    ///     `par` returns a mutable reference to the chosen parameter's five-by-34 `i8` row
    ///     array in the state:
    ///     `Iid` gives `iid_par`,
    ///     `Icc` `icc_par`,
    ///     `Ipd` `ipd_par` and
    ///     `Opd` `opd_par`.
    ///     The return type `&mut [[i8; MAX_PAR]; MAX_ENV]` is a mutable borrow of the state's
    ///     fixed-size array;
    ///     `&mut` says the caller may write through it while Rust checks no
    ///     other borrow of that field is alive.
    /// Why:
    ///     `read_par` writes decoded values and reads earlier envelopes through one accessor,
    ///     so it does not repeat a four-way match for every read and write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// par(p: Par): Int8Array[] {
    ///   switch (p) {
    ///     case Par.Iid: return this.iidPar;
    ///     case Par.Icc: return this.iccPar;
    ///     case Par.Ipd: return this.ipdPar;
    ///     case Par.Opd: return this.opdPar;
    ///   }
    /// }
    /// ```
    fn par(
        &mut self,
        p: Par,
    ) -> &mut [[i8; MAX_PAR]; MAX_ENV] {
        // What:     `match p { ... }` is Rust's exhaustive pattern match on the enum; each arm
        //           returns a mutable reference to one field. `&mut self.iid_par` borrows the
        //           field mutably for the returned lifetime, and `return` ends the function with
        //           that borrow.
        // Why:      The four variants map to four field arrays, and the compiler checks every
        //           variant is covered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (p) { /* four returns as above */ }
        // ```
        match p {
            Par::Iid => return &mut self.iid_par,
            Par::Icc => return &mut self.icc_par,
            Par::Ipd => return &mut self.ipd_par,
            Par::Opd => return &mut self.opd_par,
        }
    }

    /// What:
    ///     `#[warn(...)]` raises clippy's possible-truncation,
    ///     sign-loss and wrap casts to warn
    ///     for this function,
    ///     so the intentional `as i8` storage cast is the only one that
    ///     needs its own reason attribute.
    /// Why:
    ///     The adapted PS code keeps the linter's cast checks visible;
    ///     intentional casts carry
    ///     a reason beside them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // TypeScript has no lint attributes.
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    /// What:
    ///     `read_par` delta-decodes one envelope `e` of parameter kind `p` from `r` using the
    ///     supplied Huffman book,
    ///     and answers `Result<bool>`:
    ///     `Ok(true)` when every value was
    ///     legal,
    ///     `Ok(false)` on an illegal value,
    ///     and `Err` when the bit reader or codebook
    ///     found a truncated payload.
    ///     `dt` true means each band's delta is added to the same band of the previous envelope;
    ///     false means deltas accumulate across the bands of this envelope.
    ///     Phase values are
    ///     masked to 3 bits (modulo 8);
    ///     IID and ICC are checked against their ranges.
    /// Why:
    ///     All four parameter kinds share this decoding;
    ///     a false return tells `read_data_inner`
    ///     to reject the frame and `read_data` to disable PS until a new header.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readPar(r: BitReader, p: Par, book: SbrBook, e: number, dt: boolean): boolean {
    ///   const [num, mask] = p === Par.Iid ? [this.nrIidPar, 0]
    ///     : p === Par.Icc ? [this.nrIccPar, 0]
    ///     : [this.nrIpdopdPar, 7];
    ///   const limit = 7 + 8 * this.iidQuant;
    ///   const ePrev = e > 0 ? e - 1 : Math.max(0, this.numEnvOld - 1);
    ///   let acc = 0;
    ///   for (let b = 0; b < num; b++) {
    ///     const delta = book.decode(r);
    ///     let val = dt ? this.par(p)[ePrev][b] + delta : acc + delta;
    ///     if (mask !== 0) val &= mask;
    ///     acc = val;
    ///     let bad = p === Par.Iid ? Math.abs(val) > limit
    ///       : p === Par.Icc ? !(val >= 0 && val <= 7) : false;
    ///     this.par(p)[e][b] = val; // stored as int8 like the reference
    ///     if (bad) return false;
    ///   }
    ///   return true;
    /// }
    /// ```
    pub(super) fn read_par(
        &mut self,
        r: &mut BitReader,
        p: Par,
        book: &SbrBook,
        e: usize,
        dt: bool,
    ) -> Result<bool> {
        // What:     `let (num, mask) = match p { ... };` selects the band count `num` and bit
        //           mask `mask` for this parameter kind. `(num, mask)` destructures a tuple
        //           pair; the `Par::Ipd | Par::Opd` arm uses `|` to match either variant at once.
        //           IID and ICC use mask 0 (no masking), phase uses mask 7 (three bits).
        // Why:      IID/ICC band counts come from their own mode fields, while both phase kinds
        //           share the phase band count; phase angles wrap modulo 8.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [num, mask] = matchPar(p);
        // ```
        let (num, mask) = match p {
            Par::Iid => (self.nr_iid_par, 0),
            Par::Icc => (self.nr_icc_par, 0),
            Par::Ipd | Par::Opd => (self.nr_ipdopd_par, 7),
        };
        // What:     `limit` is the legal IID magnitude: 7 for coarse quantization (`iid_quant = 0`)
        //           and 15 for fine (`iid_quant = 1`), computed as `7 + 8 * sx32(self.iid_quant)`.
        //           `sx32` turns the `usize` index into `i32` for the arithmetic.
        // Why:      A decoded IID outside this range is illegal and rejects the frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const limit = 7 + 8 * this.iidQuant;
        // ```
        let limit = 7 + 8 * sx32(self.iid_quant);
        // What:     `e_prev` is the envelope that time-differential decoding predicts from:
        //           the previous envelope `e - 1` of this frame when `e > 0`, otherwise the last
        //           envelope of the previous frame. `self.num_env_old.saturating_sub(1)` subtracts
        //           one without underflowing if the old count is zero, answering 0 in that case.
        // Why:      The first envelope has no earlier row in this frame, so it predicts from the
        //           carried-over last row; `saturating_sub` keeps an empty history from panicking.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ePrev = e > 0 ? e - 1 : Math.max(0, this.numEnvOld - 1);
        // ```
        let e_prev = if e > 0 {
            e - 1
        } else {
            self.num_env_old.saturating_sub(1)
        };
        // What:     `acc` is the running band-difference sum, an `i32` signed 32-bit integer
        //           (its siblings `i8` and `i64` differ in range; `i32` matches the delta type).
        //           It starts at zero for each envelope.
        // Why:      In frequency-differential mode each band's value is the previous band's
        //           accumulated value plus the decoded delta.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let acc = 0i32;
        // ```
        let mut acc = 0i32;
        // What:     `for b in 0..num` decodes one parameter band at a time from band 0 to
        //           `num - 1`, in the standard's band order.
        // Why:      Delta accumulation across frequency depends on the previous band's result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let b = 0; b < num; b++) {
        // ```
        for b in 0..num {
            // What:     `delta` is one decoded Huffman value: `book.decode(r)?` returns
            //           `Result<i32>` from the borrowed codebook, and `?` propagates a bad
            //           codeword or truncated read as an error while giving the value on success.
            // Why:      Each codebook entry already includes its offset, so `delta` is the signed
            //           step in parameter units.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const delta = book.decode(r);
            // ```
            let delta = book.decode(r)?;
            // What:     `val` is the reconstructed value: when `dt` is true it is the same band
            //           of the previous envelope (`i32::from(...)` widens the stored `i8`) plus
            //           `delta`; otherwise it is `acc + delta` (the previous band's value plus
            //           this delta). `let mut val` allows masking below to change it.
            // Why:      Time-differential and frequency-differential modes differ only in this
            //           base; the rest of the loop is shared.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let val = dt ? this.par(p)[ePrev][b] + delta : acc + delta;
            // ```
            let mut val = if dt {
                i32::from(self.par(p)[e_prev][b]) + delta
            } else {
                acc + delta
            };
            // What:     when `mask != 0` (the phase kinds), `val &= mask` clears all bits except
            //           the low three, wrapping the angle index modulo 8 into 0 through 7.
            // Why:      The standard's phase values are 3-bit indices on the eight-step circle.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (mask !== 0) val &= mask;
            // ```
            if mask != 0 {
                val &= mask;
            }
            // What:     `acc = val;` stores the masked value as the next band's base, even in
            //           time-differential mode where the first branch did not read `acc`.
            // Why:      Keeping `acc` current matches the reference loop and has no effect on the
            //           time-differential path's values because that path ignores `acc`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // acc = val;
            // ```
            acc = val;
            // What:     `bad` is true when the value breaks its range: IID when `val.abs() >
            //           limit`, ICC when `!(0..=7).contains(&val)` (the `0..=7` inclusive range
            //           test), and false for both phase kinds because masking already made them
            //           legal. `val.abs()` is the magnitude.
            // Why:      The frame is rejected (`Ok(false)`) if any stored value is out of range.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const bad = p === Par.Iid ? Math.abs(val) > limit
            //   : p === Par.Icc ? !(val >= 0 && val <= 7) : false;
            // ```
            let bad = match p {
                Par::Iid => val.abs() > limit,
                Par::Icc => !(0..=7).contains(&val),
                _ => false,
            };
            // What:     this comment and `#[allow(...)]` explain the cast on the next line: the
            //           reference decoder stores each value in an `int8` cell, so an out-of-range
            //           value wraps to eight bits rather than saturating, and the linter's
            //           possible-truncation warning is intentionally allowed with that reason.
            // Why:      Matching the reference's byte storage keeps bit-exact behaviour on
            //           streams whose values touch the boundary.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // Int8Array stores the value modulo 256.
            // ```
            // The stored value is an int8 in the reference decoder, so an
            // out-of-range value wraps exactly as it does there.
            #[allow(
                clippy::cast_possible_truncation,
                reason = "matches the reference decoder's int8 storage"
            )]
            // What:     `stored` is `val as i8`, the narrowing cast to signed 8-bit storage;
            //           `let` binds it for the single assignment below.
            // Why:      The state rows are `[[i8; MAX_PAR]; MAX_ENV]`, so this is the write type.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stored = val | 0; // stored in an Int8Array
            // ```
            let stored = val as i8;
            // What:     `self.par(p)[e][b] = stored;` calls the `par` accessor, indexes envelope `e`
            //           and band `b`, and writes the decoded byte into the state.
            // Why:      Later stages read these rows to build the mixing matrices.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.par(p)[e][b] = stored;
            // ```
            self.par(p)[e][b] = stored;
            // What:     `if bad { return Ok(false); }` stops at the first illegal value and
            //           returns the success-wrapped `false` flag saying the frame is invalid.
            // Why:      `read_data_inner` checks this flag and stops parsing the frame.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (bad) return false;
            // ```
            if bad {
                return Ok(false);
            }
        }
        // What:     `return Ok(true);` reports that every band of the envelope decoded within
        //           its legal range, wrapped as a successful `Result` boolean.
        // Why:      The caller proceeds to the next envelope or parameter kind only on true.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return Ok(true);
    }

    /// What:
    ///     `#[warn(...)]` raises the clippy cast lints to warnings for this function,
    ///     the same
    ///     level the other PS bitstream functions use.
    /// Why:
    ///     A new accidental cast in the parser should be visible;
    ///     intentional casts carry
    ///     reasons.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // TypeScript has no lint attributes.
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    /// What:
    ///     `read_data` parses one frame's `ps_data()` within the caller's `bits_left` budget,
    ///     records the frame's `slots` in the state and returns the number of bits consumed.
    ///     On any failure or overrun it clears the four parameter rows,
    ///     sets `start` to false
    ///     (which disables PS until the next header),
    ///     moves the reader to `start + bits_left`
    ///     and returns all of `bits_left`.
    /// Why:
    ///     The SBR caller subtracts the return value from its remaining payload bits;
    ///     reporting
    ///     the whole budget on failure keeps the outer bitstream aligned while PS stops using
    ///     the corrupt frame.
    ///     A worked example:
    ///     with `bits_left = 64`,
    ///     a valid frame that consumed 37 bits returns
    ///     37;
    ///     a frame that reads past 64 bits returns 64,
    ///     zeroes the rows and leaves the reader
    ///     at `start + 64`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readData(r: BitReader, bitsLeft: number, slots: number): number {
    ///   this.slots = slots;
    ///   const start = r.position();
    ///   const ok = this.readDataInner(r);
    ///   if (ok && r.position() - start <= bitsLeft) return r.position() - start;
    ///   this.start = false;
    ///   this.iidPar = this.iccPar = this.ipdPar = this.opdPar = zeros(5, 34);
    ///   r.setPosition(start + bitsLeft);
    ///   return bitsLeft;
    /// }
    /// ```
    pub(crate) fn read_data(
        &mut self,
        r: &mut BitReader,
        bits_left: usize,
        slots: usize,
    ) -> usize {
        // What:     `self.slots = slots;` stores the QMF slots per frame (30 or 32) from the
        //           SBR caller so the parser and later stages know the frame length.
        // Why:      Border positions and the repeated-final-envelope check compare against the
        //           frame's slot count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.slots = slots;
        // ```
        self.slots = slots;
        // What:     `start` is the bit position before parsing, a `usize` count from
        //           `r.position()`.
        // Why:      The success return is the difference from this position and the error path
        //           restores the reader to `start + bits_left`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = r.position();
        // ```
        let start = r.position();
        // What:     `match self.read_data_inner(r)` handles the `Result<bool>`: the first arm
        //           `Ok(true) if r.position() - start <= bits_left` is a match guard that
        //           accepts a successful parse only if it fit in the budget, and returns the
        //           consumed count; the `_` arm catches every other outcome (invalid data,
        //           bit-read error, or overrun). `Ok(true)` is the success variant holding true;
        //           `bits_left` is the caller's allowed bit count.
        // Why:      A frame that consumes more bits than allowed must be rejected as a whole
        //           even if its inner parser returned success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ok = this.readDataInner(r);
        // if (ok && r.position() - start <= bitsLeft) return r.position() - start;
        // // else the error block below
        // ```
        match self.read_data_inner(r) {
            Ok(true) if r.position() - start <= bits_left => return r.position() - start,
            _ => {
                // What:     this block disables PS (`self.start = false`), clears all four
                //           parameter rows to zero arrays (`[[0; MAX_PAR]; MAX_ENV]` repeats a
                //           zeroed row), and sets the reader position to `start + bits_left`;
                //           then it returns `bits_left` as the consumed count.
                // Why:      A bad frame must not keep using stale parameters, and the outer
                //           parser must find its bit position exactly at the end of this
                //           PS payload budget.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.start = false;
                // this.iidPar = zeros(...); this.iccPar = zeros(...);
                // this.ipdPar = zeros(...); this.opdPar = zeros(...);
                // r.setPosition(start + bitsLeft);
                // return bitsLeft;
                // ```
                self.start = false;
                self.iid_par = [[0; MAX_PAR]; MAX_ENV];
                self.icc_par = [[0; MAX_PAR]; MAX_ENV];
                self.ipd_par = [[0; MAX_PAR]; MAX_ENV];
                self.opd_par = [[0; MAX_PAR]; MAX_ENV];
                r.set_position(start + bits_left);
                return bits_left;
            }
        }
    }

    /// What:
    ///     `#[warn(...)]` raises the clippy cast lints to warnings for `read_data_inner`,
    ///     as for
    ///     the sibling bitstream readers.
    /// Why:
    ///     An accidental narrowing cast in the parser becomes visible.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // TypeScript has no lint attributes.
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    /// What:
    ///     `read_data_inner` parses the body of `ps_data()` and answers `Result<bool>`:
    ///     `Ok(true)` for a valid frame,
    ///     `Ok(false)` for an illegal value or header,
    ///     and `Err`
    ///     when the bit stream ends early.
    ///     It reads the optional header (IID/ICC modes and extension flag),
    ///     the envelope count
    ///     and borders,
    ///     the delta-coded IID and ICC envelopes,
    ///     the extension blocks,
    ///     and finally
    ///     appends a repeated last envelope and updates the 20/34-band flag.
    /// Why:
    ///     This fills every per-frame parameter the later stages read;
    ///     separating it from
    ///     `read_data` lets that wrapper handle the bit budget and error reset in one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readDataInner(r: BitReader): boolean {
    ///   /* reads header, envelopes, parameters, extension, repeated final envelope */
    /// }
    /// ```
    fn read_data_inner(
        &mut self,
        r: &mut BitReader,
    ) -> Result<bool> {
        // What:     `bk` borrows the cached PS codebooks record from `books()`, a shared
        //           `&'static` reference used by the IID and ICC loops below.
        // Why:      Rebuilding lookup tables per frame would waste time; one cached record is
        //           borrowed read-only.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bk = books();
        // ```
        let bk = books();
        // What:     `header = r.read_bool()?` reads the optional-header flag bit; `?` propagates
        //           a truncated read as an error and otherwise yields the `bool`.
        // Why:      A new header updates the stream's modes and band counts; a frame without one
        //           reuses the previous header's settings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const header = r.readBool();
        // ```
        let header = r.read_bool()?;
        // What:     `if header { ... }` parses the header fields only when the flag is true:
        //           the IID enable bit, and if enabled a 3-bit mode index checked against 5,
        //           the band counts from `NR_IIDICC_PAR[mode]` and `NR_IPDOPD_PAR[mode]`, the fine
        //           quantization flag `iid_quant = usize::from(mode > 2)`; then the same for ICC
        //           with `icc_mode`, and finally `enable_ext`.
        // Why:      The header sets which parameters and band counts the rest of the frame uses;
        //           an out-of-range mode (above 5) rejects the frame with `Ok(false)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (header) {
        //   this.enableIid = r.readBool();
        //   if (this.enableIid) {
        //     const mode = r.readBits(3); if (mode > 5) return false;
        //     this.nrIidPar = NR_IIDICC_PAR[mode];
        //     this.iidQuant = mode > 2 ? 1 : 0;
        //     this.nrIpdopdPar = NR_IPDOPD_PAR[mode];
        //   }
        //   this.enableIcc = r.readBool();
        //   if (this.enableIcc) {
        //     this.iccMode = r.readBits(3); if (this.iccMode > 5) return false;
        //     this.nrIccPar = NR_IIDICC_PAR[this.iccMode];
        //   }
        //   this.enableExt = r.readBool();
        // }
        // ```
        if header {
            self.enable_iid = r.read_bool()?;
            if self.enable_iid {
                // What:     `mode` is the three-bit IID mode index read from `r` (`read_bits(3)`
                //           returns `Result<u32>`, `?` unwraps it, `as usize` casts for table
                //           indexing); mode values above 5 are rejected.
                // Why:      The mode selects the band count, quantization width and phase band
                //           count; modes 0 to 2 are coarse and 3 to 5 fine.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const mode = r.readBits(3);
                // if (mode > 5) return false;
                // ```
                let mode = r.read_bits(3)? as usize;
                if mode > 5 {
                    return Ok(false);
                }
                self.nr_iid_par = NR_IIDICC_PAR[mode];
                self.iid_quant = usize::from(mode > 2);
                self.nr_ipdopd_par = NR_IPDOPD_PAR[mode];
            }
            self.enable_icc = r.read_bool()?;
            if self.enable_icc {
                self.icc_mode = r.read_bits(3)? as usize;
                if self.icc_mode > 5 {
                    return Ok(false);
                }
                self.nr_icc_par = NR_IIDICC_PAR[self.icc_mode];
            }
            self.enable_ext = r.read_bool()?;
        }
        // What:     `frame_class = r.read_bool()?` reads the bit that selects fixed or explicit
        //           envelope borders.
        // Why:      `frame_class` picks which row of `NUM_ENV_TAB` gives the envelope count and
        //           whether explicit border offsets follow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frameClass = r.readBool();
        // ```
        let frame_class = r.read_bool()?;
        // What:     `self.num_env_old = self.num_env;` copies the previous frame's envelope count
        //           into the history field before the new count replaces it.
        // Why:      Delta decoding and the repeated final envelope need the previous count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.numEnvOld = this.numEnv;
        // ```
        self.num_env_old = self.num_env;
        // What:     `self.num_env = NUM_ENV_TAB[usize::from(frame_class)][r.read_bits(2)? as usize];`
        //           looks up the new envelope count from the table: the row is `frame_class`
        //           converted to 0 or 1 with `usize::from`, and the column is the next two bits.
        // Why:      The bitstream codes a two-bit selector, not the count itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.numEnv = NUM_ENV_TAB[frameClass ? 1 : 0][r.readBits(2)];
        // ```
        self.num_env = NUM_ENV_TAB[usize::from(frame_class)][r.read_bits(2)? as usize];
        // What:     `self.border_position[0] = -1;` sets the sentinel border before slot 0.
        // Why:      Envelope `e` spans slots `border_position[e] + 1` through
        //           `border_position[e + 1]`, so starting at -1 makes the first span begin at 0.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.borderPosition[0] = -1;
        // ```
        self.border_position[0] = -1;
        // What:     `if frame_class { ... } else { ... }` reads explicit borders in the true branch
        //           and computes equally spaced fixed borders in the false branch.
        // Why:      Explicit frames let the encoder place envelope boundaries at arbitrary slots;
        //           fixed frames divide the frame evenly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (frameClass) {
        //   for (let e = 1; e <= this.numEnv; e++) {
        //     this.borderPosition[e] = r.readI32(5);
        //     if (this.borderPosition[e] < this.borderPosition[e - 1]) return false;
        //   }
        // } else {
        //   const log2 = [0, 0, 1, 1, 2][this.numEnv];
        //   for (let e = 1; e <= this.numEnv; e++) {
        //     this.borderPosition[e] = ((e * this.slots) >> log2) - 1;
        //   }
        // }
        // ```
        if frame_class {
            // What:     `for e in 1..=self.num_env` is an inclusive range over envelopes 1 to
            //           `num_env`. Each reads a 5-bit signed border `r.read_i32(5)?` and rejects a
            //           border that is smaller than the previous one (`return Ok(false)`).
            // Why:      Borders must be non-decreasing for every envelope to have a non-negative
            //           length; the negative values are stored in the signed `i32` array.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let e = 1; e <= this.numEnv; e++) {
            //   this.borderPosition[e] = r.readI32(5);
            //   if (this.borderPosition[e] < this.borderPosition[e - 1]) return false;
            // }
            // ```
            for e in 1..=self.num_env {
                self.border_position[e] = r.read_i32(5)?;
                if self.border_position[e] < self.border_position[e - 1] {
                    return Ok(false);
                }
            }
        } else {
            // What:     `log2` is picked from the five-entry array `[0, 0, 1, 1, 2]` by
            //           `num_env`; it is the base-2 logarithm of the number of envelopes round
            //           up, used to split `slots` evenly. The loop computes each border as
            //           `sx32((e * self.slots) >> log2) - 1`: multiply envelope index by slots,
            //           shift right by `log2` (integer divide by 2^log2), widen with `sx32`, and
            //           subtract one for the inclusive border position.
            // Why:      Fixed-border frames have no border bits; deriving them gives the
            //           standard's evenly divided envelopes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const log2 = [0, 0, 1, 1, 2][this.numEnv];
            // for (let e = 1; e <= this.numEnv; e++) {
            //   this.borderPosition[e] = ((e * this.slots) >> log2) - 1;
            // }
            // ```
            let log2 = [0, 0, 1, 1, 2][self.num_env];
            for e in 1..=self.num_env {
                self.border_position[e] = sx32((e * self.slots) >> log2) - 1;
            }
        }
        // What:     `if self.enable_iid { ... } else { self.iid_par = [[0; MAX_PAR]; MAX_ENV]; }`
        //           decodes one IID envelope per entry in `num_env` when the header enabled IID;
        //           each iteration reads the time-differential flag `dt`, picks the coarse/fine
        //           and frequency/time book from `bk.iid_df`/`bk.iid_dt` by `self.iid_quant`, and
        //           calls `read_par`; an illegal value from `read_par` returns `Ok(false)`. If IID
        //           is disabled, the rows are cleared to zeros so stale values cannot leak.
        // Why:      IID is the loudness parameter and its rows drive the mixing table's row index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.enableIid) {
        //   for (let e = 0; e < this.numEnv; e++) {
        //     const dt = r.readBool();
        //     const q = this.iidQuant;
        //     const book = dt ? bk.iidDt[q] : bk.iidDf[q];
        //     if (!this.readPar(r, Par.Iid, book, e, dt)) return false;
        //   }
        // } else {
        //   this.iidPar = zeros(5, 34);
        // }
        // ```
        if self.enable_iid {
            // What:     `for e in 0..self.num_env` walks envelope indices 0 to `num_env - 1`.
            // Why:      The bitstream writes each envelope's differential flag and deltas in
            //           order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let e = 0; e < this.numEnv; e++) {
            // ```
            for e in 0..self.num_env {
                // What:     `dt` is the one-bit time-differential flag for this IID envelope;
                //           `q` copies `self.iid_quant` for indexing the two-element book pairs;
                //           `book` is a shared `&SbrBook` borrow selected by `dt`.
                // Why:      Each envelope can choose time or frequency prediction independently.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const dt = r.readBool();
                // const q = this.iidQuant;
                // const book = dt ? bk.iidDt[q] : bk.iidDf[q];
                // ```
                let dt = r.read_bool()?;
                let q = self.iid_quant;
                let book = if dt { &bk.iid_dt[q] } else { &bk.iid_df[q] };
                // What:     `!self.read_par(r, Par::Iid, book, e, dt)?` calls the delta decoder; `?`
                //           propagates bit-read errors and `!` inverts the returned `bool` so an
                //           illegal value returns `Ok(false)` to the caller.
                // Why:      The frame must be rejected before later envelopes use bad values.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!this.readPar(r, Par.Iid, book, e, dt)) return false;
                // ```
                if !self.read_par(r, Par::Iid, book, e, dt)? {
                    return Ok(false);
                }
            }
        } else {
            self.iid_par = [[0; MAX_PAR]; MAX_ENV];
        }
        // What:     the ICC block has the same shape as the IID block but reads `enable_icc`,
        //           uses `bk.icc_dt`/`bk.icc_df` (one book per direction, no quantization pair),
        //           and clears `icc_par` when ICC is disabled.
        // Why:      Coherence has no coarse/fine codebook pair, only the two differential books.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.enableIcc) {
        //   for (let e = 0; e < this.numEnv; e++) {
        //     const dt = r.readBool();
        //     const book = dt ? bk.iccDt : bk.iccDf;
        //     if (!this.readPar(r, Par.Icc, book, e, dt)) return false;
        //   }
        // } else {
        //   this.iccPar = zeros(5, 34);
        // }
        // ```
        if self.enable_icc {
            for e in 0..self.num_env {
                let dt = r.read_bool()?;
                let book = if dt { &bk.icc_dt } else { &bk.icc_df };
                if !self.read_par(r, Par::Icc, book, e, dt)? {
                    return Ok(false);
                }
            }
        } else {
            self.icc_par = [[0; MAX_PAR]; MAX_ENV];
        }
        // What:     `if self.enable_ext { ... }` walks the extension payloads when the header
        //           enabled them. `cnt` starts as a 4-bit byte count (or 15 plus an extra 8-bit
        //           count, multiplied by 8 to bits). While more than 7 bits remain, it reads a
        //           2-bit extension id, calls `read_extension` to consume that block, and subtracts
        //           `2 + consumed` from `cnt`. A negative `cnt` rejects the frame; leftover bits up
        //           to 7 are skipped as padding.
        // Why:      The optional IPD/OPD phase parameters sit inside these extension bytes;
        //           the loop lets phase data coexist with reserved padding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.enableExt) {
        //   let cnt = r.readBits(4);
        //   if (cnt === 15) cnt += r.readBits(8);
        //   cnt *= 8;
        //   while (cnt > 7) {
        //     const id = r.readBits(2);
        //     cnt -= 2 + this.readExtension(r, id);
        //   }
        //   if (cnt < 0) return false;
        //   r.skip(cnt);
        // }
        // ```
        if self.enable_ext {
            // What:     `let mut cnt = i64::from(r.read_bits(4)?);` reads the 4-bit extension
            //           byte count (`read_bits` returns `Result<u32>`; `?` unwraps, `i64::from`
            //           widens to signed 64-bit so later subtraction can go negative). `mut` lets
            //           the count change.
            // Why:      The extension payload length is counted in bytes and checked against
            //           consumed bits; signed arithmetic catches over-consumption.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let cnt = r.readBits(4);
            // ```
            let mut cnt = i64::from(r.read_bits(4)?);
            // What:     if the 4-bit count is the escape value 15, `cnt += i64::from(r.read_bits(8)?)`
            //           adds an extra 8-bit count.
            // Why:      Longer extension blocks use the standard's two-field length encoding.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (cnt === 15) cnt += r.readBits(8);
            // ```
            if cnt == 15 {
                cnt += i64::from(r.read_bits(8)?);
            }
            // What:     `cnt *= 8;` converts the byte count to bits.
            // Why:      The reader and `read_extension` count bits, so the loop compares in bits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // cnt *= 8;
            // ```
            cnt *= 8;
            // What:     `while cnt > 7 { ... }` repeats while more than a byte of extension data is
            //           left; each pass reads a 2-bit id, calls `read_extension(r, id)?` (which
            //           returns `Result<usize>` bits consumed), subtracts `2 + consumed` from
            //           `cnt`; `sx64` widens the consumed `usize` to the signed count type.
            // Why:      A block plus its id can be any length; `cnt` tracks what remains so the
            //           loop stops exactly at the extension boundary.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (cnt > 7) {
            //   const id = r.readBits(2);
            //   cnt -= 2 + this.readExtension(r, id);
            // }
            // ```
            while cnt > 7 {
                let id = r.read_bits(2)?;
                cnt -= 2 + sx64(self.read_extension(r, id)?);
            }
            // What:     `if cnt < 0 { return Ok(false); }` rejects a frame whose extension blocks
            //           claimed more bits than the length field gave; otherwise `r.skip(ux(cnt))?`
            //           skips the remaining 0 to 7 padding bits, converting `cnt` with `ux` to the
            //           unsigned count `skip` takes.
            // Why:      Negative left-over bits mean corrupted lengths; skipping the tail keeps
            //           the outer bit position aligned for a valid frame.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (cnt < 0) return false;
            // r.skip(cnt);
            // ```
            if cnt < 0 {
                return Ok(false);
            }
            r.skip(ux(cnt))?;
        }

        // What:     this block appends a repeated final envelope when the last stated border is
        //           before the frame end (`n == 0 || border_position[n] < slots - 1`). It picks a
        //           source envelope (`n - 1` if the frame has one, otherwise the previous frame's
        //           last envelope) and copies that source's IID, ICC, IPD and OPD rows into the
        //           new envelope only for the parameters that are enabled; then it re-checks the
        //           repeated envelope's IID and ICC values for range, increments `num_env`, and
        //           sets the new final border to `slots - 1`.
        // Why:      The last envelope must cover the rest of the frame even when the encoder’s
        //           border list stops early; repeating the last values holds the stereo image
        //           steady to the frame end instead of falling back to zeros.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const n = this.numEnv;
        // if (n === 0 || this.borderPosition[n] < this.slots - 1) {
        //   const source = n > 0 ? n - 1 : this.numEnvOld - 1;
        //   if (source >= 0 && source !== n) {
        //     if (this.enableIid) this.iidPar[n] = this.iidPar[source];
        //     if (this.enableIcc) this.iccPar[n] = this.iccPar[source];
        //     if (this.enableIpdopd) {
        //       this.ipdPar[n] = this.ipdPar[source];
        //       this.opdPar[n] = this.opdPar[source];
        //     }
        //   }
        //   /* range-check repeated IID and ICC, increment numEnv, set final border */
        // }
        // ```
        // A last border before the frame end gets a repeated envelope.
        let n = self.num_env;
        // What:     `if n == 0 || self.border_position[n] < sx32(self.slots) - 1` tests whether the
        //           frame has no envelope or its last border stops before the last slot (`slots -
        //           1`); `sx32` converts the slot count to the signed border type.
        // Why:      Both cases need one more envelope covering the remaining slots.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const n = this.numEnv;
        // if (n === 0 || this.borderPosition[n] < this.slots - 1) {
        // ```
        if n == 0 || self.border_position[n] < sx32(self.slots) - 1 {
            // What:     `source` is the signed 64-bit envelope index to copy from: `sx64(n) - 1`
            //           when the frame has envelopes, otherwise `sx64(self.num_env_old) - 1`
            //           (the previous frame's last envelope). It is signed because an empty history
            //           produces -1.
            // Why:      The repeated values should continue the last available parameter row.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const source = n > 0 ? n - 1 : this.numEnvOld - 1;
            // ```
            let source = if n > 0 {
                sx64(n) - 1
            } else {
                sx64(self.num_env_old) - 1
            };
            // What:     `if source >= 0 && ux(source) != n` runs the copy only from a real earlier
            //           envelope that is not the new slot itself; `ux(source)` converts the checked
            //           non-negative `i64` back to the `usize` index `s`.
            // Why:      With no history (source -1) the new rows stay zero, and copying `n` onto
            //           itself would be pointless.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (source >= 0 && source !== n) {
            //   const s = source;
            // ```
            if source >= 0 && ux(source) != n {
                let s = ux(source);
                // What:     these three conditionals copy the enabled parameter rows from envelope
                //           `s` into envelope `n`: one for IID, one for ICC, and one that copies both
                //           IPD and OPD when phase is enabled.
                // Why:      Only enabled parameter kinds have meaningful values to repeat.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.enableIid) this.iidPar[n] = this.iidPar[s];
                // if (this.enableIcc) this.iccPar[n] = this.iccPar[s];
                // if (this.enableIpdopd) { this.ipdPar[n] = this.ipdPar[s]; this.opdPar[n] = this.opdPar[s]; }
                // ```
                if self.enable_iid {
                    self.iid_par[n] = self.iid_par[s];
                }
                if self.enable_icc {
                    self.icc_par[n] = self.icc_par[s];
                }
                if self.enable_ipdopd {
                    self.ipd_par[n] = self.ipd_par[s];
                    self.opd_par[n] = self.opd_par[s];
                }
            }
            // What:     `limit` recomputes the IID range bound exactly as `read_par` did, using
            //           `self.iid_quant`.
            // Why:      The copied rows bypassed `read_par`'s per-value check, so this final check
            //           validates them before the frame is accepted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const limit = 7 + 8 * this.iidQuant;
            // ```
            let limit = 7 + 8 * sx32(self.iid_quant);
            // What:     when IID is enabled, this loop scans the first `nr_iid_par` cells of the
            //           repeated envelope `n`, returning `Ok(false)` if any absolute value exceeds
            //           `limit`. `for &v in &self.iid_par[n][..self.nr_iid_par]` borrows the slice and
            //           pattern-destructures each shared reference into a copied `i8` `v`; `i32::from(v)`
            //           widens before `.abs()`.
            // Why:      A stale or copied out-of-range value must reject the frame just like a
            //           newly decoded one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.enableIid) {
            //   for (const v of this.iidPar[n].slice(0, this.nrIidPar)) {
            //     if (Math.abs(v) > limit) return false;
            //   }
            // }
            // ```
            if self.enable_iid {
                for &v in &self.iid_par[n][..self.nr_iid_par] {
                    if i32::from(v).abs() > limit {
                        return Ok(false);
                    }
                }
            }
            // What:     `// (The reference bounds...)` notes a quirk kept intentionally: the ICC check
            //           scans `nr_iid_par` cells (the IID band count), not `nr_icc_par`, and returns
            //           `Ok(false)` if any is not in 0 through 7.
            // Why:      The adapted decoder preserves the reference decoder's exact bounds even
            //           where they look odd.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.enableIcc) {
            //   for (const v of this.iccPar[n].slice(0, this.nrIidPar)) {
            //     if (!(v >= 0 && v <= 7)) return false;
            //   }
            // }
            // ```
            // (The reference bounds this check by the IID band count.)
            if self.enable_icc {
                for &v in &self.icc_par[n][..self.nr_iid_par] {
                    if !(0..=7).contains(&v) {
                        return Ok(false);
                    }
                }
            }
            // What:     `self.num_env += 1;` counts the appended envelope, and
            //           `self.border_position[self.num_env] = sx32(self.slots) - 1;` sets its end
            //           border to the last slot of the frame.
            // Why:      Later loops now include the repeated envelope and its span reaches the frame
            //           end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.numEnv += 1;
            // this.borderPosition[this.numEnv] = this.slots - 1;
            // ```
            self.num_env += 1;
            self.border_position[self.num_env] = sx32(self.slots) - 1;
        }

        // What:     `self.is34bands_old = self.is34bands;` saves the previous frame's band mode,
        //           and `if self.enable_iid || self.enable_icc { self.is34bands = ... }` sets the
        //           new mode true if IID uses 34 bands or ICC uses 34 bands.
        // Why:      Decorrelation and stereo processing compare old and new mode to clear history
        //           or convert matrices when the stream switches between 20 and 34 bands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.is34bandsOld = this.is34bands;
        // if (this.enableIid || this.enableIcc) {
        //   this.is34bands = (this.enableIid && this.nrIidPar === 34)
        //     || (this.enableIcc && this.nrIccPar === 34);
        // }
        // ```
        self.is34bands_old = self.is34bands;
        if self.enable_iid || self.enable_icc {
            self.is34bands = (self.enable_iid && self.nr_iid_par == 34)
                || (self.enable_icc && self.nr_icc_par == 34);
        }
        // What:     `if !self.enable_ipdopd { ... }` clears the IPD and OPD rows when phase is off.
        // Why:      A frame without phase must not mix stale angles from a previous frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.enableIpdopd) { this.ipdPar = zeros(5, 34); this.opdPar = zeros(5, 34); }
        // ```
        if !self.enable_ipdopd {
            self.ipd_par = [[0; MAX_PAR]; MAX_ENV];
            self.opd_par = [[0; MAX_PAR]; MAX_ENV];
        }
        // What:     `if header { self.start = true; }` marks PS as started only on a frame that
        //           carried a header; then `return Ok(true);` reports a valid frame.
        // Why:      The SBR caller runs PS only after a header has established the stream’s
        //           parameters, so `started()` must flip here and not on headerless frames.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (header) this.start = true;
        // return true;
        // ```
        if header {
            self.start = true;
        }
        return Ok(true);
    }
}
