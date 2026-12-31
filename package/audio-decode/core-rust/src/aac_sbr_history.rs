//! What:
//!     Keep the noise generator at a repeated spectral band replication (SBR) header aligned with
//!     continuous playback after a seek.
//!     Each MP4 decoder owns its observations,
//!     keyed by the absolute packet index.
//!     An observation is the pair of noise table positions the imported decoder reached just before
//!     its high-frequency assembly step.
//! Why:
//!     A fresh SBR decoder starts its noise and sinusoid sequence at zero.
//!     The two HE-AAC player fixtures repeat their in-band SBR header every ten packets,
//!     and without the earlier positions a seek produces different high-frequency noise than uninterrupted playback.
//!     The imported decoder in `src/vendor/rusty-aac-decoder` exposes those positions for one packet at a time,
//!     so this file remembers the last few reliable ones and restores the matching phase on a seek.
//!     The MP4 caller gives packets stable indices,
//!     and the mechanism follows the imported decoder's `restore_sbr_phase` and `observed_sbr_phase`
//!     contract described in its README.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class History {
//!   private seen: Array<[number, SbrPhase] | undefined>;
//!   private cursor: number;
//!   private next: number | undefined;
//!   private longest: number;
//!   reset(): void { /* stop treating the next packet as continuous */ }
//!   before(packet: number): SbrPhase | undefined { /* restore only a saved phase */ }
//!   after(packet: number, phase: SbrPhase | undefined): void { /* record a continuous pass */ }
//! }
//! ```

/// What:
///     `super` reaches the parent `aac` module,
///     and `Decoder` is the AAC wrapper this file adds the numbered-packet method to.
///     Its siblings are the `aac::Layout` type and the other files in the crate.
/// Why:
///     The history bool lives inside one stream's `Decoder`,
///     and the numbered decode method is written as an inherent method on that same type so callers
///     still use one decoder API.
///     Importing the type keeps the implementation block below readable without a module prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Decoder } from "./aac.ts";
/// ```
use super::Decoder;

/// What:
///     `rusty_aac_decoder::decode::SbrPhase` is the imported decoder's opaque snapshot of the noise
///     and sinusoid table positions before high-frequency assembly.
///     It is `Copy`,
///     so reading a saved phase duplicates its few numbers rather than moving ownership.
///     Its siblings are the other decoder result types such as the sample block and stream configuration.
/// Why:
///     This file stores one snapshot per observed header and hands it back to the decoder before
///     replaying the matching packet.
///     The type is imported from the decoder so this wrapper can neither inspect nor invent phase values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node module defines this; it is a plain value type inside src/vendor/rusty-aac-decoder.
/// type SbrPhase = { spectrum: unknown; positions: [[number, number], [number, number]] };
/// ```
use rusty_aac_decoder::decode::SbrPhase;

/// What:
///     `std::io` is Rust's standard input and output module,
///     used here only for its error result type.
/// Why:
///     The numbered decode method shares the `io::Result` error channel of the rest of the AAC wrapper,
///     so a packet error reaches the player through the same type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a function throws an Error.
/// ```
use std::io;

/// What:
///     `HEADERS: usize` is the number of recent SBR header phases the ring keeps,
///     six.
///     `usize` is the machine's unsigned memory-sized integer for array lengths;
///     its siblings are `u32`,
///     `u64` and `isize`.
/// Why:
///     `ticks.he-aac-v2.m4a` contains six observed headers,
///     one every ten packets.
///     Retaining that many recent positions regardless of track or playback duration
///     covers the whole fixture's header set without growing with track length.
///     `usize` is needed because the value sizes an array and indexes its ring;
///     `u32` and `u64` would require casts at those uses,
///     and `isize` is signed though the length is never negative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEADERS = 6;
/// ```
const HEADERS: usize = 6;

