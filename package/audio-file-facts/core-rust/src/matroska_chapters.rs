// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Read Matroska attachment pictures and chapter editions for File details.
//!     An attachment carries a file name,
//!     a MIME type and its stored file data;
//!     a chapter edition holds nested chapter atoms with UIDs,
//!     start times and display titles.
//! Why:
//!     RFC 9559 sections 5.1.6 and 5.1.7 describe attachments and chapter editions.
//!     A picture needs only its media type and stored length for File details,
//!     and chapter times are in nanoseconds regardless of the Segment tick scale.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function pictures(input: Input, span: Span, facts: AudioFileFacts): void;
//! export function readChapters(input: Input, span: Span, titles: Map<bigint, string>, facts: AudioFileFacts): void;
//! ```

/// What:
///     `super` names the parent Matroska module.
///     From it this file imports the shared `AudioFileFacts` record,
///     the `Input` cursor,
///     the `Span` byte range,
///     the sibling `tracks::text` string reader,
///     and the `Walker` child-element walker.
/// Why:
///     Attachments and chapters read the same bounded elements and strings as the other Matroska sections.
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
///     From it this file imports `ChapterFacts` and `PictureFacts` for the two row records,
///     `media_type_name` to label a picture format,
///     the shared record limit `MAX_TAG_RECORDS`,
///     and `clean_text` to drop control characters from display text.
/// Why:
///     Chapters become chapter rows and pictures become cover rows in the same records the other containers use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChapterFacts } from './chapter_facts.ts';
/// import { PictureFacts, mediaTypeName } from './picture_facts.ts';
/// import { MAX_TAG_RECORDS } from './tags.ts';
/// import { cleanText } from './words.ts';
/// ```
use crate::{
    chapter_facts::ChapterFacts,
    picture_facts::{
        PictureFacts,
        media_type_name,
    },
    tags::MAX_TAG_RECORDS,
    words::clean_text,
};
/// What:
///     `std::collections::BTreeMap` is Rust's ordered key-to-value map,
///     sorted by numeric key.
///     Its siblings `HashMap` and `Vec` give unordered lookup and an ordered list.
///     `std::io` provides `io::Result` and `io::Error`,
///     `Read` yields bytes and `Seek` moves the cursor.
/// Why:
///     Chapter titles are looked up by chapter UID,
///     and the map is created by the tag reader before chapters are read.
///     In TypeScript,
///     `Map` is built in,
///     a thrown `Error` plays the error role and a `Uint8Array` cursor supplies bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map for chapter titles, Error for failures, a Uint8Array cursor for bytes.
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
///     `picture_format` chooses the image format name from an attachment's MIME type,
///     falling back to its file extension.
///     `name` is the attachment's file name and `mime` its MIME type string.
///     `Option<String>` is Rust's `string | undefined`:
///     `Some(format)` is a recognised image and `None` means no picture format could be named.
/// Why:
///     Preferring an explicit `image/` MIME type keeps the attachment's own declaration,
///     while a missing type can still be recognised from common image extensions.
///     A non-image attachment such as a font has no picture row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pictureFormat(name: string, mime: string): string | undefined {
///   if (mime.toLowerCase().startsWith('image/')) return mediaTypeName(mime);
///   const ext = name.split('.').pop()?.toLowerCase();
///   return { jpg: 'JPEG', jpeg: 'JPEG', png: 'PNG', gif: 'GIF', webp: 'WebP' }[ext];
/// }
/// ```
fn picture_format(
    name: &str,
    mime: &str,
) -> Option<String> {
    // Normalise the MIME type to lowercase for the prefix test.
    let lower = mime.to_ascii_lowercase();
    // An explicit image MIME type is named by the shared media-type helper.
    if lower.starts_with("image/") {
        return Some(media_type_name(mime));
    }
    // `name.rsplit_once('.')?` splits at the last dot and returns `None` when the name has no extension.
    let (_, ext) = name.rsplit_once('.')?;
    // `to_ascii_lowercase().as_str()` gives the lowercased extension for matching.
    let image = match ext.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "JPEG",
        "png" => "PNG",
        "gif" => "GIF",
        "webp" => "WebP",
        // Unknown extensions name no image format.
        _ => return None,
    };
    // `image.to_owned()` allocates the owned format name string wrapped in `Some`.
    return Some(image.to_owned());
}

