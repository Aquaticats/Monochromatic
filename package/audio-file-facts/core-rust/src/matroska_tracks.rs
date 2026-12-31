// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Read Matroska Segment Info and TrackEntry audio properties.
//!     Info holds the timestamp scale and the optional duration,
//!     while each TrackEntry names a codec and carries an Audio element with rate,
//!     channels and precision.
//! Why:
//!     The Matroska codec mappings define CodecID names,
//!     and RFC 9559 sections 5.1.2 and 5.1.4 define the clock,
//!     defaults and element identifiers.
//!     File details follows the first audio track and keeps its unique ID for tag matching.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readTracks(input: Input, span: Span, facts: AudioFileFacts): Selected;
//! ```

/// What:
///     `super` names the parent Matroska module.
///     From it this file imports the shared `AudioFileFacts` record,
///     the `Input` cursor,
///     the `Span` byte range,
///     the `invalid` error constructor,
///     and the `Walker` child-element walker.
/// Why:
///     This file reads children through the same bounded walker as the section scan,
///     and fills the same facts record the container reader created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioFileFacts } from './public_types.ts';
/// import { Input } from '../../../audio-decode/core-rust/src/matroska_elements.ts';
/// import { Span, invalid, Walker } from './matroska.ts';
/// ```
use super::{
    AudioFileFacts,
    Input,
    Span,
    Walker,
    invalid,
};
/// What:
///     `crate::tags::MAX_TAG_TEXT_BYTES` is the shared largest text tag value in bytes.
///     `usize` is the machine's unsigned memory-sized integer,
///     the sibling of `u32`,
///     `u64` and `isize`,
///     chosen because buffer lengths use it.
/// Why:
///     A text element longer than that limit is ignored by the tag policy,
///     so an oversized Matroska string is skipped without allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_TAG_TEXT_BYTES } from './tags.ts';
/// ```
use crate::tags::MAX_TAG_TEXT_BYTES;
/// What:
///     `monochromatic_audio_decode::flac::StreamInfo` is the playback decoder's parser for a 34-byte FLAC STREAMINFO block.
/// Why:
///     A Matroska FLAC track can omit the bit depth from its Audio element,
///     leaving only the FLAC header inside CodecPrivate,
///     and the shared parser validates that header exactly as playback does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StreamInfo } from '../../../audio-decode/core-rust/src/flac.ts';
/// ```
use monochromatic_audio_decode::flac::StreamInfo;
/// What:
///     `std::io` is Rust's standard input and output module,
///     providing `io::Result` and `io::Error`.
///     `Read` yields bytes and `Seek` moves the cursor.
/// Why:
///     The shared EBML cursor reads through any source that supports both traits,
///     and a malformed field returns an `io::Error` to the caller.
///     In TypeScript,
///     Node's `node:fs` handle or a `Uint8Array` cursor plus a thrown `Error` does the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Uint8Array cursor or node:fs handle, and throw new Error(...).
/// ```
use std::io::{
    self,
    Read,
    Seek,
};

