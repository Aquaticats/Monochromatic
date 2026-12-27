//! Where a seek really lands,
//! and what is dropped so that sound starts at the place asked for.
//!
//! A reader can only land where one of its packets begins,
//! and that is up to one packet before the place.
//! Both apps therefore ask for a little earlier than the place,
//! decode from where the reader landed,
//! and throw away the frames that lie before the place.
//! All positions here are "frames on the reader's own time line":
//! a frame is one sample for every channel,
//! and the number is the timestamp the reader puts on its packets.

/// What:
///     `PRE_ROLL_MILLISECONDS: u64` is how much earlier than the place the reader is asked to go.
///     `u64` (not `u32` or `i64`) because it multiplies a sample rate without overflowing.
/// Why:
///     A lossy decoder that was just reset gives wrong sound at first,
///     because each of its packets builds on the ones before it.
///     Eighty milliseconds is what RFC 7845 (Ogg Opus,
///     section 4.6) asks a player to decode before the place,
///     and it is several packets of MP3,
///     AAC and Vorbis too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRE_ROLL_MILLISECONDS = 80;
/// ```
const PRE_ROLL_MILLISECONDS: u64 = 80;

/// What:
///     `pub trait SeeksByFrame` is an interface (`trait`) for a reader that can be sent to a frame.
///     `type Failure;` leaves the error type to whoever implements it.
///     `seek_to_frame` answers the frame the reader landed on.
/// Why:
///     This crate knows no demuxer,
///     and each app hands in its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface SeeksByFrame { seekToFrame(frame: number): number }
/// ```
pub trait SeeksByFrame {
    /// The error the reader answers with when it refuses a frame.
    type Failure;

    /// Moves to a frame and answers with the frame landed on.
    ///
    /// # Errors
    ///
    /// The reader's own error when it cannot go there.
    fn seek_to_frame(
        &mut self,
        frame: i64,
    ) -> Result<i64, Self::Failure>;

    /// Prepares the reader for another try after a late or refused landing.
    ///
    /// # Errors
    ///
    /// The reader's own error when it cannot be made ready.
    fn prepare_retry(&mut self) -> Result<(), Self::Failure> {
        return Ok(());
    }
}

/// What:
///     `seek_to_before_the_place` asks `seek_reader` for a position before `place`.
///     `reader` is anything that implements `SeeksByFrame`,
///     lent changeably.
///     `lowest` is the first frame the reader accepts and `highest` the last one,
///     when the file says it.
///     `Reader: SeeksByFrame` says the type parameter must implement that interface.
/// Why:
///     A reader may land after the place it was asked for,
///     or refuse a place near the end of a file whose length was only estimated.
///     Both are answered by asking again from further back,
///     with a step that doubles so that a few tries reach the start.
///
/// # Errors
///
/// The reader's own error when it refuses even the lowest frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seekToBeforeThePlace(
///   place: number, rate: number, lowest: number, highest: number | undefined,
///   reader: SeeksByFrame,
/// ): void
/// ```
pub fn seek_to_before_the_place<Reader: SeeksByFrame>(
    place: i64,
    rate: u32,
    lowest: i64,
    highest: Option<i64>,
    reader: &mut Reader,
) -> Result<(), Reader::Failure> {
    // What:     `i64::try_from(...)` converts the unsigned product to the signed type of timestamps,
    //           and `.unwrap_or(i64::MAX)` takes the largest number if it did not fit.
    //           `.max(1)` keeps the step above zero, so that doubling it gets somewhere.
    // Why:      The pre-roll in frames depends on the file's sample rate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let step = Math.max(1, Math.floor((rate * PRE_ROLL_MILLISECONDS) / 1000));
    // ```
    let mut step = i64::try_from(u64::from(rate) * PRE_ROLL_MILLISECONDS / 1000)
        .unwrap_or(i64::MAX)
        .max(1);
    // What:     `match highest { Some(end) => ..., None => place }` takes the end when the file has one.
    //           `Some` and `None` are the two cases of an optional value.
    // Why:      A reader refuses a frame after the end it declares.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reachable = highest === undefined ? place : Math.min(place, highest);
    // ```
    let reachable = match highest {
        Some(end) => place.min(end),
        None => place,
    };
    // What:     `saturating_sub` subtracts and stops at the type's limit instead of overflowing.
    // Why:      One pre-roll before the place, and never before the first frame the reader accepts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let asked = Math.max(lowest, reachable - step);
    // ```
    let mut asked = reachable.saturating_sub(step).max(lowest);
    loop {
        // What:     `match` on the reader's answer: `Ok(landed)` is success, `Err(failure)` is its error.
        // Why:      Stop when the reader is at or before the place; otherwise go further back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { if (reader.seekToFrame(asked) <= place || asked === lowest) return; }
        // catch (failure) { if (asked === lowest) throw failure; }
        // ```
        match reader.seek_to_frame(asked) {
            Ok(landed) => {
                if landed <= place || asked <= lowest {
                    // What:     `Ok(())` is success with no value.
                    // Why:      The reader is where the frames can be dropped from.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return;
                    // ```
                    return Ok(());
                }
                // What:     `tracing::debug!` writes a line to the log at the quiet "debug" level.
                // Why:      A reader that overshoots is worth seeing when a seek is slow.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // log.debug({ asked, landed, place }, "the reader landed after the place");
                // ```
                tracing::debug!(asked, landed, place, "the reader landed after the place");
            }
            Err(failure) => {
                if asked <= lowest {
                    // The reader refuses every frame: hand its own error on.
                    return Err(failure);
                }
                tracing::debug!(asked, place, "the reader refused the frame");
            }
        }
        reader.prepare_retry()?;
        step = step.saturating_mul(2);
        asked = asked.saturating_sub(step).max(lowest);
    }
}

