//! What:
//!     Two small band tables derived from the master band table:
//!     the copy patches (which low bands feed each high band) and the limiter band borders
//!     (which groups of high bands share one gain ceiling).
//!     A patch is a pair `(start, width)`:
//!     the high band range `[usb, usb + width)` is filled by copying the low bands `[start, start + width)`,
//!     mirrored below the crossover `kx`.
//!     A worked example in numbers:
//!     with crossover `kx = 16`,
//!     high width `m = 16`,
//!     top `32` and master borders `f_master = [0, 8, 16, 24, 32]`,
//!     `calc_patches` walks down from the top border 32 to 24 and produces patch 0:
//!     width 8,
//!     start subband 8,
//!     filling high bands `[16, 24)` from low `[8, 16)`,
//!     then patch 1:
//!     width 8,
//!     start subband 8,
//!     filling `[24, 32)` from the same low range.
//!     For the limiter,
//!     a border 12 following a border 10 is too narrow when `12 < 10 * 1.327 = 13.27`,
//!     so the merge step folds it away unless it is a patch border.
//! Why:
//!     The high-band generator needs the patch list to copy the right low bands,
//!     and the gain calculator needs limiter bands wide enough that a narrow band's noise does not
//!     modulate a wide one's gain.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods calcPatches(): boolean and makeFTablelim(): void on SbrChannelState
//! ```

/// What:
///     `SbrChannelState` is the element state from `state.rs` whose patch and limiter tables these methods fill.
/// Why:
///     Both methods read and write the band tables stored on the element state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SbrChannelState } from './state.ts';
/// ```
use super::state::SbrChannelState;