/// What:
///     `History` is a fixed ring of `Option<(u32, SbrPhase)>` entries captured during uninterrupted playback.
///     Each entry pairs the absolute packet number with the decoder phase observed after that packet.
///     `Option<T>` is Rust's `T | undefined`;
///     its sibling `Result<T, E>` carries either a value or an error,
///     while a missing ring slot here is simply empty and never an error.
///     `(u32, SbrPhase)` is a tuple,
///     an ordered fixed-length group like `[number, SbrPhase]` in TS.
///     `#[derive(Default)]` generates the code that makes an empty ring,
///     zero cursor and no next packet.
/// Why:
///     A seek must never overwrite reliable measurements with estimates derived from a restarted decoder.
///     Ring storage has a fixed bound because only the most recent header positions can match a nearby seek,
///     and the cursor walks slots without shifting the array.
///     `Option` distinguishes an empty slot from a real phase because `SbrPhase` has no default value,
///     and the `Result` sibling would claim an empty slot is a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type History = {
///   seen: Array<[number, SbrPhase] | undefined>;
///   cursor: number;
///   next: number | undefined;
///   longest: number;
/// };
/// ```
#[derive(Default)]
pub(super) struct History {
    /// What:
    ///     `seen: [Option<(u32, SbrPhase)>; HEADERS]` is the fixed six-slot ring.
    ///     Each slot is either empty (`None`) or holds a packet number and observed phase (`Some`).
    ///     `[T; N]` is a fixed-size array stored inline,
    ///     the sibling of the growable `Vec<T>` and the borrowed slice `&[T]`.
    /// Why:
    ///     The number of retained headers is fixed by the fixture and never grows,
    ///     so inline array storage avoids heap allocation.
    ///     `Vec` would allow the ring to grow without need,
    ///     and `&[T]` cannot own the observations beyond a call.
    seen: [Option<(u32, SbrPhase)>; HEADERS],
    /// What:
    ///     `cursor: usize` is the next ring slot to overwrite,
    ///     moving from zero to five and wrapping.
    /// Why:
    ///     Round-robin replacement keeps the newest observations without shifting earlier entries.
    ///     `usize` indexes the array directly;
    ///     `u32` and `u64` would need casts for indexing and `isize` is signed.
    cursor: usize,
    /// What:
    ///     `next: Option<u32>` is the packet number expected from the currently continuous pass,
    ///     or `None` when this stream is not in a continuous pass.
    ///     `Option` is explained on `seen`;
    ///     its absent variant `None` stops all observation recording.
    /// Why:
    ///     Only decoding packet zero onward without a discontinuity can produce an exact phase.
    ///     Tracking the expected next number lets `before` and `after` tell continuous playback from a
    ///     seek that landed at an arbitrary packet.
    ///     `u32` matches the MP4 packet index API;
    ///     `u64` is wider and `i32` would be signed though packet numbers never are.
    next: Option<u32>,
    /// What:
    ///     `longest: u32` is one past the highest packet number this history has observed,
    ///     used to reject an old or repeated packet from overwriting newer slots.
    /// Why:
    ///     A replay from an earlier packet during the same continuous pass must keep the first
    ///     observation of each slot,
    ///     so a packet number below this bound is ignored.
    ///     `u32` matches packet numbers;
    ///     `u64` is wider and `i64` would be signed.
    longest: u32,
}

/// What:
///     The `impl History` block holds the three operations on the phase ring:
///     clearing continuity,
///     looking up a saved phase,
///     and recording a new observation.
/// Why:
///     The decoder calls these in packet order,
///     and keeping them together shows the whole state machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the History type.
/// ```
impl History {
    /// What:
    ///     `reset` stops treating the current stream as one continuous pass by clearing `next`.
    ///     It deliberately keeps `seen`,
    ///     `cursor` and `longest`,
    ///     so saved observations survive a seek.
    /// Why:
    ///     `Decoder::reset` runs on every seek.
    ///     The next packet after that seek may be a midpoint,
    ///     so it must not be accepted as the next packet of the old continuous run,
    ///     while the earlier saved phases are still useful for restoring.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reset(): void { this.next = undefined; }
    /// ```
    pub(super) fn reset(&mut self) {
        // What:
        //     `self.next = None` writes the absent `Option` variant into the expected-packet slot.
        // Why:
        //     Clearing it makes the next `before` call take the non-continuous path and search the ring.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.next = undefined;
        // ```
        self.next = None;
    }

