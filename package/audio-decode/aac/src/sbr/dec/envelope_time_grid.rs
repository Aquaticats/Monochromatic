//! What:
//!     Reading one channel's envelope time grid and copying it to a coupled partner:
//!     `read_grid` reads the 2-bit time-grid class and the envelope borders,
//!     checks that the borders are strictly increasing and inside the frame,
//!     stores them as time slots `t_env`,
//!     derives the one or two noise-floor borders `t_q`,
//!     sets the frequency-resolution codes `bs_freq_res`,
//!     and marks the transient-envelope indices `e_a`;
//!     `copy_grid` copies channel 0's grid to channel 1 for a coupled pair.
//!     A worked example in numbers:
//!     a 16-slot frame (`nts = 16`) with class `FIXFIX` (0) and the 2-bit value 1 gives `n = 4` envelopes;
//!     the step is `(16 + 2) / 4 = 4`,
//!     so the borders are `t_env = [0, 4, 8, 12, 16]`,
//!     each envelope covering four time slots;
//!     the two noise floors split at index `n >> 1 = 2`,
//!     giving `t_q = [0, 8, 16]`.
//!     With class `VARFIX` (2) and `num_rel_lead = 1`,
//!     `n = 2`:
//!     the start border is one 2-bit code,
//!     the first relative lead adds `2 * code + 2` slots,
//!     and the trailing border is the frame end.
//! Why:
//!     The envelope and noise readers place their levels on this grid,
//!     and the high-band assembly fills gains and noise scales into the slots the borders delimit;
//!     reading the grid first gives every later stage valid slot ranges.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readGrid(self: SbrChannelState, r: BitReader, ch: number, numTimeSlots: number): boolean;
//! function copyGrid(self: SbrChannelState): void;
//! ```

/// What:
///     `SbrChannelState` is the element state from `state.rs` whose `read_grid` and `copy_grid` methods live here.
/// Why:
///     The grid fields `t_env`,
///     `t_q`,
///     `bs_freq_res`,
///     `bs_num_env`,
///     `bs_num_noise` and `e_a` are stored on the element state's two channels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SbrChannelState } from './state.ts';
/// ```
use super::state::SbrChannelState;

/// What:
///     `sx32`,
///     `sx64` and `ux` are the syntax-bounded conversions from `syntax_bounded_numbers.rs`:
///     `sx64` widens a count to signed 64-bit for the border differences,
///     `sx32` narrows to signed 32-bit for the stored `e_a` markers,
///     and `ux` turns a checked non-negative border back into a `usize` slot index.
/// Why:
///     Bitstream border codes are small unsigned counts,
///     the relative-border arithmetic subtracts them into signed `i64` values,
///     and the channel arrays store `usize`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sx32, sx64, ux } from './syntax_bounded_numbers.ts';
/// ```
use super::syntax_bounded_numbers::{
    sx32,
    sx64,
    ux,
};

/// What:
///     `Result` is the crate's result alias `Result<T, crate::Error>`.
/// Why:
///     Reading the grid can fail on a truncated bitstream,
///     and the `?` operator passes the error back to the payload reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: functions throw on a truncated bitstream.
/// ```
use crate::Result;

/// What:
///     `BitReader` is the bit-level reader from `bits.rs` (`read_bits`,
///     `read_u8`,
///     `read_bool`).
/// Why:
///     The time-grid class,
///     border increments and resolution codes are bit-packed fields read in order from the payload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BitReader } from '../../bits.ts';
/// ```
use crate::bits::BitReader;

/// What:
///     `FIXFIX` is the 2-bit class code 0,
///     meaning a fixed number of evenly spaced envelopes with one frequency resolution for all of them.
/// Why:
///     `read_grid` names this class in its `match` and `t_q` split calculation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXFIX = 0;
/// ```
const FIXFIX: u32 = 0;

/// What:
///     `VARFIX` is the 2-bit class code 2,
///     meaning a variable first border and fixed trailing end
///     (envelopes built forward from the start border).
/// Why:
///     `read_grid` names this class in its `match` and in the transient marker calculation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VARFIX = 2;
/// ```
const VARFIX: u32 = 2;

