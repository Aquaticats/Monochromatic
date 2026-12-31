//! What:
//!     Select the movie's first audio track from a `moov` body,
//!     validate that it uses local media and no edit offsets or encryption,
//!     and build progressive packet locations or fragmented track defaults.
//!     A `trak` box holds `mdia` (handler,
//!     media header,
//!     sample tables),
//!     optional `edts` edit lists and a `tkhd` track header with the track id.
//! Why:
//!     The player plays only the first audio track and must never silently fall through to another song,
//!     and it must reject external references or encrypted tracks before reading media bytes.
//!     ISO/IEC 14496-12 defines the track,
//!     media,
//!     edit and sample table boxes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function select(movie: Uint8Array): [Uint8Array, boolean];
//! export function rate(bytes: Uint8Array): number;
//! export function parseTrack(movie: Movie, packetLimit: number, metadataLimit: number): Track;
//! ```

/// What:
///     `super` names the parent `mp4` module.
///     From it this file imports `Description` (one parsed audio sample description),
///     `Index` (the progressive packet location table),
///     `Track` (the player track record),
///     the `boxes` module (box helpers),
///     the `fragments` module,
///     the `root::Movie` record,
///     and the `invalid` and `unsupported` error constructors.
/// Why:
///     Track setup joins the parsed sample description,
///     timing clock,
///     packet index and fragment state,
///     and every missing or unsupported box must use the same error kinds as the rest of the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Description } from './mp4_description.ts';
/// import { Index } from './mp4_packet_locations.ts';
/// import { Track, invalid, unsupported } from './mp4.ts';
/// import * as boxes from './mp4_boxes.ts';
/// import * as fragments from './mp4_fragments.ts';
/// import * as root from './mp4_root.ts';
/// ```
use super::{
    Description,
    Index,
    Track,
    boxes::{
        self,
        child,
        required,
        word,
    },
    fragments,
    invalid,
    root,
    unsupported,
};
/// What:
///     `crate::mp4_clock::Tables` is the borrowed timing tables struct used to build a `Clock`.
/// Why:
///     Track setup collects the movie and media rates,
///     time-to-sample table,
///     edit list and Opus pre-skip into `Tables` before asking it to build the presentation clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Tables } from './mp4_clock.ts';
/// ```
use crate::mp4_clock::Tables;
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`.
/// Why:
///     A malformed header,
///     missing box or unsupported layout returns one error type to the player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the setup function throws an Error.
/// ```
use std::io;

/// What:
///     `select` uses the handler rather than codec spelling to select the first audio track,
///     and reports whether any video track has moving pictures.
///     `movie` borrows the retained `moov` body and the returned `&[u8]` borrows the chosen `trak` body.
/// Why:
///     Tracks can be interleaved,
///     and an unsupported first song must never silently turn into another track;
///     the first `soun` handler wins and the moving-video flag scans only `vide` tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function select(movie: Uint8Array): [Uint8Array, boolean] {
///   let audio: Uint8Array | undefined; let video = false;
///   for (const trak of childBoxes(movie, 'trak')) {
///     const hdlr = child(child(trak, 'mdia'), 'hdlr');
///     if (handlerType(hdlr) === 'soun' && audio === undefined) audio = trak;
///     else if (handlerType(hdlr) === 'vide' && !video) video = movingVideo(media);
///   }
///   if (audio === undefined) throw unsupported('no MP4 audio track');
///   return [audio, video];
/// }
/// ```
fn select(movie: &[u8]) -> io::Result<(&[u8], bool)> {
    let mut audio = None;
    let mut video = false;
    let mut fields = movie;
    while let Some((kind, body)) = boxes::next(&mut fields)? {
        if &kind != b"trak" {
            continue;
        }
        let media = required(body, b"mdia")?;
        let handler = required(media, b"hdlr")?;
        // A handler box stores its four-byte type at offset 8 after version/flags and pre_defined.
        match handler.get(8..12) {
            Some(b"soun") if audio.is_none() => audio = Some(body),
            Some(b"vide") if !video => {
                // `Cursor::new(media)` wraps the borrowed bytes so the picture probe reads from offset zero.
                video = super::picture::moving(&mut io::Cursor::new(media), 0..media.len() as u64)?;
            }
            None => return Err(invalid("short MP4 handler")),
            _ => {}
        }
    }
    let Some(track) = audio else {
        return Err(unsupported("no MP4 audio track"));
    };
    return Ok((track, video));
}

/// What:
///     `rate` reads the time scale from a movie (`mvhd`) or media (`mdhd`) header body,
///     or the track id from a track header (`tkhd`) body,
///     which stores that id at the same offset.
///     Movie and media headers both store creation and modification times before the time scale;
///     in version one these fields are 64 bits.
/// Why:
///     The clock needs the movie and media time scales,
///     and fragment playback needs the track id;
///     one helper reads the same version-dependent offset for all three boxes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rate(bytes: Uint8Array): number {
///   if (bytes[0] === 0) return readU32(bytes, 12);
///   if (bytes[0] === 1) return readU32(bytes, 20);
///   throw unsupported('unrecognized MP4 header version');
/// }
/// ```
pub(super) fn rate(bytes: &[u8]) -> io::Result<u32> {
    return match bytes.first() {
        // Version 0: 4-byte version/flags plus two 4-byte timestamps puts the field at offset 12.
        Some(0) => word(bytes, size_of::<u32>() * 3),
        // Version 1: 4-byte version/flags plus two 8-byte timestamps puts the field at offset 20.
        Some(1) => word(bytes, size_of::<u32>() + size_of::<u64>() * 2),
        _ => Err(unsupported("unrecognized MP4 header version")),
    };
}