    /// What:
    ///     `before` prepares the decoder for packet `number` and returns a saved phase when one matches.
    ///     `Option<SbrPhase>` is `SbrPhase | undefined`;
    ///     `Some` carries a saved phase and `None` means no restoration is needed or none is known.
    ///     A reset outside packet zero can reconstruct filters from nearby packets,
    ///     so only continuous decoding from packet zero records an exact phase.
    /// Why:
    ///     The spectrum and envelope lengths may change between headers,
    ///     so a phase observed at another point in the stream is not an estimate this decoder can use.
    ///     The method also rejects any further recording on a discontinuous pass by setting `next` to `None`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// before(number: number): SbrPhase | undefined {
    ///   if (number === 0) this.next = 0;
    ///   if (this.next === number) return undefined;
    ///   this.next = undefined;
    ///   return this.seen.flat().find((entry) => entry?.[0] === number)?.[1];
    /// }
    /// ```
    fn before(
        &mut self,
        number: u32,
    ) -> Option<SbrPhase> {
        // What:
        //     `number == 0` is true when the caller decodes the stream's very first packet.
        //     `self.next = Some(0)` wraps zero in the present `Option` variant to start a continuous pass.
        // Why:
        //     Packet zero is the only point from which a full uninterrupted decode can begin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (number === 0) this.next = 0;
        // ```
        if number == 0 {
            self.next = Some(0);
        }
        // What:
        //     This compares the expected continuous packet number with the requested `number`.
        //     `Some(number)` wraps the requested number in the present `Option` variant for the comparison.
        // Why:
        //     When they match, decoding is still continuous and the decoder already holds the correct phase,
        //     so no saved value should be restored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.next === number) return undefined;
        // ```
        if self.next == Some(number) {
            // `None` is the absent `Option` variant and tells the caller not to restore a phase.
            return None;
        }
        // What:
        //     `self.next = None` clears continuity for every packet reached by a seek or gap.
        // Why:
        //     A decoder restarted outside packet zero may synthesize approximations,
        //     and those estimates must never be saved as exact observations.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.next = undefined;
        // ```
        self.next = None;
        // What:
        //     `for entry in self.seen.iter().flatten()` walks the fixed ring by reference,
        //     skipping empty slots by flattening `Option` entries into their `(u32, SbrPhase)` pairs.
        //     `let (at, phase) = *entry` copies the pair out because both fields are `Copy`.
        //     When `at == number`, `return Some(phase)` wraps the phase in the present `Option` variant and leaves `before`.
        // Why:
        //     The ring holds six slots and an unordered wrap-around,
        //     so an in-order scan of those slots is the whole lookup and a named method cannot carry the captured `number`.
        //     Falling through the loop to `None` means no saved phase matches.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const entry of this.seen.flat()) {
        //   if (entry !== undefined && entry[0] === number) return entry[1];
        // }
        // return undefined;
        // ```
        for entry in self.seen.iter().flatten() {
            let (at, phase) = *entry;
            if at == number {
                return Some(phase);
            }
        }
        // `None` is the absent `Option` variant returned when the ring holds no phase for this packet.
        return None;
    }