/// What:
///     `drop_before_the_place` removes from `samples` the frames that lie before `*place`.
///     `samples` is one decoded packet,
///     channels interleaved,
///     and `starts_at` the frame its first sample belongs to.
///     `place: &mut Option<i64>` is a changeable loan of "the place still to be reached";
///     `None` means sound has already started.
///     `Vec<f32>` (not a borrowed `&[f32]`) is taken and given back,
///     so that the usual packet,
///     with nothing to drop,
///     is not copied.
/// Why:
///     This is what makes the first sound after a seek the sound at the place.
///     An empty answer means the whole packet was before the place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dropBeforeThePlace(state: { place?: number }, startsAt: number, samples: number[], channels: number): number[]
/// ```
pub fn drop_before_the_place(
    place: &mut Option<i64>,
    starts_at: i64,
    mut samples: Vec<f32>,
    channels: usize,
) -> Vec<f32> {
    // What:     `let Some(target) = *place else { ... }` takes the number out of the option,
    //           or runs the block when there is none. `*place` reads through the loan.
    // Why:      Without a place to reach, every frame is kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state.place === undefined) return samples;
    // ```
    let Some(target) = *place else {
        return samples;
    };
    // What:     `usize::try_from` turns the signed distance into a count,
    //           and `.unwrap_or(0)` answers 0 for a negative one (the packet starts after the place).
    //           `usize` (not `u64`) because it indexes the list.
    //           `checked_div` gives nothing for zero channels, so `unwrap_or(0)` covers that too.
    // Why:      Only the frames between the packet's start and the place are dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const frames = channels === 0 ? 0 : Math.floor(samples.length / channels);
    // const before = Math.max(0, target - startsAt);
    // ```
    let frames = samples.len().checked_div(channels).unwrap_or(0);
    let before = usize::try_from(target.saturating_sub(starts_at)).unwrap_or(0);
    if before >= frames {
        // The whole packet lies before the place: give nothing and keep looking.
        samples.clear();
        return samples;
    }
    // What:     `*place = None` writes through the loan that the place is reached.
    // Why:      Later packets are kept whole without any arithmetic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.place = undefined;
    // ```
    *place = None;
    // What:     `drain(..n)` removes the first `n` elements and moves the rest to the front.
    // Why:      These are the frames before the place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // samples.splice(0, before * channels);
    // ```
    samples.drain(..before * channels);
    // What:     `samples` as the last expression is the return value.
    // Why:      Hand the kept sound back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return samples;
    // ```
    return samples;
}

