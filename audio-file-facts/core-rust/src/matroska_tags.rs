// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Select Matroska Tags for the recording and its first audio track.
//!     Each Tag carries a Target that names the media,
//!     a track by UID,
//!     or a chapter by UID,
//!     and SimpleTag entries hold names and values.
//! Why:
//!     RFC 9559 section 5.1.8 defines the element identifiers.
//!     The Matroska tag specification defines target levels,
//!     nested tag names and UID matching.
//!     Media tags precede track tags to preserve the player's File row order,
//!     and Info.Title is only a fallback when no selected tag names the recording.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readTags(input: Input, spans: Span[], uid?: bigint, fallback: string, facts: AudioFileFacts): Map<bigint, string>;
//! ```

/// What:
///     `super` names the parent Matroska module.
///     From it this file imports the shared `AudioFileFacts` record,
///     the `Input` cursor,
///     the `Span` byte range,
///     the sibling `tracks::text` string reader,
///     and the `Walker` child-element walker.
/// Why:
///     Tag parsing reads the same bounded elements and strings as the rest of the container reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioFileFacts } from './public_types.ts';
/// import { Input } from '../../../audio-decode/core-rust/src/matroska_elements.ts';
/// import { Span, Walker } from './matroska.ts';
/// import { text } from './matroska_tracks.ts';
/// ```
use super::{
    AudioFileFacts,
    Input,
    Span,
    Walker,
    tracks::text,
};
/// What:
///     `crate` names this package's own library modules.
///     From it this file imports the shared tag limits `MAX_TAG_RECORDS` and `MAX_TAG_TEXT_BYTES`,
///     the `add_text` row appender,
///     and `clean_text` to drop control characters from displayed text.
/// Why:
///     Matroska tags use the same record cap and text cleaning as every other container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_TAG_RECORDS, MAX_TAG_TEXT_BYTES, addText } from './tags.ts';
/// import { cleanText } from './words.ts';
/// ```
use crate::{
    tags::{
        MAX_TAG_RECORDS,
        MAX_TAG_TEXT_BYTES,
        add_text,
    },
    words::clean_text,
};
/// What:
///     `std::collections::BTreeMap` is Rust's ordered key-to-value map,
///     sorted by key.
///     Its siblings are `HashMap`,
///     which gives faster lookup without order,
///     and `Vec`,
///     which stores an ordered list without key lookup.
/// Why:
///     Chapter titles are later looked up by chapter UID,
///     and the returned map is keyed by that numeric UID;
///     `HashMap` would also work but the ordered map needs no extra ordering for deterministic output.
///     `std::io` provides `io::Result` and `io::Error`,
///     `Read` yields bytes and `Seek` moves the cursor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map for chapter titles, Error for failures, a Uint8Array cursor for bytes.
/// const chapters = new Map<bigint, string>();
/// ```
use std::{
    collections::BTreeMap,
    io::{
        self,
        Read,
        Seek,
    },
};

/// What:
///     `Target` holds the scope a Matroska Tag applies to.
///     `level` is the optional target level,
///     `name` the optional normalised target type name,
///     `track` whether the target names the selected audio track or every track,
///     `other` whether the tag names some other target such as a chapter or attachment,
///     and `chapters` the chapter UIDs it targets.
///     `Vec<u64>` is a growable heap list of UID integers,
///     sibling of the borrowed slice `&[u64]` and fixed array `[u64; N]`;
///     the number of chapter targets is known only while reading.
///     `#[derive(Default)]` writes an empty target with no fields set.
/// Why:
///     A chapter title must never replace the song's title,
///     and a target can name several chapters by UID,
///     so the scope is parsed before any SimpleTag is interpreted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Target = { level?: bigint; name?: string; track: boolean; other: boolean; chapters: bigint[] };
/// ```
#[derive(Default)]
struct Target {
    /// The optional TargetTypeValue level;
    /// the media default is 50.
    level: Option<u64>,
    /// The optional normalised TargetType string:
    /// `ALBUM`,
    /// `PART`,
    /// `TRACK` or empty.
    name: Option<&'static str>,
    /// Whether this target names the selected track or all tracks (`TagTrackUID` zero).
    track: bool,
    /// Whether this target names something other than the media or the selected track.
    other: bool,
    /// The chapter UIDs this tag targets.
    chapters: Vec<u64>,
}