    /// What:
    ///     `after` records the phase observed after decoding packet `number`,
    ///     but only while the stream stays continuous and the packet is newer than anything recorded.
    ///     Its `phase` argument is `Option<SbrPhase>` because a packet without an in-band header
    ///     produces no observation.
    /// Why:
    ///     Recording only after a valid continuous decode prevents a seek replay from replacing exact measurements.
    ///     Ignoring packets older than `longest` keeps the first observation of a slot when a continuous pass
    ///     is replayed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// after(number: number, phase: SbrPhase | undefined): void {
    ///   if (this.next !== number) return;
    ///   this.next = number + 1;
    ///   if (number < this.longest) return;
    ///   this.longest = number + 1;
    ///   if (phase !== undefined) {
    ///     this.seen[this.cursor] = [number, phase];
    ///     this.cursor = (this.cursor + 1) % this.seen.length;
    ///   }
    /// }
    /// ```
    fn after(
        &mut self,
        number: u32,
        phase: Option<SbrPhase>,
    ) {
        // What:
        //     This compares the expected continuous packet number with `number`,
        //     wrapping `number` in `Some` for the comparison.
        // Why:
        //     A packet decoded after a seek is not part of the continuous observation pass,
        //     so its phase must not enter the ring.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.next !== number) return;
        // ```
        if self.next != Some(number) {
            return;
        }
        // What:
        //     `number.checked_add(1)` returns `Some(number + 1)` unless `number` is `u32::MAX`,
        //     in which case it returns `None` and ends the continuous pass.
        // Why:
        //     Advancing to the next packet number makes the following packet continuous;
        //     the overflow case cannot name a next packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.next = number + 1;
        // ```
        self.next = number.checked_add(1);
        // What:
        //     This returns early when `number` is less than the highest observed number.
        // Why:
        //     A resumed continuous pass that repeats an old packet must not overwrite the first saved phase.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (number < this.longest) return;
        // ```
        if number < self.longest {
            return;
        }
        // What:
        //     `number.saturating_add(1)` advances the highest observed bound without wrapping at `u32::MAX`.
        // Why:
        //     Every later packet below this bound is old and rejected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.longest = number + 1;
        // ```
        self.longest = number.saturating_add(1);
        // What:
        //     `if let Some(value) = phase` extracts the observed phase when the packet had an in-band header;
        //     `self.seen[self.cursor] = Some((number, value))` wraps the pair in the present `Option` variant
        //     and stores it at the cursor;
        //     `self.cursor = (self.cursor + 1) % self.seen.len()` advances and wraps the ring position.
        // Why:
        //     A packet without a header has no phase to remember,
        //     and a header packet replaces the oldest slot once the six-slot ring is full.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (phase !== undefined) {
        //   this.seen[this.cursor] = [number, phase];
        //   this.cursor = (this.cursor + 1) % this.seen.length;
        // }
        // ```
        if let Some(value) = phase {
            self.seen[self.cursor] = Some((number, value));
            self.cursor = (self.cursor + 1) % self.seen.len();
        }
    }
}

