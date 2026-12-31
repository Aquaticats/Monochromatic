// SPDX-License-Identifier: LGPL-3.0-or-later
//! RFC 9559 sections 5.1.6 and 5.1.7 describe attachments and chapter editions.
//! A picture needs only its media type and stored length for File details.

use super::{
    AudioFileFacts,
    Input,
    Span,
    tracks::text,
    walk,
};
use crate::{
    chapter_facts::ChapterFacts,
    picture_facts::{
        PictureFacts,
        media_type_name,
    },
    tags::MAX_TAG_RECORDS,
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

/// Prefer an explicit MIME type.
/// Recognize a missing type by the file extension.
fn picture_format(
    name: &str,
    mime: &str,
) -> Option<String> {
    let lower = mime.to_ascii_lowercase();
    if lower.starts_with("image/") {
        return Some(media_type_name(mime));
    }
    let (_, ext) = name.rsplit_once('.')?;
    let image = match ext.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "JPEG",
        "png" => "PNG",
        "gif" => "GIF",
        "webp" => "WebP",
        _ => return None,
    };
    return Some(image.to_owned());
}

/// Skip the FileData body,
/// even if it comes before the filename and type.
pub(super) fn pictures<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    return walk(input, span, |master, id, file| {
        if id != 0x61a7 || facts.pictures.len() >= MAX_TAG_RECORDS {
            return Ok(());
        }
        let mut name = String::new();
        let mut mime = String::new();
        let mut size = None;
        walk(master, file, |source, kind, field| {
            match kind {
                0x466e => name = text(source, field)?,
                0x4660 => mime = text(source, field)?,
                0x465c => size = usize::try_from(field.end - field.start).ok(),
                _ => {}
            }
            return Ok(());
        })?;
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
        return Ok(());
    });
}

/// What:
///     An edition can contain chapters nested inside other chapters.
///     Keep each child's bounds on an explicit stack instead of recursing.
/// Why:
///     Preserve source order so the common stable sort handles coincident chapters.
///     ChapterTimeStart is in nanoseconds regardless of the Segment tick scale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (pending.length) { const chapter = pending.pop(); pending.push(...children.reverse()); }
/// ```
pub(super) fn read<R: Read + Seek>(
    input: &mut Input<R>,
    span: Span,
    titles: &BTreeMap<u64, String>,
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    let mut pending = vec![span];
    let mut remaining = MAX_TAG_RECORDS;
    while let Some(group) = pending.pop() {
        let mut children = Vec::new();
        let mut uid = None;
        let mut start = None;
        let mut title = None;
        walk(input, group, |master, id, field| {
            match id {
                0x45b9 | 0xb6 if remaining > 0 => {
                    remaining -= 1;
                    children.push(field);
                }
                0x73c4 => uid = Some(master.integer(field.end, false)?),
                0x91 => start = Some(master.integer(field.end, false)?),
                0x80 if title.is_none() => {
                    walk(master, field, |source, kind, label| {
                        if kind == 0x85 && title.is_none() {
                            let value = clean_text(&text(source, label)?);
                            if !value.is_empty() {
                                title = Some(value);
                            }
                        }
                        return Ok(());
                    })?;
                }
                _ => {}
            }
            return Ok(());
        })?;
        if let Some(nanos) = start {
            let targeted = uid
                .and_then(|number| return titles.get(&number))
                .or_else(|| return titles.get(&0));
            facts.chapters.push(ChapterFacts {
                start_secs: nanos as f64 / 1_000_000_000.0,
                title: title.or_else(|| return targeted.cloned()),
            });
        }
        pending.extend(children.into_iter().rev());
    }
    return Ok(());
}