/// What:
///     The `impl Target` block reads one Target element and maps common Matroska tag names to shared keys.
/// Why:
///     Reading and interpreting a target are separate from tag group collection,
///     and both operations belong to the scope they describe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Target
/// ```
impl Target {
    /// What:
    ///     `read` clears this target and reads one Target element.
    ///     `input` is the EBML cursor,
    ///     `span` the Target payload range,
    ///     `uid` the selected audio track's unique ID,
    ///     and `chapter_slots` a shared remaining count of chapter UIDs.
    /// Why:
    ///     A zero TagTrackUID names every track,
    ///     a matching TrackUID names the chosen audio track,
    ///     and chapter and attachment targets must be kept separate so their titles never replace song fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function read(target: Target, input: Input, span: Span, uid?: bigint, chapterSlots: { left: number }): void {
    ///   target.level = 50n;
    ///   for (const field of children(input, span)) { /* switch on target elements */ }
    /// }
    /// ```
    fn read<R: Read + Seek>(
        &mut self,
        input: &mut Input<R>,
        span: Span,
        uid: Option<u64>,
        chapter_slots: &mut usize,
    ) -> io::Result<()> {
        // `Some(50)` sets the RFC 9559 default TargetTypeValue for the media level.
        self.level = Some(50);
        // Walk the Target's child fields.
        let mut fields = Walker::new(input, span)?;
        while let Some((id, field)) = fields.next()? {
            match id {
                // `0x68ca` is TargetTypeValue, an unsigned integer level.
                0x68ca => self.level = Some(fields.input().integer(field.end, false)?),
                // `0x63ca` is TargetType, a string naming the target level.
                0x63ca => {
                    // Read the target name and uppercase it for case-insensitive mapping.
                    let name = text(fields.input(), field)?.to_ascii_uppercase();
                    // Retain only the target names that affect field interpretation.
                    self.name = Some(match name.as_str() {
                        "ALBUM" => "ALBUM",
                        "PART" => "PART",
                        "TRACK" | "SONG" => "TRACK",
                        _ => "",
                    });
                }
                // `0x63c5` is TagTrackUID; zero means every track, otherwise it must match the chosen track.
                0x63c5 => {
                    let track = fields.input().integer(field.end, false)?;
                    self.track |= track == 0 || uid == Some(track);
                    self.other = true;
                }
                // `0x63c4` is TagChapterUID; keep at most the shared remaining chapter slots.
                0x63c4 if *chapter_slots != 0 => {
                    *chapter_slots -= 1;
                    self.chapters
                        .push(fields.input().integer(field.end, false)?);
                }
                // A chapter UID without room, or an attachment UID, marks another target kind.
                0x63c4 | 0x63c6 | 0x63c9 => self.other = true,
                // Other Target children do not affect scope.
                _ => {}
            }
        }
        // `Ok(())` reports that the whole Target element was read.
        return Ok(());
    }

    /// What:
    ///     `key` maps a Matroska tag name into the shared standard tag key using this target's scope.
    ///     `name` is the raw SimpleTag name,
    ///     and `video` says whether the file has a moving-picture track.
    /// Why:
    ///     Matroska reuses names such as TITLE and ARTIST at album,
    ///     part and track levels,
    ///     and the shared resolver expects album-scoped names such as ALBUM and ALBUMARTIST.
    ///     A target with an explicit type name uses it;
    ///     otherwise the numeric level chooses the scope.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function key(target: Target, name: string, video: boolean): string {
    ///   const scope = target.name ?? (target.level === 50 && !video && !target.track ? 'ALBUM' : target.level === 40 ? 'PART' : target.level === 30 ? 'TRACK' : '');
    ///   return remap(scope, name);
    /// }
    /// ```
    fn key<'a>(
        &self,
        name: &'a str,
        video: bool,
    ) -> &'a str {
        // Prefer an explicit TargetType name; otherwise derive a scope from the numeric level.
        let scope = if let Some(explicit) = self.name {
            explicit
        } else {
            match self.level {
                // Level 50 is an album, unless a video makes the recording a film or the target names a track.
                Some(50) if !video && !self.track => "ALBUM",
                // Level 40 is a part of a multi-part work.
                Some(40) => "PART",
                // Level 30 is one track.
                Some(30) => "TRACK",
                // Any other level keeps the tag name unchanged.
                _ => "",
            }
        };
        // `match (scope, name)` remaps the names whose meaning depends on scope.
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
            // Every other name keeps its own spelling.
            _ => name,
        };
    }
}

