//! What:
//!     Reading of a Parametric Stereo extension payload:
//!     the optional inter-channel phase
//!     difference (IPD) and overall phase difference (OPD) values for every envelope.
//!     The extension id 0 is PS;
//!     after the phase flag it carries one time-differential flag
//!     and one delta-coded IPD value per envelope and phase band,
//!     then the same for OPD,
//!     then one reserved bit.
//!     A worked example:
//!     a frame with 2 envelopes and 5 phase bands reads 1 phase flag bit,
//!     then for each
//!     envelope a 1-bit IPD differential flag followed by 5 Huffman-delimited IPD deltas,
//!     and
//!     a 1-bit OPD differential flag followed by 5 OPD deltas;
//!     the function returns the whole
//!     bit count it consumed so the caller can subtract it from the extension byte count.
//! Why:
//!     Phase parameters are optional and travel in their own extension block after the IID
//!     and ICC data;
//!     a decoder that ignored them would lose the phase relationship between
//!     the ears and produce a narrower or flatter stereo image on streams that send them.
//!     Keeping this in a small file keeps the main `ps_data` reader focused on the header and
//!     intensity/coherence parameters.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // method of PsState
//! readExtension(bits: BitReader, id: number): number; // returns bits consumed
//! ```

/// What:
///     `PsState` is the parent PS state type whose `read_extension` method this file adds;
///     the method writes the decoded phase rows (`ipd_par`,
///     `opd_par`) and `enable_ipdopd`
///     flag into that state.
/// Why:
///     The parsing logic belongs beside the other bitstream readers while the fields stay in
///     the root state struct shared by all stages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PsState } from '../ps.ts';
/// ```
use super::PsState;

/// What:
///     `books` from the sibling `cached_codebooks` file returns the process-wide cached
///     Huffman lookup books;
///     this file borrows `bk.ipd_dt`,
///     `bk.ipd_df`,
///     `bk.opd_dt` and
///     `bk.opd_df` from it.
/// Why:
///     The phase deltas use the same canonical-code lookup tables as IID and ICC,
///     so the
///     extension reader reuses the cached books instead of owning copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { books } from './cached_codebooks.ts';
/// ```
use super::cached_codebooks::books;

/// What:
///     `Par` is the parameter-kind enum from the sibling `ps_data_bitstream` file,
///     whose
///     `Ipd` and `Opd` variants tell `read_par` which state row and band count to fill.
/// Why:
///     Phase values are delta-decoded with the same routine as IID and ICC,
///     so this file
///     passes the same enum variants rather than duplicating the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Par } from './ps_data_bitstream.ts';
/// ```
use super::ps_data_bitstream::Par;

/// What:
///     `Result` is this crate's result alias `Result<T, crate::Error>`;
///     its sibling
///     `std::result::Result<T, E>` spells out the error type each time.
///     `read_extension` returns `Result<usize>` so a truncated payload reports an error
///     instead of a partial bit count.
/// Why:
///     The `?` operator below needs a `Result` return type bound to the crate's single error
///     type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: functions throw Error rather than returning a Result.
/// ```
use crate::Result;

/// What:
///     `BitReader` is this crate's bit reader from `crate::bits`,
///     which reads fields from the
///     payload's bit reservoir and tracks the current bit position.
/// Why:
///     The extension fields are tightly packed bits;
///     the reader supplies `read_bool`,
///     `position` and `skip`,
///     and the `&mut BitReader` borrow lets this function advance it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BitReader } from '../../bits.ts';
/// ```
use crate::bits::BitReader;