/// What:
///     `text` reads a Matroska UTF-8 string element and returns its text.
///     `input` is a mutable borrow of the EBML cursor,
///     and `span` is the element's payload range.
/// Why:
///     Matroska strings may be NUL-terminated and may contain invalid UTF-8 bytes.
///     An oversized string is ignored rather than allocated,
///     while an ordinary string is trimmed at the first NUL and decoded lossily.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function text(input: Input, span: Span): string {
///   if (span.end - span.start > MAX_TAG_TEXT_BYTES) return '';
///   const bytes = input.fill(span);
///   const end = bytes.indexOf(0);
///   return new TextDecoder().decode(end === -1 ? bytes : bytes.subarray(0, end));
/// }
/// ```
pub(super) fn text<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
) -> io::Result<String> {
    // `span.end - span.start` is the payload length in bytes.
    let size = span.end - span.start;
    // An oversized string is ignored under the shared tag size policy.
    if size > MAX_TAG_TEXT_BYTES as u64 {
        // `Ok(String::new())` returns an empty owned string as the success value.
        return Ok(String::new());
    }
    // `vec![0; size as usize]` creates an owned buffer for the payload;
    // `as usize` converts the length for indexing because the buffer holds that many bytes.
    let mut bytes = vec![0; size as usize];
    // `input.fill(&mut bytes, Some(span.end))?` reads the bytes while checking the element bound.
    input.fill(&mut bytes, Some(span.end))?;
    // What:
    //     `end` starts at the full buffer length.
    //     The loop walks each byte once;
    //     when it sees a NUL byte it remembers that index and stops.
    // Why:
    //     A NUL marks the logical end of a Matroska string,
    //     while the declared element may carry padding after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let end = bytes.length;
    // for (let index = 0; index < bytes.length; index += 1) {
    //   if (bytes[index] === 0) { end = index; break; }
    // }
    // ```
    let mut end = bytes.len();
    // `&byte` borrows each byte read-only from the iterator.
    for (index, &byte) in bytes.iter().enumerate() {
        if byte == 0 {
            end = index;
            break;
        }
    }
    // `bytes.truncate(end)` drops the NUL and any bytes after it.
    bytes.truncate(end);
    // `String::from_utf8(bytes)` succeeds only for valid UTF-8 and returns an owned string on success.
    return Ok(match String::from_utf8(bytes) {
        // `Ok(value)` is the success variant carrying the decoded text.
        Ok(value) => value,
        // `Err(error)` carries the invalid bytes; `from_utf8_lossy` replaces bad sequences,
        // and `into_owned()` allocates the owned result string.
        Err(error) => String::from_utf8_lossy(error.as_bytes()).into_owned(),
    });
}

/// What:
///     `number` reads a Matroska float element and returns it as `f64`.
///     `f32` and `f64` are the 32-bit and 64-bit IEEE floating-point siblings:
///     the format stores either width,
///     and `f64` is chosen for the returned value so both widen without losing precision.
/// Why:
///     Both big-endian float widths occur in real Matroska headers,
///     and a non-finite or non-positive rate or duration is malformed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function number(input: Input, span: Span): number {
///   const width = span.end - span.start;
///   if (width !== 4 && width !== 8) throw invalid('invalid Matroska floating-point width');
///   const value = new DataView(input.fill(span)).getFloat32/64(0, false);
///   if (!Number.isFinite(value) || value <= 0) throw invalid('invalid Matroska duration or rate');
///   return value;
/// }
/// ```
fn number<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
) -> io::Result<f64> {
    // `match` chooses the element width from its payload length.
    let value = match span.end - span.start {
        // Four-byte floats are read as `f32` and widened to `f64`.
        4 => {
            let mut bytes = [0; size_of::<f32>()];
            input.fill(&mut bytes, Some(span.end))?;
            f64::from(f32::from_be_bytes(bytes))
        }
        // Eight-byte floats are read directly as `f64`.
        8 => {
            let mut bytes = [0; size_of::<f64>()];
            input.fill(&mut bytes, Some(span.end))?;
            f64::from_be_bytes(bytes)
        }
        // Any other width is not a Matroska float.
        _ => return Err(invalid("invalid Matroska floating-point width")),
    };
    // A NaN, infinity, zero or negative value cannot be a duration or sample rate.
    if !value.is_finite() || value <= 0.0 {
        return Err(invalid("invalid Matroska duration or rate"));
    }
    // `Ok(value)` wraps the checked `f64` in the success variant.
    return Ok(value);
}