/// What:
///     The `impl Track` block builds one playable track from the located movie tables.
/// Why:
///     It cross-checks the data reference,
///     sample description,
///     timing clock,
///     packet index and fragment defaults in one place before the player receives any packet bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // static parse on Track
/// ```
impl Track {
    /// What:
    ///     `parse` validates one located movie and constructs the `Track` record.
    ///     `located` carries the retained metadata and media range,
    ///     `packet_limit` bounds one packet
    ///     and `metadata_limit` bounds retained fragment tables.
    /// Why:
    ///     Every check here can decline the file with `Unsupported` or `InvalidData`,
    ///     letting the player fall back before creating a decoder or reading compressed audio.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static parse(located: Movie, packetLimit: number, metadataLimit: number): Track {
    ///   // read mvex, select audio track, validate local dref, reject ctts/senc, parse stsd and stts
    ///   // build clock, progressive Index when packets exist, PCM group width, fragment state
    /// }
    /// ```
    pub(super) fn parse(
        located: root::Movie,
        packet_limit: usize,
        metadata_limit: usize,
    ) -> io::Result<Self> {
        let movie = located.metadata.as_slice();
        let extensions = child(movie, b"mvex")?;
        let (audio, video) = select(movie)?;
        let media = required(audio, b"mdia")?;
        let information = required(media, b"minf")?;
        let references = required(required(information, b"dinf")?, b"dref")?;
        // ISO/IEC 14496-12 DataEntryUrlBox flag 1 denotes the enclosing file.
        // Never interpret a different source's offsets as local data.
        if word(references, 0)? != 0
            || word(references, 4)? != 1
            || required(&references[8..], b"url ")? != 1_u32.to_be_bytes()
        {
            return Err(unsupported("MP4 audio uses external media"));
        }
        let table = required(information, b"stbl")?;
        // Composition offsets and sample encryption need timing or decryption this reader do not provide.
        if child(table, b"ctts")?.is_some() || child(table, b"senc")?.is_some() {
            return Err(unsupported(
                "MP4 audio has composition offsets or encryption",
            ));
        }
        let description = Description::parse(required(table, b"stsd")?)?;
        let edits = match child(audio, b"edts")? {
            Some(bytes) => child(bytes, b"elst")?,
            None => None,
        };
        let media_header = required(media, b"mdhd")?;
        let clock = Tables {
            movie_rate: rate(required(movie, b"mvhd")?)?,
            media_rate: rate(media_header)?,
            output_rate: description.rate,
            time_to_sample: required(table, b"stts")?,
            edit_list: edits,
            itunes_gapless: boxes::gapless(movie)?,
            pre_skip: u32::from(description.pre_skip),
        }
        // `build(extensions.is_some())` permits an open edit only for fragmented movies.
        .build(extensions.is_some())?;
        let index = if clock.packet_count() == 0 {
            None
        } else {
            let Some(data) = located.data.as_ref() else {
                return Err(invalid("missing MP4 media"));
            };
            // Stored offsets are relative to this file's format origin, so subtract the root start.
            let range = data.start - located.origin..data.end - located.origin;
            Some(Index::build(
                table,
                range,
                clock.packet_count(),
                packet_limit,
            )?)
        };
        let group = if let super::Codec::Pcm(layout) = description.codec {
            let width = layout.frame_bytes(description.channels);
            let matching_width =
                matches!(&index, Some(locations) if locations.matches_width(width));
            if !clock.frame_clock() || extensions.is_some() || !matching_width {
                return Err(unsupported("unsupported MP4 PCM sample layout"));
            }
            // FFmpeg PCM_DEMUX_TARGET_FPS and the shared WAVE reader target
            // ten blocks per second, rounding the frame count down to a power of two.
            let frames = 1_u32 << (description.rate / 10).max(1).ilog2();
            frames.min(u32::try_from(packet_limit / width as usize).unwrap_or(u32::MAX))
        } else {
            1
        };
        let fragments = if let Some(defaults) = extensions {
            // tkhd stores the track id immediately after the timestamps,
            // in the same position as the timescale in mdhd.
            let selected = rate(required(audio, b"tkhd")?)?;
            Some(Box::new(fragments::Fragments::new(
                &located,
                defaults,
                selected,
                &clock,
                media_header,
                packet_limit,
                metadata_limit,
            )?))
        } else {
            if located.at < located.limit && located.limit != u64::MAX {
                return Err(invalid("MP4 fragment without track defaults"));
            }
            None
        };
        return Ok(Self {
            description,
            clock,
            index,
            group,
            fragments,
            origin: located.origin,
            video,
        });
    }
}