/// What:
///     `Group` is one Tag element's target and its SimpleTag payload spans.
///     `simple` is a `Vec<Span>` because a tag can carry several SimpleTag elements,
///     and storing spans lets targets that appear after SimpleTags still apply to all of them.
///     `#[derive(Default)]` writes an empty group before reading.
/// Why:
///     RFC 9559 allows Target and SimpleTag children in any order,
///     so storing the SimpleTag spans first lets the target be applied after the group is complete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Group = { target: Target; simple: Span[] };
/// ```
#[derive(Default)]
struct Group {
    /// The tag's target scope.
    target: Target,
    /// The SimpleTag payload spans waiting to be read for this target.
    simple: Vec<Span>,
}

/// What:
///     `simple` parses one SimpleTag element into its name,
///     value and nested SimpleTag spans.
///     `input` is the EBML cursor and `span` the SimpleTag payload range.
///     `Vec<Span>` holds the nested children because nested tags have no fixed depth.
/// Why:
///     A Matroska SimpleTag carries its name (`TagName`),
///     its value (`TagString`) and optional nested SimpleTag elements.
///     Collecting nested spans first keeps the outer parse shallow,
///     and the caller walks them iteratively within the shared limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function simple(input: Input, span: Span): [string, string, Span[]] {
///   let name = ''; let value = ''; const nested: Span[] = [];
///   for (const field of children(input, span)) { /* read name, value or nested */ }
///   return [name, value, nested];
/// }
/// ```
fn simple<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
) -> io::Result<(String, String, Vec<Span>)> {
    // Start with empty name and value strings and an empty nested span list.
    let mut name = String::new();
    let mut value = String::new();
    let mut nested = Vec::new();
    // Walk the SimpleTag's children.
    let mut fields = Walker::new(input, span)?;
    while let Some((id, field)) = fields.next()? {
        match id {
            // `0x45a3` is TagName, a UTF-8 string.
            0x45a3 => name = text(fields.input(), field)?,
            // `0x4487` is TagString, a UTF-8 string.
            0x4487 => value = text(fields.input(), field)?,
            // `0x67c8` is a nested SimpleTag; keep at most the shared record count.
            0x67c8 if nested.len() < MAX_TAG_RECORDS => nested.push(field),
            // Other SimpleTag fields such as language, default flag and binary value are not needed.
            _ => {}
        }
    }
    // Return the parsed name, value and nested spans as one tuple.
    return Ok((name, value, nested));
}