/// What:
///     `SbrChannelState` has two methods here:
///     `read_grid` reads one channel's time grid from the payload,
///     and `copy_grid` copies channel 0's grid to channel 1 for a coupled channel pair.
/// Why:
///     Coupled pairs share one grid,
///     so reading and copying belong together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // impl block with readGrid, copyGrid
/// ```
impl SbrChannelState {
    /// What:
    ///     `read_grid` reads the envelope time grid for channel `ch` in a frame of `num_time_slots` SBR time slots:
    ///     it remembers the previous frame's resolution,
    ///     envelope count and last border in slot 0
    ///     and `t_env_num_env_old`,
    ///     takes the header's amplitude-resolution default,
    ///     reads the 2-bit class and branches:
    ///     class `FIXFIX` reads a 2-bit count exponent `n = 1 << value` (rejecting `n > 5`) and one resolution bit,
    ///     spacing borders evenly from 0 to `num_time_slots`;
    ///     class 1 reads a trailing border increment,
    ///     a relative trailing count `n - 1`,
    ///     borders walked backward in `2 * code + 2` steps,
    ///     a `bs_pointer` of `CEIL_LOG2[n]` bits and one resolution bit per envelope backward;
    ///     class `VARFIX` reads a start border,
    ///     a relative leading count `n - 1`,
    ///     borders walked forward in `2 * code + 2` steps,
    ///     a pointer and forward resolution bits;
    ///     class 3 (`_`) combines a start border,
    ///     a trailing increment,
    ///     leading and trailing counts
    ///     (rejecting `n > 5`),
    ///     backward and forward borders,
    ///     a pointer and forward resolution bits.
    ///     It then rejects `bs_pointer > n + 1` and any non-increasing or negative border,
    ///     stores the borders,
    ///     sets `bs_num_env`,
    ///     `bs_num_noise` (1 or 2),
    ///     the noise-floor borders `t_q` (splitting at an index chosen by the class and pointer),
    ///     and the transient markers `e_a`.
    ///     `&mut BitReader` advances the payload position;
    ///     `&mut self` writes the channel fields.
    ///     The `#[warn(...)]` attribute keeps the narrowing-cast lints active.
    /// Why:
    ///     Every level in the payload belongs to one envelope or noise floor;
    ///     the grid defines how many there are and which slots they cover,
    ///     so a malformed grid must be rejected before any level is read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readGrid(r: BitReader, ch: number, numTimeSlots: number): boolean
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_grid(
        &mut self,
        r: &mut BitReader,
        ch: usize,
        num_time_slots: usize,
    ) -> Result<bool> {
        /// What:
        ///     `CEIL_LOG2` maps an envelope count 1 to 5 to the number of bits needed to code a pointer in `0..n + 1`:
        ///     0 bits for 1,
        ///     1 for 2,
        ///     2 for 3 and 4,
        ///     3 for 5.
        ///     It is a fixed inline array of six `u32` entries (entry 0 is unused because `n >= 1`).
        /// Why:
        ///     The pointer field is variable-length so each grid class spends only the bits its envelope count needs.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const CEIL_LOG2 = [0, 1, 2, 2, 3, 3];
        /// ```
        const CEIL_LOG2: [u32; 6] = [0, 1, 2, 2, 3, 3];
        // What:     `d` mutably borrows channel `ch`; `bs_pointer` is the decoded envelope pointer
        //           (a position used for the noise split and transient marker), initialized to 0;
        //           `abs_bord_trail` is the absolute trailing border, starting at `num_time_slots`
        //           and possibly increased by class 1 and 3; `bs_num_env_old` copies the previous
        //           frame's envelope count before it is overwritten.
        // Why:      All four values are needed by the class branches and the bookkeeping after them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const d = self.data[ch];
        // let bsPointer = 0;
        // let absBordTrail = numTimeSlots;
        // const bsNumEnvOld = d.bsNumEnv;
        // ```
        let d = &mut self.data[ch];
        let mut bs_pointer = 0usize;
        let mut abs_bord_trail = num_time_slots;
        let bs_num_env_old = d.bs_num_env;
        // What:     Shifts the channel's previous envelope data into slot 0: the previous
        //           resolution, the old last border `t_env_num_env_old`, and the header's default
        //           amplitude resolution `bs_amp_res`.
        // Why:      The frequency-delta reader and the gain stage compare with or read these
        //           previous-frame values, so they must be saved before this frame overwrites the
        //           arrays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // d.bsFreqRes[0] = d.bsFreqRes[d.bsNumEnv];
        // d.bsAmpRes = self.bsAmpResHeader;
        // d.tEnvNumEnvOld = d.tEnv[bsNumEnvOld];
        // ```
        d.bs_freq_res[0] = d.bs_freq_res[d.bs_num_env];
        d.bs_amp_res = self.bs_amp_res_header;
        d.t_env_num_env_old = d.t_env[bs_num_env_old];
        // What:     `class` is the 2-bit time-grid class (`r.read_bits(2)?`).
        // Why:      The class selects which border layout follows in the payload.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cls = r.readBits(2);
        // ```
        let class = r.read_bits(2)?;
        // What:     The comment explains that relative borders count backward from the trailing
        //           border, and an underflow is caught by the monotonicity check below rather than a
        //           separate subtraction guard.
        // Why:      The signed `t_env` array below can go negative temporarily; the check after the
        //           match rejects any negative or non-increasing border.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Relative borders count back from the trailing border; an underflow is caught below.
        // ```
        // What:     `t_env` is a working copy of the channel's seven time borders as `i64`,
        //           made by `d.t_env.map(sx64)`: `map` applies the named conversion `sx64` to each
        //           `usize` entry and returns a new `[i64; 7]`.
        //           The copy keeps the old values in slots not overwritten and lets the branches
        //           subtract relative borders without unsigned underflow.
        // Why:      Time borders are signed during construction and stored as `usize` only after the
        //           monotonicity check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tEnv = d.tEnv.map(sx64);
        // ```
        let mut t_env = d.t_env.map(sx64);
        // What:     `let n = match class { ... };` assigns the number of envelopes each class reads:
        //           the match has arms for `FIXFIX`, `1`, `VARFIX` and `_` (everything else), each
        //           computing one `n: usize` and patching `t_env`, `d.bs_freq_res` and `bs_pointer`
        //           along the way.
        // Why:      The four grid classes differ in bit layout, and returning the envelope count from
        //           the expression keeps the common checks in one place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const n: number = (() => {
        // ```
        let n = match class {
            // What:     The `FIXFIX` arm reads a 2-bit exponent and computes `1usize << value`, so
            //           the count is 1, 2, 4 or 8; it rejects `n > 5` with `return Ok(false)`, sets
            //           `bs_amp_res = false` when `n == 1`, sets `t_env[0] = 0` and the last border
            //           `t_env[n] = abs_bord_trail`, computes the equal step
            //           `(abs_bord_trail + n / 2) / n` rounded by adding half the count, fills the
            //           interior borders forward, reads one frequency-resolution bit into
            //           `d.bs_freq_res[1]` and copies it to the other envelopes' slots `2..=n`.
            // Why:      This class codes evenly spaced envelopes in two bits plus one resolution bit;
            //           a single envelope always uses 1.5 dB resolution (`bs_amp_res = false`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case FIXFIX: {
            //   const n = 1 << r.readBits(2);
            //   if (n > 5) return false;
            //   if (n === 1) d.bsAmpRes = false;
            //   tEnv[0] = 0; tEnv[n] = absBordTrail;
            //   const step = Math.trunc((absBordTrail + (n >> 1)) / n);
            //   for (let i = 0; i < n - 1; i++) tEnv[i + 1] = tEnv[i] + step;
            //   d.bsFreqRes[1] = r.readU8(1);
            //   for (let i = 1; i < n; i++) d.bsFreqRes[i + 1] = d.bsFreqRes[1];
            //   return n;
            // }
            // ```
            FIXFIX => {
                let n = 1usize << r.read_bits(2)?;
                if n > 5 {
                    return Ok(false);
                }
                if n == 1 {
                    d.bs_amp_res = false;
                }
                t_env[0] = 0;
                t_env[n] = sx64(abs_bord_trail);
                let step = sx64((abs_bord_trail + (n >> 1)) / n);
                for i in 0..n - 1 {
                    t_env[i + 1] = t_env[i] + step;
                }
                d.bs_freq_res[1] = r.read_u8(1)?;
                for i in 1..n {
                    d.bs_freq_res[i + 1] = d.bs_freq_res[1];
                }
                n
            }
            // What:     The class `1` arm reads a 2-bit trailing increment added to `abs_bord_trail`,
            //           then a 2-bit relative trailing count giving `n = count + 1`; sets
            //           `t_env[0] = 0` and `t_env[n] = abs_bord_trail`;
            //           walks backward `for i in 0..count`: `t_env[n - 1 - i] = t_env[n - i] -
            //           2 * read_bits(2) - 2`, so each step backward is an even gap of at least 2;
            //           reads `bs_pointer` with `CEIL_LOG2[n]` bits; reads one resolution bit per
            //           envelope in reverse order into `d.bs_freq_res[n - i]`.
            // Why:      This class codes the trailing borders relative to the end of the frame,
            //           which is efficient when envelope changes cluster near the end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 1: {
            //   absBordTrail += r.readBits(2);
            //   const numRelTrail = r.readBits(2);
            //   const n = numRelTrail + 1;
            //   tEnv[0] = 0; tEnv[n] = absBordTrail;
            //   for (let i = 0; i < numRelTrail; i++)
            //     tEnv[n - 1 - i] = tEnv[n - i] - 2 * r.readBits(2) - 2;
            //   bsPointer = r.readBits(CEIL_LOG2[n]);
            //   for (let i = 0; i < n; i++) d.bsFreqRes[n - i] = r.readU8(1);
            //   return n;
            // }
            // ```
            1 => {
                abs_bord_trail += r.read_bits(2)? as usize;
                let num_rel_trail = r.read_bits(2)? as usize;
                let n = num_rel_trail + 1;
                t_env[0] = 0;
                t_env[n] = sx64(abs_bord_trail);
                for i in 0..num_rel_trail {
                    t_env[n - 1 - i] = t_env[n - i] - 2 * i64::from(r.read_bits(2)?) - 2;
                }
                bs_pointer = r.read_bits(CEIL_LOG2[n])? as usize;
                for i in 0..n {
                    d.bs_freq_res[n - i] = r.read_u8(1)?;
                }
                n
            }
            // What:     The `VARFIX` arm reads a 2-bit start border into `t_env[0]`,
            //           a 2-bit relative leading count giving `n = count + 1`,
            //           sets `t_env[n] = abs_bord_trail`,
            //           walks forward `for i in 0..count`: `t_env[i + 1] = t_env[i] + 2 * code + 2`,
            //           reads `bs_pointer` with `CEIL_LOG2[n]` bits, and reads one resolution bit per
            //           envelope forward into `d.bs_freq_res[i + 1]`.
            // Why:      This class codes leading borders relative to the start, efficient when
            //           changes cluster near the frame start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case VARFIX: {
            //   tEnv[0] = r.readBits(2);
            //   const numRelLead = r.readBits(2);
            //   const n = numRelLead + 1;
            //   tEnv[n] = absBordTrail;
            //   for (let i = 0; i < numRelLead; i++)
            //     tEnv[i + 1] = tEnv[i] + 2 * r.readBits(2) + 2;
            //   bsPointer = r.readBits(CEIL_LOG2[n]);
            //   for (let i = 0; i < n; i++) d.bsFreqRes[i + 1] = r.readU8(1);
            //   return n;
            // }
            // ```
            VARFIX => {
                t_env[0] = i64::from(r.read_bits(2)?);
                let num_rel_lead = r.read_bits(2)? as usize;
                let n = num_rel_lead + 1;
                t_env[n] = sx64(abs_bord_trail);
                for i in 0..num_rel_lead {
                    t_env[i + 1] = t_env[i] + 2 * i64::from(r.read_bits(2)?) + 2;
                }
                bs_pointer = r.read_bits(CEIL_LOG2[n])? as usize;
                for i in 0..n {
                    d.bs_freq_res[i + 1] = r.read_u8(1)?;
                }
                n
            }
            // What:     The `_` arm (class 3) combines both ends: a 2-bit start border into
            //           `t_env[0]`, a 2-bit trailing increment added to `abs_bord_trail`,
            //           a 2-bit leading count and a 2-bit trailing count, `n = lead + trail + 1`
            //           (rejecting `n > 5`), the last border `t_env[n]`, forward leading borders
            //           with `2 * code + 2` gaps, backward trailing borders with the same gap rule,
            //           `bs_pointer`, and one resolution bit per envelope forward.
            // Why:      This is the general class with variable borders at both ends of the frame.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // default: {
            //   tEnv[0] = r.readBits(2);
            //   absBordTrail += r.readBits(2);
            //   const numRelLead = r.readBits(2);
            //   const numRelTrail = r.readBits(2);
            //   const n = numRelLead + numRelTrail + 1;
            //   if (n > 5) return false;
            //   tEnv[n] = absBordTrail;
            //   for (let i = 0; i < numRelLead; i++)
            //     tEnv[i + 1] = tEnv[i] + 2 * r.readBits(2) + 2;
            //   for (let i = 0; i < numRelTrail; i++)
            //     tEnv[n - 1 - i] = tEnv[n - i] - 2 * r.readBits(2) - 2;
            //   bsPointer = r.readBits(CEIL_LOG2[n]);
            //   for (let i = 0; i < n; i++) d.bsFreqRes[i + 1] = r.readU8(1);
            //   return n;
            // }
            // ```
            _ => {
                t_env[0] = i64::from(r.read_bits(2)?);
                abs_bord_trail += r.read_bits(2)? as usize;
                let num_rel_lead = r.read_bits(2)? as usize;
                let num_rel_trail = r.read_bits(2)? as usize;
                let n = num_rel_lead + num_rel_trail + 1;
                if n > 5 {
                    return Ok(false);
                }
                t_env[n] = sx64(abs_bord_trail);
                for i in 0..num_rel_lead {
                    t_env[i + 1] = t_env[i] + 2 * i64::from(r.read_bits(2)?) + 2;
                }
                for i in 0..num_rel_trail {
                    t_env[n - 1 - i] = t_env[n - i] - 2 * i64::from(r.read_bits(2)?) - 2;
                }
                bs_pointer = r.read_bits(CEIL_LOG2[n])? as usize;
                for i in 0..n {
                    d.bs_freq_res[i + 1] = r.read_u8(1)?;
                }
                n
            }
        };
        // What:     The check `if bs_pointer > n + 1` rejects a pointer past the valid range of
        //           envelope positions and returns `Ok(false)`.
        // Why:      `bs_pointer` indexes envelope positions in the noise-split and transient formulas
        //           below; a value past `n + 1` would mean an invalid grid.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bsPointer > n + 1) return false;
        // ```
        if bs_pointer > n + 1 {
            return Ok(false);
        }
        // What:     The monotonicity loop `for i in 1..=n` checks each border pair:
        //           `t_env[i - 1] >= t_env[i]` rejects equal or decreasing borders, and
        //           `t_env[i - 1] < 0` rejects a negative start; either returns `Ok(false)`.
        // Why:      Every envelope must cover at least one slot and lie inside the frame; a
        //           backwards or negative border would make later slot ranges empty or invalid.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 1; i <= n; i++)
        //   if (tEnv[i - 1] >= tEnv[i] || tEnv[i - 1] < 0) return false;
        // ```
        for i in 1..=n {
            if t_env[i - 1] >= t_env[i] || t_env[i - 1] < 0 {
                return Ok(false);
            }
        }
        // What:     `d.t_env.iter_mut().zip(&t_env)` walks the channel's seven border slots and the
        //           signed working copy together; for each pair `*dst = ux(src.max(0))` clamps the
        //           signed value at 0 and converts it to `usize` with `ux`.
        // Why:      The checks above proved the borders non-negative and increasing, so the clamped
        //           conversion is exact; the channel stores borders as `usize` slot indices.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < d.tEnv.length; i++) d.tEnv[i] = Math.max(tEnv[i], 0);
        // ```
        for (dst, &src) in d.t_env.iter_mut().zip(&t_env) {
            *dst = ux(src.max(0));
        }
        // What:     Stores the envelope count `n` and the noise-floor count
        //           `usize::from(n > 1) + 1` (1 for one envelope, 2 for two or more) into the
        //           channel; `usize::from(bool)` converts the comparison to 0 or 1.
        // Why:      Two or more envelopes need two noise floors so noise can change between them;
        //           a single envelope needs only one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // d.bsNumEnv = n;
        // d.bsNumNoise = (n > 1 ? 1 : 0) + 1;
        // ```
        d.bs_num_env = n;
        d.bs_num_noise = usize::from(n > 1) + 1;
        // What:     Sets the first and last noise-floor borders to the first and last envelope
        //           borders: `t_q[0] = t_env[0]` and `t_q[bs_num_noise] = t_env[n]`.
        // Why:      Noise floors cover the same frame span as the envelopes; the middle split is
        //           filled next when there are two.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // d.tQ[0] = d.tEnv[0];
        // d.tQ[d.bsNumNoise] = d.tEnv[n];
        // ```
        d.t_q[0] = d.t_env[0];
        d.t_q[d.bs_num_noise] = d.t_env[n];
        // What:     When `bs_num_noise > 1`, `idx` chooses the envelope border that splits the two
        //           noise floors:
        //           for `FIXFIX` it is `n >> 1` (the middle border);
        //           for odd classes (`class & 1 == 1`, classes 1 and 3) it is
        //           `n - bs_pointer.saturating_sub(1).max(1)`;
        //           otherwise (`VARFIX`): pointer 0 gives 1, pointer 1 gives `n - 1`, and any other
        //           pointer gives `bs_pointer - 1`.
        //           `t_q[1]` is set to `t_env[idx]`.
        // Why:      The split position follows the standard's rule tied to the grid class and its
        //           pointer value, so the noise change lands where the encoder put it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (d.bsNumNoise > 1) {
        //   let idx: number;
        //   if (cls === FIXFIX) idx = n >> 1;
        //   else if ((cls & 1) === 1) idx = n - Math.max(Math.max(bsPointer - 1, 0), 1);
        //   else if (bsPointer === 0) idx = 1;
        //   else if (bsPointer === 1) idx = n - 1;
        //   else idx = bsPointer - 1;
        //   d.tQ[1] = d.tEnv[idx];
        // }
        // ```
        if d.bs_num_noise > 1 {
            // What:     `idx` is the split border index, an `usize` chosen by the class chain.
            // Why:      One expression can select the standard's split for all four classes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const idx = cls === FIXFIX ? n >> 1
            //   : (cls & 1) === 1 ? n - Math.max(Math.max(bsPointer - 1, 0), 1)
            //   : bsPointer === 0 ? 1 : bsPointer === 1 ? n - 1 : bsPointer - 1;
            // ```
            let idx = if class == FIXFIX {
                n >> 1
            } else if class & 1 == 1 {
                n - bs_pointer.saturating_sub(1).max(1)
            } else if bs_pointer == 0 {
                1
            } else if bs_pointer == 1 {
                n - 1
            } else {
                bs_pointer - 1
            };
            // What:     Stores the selected border as `t_q[1]`, the noise-floor split.
            // Why:      The mapping stage reads `t_q[1]` to choose which noise floor applies to an
            //           envelope starting at or after the split.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // d.tQ[1] = d.tEnv[idx];
            // ```
            d.t_q[1] = d.t_env[idx];
        }
        // What:     `e_a[0]` is set to `-i32::from(d.e_a[1] != sx32(bs_num_env_old))`: 0 when the
        //           previous frame's transient marker `e_a[1]` equalled the old envelope count,
        //           -1 otherwise. `e_a[1]` is then cleared to -1 and rebuilt:
        //           for odd classes with a nonzero pointer `e_a[1] = sx32(n + 1 - bs_pointer)`;
        //           for `VARFIX` with a pointer above 1 `e_a[1] = sx32(bs_pointer) - 1`.
        //           `sx32` converts the `usize` count to signed `i32` for the stored markers;
        //           `i32::from(bool)` turns the comparison into 0 or 1 before negating.
        // Why:      The gain and assembly stages treat an envelope equal to `e_a[1]` (or the
        //           boundary marker `e_a[0]`) as a transient where noise is suppressed; the marker
        //           comes from the grid class and pointer, and `e_a[0]` carries the previous frame's
        //           boundary mismatch across the frame edge.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // d.eA[0] = -(d.eA[1] !== sx32(bsNumEnvOld) ? 1 : 0);
        // d.eA[1] = -1;
        // if ((cls & 1) === 1 && bsPointer !== 0) d.eA[1] = n + 1 - bsPointer;
        // else if (cls === VARFIX && bsPointer > 1) d.eA[1] = bsPointer - 1;
        // ```
        d.e_a[0] = -i32::from(d.e_a[1] != sx32(bs_num_env_old));
        d.e_a[1] = -1;
        if class & 1 == 1 && bs_pointer != 0 {
            d.e_a[1] = sx32(n + 1 - bs_pointer);
        } else if class == VARFIX && bs_pointer > 1 {
            d.e_a[1] = sx32(bs_pointer) - 1;
        }
        // What:     `return Ok(true)` reports a valid time grid.
        // Why:      The payload reader proceeds to the envelope and noise levels only on success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return Ok(true);
    }