/// What:
///     This `impl PsState` block adds `read_extension` to the PS state.
///     The method reads one extension block with the given 2-bit `id`:
///     for id 0 it reads the
///     optional IPD/OPD phase data and returns the number of bits consumed;
///     for any other id
///     it returns 0 and consumes no bits.
/// Why:
///     `read_data_inner` calls it while walking the extension byte count,
///     so its return value
///     is subtracted from the remaining bytes to know where the next extension starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // PsState.readExtension(bits, id) as declared above
/// ```
impl PsState {
    /// What:
    ///     The `#[warn(...)]` attribute raises clippy's possible-truncation,
    ///     sign-loss and
    ///     wrap casts from allow to warn for this function body,
    ///     so an unintentional `as` cast
    ///     is reported instead of silently ignored;
    ///     the intentional casts are inside
    ///     `read_par`,
    ///     not directly in this body.
    /// Why:
    ///     The PS bitstream functions were adapted with the linter's cast rules in mind and
    ///     this attribute keeps the warning level consistent with the sibling reader.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // TypeScript has no attributes; `as any` casts would not be checked.
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    /// What:
    ///     `read_extension` reads one PS extension payload from `r` and answers the bit count
    ///     it consumed,
    ///     wrapped in `Result` because a short payload is an error.
    ///     `id` is the 2-bit extension type;
    ///     only id 0 (phase data) is consumed here.
    ///     A worked example:
    ///     with `num_env = 1` and 5 phase bands,
    ///     id 0 reads 1 enable bit;
    ///     if
    ///     it is true,
    ///     the loop reads an IPD differential flag,
    ///     5 IPD deltas,
    ///     an OPD flag and
    ///     5 OPD deltas,
    ///     then one reserved bit.
    /// Why:
    ///     The caller needs the bit count to step through several extension blocks inside one
    ///     SBR extension payload.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readExtension(r: BitReader, id: number): number {
    ///   if (id !== 0) return 0;
    ///   const start = r.position();
    ///   const bk = books();
    ///   this.enableIpdopd = r.readBool();
    ///   if (this.enableIpdopd) {
    ///     for (let e = 0; e < this.numEnv; e++) {
    ///       const dt = r.readBool();
    ///       this.readPar(r, Par.Ipd, dt ? bk.ipdDt : bk.ipdDf, e, dt);
    ///       const dtOpd = r.readBool();
    ///       this.readPar(r, Par.Opd, dtOpd ? bk.opdDt : bk.opdDf, e, dtOpd);
    ///     }
    ///   }
    ///   r.skip(1);
    ///   return r.position() - start;
    /// }
    /// ```
    pub(super) fn read_extension(
        &mut self,
        r: &mut BitReader,
        id: u32,
    ) -> Result<usize> {
        // What:     `if id != 0 { return Ok(0); }` checks the extension type; anything other
        //           than 0 is left unread and the function returns `Ok(0)`, the success variant
        //           of `Result` wrapping the number 0 bits consumed. `Ok(...)` is the success
        //           constructor; its sibling `Err(...)` would report a failure.
        // Why:      Only id 0 carries the phase parameters this decoder reads; an unknown id
        //           must report zero bits rather than pretending to have consumed its payload.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (id !== 0) return 0;
        // ```
        if id != 0 {
            return Ok(0);
        }
        // What:     `start` saves the bit position before reading, as a `usize` count from the
        //           reader; `r.position()` reports how many bits have been consumed so far.
        // Why:      The return value is the difference between the final and starting
        //           positions, so the caller can advance its extension byte count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = r.position();
        // ```
        let start = r.position();
        // What:     `bk` borrows the cached `PsBooks` record from `books()`, a shared
        //           `&'static` reference so the borrowed codebooks outlive this call without
        //           copying them.
        // Why:      The loop below needs four of the phase codebooks from this record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bk = books();
        // ```
        let bk = books();
        // What:     `self.enable_ipdopd = r.read_bool()?` reads one bit and stores whether the
        //           extension carries phase data; `r.read_bool()` returns `Result<bool>` and the
        //           `?` operator returns an error immediately if the read fails, otherwise
        //           unwraps the `bool`. `self.enable_ipdopd` writes through the mutable
        //           `&mut self` borrow.
        // Why:      Without the flag no phase bits follow, and the mixer must not apply phase
        //           rotation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.enableIpdopd = r.readBool(); // throws on truncation
        // ```
        self.enable_ipdopd = r.read_bool()?;
        // What:     `if self.enable_ipdopd { ... }` runs the per-envelope loop only when the
        //           phase flag was true.
        // Why:      The standard omits all phase fields when the extension disables them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.enableIpdopd) {
        // ```
        if self.enable_ipdopd {
            // What:     `for e in 0..self.num_env` iterates envelope indices 0 to `num_env - 1`;
            //           `num_env` is the count already read for this frame's main parameters.
            // Why:      Every envelope has its own IPD and OPD values and its own differential
            //           flags.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let e = 0; e < this.numEnv; e++) {
            // ```
            for e in 0..self.num_env {
                // What:     `let dt = r.read_bool()?;` reads the one-bit time-differential flag
                //           for IPD into `dt`; `?` propagates a truncated read as an error.
                // Why:      `dt` selects the time-differential codebook (delta from the previous
                //           envelope) versus the frequency-differential codebook (delta across
                //           bands).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const dt = r.readBool();
                // ```
                let dt = r.read_bool()?;
                // What:     `self.read_par(r, Par::Ipd, if dt { &bk.ipd_dt } else { &bk.ipd_df },
                //           e, dt)?` delta-decodes envelope `e`'s IPD bands. The `if dt { ... }`
                //           expression yields one of two `&SbrBook` shared borrows: `&bk.ipd_dt`
                //           or `&bk.ipd_df`. `read_par` returns `Result<bool>`; `?` propagates a
                //           bit-read error and discards the returned `bool` (an illegal value
                //           itself is not turned into an error here, matching the reference).
                // Why:      IPD is the inter-channel phase difference, read before OPD because
                //           that is the order the standard packs them.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.readPar(r, Par.Ipd, dt ? bk.ipdDt : bk.ipdDf, e, dt);
                // ```
                self.read_par(r, Par::Ipd, if dt { &bk.ipd_dt } else { &bk.ipd_df }, e, dt)?;
                // What:     `let dt_opd = r.read_bool()?;` reads the separate time-differential
                //           flag for OPD.
                // Why:      OPD has its own flag and can choose a different differential
                //           direction from IPD in the same envelope.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const dtOpd = r.readBool();
                // ```
                let dt_opd = r.read_bool()?;
                // What:     the multi-line `self.read_par(r, Par::Opd, if dt_opd { &bk.opd_dt }
                //           else { &bk.opd_df }, e, dt_opd)?` decodes envelope `e`'s OPD bands with
                //           the book selected by `dt_opd`, propagating read errors with `?`.
                // Why:      OPD is the overall phase difference; together with IPD it determines
                //           the phase rotation the mixer applies at this envelope.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.readPar(r, Par.Opd, dtOpd ? bk.opdDt : bk.opdDf, e, dtOpd);
                // ```
                self.read_par(
                    r,
                    Par::Opd,
                    if dt_opd { &bk.opd_dt } else { &bk.opd_df },
                    e,
                    dt_opd,
                )?;
            }
        }
        // What:     `r.skip(1)?;` advances the reader past the one reserved bit
        //           (`reserved_ps`), and `?` reports a truncated read.
        // Why:      The standard still puts one reserved bit after the phase fields; the reader
        //           must consume it so the returned bit count includes it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // r.skip(1); // reserved_ps
        // ```
        r.skip(1)?; // reserved_ps
        // What:     `return Ok(r.position() - start);` wraps the difference between the
        //           reader's current position and the saved start in the success variant
        //           `Ok`, the consumed bit count as `usize`.
        // Why:      The caller subtracts this count from its remaining extension bytes to find
        //           the next block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return r.position() - start;
        // ```
        return Ok(r.position() - start);
    }
}
