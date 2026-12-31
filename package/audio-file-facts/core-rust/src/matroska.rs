// SPDX-License-Identifier: LGPL-3.0-or-later
//! Read Matroska and WebM File details without decoding packets or reading cluster bodies.
//! RFC 9559 section 5 defines the identifiers,
//! defaults and Segment-relative SeekPosition.
//! Follow the player's previous Symphonia reader's ordering of Info and track tags,
//! then hand the fields to the common File details row builder.

use crate::{
    public_types::AudioFileFacts,
    tags::MAX_TAG_RECORDS,
    words::format_name_for,
};
/// The same EBML parser enforces parent bounds in playback and File details.
use monochromatic_audio_decode::matroska::elements::Input;
use std::{
    collections::BTreeMap,
    io::{
        self,
        Error,
        ErrorKind,
        Read,
        Seek,
    },
};

/// Chapter display titles and attachment descriptions need no sample or picture data.
#[path = "matroska_chapters.rs"]
mod chapters;
/// Tag targets distinguish per-recording facts from chapters and unrelated tracks.
#[path = "matroska_tags.rs"]
mod tags;
/// Read scalar fields and collect the selected audio and video properties.
#[path = "matroska_tracks.rs"]
mod tracks;

/// Top-level identifiers from the Matroska schema in RFC 9559 section 5.1.
const EBML: u32 = 0x1a45_dfa3;
const DOC_TYPE: u32 = 0x4282;
const SEGMENT: u32 = 0x1853_8067;
const SEEK_HEAD: u32 = 0x114d_9b74;
const INFO: u32 = 0x1549_a966;
const TRACKS: u32 = 0x1654_ae6b;
const CLUSTER: u32 = 0x1f43_b675;
const CHAPTERS: u32 = 0x1043_a770;
const ATTACHMENTS: u32 = 0x1941_a469;
const TAGS: u32 = 0x1254_c367;

/// Malformed scalar fields and missing mandatory sections cannot identify a file.
fn invalid(reason: &'static str) -> Error {
    return Error::new(ErrorKind::InvalidData, reason);
}

/// Absolute bounds of a sized master element's payload.
#[derive(Clone, Copy)]
struct Span {
    start: u64,
    end: u64,
}

/// What:
///     Visit each sized child once,
///     leaving unread bytes to a seek.
/// Why:
///     Every visitor sees a validated payload.
///     Unknown elements,
///     attachments and
///     private codec data can be large,
///     and never need an allocation to bypass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (child = input.next(end)) { visit(child); input.jump(child.end); }
/// ```
fn walk<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
    mut visit: impl FnMut(&mut Input<R>, u32, Span) -> io::Result<()>,
) -> io::Result<()> {
    if input.position() != span.start {
        input.jump(span.start)?;
    }
    while let Some(child) = input.next(Some(span.end))? {
        let end = child.limit()?;
        visit(
            input,
            child.id,
            Span {
                start: input.position(),
                end,
            },
        )?;
        input.skip(end)?;
    }
    return Ok(());
}

/// Only metadata sections are useful.
/// Cues can point into hours of playable media.
fn metadata(id: u32) -> bool {
    return matches!(id, INFO | TRACKS | TAGS | CHAPTERS | ATTACHMENTS);
}

/// Follow SeekHead entries for metadata written after the first cluster.
/// The index may repeat positions already visited in the leading header.
fn references<R: Read + Seek>(
    input: &mut Input<R>,
    table: Span,
    base: u64,
    positions: &mut BTreeMap<u64, u32>,
) -> io::Result<()> {
    // RFC 9559 section 5.1.1, Seek, SeekID and SeekPosition.
    return walk(input, table, |master, id, entry| {
        if id != 0x4dbb || positions.len() >= MAX_TAG_RECORDS {
            return Ok(());
        }
        let mut kind = None;
        let mut offset = None;
        walk(master, entry, |source, field, span| {
            match field {
                0x53ab => kind = u32::try_from(source.integer(span.end, false)?).ok(),
                0x53ac => offset = base.checked_add(source.integer(span.end, false)?),
                _ => {}
            }
            return Ok(());
        })?;
        if let (Some(tag), Some(at)) = (kind, offset)
            && metadata(tag)
        {
            positions.insert(at, tag);
        }
        return Ok(());
    });
}