/// What:
///     `SbrChannelState` has two methods here:
///     `calc_patches` builds the copy patch list from the master table,
///     and `make_f_tablelim` builds the limiter band borders from the low-resolution table and the patch borders.
///     There is one `impl` block because the two functions are the band-table derivations of
///     `frequency_band_tables.rs` that depend on the patch layout.
/// Why:
///     Keeping them beside each other shows that the limiter table uses the patches `calc_patches` just produced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // impl block with both methods
/// ```
impl SbrChannelState {
    /// What:
    ///     `calc_patches` fills `patch_num_subbands`,
    ///     `patch_start_subband` and `num_patches`:
    ///     it starts at a master border near 1 kHz (or at the top table end),
    ///     then repeatedly picks the lowest border `sb` at least `msb` below the previous top,
    ///     sets the patch width to `sb - usb` and the source start to `k0 - odd - width`,
    ///     and stops when it reaches the top `kx + m`.
    ///     It returns `false` when a step makes no progress (repeated `k` and `msb` state) or when
    ///     more than five patches would be needed,
    ///     which tells the caller the header is invalid.
    ///     `sb: i32` is declared without a value because both inner loops assign it before the
    ///     code below reads it (`let mut sb: i32;` is Rust's declaration-without-initializer).
    ///     `&mut self` lets it write the patch arrays.
    /// Why:
    ///     The header's start and stop frequencies decide the high band,
    ///     but the copy pattern comes from the master band borders and the standard's 1 kHz starting rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// calcPatches(): boolean
    /// ```
    pub(super) fn calc_patches(&mut self) -> bool {
        // What:     `(mut last_k, mut last_msb)` are the previous iteration's master index `k` and
        //           top border `msb` as `i64` (signed 64-bit integers, siblings `i32`, `usize`);
        //           they start at `-1`, a value no valid index has.
        //           The loop below compares against them and returns `false` when unchanged,
        //           which is the standard's escape from a table layout that would spin forever.
        // Why:      A malformed border table could make the loop reproduce the same state;
        //           the pair catches that instead of hanging the decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let lastK = -1n, lastMsb = -1n;
        // ```
        let (mut last_k, mut last_msb) = (-1i64, -1i64);
        // What:     `sb` is the patch's lower target border; it has no initializer because the
        //           inner loop assigns it on its first line before any read.
        // Why:      The variable is written and read inside the loop; declaring it outside avoids an
        //           extra `let` inside the loop that the exit check below needs to see.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let sb: number;
        // ```
        let mut sb: i32;
        // What:     `k0` is the first low source band from the header, cast from `usize` to `i32`
        //           for the signed arithmetic of borders and parity below.
        // Why:      The patch start is measured relative to `k0`, and the parity check adds `sb`
        //           to it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const k0 = self.k[0] as number;
        // ```
        let k0 = self.k[0] as i32;
        // What:     `msb` is the current top border, starting at `k0`;
        //           `usb` is the top of the lowest high band, starting at the crossover `kx[1]`.
        //           Both are `i32` for the signed border arithmetic.
        // Why:      Each iteration fills the gap from `usb` up to `sb` and then raises `msb`
        //           (and `usb` when a patch was made) to `sb`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let msb = k0;
        // let usb = self.kx[1];
        // ```
        let mut msb = k0;
        let mut usb = self.kx[1] as i32;
        // What:     `goal_sb` is the standard's rounded master band index for about 1 kHz:
        //           `(1000 * 2048 + rate / 2) / rate`, computed in `u32` then narrowed to `i32`.
        //           `1000u32 << 11` is `1000 * 2048`; adding `rate / 2` before the division rounds
        //           to nearest instead of truncating.
        // Why:      Starting the patch search near 1 kHz keeps the copied high band close to the
        //           low band's harmonic range at every sample rate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const goalSb = Math.trunc((((1000 << 11) + (self.sampleRate >> 1)) / self.sampleRate));
        // ```
        let goal_sb = (((1000u32 << 11) + (self.sample_rate >> 1)) / self.sample_rate) as i32;
        // What:     `top` is the highest high band `kx[1] + m[1]` as `i32`.
        // Why:      The loop stops at `sb == top`, and `goal_sb` is compared with it to choose the
        //           starting master index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const top = self.kx[1] + self.m[1];
        // ```
        let top = (self.kx[1] + self.m[1]) as i32;
        // What:     Resets the element's patch count to 0 before filling the arrays.
        // Why:      Rebuilding the table after a header change must not keep old patches.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.numPatches = 0;
        // ```
        self.num_patches = 0;
        // What:     `k` is the starting master index:
        //           when `goal_sb < top`, a small `while` loop increments a local `k` from 0 until
        //           `f_master[k]` reaches `goal_sb`, and that local value (the tail expression of
        //           the `then` block) becomes `k`;
        //           otherwise `k` starts at `n_master`, the table's last index.
        //           The `if ... else` expression assigns either branch's result.
        // Why:      Patches above 1 kHz start from the master border nearest that goal;
        //           when the whole high band is below 1 kHz, the search starts from the top table
        //           end instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let k = goalSb < top ? firstBorderAtLeast(self.fMaster, goalSb) : self.nMaster;
        // ```
        let mut k = if goal_sb < top {
            // What:     `let mut k = 0;` is the search index; the loop stops at the first
            //           master border `f_master[k] >= goal_sb`.
            // Why:      The master borders are increasing, so the first index reaching the goal is
            //           the one the standard wants.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let k = 0;
            // ```
            let mut k = 0;
            // What:     `while self.f_master[k] < goal_sb { k += 1; }` advances until the border is
            //           at or past the goal. `f_master` has `n_master + 1` entries and its last is
            //           `top`, so the loop stops before the end.
            // Why:      It finds the starting border without a separate binary search.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (self.fMaster[k] < goalSb) k++;
            // ```
            while self.f_master[k] < goal_sb {
                k += 1;
            }
            // What:     The tail expression `k` (no `;`) is this branch's value for the outer `k`.
            // Why:      It selects the master index the search found.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // k;
            // ```
            k
        } else {
            // What:     The tail expression `self.n_master` is the last master index.
            // Why:      It makes the first iteration start from the top border.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // self.nMaster;
            // ```
            self.n_master
        };
        // What:     `loop { ... }` is Rust's unconditional loop; the `break` inside and the
        //           `return false` guards end it. `let mut odd;` declares the parity variable
        //           assigned in the inner loop.
        // Why:      The standard walks patches downward from the top; one iteration builds one
        //           candidate patch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) {
        // ```
        loop {
            // What:     `odd` is the parity bit of `sb + k0`, used to keep the patched high band
            //           aligned with the QMF band grid.
            // Why:      The standard's patch source start subtracts `odd` so the copy aligns by
            //           one band when the borders have odd parity.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let odd: number;
            // ```
            let mut odd;
            // What:     The guard compares the current `k` and `msb` with the previous iteration's
            //           values; `k as i64` and `i64::from(msb)` widen to the stored `i64` type.
            //           If both are unchanged, it returns `false`.
            // Why:      No progress means the border table is malformed; returning false turns SBR
            //           off instead of looping forever.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (BigInt(k) === lastK && BigInt(msb) === lastMsb) return false;
            // ```
            if k as i64 == last_k && i64::from(msb) == last_msb {
                // What:     `return false` leaves the method with the invalid-header answer.
                // Why:      `apply` turns SBR off when `calc_patches` fails.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return false;
                // ```
                return false;
            }
            // What:     Stores the current `k` and `msb` as the previous iteration's values.
            // Why:      The next iteration's guard compares against them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // lastK = BigInt(k); lastMsb = BigInt(msb);
            // ```
            last_k = k as i64;
            last_msb = i64::from(msb);
            // What:     `let mut i = k as i64;` starts the inner downward search at master index
            //           `k`, widened to `i64` so it can go to `-1` below the first border.
            // Why:      The inner loop steps `i` down looking for the highest border `sb` that fits
            //           below `msb`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let i = BigInt(k);
            // ```
            let mut i = k as i64;
            // What:     The inner `loop` walks `i` downward:
            //           `sb = self.f_master[i as usize]` reads the border,
            //           `odd = (sb + k0) & 1` computes its parity, and `i -= 1` steps down.
            //           It breaks when `sb <= k0 - 1 + msb - odd` (the border is low enough to fit a
            //           patch below the current top) or when `i < 0` (the table ran out).
            //           `i as usize` narrows the index back for indexing; `i` is checked nonnegative
            //           by the loop condition only after the first iteration: the first border at
            //           `k` is read before `i` becomes negative, matching the standard.
            // Why:      This finds the lower target border of the next patch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (true) {
            //   sb = self.fMaster[Number(i)];
            //   odd = (sb + k0) & 1;
            //   i -= 1n;
            //   if (sb <= k0 - 1 + msb - odd || i < 0) break;
            // }
            // ```
            loop {
                sb = self.f_master[i as usize];
                odd = (sb + k0) & 1;
                i -= 1;
                if (sb <= k0 - 1 + msb - odd) || i < 0 {
                    break;
                }
            }
            // What:     The check rejects a sixth patch: `num_patches > 5` with the array length six
            //           means the next write would still fit only before padding; the standard allows
            //           at most six patches, and a seventh is an invalid header.
            // Why:      The arrays hold six patches, so counting past five is the failure limit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (self.numPatches > 5) return false;
            // ```
            if self.num_patches > 5 {
                return false;
            }
            // What:     `nsub` is the patch width in subbands: `sb - usb`, clamped at 0 by `.max(0)`.
            // Why:      When `sb` is below the current top, the gap is empty and the patch width is 0
            //           (the iteration then just resets the top marker).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const nsub = Math.max(sb - usb, 0);
            // ```
            let nsub = (sb - usb).max(0);
            // What:     Writes the patch's width and its source low subband start:
            //           `patch_num_subbands[num_patches] = nsub as usize`,
            //           and `patch_start_subband[num_patches] = (k0 - odd - nsub).max(0) as usize`.
            //           `as usize` narrows the signed `i32` to the array's unsigned index type after
            //           the clamp.
            // Why:      The copy stage mirrors a high patch of width `nsub` from the low band ending
            //           just below `k0 - odd`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // self.patchNumSubbands[self.numPatches] = nsub;
            // self.patchStartSubband[self.numPatches] = Math.max(k0 - odd - nsub, 0);
            // ```
            self.patch_num_subbands[self.num_patches] = nsub as usize;
            self.patch_start_subband[self.num_patches] = (k0 - odd - nsub).max(0) as usize;
            // What:     When the patch has positive width, `usb` and `msb` move up to `sb` and the
            //           patch count increases; when the width is zero, only `msb` resets to the
            //           crossover `kx[1]` so the next try uses the original top.
            // Why:      The standard's loop resets the reference top after an empty gap.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (nsub > 0) { usb = sb; msb = sb; self.numPatches++; }
            // else msb = self.kx[1];
            // ```
            if nsub > 0 {
                usb = sb;
                msb = sb;
                self.num_patches += 1;
            } else {
                msb = self.kx[1] as i32;
            }
            // What:     If the master border at `k` reaches `sb` by less than 3 subbands,
            //           `k = self.n_master` jumps the search to the top border next time.
            // Why:      Gaps narrower than 3 bands are not worth a patch; the standard skips ahead.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (self.fMaster[k] - sb < 3) k = self.nMaster;
            // ```
            if self.f_master[k] - sb < 3 {
                k = self.n_master;
            }
            // What:     The loop ends when `sb == top`, i.e. the patches have reached the top of the
            //           high band.
            // Why:      No more high bands are left to fill.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (sb === top) break;
            // ```
            if sb == top {
                break;
            }
        }
        // What:     After the loop, if more than one patch was made and the last patch is narrower
        //           than 3 subbands, the patch count is decremented to drop it.
        // Why:      The standard discards a too-narrow final patch; its high bands then stay silent
        //           rather than being filled by a sliver.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.numPatches > 1 && self.patchNumSubbands[self.numPatches - 1] < 3) self.numPatches--;
        // ```
        if self.num_patches > 1 && self.patch_num_subbands[self.num_patches - 1] < 3 {
            self.num_patches -= 1;
        }
        // What:     `return true` reports that a valid patch table was built.
        // Why:      The caller `make_f_derived` proceeds to the limiter table only on success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }

    /// What:
    ///     `make_f_tablelim` fills `f_tablelim` and `n_lim`,
    ///     the limiter band borders:
    ///     when the header's `bs_limiter_bands` code is above 0,
    ///     it takes the low-resolution band borders plus the patch borders,
    ///     sorts them,
    ///     merges any gap narrower than the warped resolution factor (`warped` from a three-entry table,
    ///     for example 1.327 for code 1),
    ///     and keeps patch borders where possible;
    ///     when the code is 0 it makes one band spanning the whole low-resolution range.
    /// Why:
    ///     The gain limiter adjusts groups of bands rather than single bands;
    ///     these borders define those groups,
    ///     and the warped factor makes the groups wider toward
    ///     the high end so the limiter's behaviour follows the ear's frequency resolution.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// makeFTablelim(): void
    /// ```
    pub(super) fn make_f_tablelim(&mut self) {
        // What:     `if self.bs_limiter_bands > 0` takes the merging branch when the header enables
        //           the limiter (codes 1 to 3); code 0 falls to the single-band else branch.
        // Why:      The standard turns limiter band grouping off entirely for code 0.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.bsLimiterBands > 0) {
        // ```
        if self.bs_limiter_bands > 0 {
            // What:     `warped` is the spacing factor for the limiter code:
            //           index `bs_limiter_bands - 1` picks from `[1.327_151_8, 1.185_092_8, 1.119_871_6]`,
            //           the `f32` literals with underscores for readability.
            // Why:      Each code asks for a different minimum band ratio; code 1 needs the widest
            //           spacing, code 3 the narrowest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const warped = [1.3271518, 1.1850928, 1.1198716][self.bsLimiterBands - 1];
            // ```
            let warped =
                [1.327_151_8f32, 1.185_092_8, 1.119_871_6][self.bs_limiter_bands as usize - 1];
            // What:     `np` copies `num_patches` for the border loop; `borders` is a fixed array of
            //           seven `usize` entries (the maximum six patches plus the crossover border),
            //           initialized to zeros. `borders[0]` is the crossover `kx[1]`, and each next
            //           entry adds the previous patch's width, so `borders[k]` is the top border of
            //           the first `k` patches.
            // Why:      Patch borders should stay as limiter boundaries because a gain jump at a
            //           patch edge is audible.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const np = self.numPatches;
            // const borders = new Array(7).fill(0);
            // borders[0] = self.kx[1];
            // for (let k = 1; k <= np; k++) borders[k] = borders[k - 1] + self.patchNumSubbands[k - 1];
            // ```
            let np = self.num_patches;
            let mut borders = [0usize; 7];
            borders[0] = self.kx[1];
            for k in 1..=np {
                borders[k] = borders[k - 1] + self.patch_num_subbands[k - 1];
            }
            // What:     `lim` is the working border list: a `Vec<usize>` copied from
            //           `f_tablelow[0..=n[0]]` (the low-resolution borders up to its last band),
            //           extended with the interior patch borders `borders[1..np]` when there is more
            //           than one patch, then sorted with `sort_unstable`.
            //           `to_vec()` makes an owned growable copy; `extend_from_slice` appends a slice.
            // Why:      Merging needs one sorted list that contains both the resolution borders and
            //           the patch borders; the original tables stay untouched for later frames.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const lim: number[] = self.fTablelow.slice(0, self.n[0] + 1);
            // if (np > 1) lim.push(...borders.slice(1, np));
            // lim.sort((a, b) => a - b);
            // ```
            let mut lim: Vec<usize> = self.f_tablelow[..=self.n[0]].to_vec();
            if np > 1 {
                lim.extend_from_slice(&borders[1..np]);
            }
            lim.sort_unstable();
            // What:     `n_lim` starts at `(n[0] + np).saturating_sub(1)`, the number of merged
            //           boundaries minus one (`saturating_sub` clamps at zero instead of underflowing).
            //           `out` and `inp` are the write and read indices into `lim`, starting at 0 and 1.
            // Why:      The merge loop compares the next read border `lim[inp]` with the last kept
            //           border `lim[out]` and either keeps it, drops it or replaces the kept one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let nLim = Math.max(self.n[0] + np - 1, 0);
            // let out = 0, inp = 1;
            // ```
            let mut n_lim = (self.n[0] + np).saturating_sub(1);
            let (mut out, mut inp) = (0usize, 1usize);
            // What:     The `while out < n_lim` loop merges borders narrower than the warped
            //           resolution. Each iteration examines `lim[inp]` (next) against `lim[out]`
            //           (last kept):
            //           - if `lim[inp]` is at least `warped` times `lim[out]`, keep it (advance both);
            //           - else if the two are equal or the next is not a patch border, drop the next
            //             (`inp` advances, `n_lim` shrinks by one);
            //           - else if the kept one is not a patch border, replace it with the next and
            //             drop one (`inp` advances, `n_lim` shrinks by one);
            //           - otherwise keep the next (advance both, `n_lim` shrinks by one).
            //           The two patch-border tests are written directly as
            //           `!borders[..=np].contains(&lim[inp])` and `...contains(&lim[out])`, which
            //           search the at most seven border entries for the value.
            // Why:      The result is a list where no band is narrower than the ear's resolution,
            //           while patch edges survive whenever the merge has a choice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (out < nLim) {
            //   if (lim[inp] >= lim[out] * warped) { out++; lim[out] = lim[inp]; inp++; }
            //   else if (lim[inp] === lim[out] || !borders.slice(0, np + 1).includes(lim[inp])) { inp++; nLim--; }
            //   else if (!borders.slice(0, np + 1).includes(lim[out])) { lim[out] = lim[inp]; inp++; nLim--; }
            //   else { out++; lim[out] = lim[inp]; inp++; }
            // }
            // ```
            while out < n_lim {
                // What:     Compares the next border to the kept border times `warped`, with
                //           `as f32` widening the integers for the multiplication.
                // Why:      A wide enough gap becomes a new limiter band.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (lim[inp] >= lim[out] * warped) {
                // ```
                if lim[inp] as f32 >= lim[out] as f32 * warped {
                    // What:     Keeps this border: advance `out`, copy `lim[inp]` into `lim[out]`,
                    //           advance `inp`.
                    // Why:      The kept list grows by one while `n_lim` stays the same.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // out++; lim[out] = lim[inp]; inp++;
                    // ```
                    out += 1;
                    lim[out] = lim[inp];
                    inp += 1;
                } else if lim[inp] == lim[out] || !borders[..=np].contains(&lim[inp]) {
                    // What:     Drops the next border when it equals the kept one or is not a patch
                    //           border: `inp` advances and `n_lim` shrinks by one.
                    // Why:      Duplicate or expendable resolution borders merge into the kept band.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // inp++; nLim--;
                    // ```
                    inp += 1;
                    n_lim -= 1;
                } else if !borders[..=np].contains(&lim[out]) {
                    // What:     Replaces the kept border with the next one when the kept border is
                    //           not a patch border: copies `lim[inp]` into `lim[out]`, advances `inp`,
                    //           shrinks `n_lim`.
                    // Why:      This keeps a patch border at the cost of a non-patch one.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // lim[out] = lim[inp]; inp++; nLim--;
                    // ```
                    lim[out] = lim[inp];
                    inp += 1;
                    n_lim -= 1;
                } else {
                    // What:     Both borders are patch borders: advances `out`, copies the next border
                    //           into the new slot, and advances `inp`.
                    // Why:      A kept patch border and a following border both survive as separate
                    //           limiter bands.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // out++; lim[out] = lim[inp]; inp++;
                    // ```
                    out += 1;
                    lim[out] = lim[inp];
                    inp += 1;
                }
            }
            // What:     Copies the first `n_lim + 1` entries of `lim` into `f_tablelim` with
            //           `copy_from_slice`, then stores `n_lim` into `self.n_lim`.
            // Why:      The gain calculator reads `f_tablelim` bands 0 to `n_lim` and needs the
            //           element's count to match.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // self.fTablelim.set(lim.slice(0, nLim + 1));
            // self.nLim = nLim;
            // ```
            self.f_tablelim[..=n_lim].copy_from_slice(&lim[..=n_lim]);
            self.n_lim = n_lim;
        } else {
            // What:     With the limiter off, the table has one band from the first to the last
            //           low-resolution border: `f_tablelim[0] = f_tablelow[0]`,
            //           `f_tablelim[1] = f_tablelow[n[0]]`, and `n_lim = 1`.
            // Why:      One limiter band means the same gain ceiling applies across the whole high band.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // self.fTablelim[0] = self.fTablelow[0];
            // self.fTablelim[1] = self.fTablelow[self.n[0]];
            // self.nLim = 1;
            // ```
            self.f_tablelim[0] = self.f_tablelow[0];
            self.f_tablelim[1] = self.f_tablelow[self.n[0]];
            self.n_lim = 1;
        }
    }
}