/// What:
///     `values` visits nested tag names iteratively and writes each complete path and value into `output`.
///     `input` is the EBML cursor,
///     `span` the outer SimpleTag span,
///     and `output` a `Vec<(String, String)>` collecting `path -> value` pairs.
/// Why:
///     Even valid nested tags have no fixed nesting depth,
///     and a stack walk keeps stack memory constant.
///     Queue growth is bounded by the shared limits for retained records and text,
///     and paths are copied so each collected pair owns its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function values(input: Input, span: Span, output: [string, string][]): void {
///   const pending = [[span, '']];
///   while (pending.length) { const [field, path] = pending.pop(); /* extend path and collect children */ }
/// }
/// ```
fn values<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
    output: &mut Vec<(String, String)>,
) -> io::Result<()> {
    // `vec![(span, String::new())]` starts the stack with the outer tag and an empty path.
    let mut pending = vec![(span, String::new())];
    // `path_bytes` is the remaining budget for copied path text.
    let mut path_bytes = MAX_TAG_TEXT_BYTES;
    // `pending.pop()` takes the last entry so children are visited before later siblings.
    while let Some((field, mut path)) = pending.pop() {
        // `simple(input, field)?` parses this tag and returns its children.
        let (name, value, children) = simple(input, field)?;
        // A tag without a name cannot form a path or a row.
        if name.is_empty() {
            continue;
        }
        // A nested path joins its parent name and this name with a slash.
        if !path.is_empty() {
            path.push('/');
        }
        // Append this tag name to the path.
        path.push_str(&name);
        // A non-empty value becomes one output pair under the complete path.
        if !value.is_empty() {
            output.push((path.clone(), value));
        }
        // What:
        //     `children.into_iter().rev()` consumes the nested spans in reverse order,
        //     so pushing them onto the LIFO stack makes the first child pop first.
        //     The budget check stops before a path that would exceed the text limit or record cap.
        // Why:
        //     Source order of nested values must be preserved,
        //     and an attacker cannot grow the stack or copied paths without bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const child of [...children].reverse()) {
        //   if (path.length > pathBytes || pending.length >= MAX_TAG_RECORDS) break;
        //   pathBytes -= path.length;
        //   pending.push([child, path]);
        // }
        // ```
        for child in children.into_iter().rev() {
            if path.len() > path_bytes || pending.len() >= MAX_TAG_RECORDS {
                break;
            }
            path_bytes -= path.len();
            pending.push((child, path.clone()));
        }
    }
    // `Ok(())` reports that every reachable nested tag was visited.
    return Ok(());
}

/// What:
///     `group_order` gives the sort key that visits media tags before track tags and higher-scoped tags before lower ones.
///     `group` is one collected Tag group.
/// Why:
///     The previous player showed media tags before track tags,
///     and album-level fields before track-level fields,
///     so the same stable order keeps the File details rows unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function groupOrder(group: Group): [boolean, bigint] {
///   return [group.target.track, group.target.level ?? MAX_U64];
/// }
/// ```
fn group_order(group: &Group) -> (bool, u64) {
    // Track targets sort after media targets, and an absent level sorts last.
    return (group.target.track, group.target.level.unwrap_or(u64::MAX));
}