/// Remember offsets instead of copying arbitrary-sized sections.
/// Reading them by role makes track selection independent of physical order.
#[derive(Default)]
struct Sections {
    info: Option<Span>,
    tracks: Option<Span>,
    chapters: Option<Span>,
    attachments: Option<Span>,
    tags: Vec<Span>,
}

impl Sections {
    /// Keep the original order of revisions from repeated Tags sections.
    fn record(
        &mut self,
        id: u32,
        span: Span,
    ) {
        match id {
            INFO => self.info = Some(span),
            TRACKS => self.tracks = Some(span),
            CHAPTERS => self.chapters = Some(span),
            ATTACHMENTS => self.attachments = Some(span),
            TAGS if self.tags.len() < MAX_TAG_RECORDS => self.tags.push(span),
            _ => {}
        }
    }

    /// Stop at the first cluster even when the recording has no declared end.
    fn scan<R: Read + Seek>(
        input: &mut Input<R>,
        end: Option<u64>,
    ) -> io::Result<Self> {
        let base = input.position();
        let mut sections = Self::default();
        let mut positions = BTreeMap::new();
        let mut cluster_end = None;
        while let Some(child) = input.next_segment_child(end)? {
            if child.id == CLUSTER {
                cluster_end = child.end;
                break;
            }
            let span = Span {
                start: input.position(),
                end: child.limit()?,
            };
            if child.id == SEEK_HEAD {
                references(input, span, base, &mut positions)?;
            } else {
                sections.record(child.id, span);
            }
            input.skip(span.end)?;
        }
        // A stale index cannot turn packet bytes inside a sized Cluster into tags.
        let mut previous = cluster_end.unwrap_or(input.position());
        for (at, expected) in positions {
            if at < previous || end.is_some_and(|limit| return at >= limit) {
                continue;
            }
            input.jump(at)?;
            if let Some(child) = input.next(end)?
                && child.id == expected
            {
                let span = Span {
                    start: input.position(),
                    end: child.limit()?,
                };
                sections.record(child.id, span);
                previous = span.end;
            }
        }
        return Ok(sections);
    }
}

/// Parse the EBML document header,
/// then find facts only in that document's first Segment.
pub(crate) fn read<R: Read + Seek>(
    source: &mut R,
    extension: Option<&str>,
) -> io::Result<AudioFileFacts> {
    let mut input = Input::open(source)?;
    let Some(header) = input.next(None)? else {
        return Err(invalid("missing EBML header"));
    };
    if header.id != EBML {
        return Err(invalid("not an EBML file"));
    }
    let document = Span {
        start: input.position(),
        end: header.limit()?,
    };
    let mut container = None;
    walk(&mut input, document, |header_input, id, span| {
        if id == DOC_TYPE {
            container = match tracks::text(header_input, span)?.as_str() {
                "matroska" => Some("matroska"),
                "webm" => Some("webm"),
                _ => None,
            };
        }
        return Ok(());
    })?;
    let kind = container.ok_or_else(|| return invalid("unknown Matroska document type"))?;
    let Some(segment) = input.next(None)? else {
        return Err(invalid("missing Matroska segment"));
    };
    if segment.id != SEGMENT {
        return Err(invalid("missing Matroska segment"));
    }
    let sections = Sections::scan(&mut input, segment.end)?;
    let info = sections
        .info
        .ok_or_else(|| return invalid("missing Matroska Info"))?;
    let entries = sections
        .tracks
        .ok_or_else(|| return invalid("missing Matroska Tracks"))?;
    let mut facts = AudioFileFacts::default();
    let title = tracks::info(&mut input, info, &mut facts)?;
    let audio = tracks::read(&mut input, entries, &mut facts)?;
    facts.format_name = format_name_for(kind, audio.codec, extension);
    let titles = tags::read(&mut input, &sections.tags, audio.uid, title, &mut facts)?;
    if let Some(span) = sections.chapters {
        chapters::read(&mut input, span, &titles, &mut facts)?;
    }
    if let Some(span) = sections.attachments {
        chapters::pictures(&mut input, span, &mut facts)?;
    }
    return Ok(facts);
}

#[cfg(test)]
#[path = "matroska_tests.rs"]
mod tests;