/// What:
///     The `impl Decoder` block adds one MP4-oriented decode method to the AAC wrapper.
/// Why:
///     Numbered decoding needs the parent's private `history`,
///     `raw` and layout methods,
///     so the method lives in this child module beside the history type it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Decoder type in ./aac_sbr_history.ts.
/// ```
impl Decoder {
    /// What:
    ///     `decode_numbered` decodes one packet that has a stable MP4 packet index,
    ///     restoring a saved SBR phase when the index matches an observation,
    ///     and recording a new observation after a continuous packet.
    ///     `packet: &[u8]` borrows the compressed access unit read-only.
    ///     `trim_start` drops that many output frames from the front;
    ///     `trim_end` is zero because MP4 trims only from the clock side here.
    /// Why:
    ///     MP4 supplies stable packet indices across seeks,
    ///     including any priming packets and fragments.
    ///     Other transports have no numbered history and stay on the unnumbered `decode` path,
    ///     so their behaviour is unchanged.
    ///     The returned `Vec<f32>` owns the trimmed interleaved samples,
    ///     the same type as `decode`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decodeNumbered(packet: Uint8Array, number: number, trimStart: bigint): Float32Array {
    ///   if (!this.highEfficiency()) return this.decode(packet, trimStart, 0n);
    ///   const history = (this.history ??= new History());
    ///   const phase = history.before(number);
    ///   if (phase !== undefined) this.raw().restoreSbrPhase(phase);
    ///   const samples = this.decode(packet, trimStart, 0n);
    ///   if (this.raw) history.after(number, this.raw.observedSbrPhase());
    ///   return samples;
    /// }
    /// ```
    pub(crate) fn decode_numbered(
        &mut self,
        number: u32,
        packet: &[u8],
        trim_start: u64,
    ) -> io::Result<Vec<f32>> {
        // What:
        //     `self.high_efficiency()` checks the layout's SBR flag,
        //     and the `!` inverts it so plain AAC-LC takes the early return.
        // Why:
        //     Plain AAC-LC has no SBR header phases to restore or record,
        //     so skipping this machinery keeps its packet path identical to the ordinary wrapper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.highEfficiency()) return this.decode(packet, trimStart, 0n);
        // ```
        if !self.high_efficiency() {
            // `self.decode(packet, trim_start, 0)` returns the ordinary trimmed samples with zero end trim.
            return self.decode(packet, trim_start, 0);
        }
        // What:
        //     `self.history.get_or_insert_with(Box::default)` borrows the optional history slot mutably.
        //     When absent, it calls `Box::default()` to allocate a default `History` on the heap and fills the slot.
        //     `Box<T>` owns a heap value and keeps the decoder enum small;
        //     its siblings `Rc<T>` and `Arc<T>` add reference counting this single owner does not need.
        //     `Box::default()` is the wrapper constructor for a default heap value.
        // Why:
        //     Only HE-AAC streams with numbered decoding need the ring,
        //     and creating it lazily means other streams allocate nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const history = (this.history ??= new History());
        // ```
        let history = self.history.get_or_insert_with(Box::default);
        // What:
        //     `history.before(number)` asks the ring for a phase saved at this packet index.
        //     `if let Some(phase) = ...` runs the body only when the absent/present `Option` holds a phase,
        //     binding it to `phase`.
        // Why:
        //     A seek near a previously heard header can restore the exact noise sequence before decoding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const phase = history.before(number);
        // if (phase !== undefined) this.raw().restoreSbrPhase(phase);
        // ```
        if let Some(phase) = history.before(number) {
            // What:
            //     `self.raw()?` returns the mutable raw decoder and propagates any creation error.
            //     `.restore_sbr_phase(phase)` tells the imported decoder to use this phase for the next packet only.
            // Why:
            //     The raw decoder owns the noise table state and validates whether the restored phase matches this header.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.raw().restoreSbrPhase(phase);
            // ```
            self.raw()?.restore_sbr_phase(phase);
        }
        // What:
        //     This calls `self.decode(packet, trim_start, 0)` with no end trim,
        //     and `?` propagates a decode error before any observation is recorded.
        // Why:
        //     Decoding advances the raw state and yields the samples the player consumes;
        //     a failed packet must not be recorded as a valid header observation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const samples = this.decode(packet, trimStart, 0n);
        // ```
        let samples = self.decode(packet, trim_start, 0)?;
        // What:
        //     `if let (Some(observations), Some(raw)) = (&mut self.history, &self.raw)` borrows the history mutably
        //     and the raw decoder immutably at the same time, running only when both exist after decoding.
        //     `raw.observed_sbr_phase()` returns `Option<SbrPhase>`,
        //     which is passed to `observations.after(number, ...)`.
        // Why:
        //     A failed lazy decoder or an absent history leaves nothing to record,
        //     and borrowing the two fields separately is allowed because they are distinct fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.raw) history.after(number, this.raw.observedSbrPhase());
        // ```
        if let (Some(observations), Some(raw)) = (&mut self.history, &self.raw) {
            observations.after(number, raw.observed_sbr_phase());
        }
        // What:
        //     `Ok(samples)` returns the samples after this packet's SBR phase restore and observation update ran.
        // Why:
        //     The caller receives the same owned sample vector as the unnumbered path, now with any saved phase applied first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return samples;
        // ```
        return Ok(samples);
    }
}

/// What:
///     The `tests` module holds this file's phase-history checks in a sidecar file.
/// Why:
///     The tests stay beside the code without counting toward this file's code line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./aac_sbr_history_tests.ts";
/// ```
#[cfg(test)]
#[path = "aac_sbr_history_tests.rs"]
mod tests;