/// What:
///     `LastSound` remembers the sound a source handed out last,
///     and the frame its first sample belongs to.
///     `#[derive(Default)]` makes the empty value:
///     nothing heard yet.
/// Why:
///     A place inside that sound,
///     or a moment after it,
///     is reached without moving the reader.
///     The level probe measures neighbouring windows of 0.1 s,
///     so the next window starts inside the last packet of the one before;
///     asking the reader to go back there would read an MP3 from its first byte again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LastSound = { startsAt: number; samples: number[]; channels: number };
/// ```
#[derive(Default)]
pub struct LastSound {
    /// The frame of the first sample that is remembered.
    starts_at: i64,
    /// The samples,
    /// channels interleaved.
    samples: Vec<f32>,
    /// How many samples make one frame.
    /// Zero while nothing is remembered.
    channels: usize,
}

/// What:
///     `impl LastSound { ... }` holds the functions of the record.
/// Why:
///     Both decode paths of both apps use them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LastSound { remember(); forget(); from() }
/// ```
impl LastSound {
    /// What:
    ///     `remember` copies the sound a source is about to hand out.
    ///     `&[f32]` is a read-only loan of the samples (the owned `Vec<f32>` stays with the caller).
    /// Why:
    ///     `clear` and `extend_from_slice` reuse the list's memory,
    ///     so nothing new is allocated for each packet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// remember(startsAt: number, samples: number[], channels: number): void
    /// ```
    pub fn remember(
        &mut self,
        starts_at: i64,
        samples: &[f32],
        channels: usize,
    ) {
        self.starts_at = starts_at;
        self.channels = channels;
        self.samples.clear();
        self.samples.extend_from_slice(samples);
    }

    /// What:
    ///     `forget` empties the record.
    /// Why:
    ///     After the reader has moved,
    ///     the remembered sound is no longer what stands before it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forget(): void
    /// ```
    pub fn forget(&mut self) {
        self.channels = 0;
        self.samples.clear();
    }

    /// What:
    ///     `from` answers the remembered sound from `place` on,
    ///     or `None` when the reader has to be moved.
    ///     An empty list means "the place is just ahead:
    ///     decode on and drop until there".
    ///     `rate` gives the reach ahead:
    ///     one pre-roll.
    /// Why:
    ///     Within that reach the decoder goes on as it was,
    ///     so the sound is the same as if nothing had moved.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// from(place: number, rate: number): number[] | undefined
    /// ```
    pub fn from(
        &self,
        place: i64,
        rate: u32,
    ) -> Option<Vec<f32>> {
        // What:     `checked_div` gives nothing when `channels` is zero, and `?` then answers `None` at once.
        // Why:      Nothing remembered means the reader has to move.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.channels === 0) return undefined;
        // ```
        let frames = self.samples.len().checked_div(self.channels)?;
        // What:     `saturating_add` adds without overflowing; `i64::try_from` converts the unsigned counts to the type of frame numbers.
        // Why:      `end` is the frame after the last remembered one, and `reach` how far past it decoding on is cheaper than moving.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = this.startsAt + frames;
        // const reach = Math.floor((rate * PRE_ROLL_MILLISECONDS) / 1000);
        // ```
        let end = self
            .starts_at
            .saturating_add(i64::try_from(frames).unwrap_or(i64::MAX));
        let reach =
            i64::try_from(u64::from(rate) * PRE_ROLL_MILLISECONDS / 1000).unwrap_or(i64::MAX);
        if place < self.starts_at || place > end.saturating_add(reach) {
            return None;
        }
        // What:     `.min(frames)` caps the count at what is there, and `[skipped * channels..]` is the rest of the list from that index;
        //           `.to_vec()` copies it and `Some(...)` answers it.
        // Why:      These are the samples from the place on, empty when the place is at or past the end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.samples.slice(Math.min(place - this.startsAt, frames) * this.channels);
        // ```
        let skipped = usize::try_from(place - self.starts_at)
            .unwrap_or(frames)
            .min(frames);
        return Some(self.samples[skipped * self.channels..].to_vec());
    }
}

/// What:
///     `#[cfg(test)] #[path = ...] mod tests;` compiles the neighbouring test file only for test runs.
/// Why:
///     The tests stay out of the shipped code and out of the identity of measured levels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // seek_to_the_place.test.ts
/// ```
#[cfg(test)]
#[path = "seek_to_the_place_tests.rs"]
mod tests;
