//! What:
//!     Decide whether a held MP4 has moving video and how much time its header declares.
//!     A `mvhd` movie header carries the timescale and duration,
//!     a `hdlr` handler box names the track type,
//!     and a `stsd` sample description lists the codec of a video track.
//! Why:
//!     The player reserves a smaller read-ahead window only when a file has both audio and moving video,
//!     and a still cover image must not shrink that window.
//!     ISO/IEC 14496-12 defines MovieHeaderBox,
//!     HandlerBox and SampleDescriptionBox.
//!     Skip encoded media,
//!     cover art and packet tables by their declared extents.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function movingPictureDuration(input: ReadSeek): number | undefined;
//! ```

/// What:
///     `super` names the parent `mp4` module.
///     It supplies `header` (the validated root box header reader) and
///     `invalid` (the malformed-field error constructor).
/// Why:
///     The picture probe walks the same root box extents as opening,
///     and must report a short probe field as malformed input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { header } from './mp4_root.ts';
/// import { invalid } from './mp4.ts';
/// ```
use super::{
    header,
    invalid,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` supplies `io::Result` and `io::Error`,
///     while `Read` and `Seek` are the source traits.
/// Why:
///     The probe seeks over large boxes and reads short fixed fields,
///     and every read can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the probe throws an Error.
/// ```
use std::{
    io::{
        self,
        Read,
        Seek,
    },
    ops::Range,
};

/// What:
///     `find` locates one direct child box of type `kind` inside `parent` without reading sibling bodies.
///     It returns the child's body range or `None` when no child matches.
/// Why:
///     A video track's `mdia`,
///     `hdlr` or `mvhd` can be found by walking declared extents only,
///     so a large media payload between boxes is skipped by seek.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function find(input: ReadSeek, parent: ByteRange, kind: string): ByteRange | undefined {
///   for (const child of boxes(parent)) if (child.kind === kind) return child.body;
///   return undefined;
/// }
/// ```
fn find<R: Read + Seek>(
    input: &mut R,
    parent: Range<u64>,
    kind: &[u8; 4],
) -> io::Result<Option<Range<u64>>> {
    let mut at = parent.start;
    while let Some(child) = header(input, at, parent.end)? {
        if &child.kind == kind {
            return Ok(Some(child.body));
        }
        at = child.body.end;
    }
    return Ok(None);
}

/// What:
///     `prefix` reads the next `N` bytes from `input` after checking they lie inside `body`.
///     `const N: usize` is a compile-time field width,
///     returned inline as `[u8; N]` without allocating.
///     Its siblings are `Vec<u8>` and `&[u8]`.
/// Why:
///     A short field must not be completed with bytes from another box,
///     so the length check compares the field width with the declared box body before reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prefix(input: ReadSeek, body: ByteRange, width: number): Uint8Array {
///   if (body.end - body.start < BigInt(width)) throw invalid('short MP4 picture probe field');
///   const bytes = new Uint8Array(width); input.readExact(bytes); return bytes;
/// }
/// ```
fn prefix<const N: usize>(
    input: &mut impl Read,
    body: &Range<u64>,
) -> io::Result<[u8; N]> {
    if body.end - body.start < N as u64 {
        return Err(invalid("short MP4 picture probe field"));
    }
    let mut bytes = [0; N];
    input.read_exact(&mut bytes)?;
    return Ok(bytes);
}

/// What:
///     `moving` checks whether a video media (`mdia`) box describes a moving-picture codec rather than a still image.
///     It walks `minf` → `stbl` → `stsd`,
///     then reads the sample entry types.
/// Why:
///     A video handler without a recognized still format keeps the moving-picture policy,
///     and any moving entry matters when a track has several sample descriptions.
///     The still-image exclusions match the previous player's behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moving(input: ReadSeek, media: ByteRange): boolean {
///   // find minf/stbl/stsd; read entry count; return true if any entry is not png/jpeg/webp/gif
/// }
/// ```
pub(super) fn moving<R: Read + Seek>(
    input: &mut R,
    media: Range<u64>,
) -> io::Result<bool> {
    let mut span = media;
    for kind in [b"minf", b"stbl", b"stsd"] {
        let Some(child) = find(input, span, kind)? else {
            return Ok(true);
        };
        span = child;
    }
    // Skip the version, flags and entry count before the sample entry boxes.
    let fields = prefix::<8>(input, &span)?;
    let count = u32::from_be_bytes([fields[4], fields[5], fields[6], fields[7]]);
    let mut at = span.start + fields.len() as u64;
    for _ in 0..count {
        let Some(entry) = header(input, at, span.end)? else {
            return Ok(true);
        };
        // Preserve the still-image codec exclusions of the previous player.
        if !matches!(
            &entry.kind,
            b"png " | b"jpeg" | b"jpe " | b"mjpg" | b"mjpa" | b"mjpb" | b"webp" | b"gif "
        ) {
            return Ok(true);
        }
        at = entry.body.end;
    }
    // A sample description with zero entries keeps the moving-picture policy.
    return Ok(count == 0);
}

/// What:
///     `duration` reads the movie clock from a `mvhd` body and returns its duration in seconds.
///     `span` is the `mvhd` body range.
///     Version one uses 64-bit creation,
///     modification and duration fields.
/// Why:
///     The movie header stores a timescale and a duration in those ticks,
///     and an unknown all-ones value or zero rate means no usable duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function duration(input: ReadSeek, span: ByteRange): number | undefined {
///   // version 0: timescale at offset 12, 32-bit duration at 16; version 1: offset 20 and 64-bit duration
///   return rate === 0 || ticks === 0 || ticks === MAX ? undefined : Number(ticks) / rate;
/// }
/// ```
fn duration<R: Read + Seek>(
    input: &mut R,
    span: Range<u64>,
) -> io::Result<Option<f64>> {
    let version = prefix::<1>(input, &span)?[0];
    let (offset, width) = match version {
        0 => (12, 4),
        1 => (20, 8),
        _ => return Ok(None),
    };
    if span.end - span.start < offset + 4 + width {
        return Err(invalid("short MP4 movie duration"));
    }
    input.seek(io::SeekFrom::Start(span.start + offset))?;
    let rate = u32::from_be_bytes(prefix(input, &span)?);
    let ticks = if width == 4 {
        let value = u32::from_be_bytes(prefix(input, &span)?);
        if value == u32::MAX {
            return Ok(None);
        }
        u64::from(value)
    } else {
        // Version one stores the duration as a big-endian 64-bit word.
        u64::from_be_bytes(prefix(input, &span)?)
    };
    if rate == 0 || ticks == 0 || ticks == u64::MAX {
        return Ok(None);
    }
    return Ok(Some(ticks as f64 / f64::from(rate)));
}

/// What:
///     `moving_picture_duration` probes a source starting at byte zero without an end seek or a decoder.
///     It returns the movie's declared duration in seconds only when the file has both audio and moving video.
/// Why:
///     Only a file containing both audio and moving video can require a reduced read-ahead window,
///     and the held-file probe must answer that before opening a full playback reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function movingPictureDuration(input: ReadSeek): number | undefined {
///   // find moov, then walk mvhd and trak children for audio and moving video and a positive duration
/// }
/// ```
pub fn moving_picture_duration(input: &mut (impl Read + Seek)) -> io::Result<Option<f64>> {
    let Some(movie) = find(input, 0..u64::MAX, b"moov")? else {
        return Ok(None);
    };
    let mut seconds = None;
    let mut audio = false;
    let mut video = false;
    let mut at = movie.start;
    while let Some(item) = header(input, at, movie.end)? {
        at = item.body.end;
        match &item.kind {
            b"mvhd" => seconds = duration(input, item.body)?,
            b"trak" => {
                let Some(media) = find(input, item.body, b"mdia")? else {
                    continue;
                };
                let Some(handler) = find(input, media.clone(), b"hdlr")? else {
                    continue;
                };
                let fields = prefix::<12>(input, &handler)?;
                // Handler type sits at offset 8 in the 12-byte handler prefix.
                match &fields[8..] {
                    b"soun" => audio = true,
                    b"vide" if !video => video = moving(input, media)?,
                    _ => {}
                }
            }
            // Other movie children hold no audio or video handler for this probe.
            _ => {}
        }
        if audio && video && seconds.is_some() {
            return Ok(seconds);
        }
    }
    return Ok(None);
}
