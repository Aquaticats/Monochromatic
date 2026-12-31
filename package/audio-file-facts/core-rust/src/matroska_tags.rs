// SPDX-License-Identifier: LGPL-3.0-or-later
//! Select Tags for the recording and its first audio track.
//! RFC 9559 section 5.1.8 defines the element identifiers.
//! The Matroska tag
//! specification defines target levels,
//! nested names and UID matching.

use super::{
    AudioFileFacts,
    Input,
    Span,
    tracks::text,
    walk,
};
use crate::{
    tags::{
        MAX_TAG_RECORDS,
        MAX_TAG_TEXT_BYTES,
        add_text,
    },
    words::clean_text,
};
use std::{
    collections::BTreeMap,
    io::{
        self,
        Read,
        Seek,
    },
};

/// A Tag may target the media,
/// the selected audio,
/// or a chapter told apart by UID.
#[derive(Default)]
struct Target {
    level: Option<u64>,
    name: Option<&'static str>,
    track: bool,
    other: bool,
    chapters: Vec<u64>,
}

impl Target {
    /// A zero TagTrackUID names every track.
    /// Chapter and attachment titles
    /// must never replace the song's title.
    fn read<R: Read + Seek>(
        &mut self,
        input: &mut Input<R>,
        span: Span,
        uid: Option<u64>,
        chapter_slots: &mut usize,
    ) -> io::Result<()> {
        self.level = Some(50);
        return walk(input, span, |source, id, field| {
            match id {
                0x68ca => self.level = Some(source.integer(field.end, false)?),
                0x63ca => {
                    // Retain only the target names that affect field interpretation.
                    let name = text(source, field)?.to_ascii_uppercase();
                    self.name = Some(match name.as_str() {
                        "ALBUM" => "ALBUM",
                        "PART" => "PART",
                        "TRACK" | "SONG" => "TRACK",
                        _ => "",
                    });
                }
                0x63c5 => {
                    let track = source.integer(field.end, false)?;
                    self.track |= track == 0 || uid == Some(track);
                    self.other = true;
                }
                0x63c4 if *chapter_slots != 0 => {
                    *chapter_slots -= 1;
                    self.chapters.push(source.integer(field.end, false)?);
                }
                0x63c4 | 0x63c6 | 0x63c9 => self.other = true,
                _ => {}
            }
            return Ok(());
        });
    }

    /// Interpret common Matroska names by their scope before handing them to the shared resolver.
    fn key<'a>(
        &self,
        name: &'a str,
        video: bool,
    ) -> &'a str {
        let scope = if let Some(explicit) = self.name {
            explicit
        } else {
            match self.level {
                Some(50) if !video && !self.track => "ALBUM",
                Some(40) => "PART",
                Some(30) => "TRACK",
                _ => "",
            }
        };
        return match (scope, name) {
            ("ALBUM", "TITLE") => "ALBUM",
            ("ALBUM", "ARTIST") => "ALBUMARTIST",
            ("ALBUM", "REPLAYGAIN_GAIN") => "REPLAYGAIN_ALBUM_GAIN",
            ("ALBUM", "REPLAYGAIN_PEAK") => "REPLAYGAIN_ALBUM_PEAK",
            ("PART", "PART_NUMBER") => "DISCNUMBER",
            ("PART" | "ALBUM", "TOTAL_PARTS") => "TRACKTOTAL",
            ("TRACK", "PART_NUMBER") => "TRACKNUMBER",
            ("TRACK", "REPLAYGAIN_GAIN") => "REPLAYGAIN_TRACK_GAIN",
            ("TRACK", "REPLAYGAIN_PEAK") => "REPLAYGAIN_TRACK_PEAK",
            (_, "DATE_RECORDED" | "DATE_RELEASED") => "DATE",
            (_, "TITLE/SORT_WITH") => "TSOT",
            (_, "ARTIST/SORT_WITH") => "TSOP",
            _ => name,
        };
    }
}

/// Store positions first because Targets may follow SimpleTag and TrackUID may be
/// declared in another part of the segment.
#[derive(Default)]
struct Group {
    target: Target,
    simple: Vec<Span>,
}