/// What:
///     `read` reads all Tags sections and fills tag rows,
///     returning chapter titles keyed by chapter UID.
///     `input` is the EBML cursor,
///     `spans` the remembered Tags section ranges,
///     `uid` the first audio track's unique ID,
///     `fallback` the Info title used when no selected tag names the recording,
///     and `facts` receives rows and moving-picture state.
/// Why:
///     Media tags precede track tags to preserve the player's File rows,
///     and Info.Title is only a fallback.
///     A film's audio can end at a different point than its picture,
///     so an exact audio DURATION tag is kept under the movie label,
///     while duplicate muxer fields are omitted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTags(input: Input, spans: Span[], uid?: bigint, fallback: string, facts: AudioFileFacts): Map<bigint, string> {
///   // collect groups, sort them, apply simple tags, return chapter titles
/// }
/// ```
pub(super) fn read<R: Read + Seek>(
    input: &mut Input<R>,
    spans: &[Span],
    uid: Option<u64>,
    fallback: String,
    facts: &mut AudioFileFacts,
) -> io::Result<BTreeMap<u64, String>> {
    // `groups` collects Tag groups from every Tags section in file order.
    let mut groups = Vec::new();
    // `remaining` is the shared budget of retained SimpleTag records.
    let mut remaining = MAX_TAG_RECORDS;
    // `chapter_slots` bounds how many chapter UID targets are remembered.
    let mut chapter_slots = MAX_TAG_RECORDS;
    // Visit each Tags section span in order.
    for &section in spans {
        // Walk the Tags section's Tag children.
        let mut tags = Walker::new(input, section)?;
        while let Some((id, tag)) = tags.next()? {
            // Only Tag elements of type `0x7373` are read, and no more groups are collected after the record cap.
            if id != 0x7373 || remaining == 0 {
                continue;
            }
            // Start an empty group for this Tag.
            let mut group = Group::default();
            // Walk the Tag's Target and SimpleTag children.
            let mut fields = Walker::new(tags.input(), tag)?;
            while let Some((kind, field)) = fields.next()? {
                match kind {
                    // `0x63c0` is Target, which describes the tag's scope.
                    0x63c0 => group
                        .target
                        .read(fields.input(), field, uid, &mut chapter_slots)?,
                    // `0x67c8` is a SimpleTag; keep spans while the group stays within the remaining record count.
                    0x67c8 if group.simple.len() < remaining => group.simple.push(field),
                    // Other Tag children are not needed.
                    _ => {}
                }
            }
            // Keep a group with SimpleTags that target either the media or the chosen audio track.
            if !group.simple.is_empty() && (!group.target.other || group.target.track) {
                // Count the retained SimpleTags and keep this group for the later sorted pass.
                remaining -= group.simple.len();
                groups.push(group);
            }
        }
    }
    // Sort groups by target kind and level so media tags precede track tags in a stable order.
    groups.sort_by_key(group_order);
    // `BTreeMap::new()` creates the empty chapter-title map keyed by chapter UID.
    let mut chapters = BTreeMap::new();
    // `title` and `encoder` track whether a selected tag already supplied each field.
    let mut title = false;
    let mut encoder = false;
    // Visit groups in their sorted order and read each SimpleTag payload.
    for group in groups {
        let target = group.target;
        for field in group.simple {
            // Collect this SimpleTag's nested paths and values into a small list.
            // Collect this SimpleTag's nested paths and values into a small owned list.
            let mut collected = Vec::new();
            values(input, field, &mut collected)?;
            // Apply each collected path and value under this group's target.
            for (name, value) in collected {
                // A chapter-targeted tag only contributes a chapter title when its name is TITLE.
                if !target.chapters.is_empty() {
                    if name == "TITLE" {
                        for &chapter in &target.chapters {
                            if chapters.len() >= MAX_TAG_RECORDS {
                                break;
                            }
                            // What:
                            //     `chapters.entry(chapter)` looks up one chapter UID and returns an `Entry`:
                            //     `Vacant` carries the slot to insert into, and `Occupied` holds an existing title.
                            //     `if let std::collections::btree_map::Entry::Vacant(entry) = ...` inserts only when the UID has no title yet.
                            // Why:
                            //     The first title for a chapter wins,
                            //     and the entry API satisfies Clippy without a closure that the closure lint would reject.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // if (!chapters.has(chapter)) chapters.set(chapter, cleanText(value));
                            // ```
                            if let std::collections::btree_map::Entry::Vacant(entry) =
                                chapters.entry(chapter)
                            {
                                entry.insert(clean_text(&value));
                            }
                        }
                    }
                    continue;
                }
                // A film's audio can end at a different point than its picture.
                // Keep the exact audio tag under the previous reader's movie label.
                if target.track && facts.has_moving_picture && name == "DURATION" {
                    add_text(&mut facts.tag_records, "MOVIE@DURATION", &value);
                    continue;
                }
                // Omit duplicate muxer fields and prefer the media encoder.
                if target.track
                    && (matches!(name.as_str(), "DURATION" | "HANDLER_NAME")
                        || (encoder && name == "ENCODER"))
                {
                    continue;
                }
                // Remember whether a selected tag supplied a title or encoder.
                title |= name == "TITLE";
                encoder |= name == "ENCODER";
                // Map the scoped name to the shared tag key and add the row.
                // Map the scoped name to the shared tag key and append the text row.
                let key = target.key(name.as_str(), facts.has_moving_picture);
                add_text(&mut facts.tag_records, key, &value);
            }
        }
    }
    // Info.Title is added only when no selected tag supplied a title.
    if !title && !fallback.is_empty() {
        add_text(&mut facts.tag_records, "TITLE", &fallback);
    }
    // `Ok(chapters)` returns the chapter-title map to the chapter reader.
    return Ok(chapters);
}