/// What:
///     `pictures` visits Attachment elements and adds one picture row for each image attachment.
///     `input` is the EBML cursor,
///     `span` the Attachments payload range,
///     and `facts` receives the picture rows.
/// Why:
///     File data is skipped by its declared span and never loaded,
///     because File details only needs the attachment's name,
///     MIME type and stored byte length.
///     A non-image attachment or one beyond the shared record cap is ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pictures(input: Input, span: Span, facts: AudioFileFacts): void {
///   for (const file of children(input, span)) {
///     if (file.id !== 0x61a7 || facts.pictures.length >= MAX_TAG_RECORDS) continue;
///     // read FileName, FileMediaType, FileData length
///   }
/// }
/// ```
pub(super) fn pictures<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    // Walk the Attachments section's child Attachment elements.
    let mut attachments = Walker::new(input, span)?;
    while let Some((id, file)) = attachments.next()? {
        // Only Attachment elements of type `0x61a7` are pictures, and the shared record cap bounds how many are kept.
        if id != 0x61a7 || facts.pictures.len() >= MAX_TAG_RECORDS {
            continue;
        }
        // Start empty name and MIME strings and an absent size for this attachment.
        // Start with empty file name and MIME text and an absent data length.
        let mut name = String::new();
        let mut mime = String::new();
        let mut size = None;
        // Walk the Attachment's child fields.
        let mut fields = Walker::new(attachments.input(), file)?;
        while let Some((kind, field)) = fields.next()? {
            match kind {
                // `0x466e` is FileName.
                0x466e => name = text(fields.input(), field)?,
                // `0x4660` is FileMediaType.
                0x4660 => mime = text(fields.input(), field)?,
                // `0x465c` is FileData; its payload length is the stored byte count.
                0x465c => size = usize::try_from(field.end - field.start).ok(),
                // Other Attachment fields are not needed for a File details picture row.
                _ => {}
            }
        }
        // A sized FileData with a recognised image name becomes one picture row.
        if let Some(bytes) = size
            && let Some(format) = picture_format(&name, &mime)
        {
            facts.pictures.push(PictureFacts {
                kind: "Picture".to_owned(),
                format,
                width: None,
                height: None,
                bytes,
            });
        }
    }
    // `Ok(())` reports that the whole Attachments section was visited.
    return Ok(());
}

/// What:
///     `read` reads chapter editions and adds one chapter row per chapter atom with a start time.
///     `input` is the EBML cursor,
///     `span` the Chapters payload range,
///     `titles` the chapter titles selected by UID from Tags,
///     and `facts` receives the chapter rows.
/// Why:
///     An edition can contain chapters nested inside other chapters,
///     so each child's bounds are kept on an explicit stack instead of recursing.
///     Source order is preserved so the common stable sort handles coincident chapters,
///     and ChapterTimeStart is in nanoseconds regardless of the Segment tick scale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readChapters(input: Input, span: Span, titles: Map<bigint, string>, facts: AudioFileFacts): void {
///   const pending = [span];
///   while (pending.length) { const group = pending.pop(); /* read uid, start, display title, children */ }
/// }
/// ```
pub(super) fn read<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
    titles: &BTreeMap<u64, String>,
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    // `vec![span]` starts the stack with the edition payload.
    let mut pending = vec![span];
    // `remaining` bounds how many nested chapter groups are read in total.
    let mut remaining = MAX_TAG_RECORDS;
    // `pending.pop()` takes the last span so children are visited in source order after reverse pushing.
    while let Some(group) = pending.pop() {
        // `children` collects nested chapter and edition entry spans for this group.
        let mut children = Vec::new();
        // `uid` is the optional ChapterUID, `start` the optional start time in nanoseconds,
        // and `title` the optional first non-empty display title.
        // Start with absent UID, start time and display title for this chapter group.
        let mut uid = None;
        let mut start = None;
        let mut title = None;
        // Walk this chapter group's child fields.
        let mut fields = Walker::new(input, group)?;
        while let Some((id, field)) = fields.next()? {
            match id {
                // `0x45b9` is EditionEntry and `0xb6` is ChapterAtom; both are nested groups.
                0x45b9 | 0xb6 if remaining > 0 => {
                    remaining -= 1;
                    children.push(field);
                }
                // `0x73c4` is ChapterUID.
                0x73c4 => uid = Some(fields.input().integer(field.end, false)?),
                // `0x91` is ChapterTimeStart in nanoseconds.
                0x91 => start = Some(fields.input().integer(field.end, false)?),
                // `0x80` is ChapterDisplay; only its first non-empty DisplayString is kept.
                0x80 if title.is_none() => {
                    let mut labels = Walker::new(fields.input(), field)?;
                    while let Some((kind, label)) = labels.next()? {
                        // `0x85` is DisplayString.
                        if kind == 0x85 && title.is_none() {
                            // Read the label text, clean control characters, and keep it when non-empty.
                            let value = clean_text(&text(labels.input(), label)?);
                            if !value.is_empty() {
                                title = Some(value);
                            }
                        }
                    }
                }
                // Other chapter fields are not needed.
                _ => {}
            }
        }
        // Only a chapter with a start time becomes a row.
        if let Some(nanos) = start {
            // Prefer a title targeted at this chapter's UID, then a title targeted at UID zero (all chapters).
            let targeted = match uid {
                Some(number) => match titles.get(&number) {
                    Some(name) => Some(name),
                    None => titles.get(&0),
                },
                None => titles.get(&0),
            };
            // `as f64` and the division convert nanoseconds to seconds.
            // `targeted.cloned()` copies the borrowed map string when no local display title exists.
            let chapter_title = match title {
                Some(value) => Some(value),
                None => targeted.cloned(),
            };
            // Append the chapter row with its seconds and optional title.
            facts.chapters.push(ChapterFacts {
                start_secs: nanos as f64 / 1_000_000_000.0,
                title: chapter_title,
            });
        }
        // `children.into_iter().rev()` restores source order on the LIFO stack.
        pending.extend(children.into_iter().rev());
    }
    // `Ok(())` reports that every chapter group within the record cap was visited.
    return Ok(());
}