/// What:
///     `info` reads Segment Info and fills the facts duration and returns the Info title.
///     `input` is the EBML cursor,
///     `span` is the Info payload range,
///     and `facts` receives the duration.
/// Why:
///     Duration counts Segment Ticks,
///     whose length comes from TimestampScale in nanoseconds,
///     with a default of one million nanoseconds when the element is absent.
///     The previous player rounded durations to whole ticks,
///     and an unfinished recording may omit Duration altogether.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function info(input: Input, span: Span, facts: AudioFileFacts): string {
///   let nanos = 1_000_000; let ticks; let title = '';
///   for (const child of children(input, span)) { /* read scale, duration, title */ }
///   facts.durationSecs = ticks === undefined ? undefined : Math.round(ticks) * nanos / 1e9;
///   return title;
/// }
/// ```
pub(super) fn info<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
    facts: &mut AudioFileFacts,
) -> io::Result<String> {
    // `1_000_000` is the RFC 9559 default TimestampScale in nanoseconds per tick.
    let mut nanos = 1_000_000;
    // `ticks` holds the optional Duration value in Segment Ticks.
    let mut ticks = None;
    // `title` holds the optional Info Title string.
    let mut title = String::new();
    // Walk the Info children.
    let mut fields = Walker::new(input, span)?;
    while let Some((id, field)) = fields.next()? {
        match id {
            // `0x002a_d7b1` is TimestampScale, an unsigned integer in nanoseconds.
            0x002a_d7b1 => nanos = fields.input().integer(field.end, false)?,
            // `0x4489` is Duration, a float in Segment Ticks.
            0x4489 => ticks = Some(number(fields.input(), field)?),
            // `0x7ba9` is Title, a UTF-8 string.
            0x7ba9 => title = text(fields.input(), field)?,
            // Other Info children do not affect File details.
            _ => {}
        }
    }
    // A zero timestamp scale cannot convert ticks into seconds.
    if nanos == 0 {
        return Err(invalid("zero Matroska TimestampScale"));
    }
    // When Duration is present, round the tick count and convert nanoseconds per tick into seconds.
    if let Some(value) = ticks {
        let seconds = value.round() * (nanos as f64 / 1_000_000_000.0);
        // Keep the computed duration only when it is finite.
        if seconds.is_finite() {
            facts.duration_secs = Some(seconds);
        }
    }
    // `Ok(title)` returns the Info title as the success value.
    return Ok(title);
}

/// What:
///     `Selected` is the chosen first audio track's tag identity and codec name.
///     `uid` is `Option<u64>` because a track may omit its TrackUID,
///     and `codec` is `Option<&'static str>` because an unknown CodecID has no display name.
///     `Option<T>` is Rust's `T | undefined`,
///     with `Some(value)` for a value and `None` for absence;
///     its sibling `Result<T, E>` carries an error instead of absence,
///     which does not fit an optional field.
///     `#[derive(Default)]` writes an all-absent default value.
/// Why:
///     Tags match a track by its unique ID,
///     and the format label needs the codec name when one was recognised.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Selected = { uid?: bigint; codec?: string };
/// ```
#[derive(Default)]
pub(super) struct Selected {
    /// The first audio track's unique TrackUID,
    /// when the file declared one.
    pub(super) uid: Option<u64>,
    /// The display codec name,
    /// when the CodecID maps to one.
    pub(super) codec: Option<&'static str>,
}

/// What:
///     `Entry` holds the few TrackEntry fields File details needs before choosing the first audio track.
///     `kind` is the track type (`1` visual,
///     `2` audio),
///     `uid` its optional unique ID,
///     `identifier` its CodecID string,
///     `audio` the optional Audio element span,
///     and `private` the optional CodecPrivate span.
///     `String` owns the identifier text because the track entry outlives the element bytes slice;
///     its sibling `&str` only borrows and could not be stored here safely.
///     `#[derive(Default)]` writes an empty entry before its fields are read.
/// Why:
///     A Scan needs every track's kind to detect video while retaining only the first audio track's fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Entry = { kind: bigint; uid?: bigint; identifier: string; audio?: Span; private?: Span };
/// ```
#[derive(Default)]
struct Entry {
    /// The TrackType integer from element `0x83`.
    kind: u64,
    /// The optional TrackUID from element `0x73c5`.
    uid: Option<u64>,
    /// The CodecID string from element `0x86`.
    identifier: String,
    /// The optional Audio element span from `0xe1`.
    audio: Option<Span>,
    /// The optional CodecPrivate element span from `0x63a2`.
    private: Option<Span>,
}