/// Parse the name,
/// value and nested fields of a single SimpleTag.
fn simple<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
) -> io::Result<(String, String, Vec<Span>)> {
    let mut name = String::new();
    let mut value = String::new();
    let mut nested = Vec::new();
    walk(input, span, |source, id, field| {
        match id {
            0x45a3 => name = text(source, field)?,
            0x4487 => value = text(source, field)?,
            0x67c8 if nested.len() < MAX_TAG_RECORDS => nested.push(field),
            _ => {}
        }
        return Ok(());
    })?;
    return Ok((name, value, nested));
}

/// What:
///     Visit nested tag names iteratively,
///     preserving their order and bounding copied paths.
/// Why:
///     Even valid nested tags have no fixed nesting depth.
///     Queue growth cannot exceed the shared limits for retained records and text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (pending.length) { const tag = pending.pop(); collect(tag); }
/// ```
fn values<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
    mut collect: impl FnMut(&str, &str),
) -> io::Result<()> {
    let mut pending = vec![(span, String::new())];
    let mut path_bytes = MAX_TAG_TEXT_BYTES;
    while let Some((field, mut path)) = pending.pop() {
        let (name, value, children) = simple(input, field)?;
        if name.is_empty() {
            continue;
        }
        if !path.is_empty() {
            path.push('/');
        }
        path.push_str(&name);
        if !value.is_empty() {
            collect(&path, &value);
        }
        for child in children.into_iter().rev() {
            if path.len() > path_bytes || pending.len() >= MAX_TAG_RECORDS {
                break;
            }
            path_bytes -= path.len();
            pending.push((child, path.clone()));
        }
    }
    return Ok(());
}

/// Media tags precede track tags,
/// preserving the player's File rows.
/// Info.Title is a fallback when the tags do not identify the recording.
pub(super) fn read<R: Read + Seek>(
    input: &mut Input<R>,
    spans: &[Span],
    uid: Option<u64>,
    fallback: String,
    facts: &mut AudioFileFacts,
) -> io::Result<BTreeMap<u64, String>> {
    let mut groups = Vec::new();
    let mut remaining = MAX_TAG_RECORDS;
    let mut chapter_slots = MAX_TAG_RECORDS;
    for &section in spans {
        walk(input, section, |master, id, tag| {
            if id != 0x7373 || remaining == 0 {
                return Ok(());
            }
            let mut group = Group::default();
            walk(master, tag, |source, kind, field| {
                match kind {
                    0x63c0 => group.target.read(source, field, uid, &mut chapter_slots)?,
                    0x67c8 if group.simple.len() < remaining => group.simple.push(field),
                    _ => {}
                }
                return Ok(());
            })?;
            if !group.simple.is_empty() && (!group.target.other || group.target.track) {
                remaining -= group.simple.len();
                groups.push(group);
            }
            return Ok(());
        })?;
    }
    groups.sort_by_key(|group| return (group.target.track, group.target.level.unwrap_or(u64::MAX)));
    let mut chapters = BTreeMap::new();
    let mut title = false;
    let mut encoder = false;
    for group in groups {
        let target = group.target;
        for field in group.simple {
            values(input, field, |name, value| {
                if !target.chapters.is_empty() {
                    if name == "TITLE" {
                        for &chapter in &target.chapters {
                            if chapters.len() >= MAX_TAG_RECORDS {
                                break;
                            }
                            chapters
                                .entry(chapter)
                                .or_insert_with(|| return clean_text(value));
                        }
                    }
                    return;
                }
                // A film's audio can end at a different point than its picture.
                // Keep the exact audio tag under the previous reader's movie label.
                // The rounded Sound duration can come from the entire segment.
                if target.track && facts.has_moving_picture && name == "DURATION" {
                    add_text(&mut facts.tag_records, "MOVIE@DURATION", value);
                    return;
                }
                // Omit duplicate muxer fields and prefer the media encoder.
                if target.track
                    && (matches!(name, "DURATION" | "HANDLER_NAME")
                        || (encoder && name == "ENCODER"))
                {
                    return;
                }
                title |= name == "TITLE";
                encoder |= name == "ENCODER";
                let key = target.key(name, facts.has_moving_picture);
                add_text(&mut facts.tag_records, key, value);
            })?;
        }
    }
    if !title && !fallback.is_empty() {
        add_text(&mut facts.tag_records, "TITLE", &fallback);
    }
    return Ok(chapters);
}