    /// What:
    ///     `copy_grid` copies channel 0's time grid to channel 1 for a coupled pair:
    ///     it shifts channel 1's own previous values into slot 0
    ///     (`bs_freq_res[0]` from its last envelope,
    ///     `t_env_num_env_old` from its last border,
    ///     and `e_a[0]` from whether its old `e_a[1]` matches its old envelope count),
    ///     then copies the envelope resolution codes,
    ///     the time borders,
    ///     the noise borders,
    ///     the envelope count,
    ///     the amplitude resolution,
    ///     the noise count and `e_a[1]` from source to destination.
    ///     `let [src, dst] = &mut self.data;` destructures the two channels as mutable references
    ///     at once so one can be read while the other is written.
    /// Why:
    ///     A coupled pair carries one time grid;
    ///     the second channel needs the same grid and its
    ///     previous-frame history to map its levels onto the same slots.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// copyGrid(): void
    /// ```
    pub(super) fn copy_grid(&mut self) {
        // What:     Destructures `self.data` into `src` (channel 0) and `dst` (channel 1),
        //           both mutable references into the two-element array.
        // Why:      The copy reads `src` and writes `dst` within the same function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [src, dst] = self.data;
        // ```
        let [src, dst] = &mut self.data;
        // What:     These three assignments save destination channel 1's previous-frame values in
        //           slot 0: its last resolution, its last time border, and `e_a[0]` set to
        //           `-i32::from(dst.e_a[1] != dst.bs_num_env as i32)` where `as i32` widens the
        //           count before comparing.
        // Why:      Channel 1 was not overwritten by the grid reader (which read only channel 0),
        //           so its old values must be shifted the same way `read_grid` shifts them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // dst.bsFreqRes[0] = dst.bsFreqRes[dst.bsNumEnv];
        // dst.tEnvNumEnvOld = dst.tEnv[dst.bsNumEnv];
        // dst.eA[0] = -(dst.eA[1] !== dst.bsNumEnv ? 1 : 0);
        // ```
        dst.bs_freq_res[0] = dst.bs_freq_res[dst.bs_num_env];
        dst.t_env_num_env_old = dst.t_env[dst.bs_num_env];
        dst.e_a[0] = -i32::from(dst.e_a[1] != dst.bs_num_env as i32);
        // What:     `dst.bs_freq_res[1..].copy_from_slice(&src.bs_freq_res[1..])` copies the six
        //           resolution slots (index 1 on) from source to destination in one slice copy.
        // Why:      Slot 0 holds each channel's own previous resolution, so only this frame's slots
        //           are shared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // dst.bsFreqRes.set(src.bsFreqRes.slice(1), 1);
        // ```
        dst.bs_freq_res[1..].copy_from_slice(&src.bs_freq_res[1..]);
        // What:     Copies the remaining grid fields by value: `t_env` and `t_q` are fixed `Copy`
        //           arrays, `bs_num_env`, `bs_amp_res`, `bs_num_noise` are simple values, and
        //           `e_a[1]` is the source's transient marker.
        // Why:      Both channels must share the same grid and transient position after coupling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // dst.tEnv = src.tEnv; dst.tQ = src.tQ; dst.bsNumEnv = src.bsNumEnv;
        // dst.bsAmpRes = src.bsAmpRes; dst.bsNumNoise = src.bsNumNoise; dst.eA[1] = src.eA[1];
        // ```
        dst.t_env = src.t_env;
        dst.t_q = src.t_q;
        dst.bs_num_env = src.bs_num_env;
        dst.bs_amp_res = src.bs_amp_res;
        dst.bs_num_noise = src.bs_num_noise;
        dst.e_a[1] = src.e_a[1];
    }
}