/// What:
///     The `impl Entry` block holds codec naming,
///     FLAC depth recovery and sound-layout description for one track.
/// Why:
///     These steps all read one parsed TrackEntry,
///     and keeping them on `Entry` lets the track walk call `describe` once the first audio track is chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Entry
/// ```
impl Entry {
    /// What:
    ///     `name` maps the Matroska CodecID string to the player-facing codec name.
    ///     It returns `Option<&'static str>`,
    ///     where `Some(name)` is a borrowed program-lifetime name and `None` means unknown codec.
    /// Why:
    ///     File details follows the player's former codec display names,
    ///     and an unknown CodecID must not be given a misleading label.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(entry: Entry): string | undefined {
    ///   if (entry.identifier.startsWith('A_PCM/INT/') || entry.identifier === 'A_PCM/FLOAT/IEEE') return 'PCM';
    ///   // ...
    ///   return undefined;
    /// }
    /// ```
    fn name(&self) -> Option<&'static str> {
        // `match self.identifier.as_str()` reads the owned identifier as borrowed text.
        return match self.identifier.as_str() {
            "A_PCM/INT/BIG" | "A_PCM/INT/LIT" | "A_PCM/FLOAT/IEEE" => Some("PCM"),
            "A_OPUS" => Some("Opus"),
            "A_VORBIS" => Some("Vorbis"),
            "A_FLAC" => Some("FLAC"),
            "A_ALAC" => Some("ALAC"),
            "A_MPEG/L1" => Some("MP1"),
            "A_MPEG/L2" => Some("MP2"),
            "A_MPEG/L3" => Some("MP3"),
            "A_EAC3" => Some("E-AC-3"),
            "A_AC3" | "A_AC3/BSID9" | "A_AC3/BSID10" => Some("AC-3"),
            "A_AAC" => Some("AAC"),
            // Any other AAC profile name maps to AAC.
            other if other.starts_with("A_AAC/") => Some("AAC"),
            // Unknown codec identifiers have no display name.
            _ => None,
        };
    }

    /// What:
    ///     `flac_depth` reads the bit depth from a Matroska FLAC track's CodecPrivate bytes.
    ///     It returns `Ok(None)` when there is no private block or it is not a FLAC stream header,
    ///     and `Ok(Some(depth))` when STREAMINFO parses.
    /// Why:
    ///     Matroska FLAC includes the `fLaC` signature,
    ///     the first metadata block header and the 34-byte STREAMINFO in CodecPrivate.
    ///     RFC 9639 section 8.2 packs the precision across adjacent bytes,
    ///     and the shared parser already checks those fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function flacDepth(entry: Entry, input: Input): number | undefined {
    ///   // read fLaC + 4-byte block header + 34-byte STREAMINFO, return bits_per_sample
    /// }
    /// ```
    fn flac_depth<R: Read + Seek>(
        &self,
        input: &mut Input<R>,
    ) -> io::Result<Option<u32>> {
        // `let Some(span) = self.private else` returns without a depth when CodecPrivate is absent.
        let Some(span) = self.private else {
            return Ok(None);
        };
        // What:
        //     `HEADER` is the four-byte `fLaC` signature plus a four-byte metadata block header.
        //     `STREAMINFO` is the 34-byte STREAMINFO body.
        //     `usize` was explained on the `MAX_TAG_TEXT_BYTES` import.
        // Why:
        //     The prefix is fixed-size,
        //     so one small stack array can hold the signature,
        //     the block header and STREAMINFO before parsing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const HEADER = 8;
        // const STREAMINFO = 34;
        // const prefix = new Uint8Array(HEADER + STREAMINFO);
        // ```
        /// What:
        ///     `HEADER` is the four-byte `fLaC` signature plus a four-byte metadata block header,
        ///     eight bytes in total.
        /// Why:
        ///     The CodecPrivate prefix starts with these fixed bytes before STREAMINFO,
        ///     so the parser skips exactly them.
        const HEADER: usize = b"fLaC".len() + 4;
        /// What:
        ///     `STREAMINFO` is the fixed 34-byte STREAMINFO body length from RFC 9639 section 8.2.
        /// Why:
        ///     The prefix array must hold exactly the signature,
        ///     the block header and one STREAMINFO body.
        const STREAMINFO: usize = 34;
        // `[0; HEADER + STREAMINFO]` is a fixed stack array of 42 bytes.
        let mut prefix = [0; HEADER + STREAMINFO];
        // A CodecPrivate shorter than the fixed prefix cannot hold a complete STREAMINFO.
        if span.end - span.start < prefix.len() as u64 {
            return Ok(None);
        }
        // Jump to the CodecPrivate element payload before reading it.
        input.jump(span.start)?;
        // Fill the fixed prefix while checking the element end.
        input.fill(&mut prefix, Some(span.end))?;
        // The signature must be `fLaC`,
        // the metadata block must be type zero with length 34,
        // and the low seven bits of byte 4 are the block kind.
        if &prefix[..4] != b"fLaC" || prefix[4] & 0x7f != 0 || prefix[5..8] != [0, 0, 34] {
            return Ok(None);
        }
        // `StreamInfo::read(&prefix[HEADER..]).ok()` parses the fixed 34 bytes and keeps only success.
        let info = StreamInfo::read(&prefix[HEADER..]).ok();
        // When STREAMINFO parsed, widen its one-byte bit depth to `u32` and return it.
        if let Some(stream) = info {
            return Ok(Some(u32::from(stream.bits_per_sample)));
        }
        // `Ok(None)` reports that the private bytes held no valid STREAMINFO.
        return Ok(None);
    }

    /// What:
    ///     `describe` reads the Audio element of the chosen track and fills the sound facts.
    ///     `input` is the EBML cursor and `facts` receives rate,
    ///     channels,
    ///     precision and bit rate.
    /// Why:
    ///     RFC 9559 gives the Audio defaults of 8000 Hz and one channel,
    ///     an optional OutputSamplingRate that overrides the stored rate,
    ///     and an optional BitDepth used by PCM and lossless tracks.
    ///     Opus always plays at 48 kHz in this player,
    ///     so its displayed rate is the shared Opus constant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function describe(entry: Entry, input: Input, facts: AudioFileFacts): Selected {
    ///   // read Audio element fields, validate layout, set facts, return Selected
    /// }
    /// ```
    fn describe<R: Read + Seek>(
        &self,
        input: &mut Input<R>,
        facts: &mut AudioFileFacts,
    ) -> io::Result<Selected> {
        // `self.name()` maps the CodecID to its display name.
        let codec = self.name();
        // Default sample rate in hertz from RFC 9559 is 8000.
        let mut rate = 8000.0;
        // `output_rate` is the optional OutputSamplingRate override.
        let mut output_rate = None;
        // Default channel count from RFC 9559 is one.
        let mut channels = 1_u64;
        // `bits` is the optional BitDepth integer.
        let mut bits = None;
        // Read the Audio element when the track carried one.
        if let Some(audio) = self.audio {
            // Walk the Audio element's children.
            let mut fields = Walker::new(input, audio)?;
            while let Some((id, field)) = fields.next()? {
                match id {
                    // `0xb5` is SamplingFrequency, a float.
                    0xb5 => rate = number(fields.input(), field)?,
                    // `0x78b5` is OutputSamplingRate, a float.
                    0x78b5 => output_rate = Some(number(fields.input(), field)?),
                    // `0x9f` is Channels, an unsigned integer.
                    0x9f => channels = fields.input().integer(field.end, false)?,
                    // `0x6264` is BitDepth, an unsigned integer.
                    0x6264 => {
                        // `source.integer(...)` reads the value; `u32::try_from(...)` narrows it.
                        // A zero or too-wide depth is treated as absent.
                        let value = fields.input().integer(field.end, false)?;
                        bits = match u32::try_from(value) {
                            Ok(0) | Err(_) => None,
                            Ok(width) => Some(width),
                        };
                    }
                    // Other Audio children do not affect File details.
                    _ => {}
                }
            }
        }
        // What:
        //     Opus always decodes at the shared Opus rate in this player,
        //     while other codecs use OutputSamplingRate when present or SamplingFrequency otherwise.
        //     `unwrap_or(rate)` picks the fallback and `.round()` reduces the float to whole hertz.
        // Why:
        //     An Opus header can carry a lower original rate,
        //     but the decoded output is always at the Opus clock rate,
        //     and File details reports the playback layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hz = codec === 'Opus' ? 48000 : Math.round(outputRate ?? rate);
        // ```
        let hz = if codec == Some("Opus") {
            f64::from(monochromatic_audio_decode::opus::RATE)
        } else {
            output_rate.unwrap_or(rate).round()
        };
        // A rate outside the positive 32-bit range or a channel count outside the 16-bit range is invalid.
        if hz < 1.0 || hz > f64::from(u32::MAX) || channels == 0 || channels > u64::from(u16::MAX) {
            return Err(invalid("invalid Matroska audio layout"));
        }
        // `hz as u32` narrows the validated rate, and `channels as usize` widens the count for the shared facts record.
        // Store the validated rate and widen the channel count for the facts record.
        facts.sample_rate = Some(hz as u32);
        facts.channels = Some(channels as usize);
        if codec == Some("PCM") {
            // A PCM track has a float flag and a bit depth; IEEE float is the only floating CodecID.
            // PCM is floating point only for the IEEE float CodecID, and its depth is the Audio BitDepth.
            facts.float_bits = self.identifier == "A_PCM/FLOAT/IEEE";
            facts.bits_per_sample = bits;
            // The stored bit rate is rate times channels times precision when precision is known.
            if let Some(precision) = bits {
                // Compute the stored bit rate from rate, channels and precision when it fits.
                facts.sound_bit_rate_bps = (hz as u64 * channels).checked_mul(u64::from(precision));
            }
        } else if codec == Some("FLAC") && bits.is_none() {
            // FLAC falls back to the depth packed in CodecPrivate when Audio omitted BitDepth.
            facts.bits_per_sample = self.flac_depth(input)?;
        } else if matches!(codec, Some("FLAC" | "ALAC")) {
            // FLAC and ALAC use the explicit BitDepth when the file carried one.
            facts.bits_per_sample = bits;
        }
        // `Ok(Selected { ... })` returns the track's UID and codec name as the chosen audio description.
        return Ok(Selected {
            uid: self.uid,
            codec,
        });
    }
}

