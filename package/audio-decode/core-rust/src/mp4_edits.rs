//! Convert the one continuous edit used by the player into an output frame range.
//! Reject discontinuous presentations so another reader can retain its own semantics.

use super::{
    Tables,
    entries,
    invalid,
    rescale,
    take,
    unsupported,
};
use std::io;
use std::ops::Range;

/// What:
/// Check the gapless comment against the decoded length before using it.
/// Why:
/// Some files retain tags from another encode.
/// A stale tag must not cut a song short.
/// In TypeScript,
/// `if (delay + length + padding === total) return [delay, delay + length]`.
fn movie_ticks(
    difference: u64,
    movie_rate: u32,
) -> u128 {
    return u128::from(difference) * u128::from(movie_rate);
}

fn hex_token(tokens: &mut std::str::SplitAsciiWhitespace<'_>) -> Option<u64> {
    let token = tokens.next()?;
    return u64::from_str_radix(token, 16).ok();
}

fn tag(
    text: &str,
    total: u64,
) -> Option<Range<u64>> {
    let mut tokens = text.split_ascii_whitespace();
    hex_token(&mut tokens)?;
    let start = hex_token(&mut tokens)?;
    let padding = hex_token(&mut tokens)?;
    let end = start.checked_add(hex_token(&mut tokens)?)?;
    if end <= start || end.checked_add(padding)? != total {
        return None;
    }
    return Some(start..end);
}

/// In an elst entry the duration uses the movie time base.
/// The start instead uses the selected media track's time base.
fn single_edit(mut bytes: &[u8]) -> io::Result<(u64, u64)> {
    let wide = size_of::<u64>() + size_of::<i64>() + size_of::<i32>();
    let (version, count) = entries(&mut bytes, Some(wide))?;
    let mut edit = None;
    for _ in 0..count {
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

impl Tables<'_> {
    /// What:
    /// Prefer exact gapless metadata if both endpoints match the edit to one movie tick.
    /// Why:
    /// Coarse movie times can round a full-track edit to either side of the end.
    /// In TypeScript,
    /// `return agrees(edit, tag) ? tag : clamp(edit, total)`.
    pub(super) fn presentation(
        &self,
        total: u64,
    ) -> io::Result<Range<u64>> {
        let precise = match self.itunes_gapless {
            Some(text) => tag(text, total),
            None => None,
        };
        let Some(bytes) = self.edit_list else {
            return Ok(precise.unwrap_or(0..total));
        };
        let (media_start, movie_length) = single_edit(bytes)?;
        let start = rescale(media_start, self.media_rate, self.output_rate)?;
        if start >= total {
            return Err(invalid("MP4 edit starts beyond the track"));
        }
        if movie_length == 0 {
            return Ok(start..total);
        }
        let duration = rescale(movie_length, self.movie_rate, self.output_rate)?;
        let Some(end) = start.checked_add(duration) else {
            return Err(invalid("MP4 edit end overflow"));
        };
        let tolerance = if self.movie_rate == self.output_rate {
            0
        } else {
            u64::from(self.output_rate.div_ceil(self.movie_rate))
        };
        if end.saturating_sub(total) > tolerance {
            return Err(invalid("MP4 edit extends beyond the track"));
        }
        let one_tick = u128::from(self.output_rate);
        let clipped = end.min(total);
        if let Some(exact) = precise {
            if movie_ticks(start.abs_diff(exact.start), self.movie_rate) <= one_tick
                && movie_ticks(clipped.abs_diff(exact.end), self.movie_rate) <= one_tick
            {
                return Ok(exact);
            }
        } else if movie_ticks(total - clipped, self.movie_rate) < one_tick {
            return Ok(start..total);
        }
        return Ok(start..clipped);
    }
}
