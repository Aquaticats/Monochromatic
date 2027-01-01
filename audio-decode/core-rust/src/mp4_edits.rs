//! What:
//!     Convert the one continuous edit used by the player into an output frame range.
//!     An edit list maps a range of media time onto the movie presentation timeline;
//!     a leading empty edit offsets the whole track and a unit-rate media edit selects what is heard.
//!     It also checks the iTunes `iTunSMPB` gapless tag against the decoded track length.
//! Why:
//!     QuickTime File Format and ISO/IEC 14496-12 section 8.6.6 describe the edit list atom,
//!     and a gapless tag and an edit list can both claim encoder delay or final padding.
//!     Reject discontinuous presentations so another reader can retain its own semantics.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function tag(text: string, total: bigint): [bigint, bigint] | undefined;
//! export function presentation(tables: Tables, total: bigint): [bigint, bigint];
//! ```

/// What:
///     `super` names the parent `mp4_clock` module.
///     From it this file imports `Tables` (the borrowed timing tables and rates),
///     `entries` (the FullBox header and entry-count reader),
///     `invalid` and `unsupported` (the two error constructors),
///     `rescale` (the exact rate conversion) and `take` (the fixed-width field reader).
/// Why:
///     The edit list shares the FullBox layout and rate arithmetic with the sample table,
///     and malformed edits must use the same error categories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Tables, entries, invalid, rescale, take, unsupported } from './mp4_clock.ts';
/// ```
use super::{
    Tables,
    entries,
    invalid,
    rescale,
    take,
    unsupported,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`.
/// Why:
///     A malformed edit entry returns `InvalidData` and a valid unsupported edit returns `Unsupported`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the functions throw an Error.
/// ```
use std::io;
/// What:
///     `std::ops::Range` is Rust's half-open range `start..end`,
///     like `{ start: bigint; end: bigint }` in TS.
///     Its siblings `RangeInclusive` include the end and a plain pair has no range methods.
/// Why:
///     The audible presentation is a start and one-past-the-end output frame,
///     and a half-open range subtracts directly for frame counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Frames = { start: bigint; end: bigint };
/// ```
use std::ops::Range;

/// What:
///     `movie_ticks` converts a frame difference into movie ticks by multiplying by `movie_rate`.
///     `u128` is an unsigned 128-bit integer;
///     its siblings `u64` and `i64` could overflow
///     when a long frame difference meets a large timescale,
///     and `u32` cannot hold either factor.
/// Why:
///     Comparing an edit endpoint against the gapless tag needs both sides in the same tick unit,
///     and the product must not overflow before the comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function movieTicks(difference: bigint, movieRate: number): bigint {
///   return difference * BigInt(movieRate);
/// }
/// ```
fn movie_ticks(
    difference: u64,
    movie_rate: u32,
) -> u128 {
    return u128::from(difference) * u128::from(movie_rate);
}

/// What:
///     `hex_token` reads the next whitespace-separated token from an `iTunSMPB` tag
///     and parses it as a hexadecimal `u64`.
///     `tokens: &mut SplitAsciiWhitespace<'_>` is a mutable borrow of the tag's token iterator;
///     its sibling `&str` would not track the read position between fields.
/// Why:
///     Every field of the iTunes gapless tag is hexadecimal,
///     and a short or non-hex token makes the tag unusable rather than an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hexToken(tokens: Iterator<string>): bigint | undefined {
///   const token = tokens.next().value;
///   if (token === undefined || !/^[0-9a-fA-F]+$/.test(token)) return undefined;
///   return BigInt('0x' + token);
/// }
/// ```
fn hex_token(tokens: &mut std::str::SplitAsciiWhitespace<'_>) -> Option<u64> {
    // `?` turns a missing token into `None` for the caller.
    let token = tokens.next()?;
    // `from_str_radix` returns `Err` for a non-hex token, which becomes `None`.
    return u64::from_str_radix(token, 16).ok();
}

/// What:
///     `tag` checks the gapless comment against the decoded length before using it.
///     `text` is the `iTunSMPB` value and `total` is the whole decoded track frame count.
///     It returns the audible `Range<u64>` from delay to delay+length,
///     or `None` if the tag is stale.
/// Why:
///     Some files retain tags from another encode,
///     and a stale tag must not cut a song short.
///     After the first field,
///     the tag lists the start delay,
///     trailing padding and retained length in hex;
///     the tag is accepted only when the delay,
///     length and padding add up to the whole track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tag(text: string, total: bigint): [bigint, bigint] | undefined {
///   const parts = text.trim().split(/\s+/);
///   // skip first field, read delay, padding and retained length in hex
///   if (delay + length + padding !== total) return undefined;
///   return [delay, delay + length];
/// }
/// ```
fn tag(
    text: &str,
    total: u64,
) -> Option<Range<u64>> {
    let mut tokens = text.split_ascii_whitespace();
    // The first field is a fixed leading word, not one of the three range numbers.
    hex_token(&mut tokens)?;
    let start = hex_token(&mut tokens)?;
    let padding = hex_token(&mut tokens)?;
    let end = start.checked_add(hex_token(&mut tokens)?)?;
    if end <= start || end.checked_add(padding)? != total {
        return None;
    }
    // `start..end` is the half-open audible frame range selected by the tag.
    return Some(start..end);
}

/// What:
///     `single_edit` reads an `elst` edit list and returns its one continuous audio interval.
///     It returns `(media_start, movie_duration)`:
///     the start in the selected media track's time base and the duration in the movie time base.
/// Why:
///     In an `elst` entry the duration uses the movie time base while the media start uses the media time base;
///     leading empty edits only offset the track and discontinuous presentations are declined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function singleEdit(bytes: Uint8Array): [bigint, bigint] {
///   const [version, count] = entries(cursor, 20);
///   // read each entry; skip start === -1; reject a second media interval or non-unit rate
/// }
/// ```
fn single_edit(mut bytes: &[u8]) -> io::Result<(u64, u64)> {
    // Version one entries hold a 64-bit duration, 64-bit start and 32-bit rate: 20 bytes.
    let wide = size_of::<u64>() + size_of::<i64>() + size_of::<i32>();
    let (version, count) = entries(&mut bytes, Some(wide))?;
    let mut edit = None;
    for _ in 0..count {
        // Version zero uses 32-bit duration and start; version one widens both to 64 bits.
        let (duration, start) = if version == 0 {
            (
                u64::from(u32::from_be_bytes(take(&mut bytes)?)),
                i64::from(i32::from_be_bytes(take(&mut bytes)?)),
            )
        } else {
            (
                u64::from_be_bytes(take(&mut bytes)?),
                i64::from_be_bytes(take(&mut bytes)?),
            )
        };
        let rate = i32::from_be_bytes(take(&mut bytes)?);
        if edit.is_some() {
            return Err(unsupported(
                "MP4 audio has more than one presentation interval",
            ));
        }
        if start == -1 {
            // A leading empty edit offsets the whole track relative to other tracks.
            continue;
        }
        // Media start must be non-negative and the playback rate must be exactly 1.0 (65536 in 16.16).
        if start < 0 || rate != 1 << i16::BITS {
            return Err(unsupported(
                "invalid MP4 media start or non-unit playback rate",
            ));
        }
        edit = Some((start as u64, duration));
    }
    return match edit {
        Some(interval) => Ok(interval),
        None => Err(unsupported("MP4 edit list has no audio interval")),
    };
}

/// What:
///     The `impl Tables<'_>` block holds the presentation-range calculation for one track's timing tables.
///     `'_` means the method works for any lifetime of the borrowed table bytes.
/// Why:
///     The edit list,
///     gapless tag and rate conversions all live on the timing `Tables` value,
///     so building a clock can call `presentation` with the same rates it converts with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Tables
/// ```
impl Tables<'_> {
    /// What:
    ///     `presentation` converts the edit list and gapless tag into one audible output frame range.
    ///     `total` is the whole decoded track length in output frames.
    ///     It prefers exact gapless metadata when both endpoints match the edit to one movie tick.
    /// Why:
    ///     Coarse movie times can round a full-track edit to either side of the end,
    ///     and an edit that extends beyond the track or starts past it is malformed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// presentation(total: bigint): [bigint, bigint] {
    ///   const precise = tagIfValid(this.itunesGapless, total);
    ///   if (this.editList === undefined) return precise ?? [0n, total];
    ///   // rescale start and duration, check bounds, reconcile with tag within one movie tick
    /// }
    /// ```
    pub(super) fn presentation(
        &self,
        total: u64,
    ) -> io::Result<Range<u64>> {
        // `match` computes the tag range only when a gapless string exists.
        let precise = match self.itunes_gapless {
            Some(text) => tag(text, total),
            None => None,
        };
        let Some(bytes) = self.edit_list else {
            // `unwrap_or` falls back to the whole track when no exact tag passed its check.
            return Ok(precise.unwrap_or(0..total));
        };
        let (media_start, movie_length) = single_edit(bytes)?;
        let start = rescale(media_start, self.media_rate, self.output_rate)?;
        if start >= total {
            return Err(invalid("MP4 edit starts beyond the track"));
        }
        if movie_length == 0 {
            // A zero movie duration means the edit runs to the end of the media.
            return Ok(start..total);
        }
        let duration = rescale(movie_length, self.movie_rate, self.output_rate)?;
        let Some(end) = start.checked_add(duration) else {
            return Err(invalid("MP4 edit end overflow"));
        };
        // One movie tick is `output_rate / movie_rate` output frames, rounded up.
        let tolerance = if self.movie_rate == self.output_rate {
            0
        } else {
            u64::from(self.output_rate.div_ceil(self.movie_rate))
        };
        if end.saturating_sub(total) > tolerance {
            return Err(invalid("MP4 edit extends beyond the track"));
        }
        let one_tick = u128::from(self.output_rate);
        // Clamp the edit end to the decoded length before comparing with the tag.
        let clipped = end.min(total);
        if let Some(exact) = precise {
            if movie_ticks(start.abs_diff(exact.start), self.movie_rate) <= one_tick
                && movie_ticks(clipped.abs_diff(exact.end), self.movie_rate) <= one_tick
            {
                return Ok(exact);
            }
        } else if movie_ticks(total - clipped, self.movie_rate) < one_tick {
            // An edit ending within one movie tick of the track end is treated as the whole end.
            return Ok(start..total);
        }
        return Ok(start..clipped);
    }
}