/// What:
///     `read` walks every TrackEntry in the Tracks section,
///     notes whether any video track exists,
///     selects the first audio track and fills the sound facts.
///     `input` is the EBML cursor,
///     `span` is the Tracks payload range,
///     and `facts` receives layout and video-presence fields.
/// Why:
///     A film can end at a different point than its audio,
///     and the tag reader needs to know whether the file has moving pictures.
///     Only the first audio track supplies the sound layout,
///     as the previous player did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTracks(input: Input, span: Span, facts: AudioFileFacts): Selected {
///   let selected; let found = false;
///   for (const entry of children(input, span)) { /* parse TrackEntry */ }
///   if (!found) throw invalid('empty Matroska Tracks');
///   return selected ? selected.describe(input, facts) : {};
/// }
/// ```
pub(super) fn read<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
    facts: &mut AudioFileFacts,
) -> io::Result<Selected> {
    // `selected` holds the first audio `Entry` once one is seen.
    let mut selected = None;
    // `found` becomes true when any TrackEntry exists, even a video-only one.
    let mut found = false;
    // Walk the Tracks section's children.
    let mut entries = Walker::new(input, span)?;
    while let Some((id, entry)) = entries.next()? {
        // Only TrackEntry elements of type `0xae` are tracks.
        if id != 0xae {
            continue;
        }
        // A track entry was present.
        found = true;
        // Build an empty entry and read its fields.
        let mut track = Entry::default();
        // Walk the TrackEntry children to fill this entry.
        let mut fields = Walker::new(entries.input(), entry)?;
        while let Some((kind, field)) = fields.next()? {
            match kind {
                // `0x83` is TrackType.
                0x83 => track.kind = fields.input().integer(field.end, false)?,
                // `0x73c5` is TrackUID.
                0x73c5 => track.uid = Some(fields.input().integer(field.end, false)?),
                // `0x86` is CodecID.
                0x86 => track.identifier = text(fields.input(), field)?,
                // `0xe1` is the Audio element, remembered by span for the chosen track.
                0xe1 => track.audio = Some(field),
                // `0x63a2` is CodecPrivate, remembered by span for FLAC depth recovery.
                0x63a2 => track.private = Some(field),
                // Other TrackEntry children are not needed for File details.
                _ => {}
            }
        }
        // TrackType 1 marks video; TrackType 2 marks audio, and only the first audio track is kept.
        match track.kind {
            1 => facts.has_moving_picture = true,
            2 if selected.is_none() => selected = Some(track),
            _ => {}
        }
    }
    // An empty Tracks section cannot identify any sound or video.
    if !found {
        return Err(invalid("empty Matroska Tracks"));
    }
    // When an audio track was chosen, describe it; otherwise return the empty default selection.
    return match selected {
        Some(audio) => audio.describe(input, facts),
        None => Ok(Selected::default()),
    };
}
