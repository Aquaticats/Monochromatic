//! Read Vorbis comments shared by FLAC and Ogg,
//! including timed chapters and cover art.
//! Xiph Vorbis I section 5 stores lengths little-endian,
//! while the embedded
//! FLAC picture (RFC 9639 section 8.8) uses big-endian fields.

use crate::{
    chapter_facts::ChapterFacts,
    picture_facts::{
        PictureFacts,
        dimensions,
        kind_name,
        media_type_name,
    },
    public_types::AudioFileFacts,
    reading::VISUAL_BYTES_LIMIT,
    tags::{
        MAX_TAG_RECORDS,
        add_text,
    },
};
use base64::{
    Engine,
    engine::general_purpose::STANDARD_PAD_INDIFFERENT,
};
use std::collections::BTreeMap;

/// Advance only on success,
/// without forming unchecked end offsets from file lengths.
fn take<'a>(
    source: &mut &'a [u8],
    count: usize,
) -> Option<&'a [u8]> {
    let (field, rest) = source.split_at_checked(count)?;
    *source = rest;
    return Some(field);
}

fn little(source: &mut &[u8]) -> Option<usize> {
    return Some(u32::from_le_bytes(take(source, 4)?.try_into().ok()?) as usize);
}

fn big(source: &mut &[u8]) -> Option<u32> {
    return Some(u32::from_be_bytes(take(source, 4)?.try_into().ok()?));
}

/// What:
/// Extract only the declared type,
/// size and dimensions of an embedded picture.
/// Why:
/// Large images should not outlive the block,
/// and an external URL is never fetched.
/// In TypeScript,
/// `return pictureHeader(block) ?? undefined`.
pub(crate) fn picture(mut bytes: &[u8]) -> Option<PictureFacts> {
    let role = big(&mut bytes)?;
    let mime_length = big(&mut bytes)? as usize;
    let mime = std::str::from_utf8(take(&mut bytes, mime_length)?).ok()?;
    if mime == "-->" {
        return None;
    }
    let description = big(&mut bytes)? as usize;
    take(&mut bytes, description)?;
    let width = big(&mut bytes)?;
    let height = big(&mut bytes)?;
    // Depth and palette size do not describe the sound.
    take(&mut bytes, 8)?;
    let length = big(&mut bytes)? as usize;
    if length > VISUAL_BYTES_LIMIT {
        return None;
    }
    let data = take(&mut bytes, length)?;
    let (detected_width, detected_height) = if width == 0 || height == 0 {
        dimensions(data)
    } else {
        (None, None)
    };
    let kind = match u8::try_from(role) {
        Ok(0) | Err(_) => "Picture",
        Ok(code) => kind_name(code),
    };
    return Some(PictureFacts {
        kind: kind.to_owned(),
        format: media_type_name(mime),
        width: (width != 0).then_some(width).or(detected_width),
        height: (height != 0).then_some(height).or(detected_height),
        bytes: length,
    });
}

/// The chapter text convention uses hours:minutes:seconds with fractional seconds.
fn timestamp(text: &str) -> Option<f64> {
    let mut fields = text.split(':');
    let hours = fields.next()?.parse::<u32>().ok()?;
    let minutes = fields.next()?.parse::<u8>().ok()?;
    let seconds = fields.next()?.parse::<f64>().ok()?;
    if fields.next().is_some() || minutes >= 60 || !(0.0..60.0).contains(&seconds) {
        return None;
    }
    return Some((f64::from(hours) * 60.0 + f64::from(minutes)) * 60.0 + seconds);
}

/// What:
/// Pair a chapter's title and timestamp by index even when the title comes first.
/// Why:
/// Malformed fields stay available for Other tags rather than hiding the following entries.
/// In TypeScript,
/// `const { start, title } = chapterFields.get(index) ?? {}`.
fn chapter(
    key: &str,
    value: &str,
    chapters: &mut BTreeMap<u32, (Option<f64>, Option<String>)>,
) -> bool {
    let Some(prefix) = key.get(..7) else {
        return false;
    };
    if !prefix.eq_ignore_ascii_case("CHAPTER") {
        return false;
    }
    let suffix = key[7..].to_ascii_uppercase();
    let number = suffix.strip_suffix("NAME").unwrap_or(&suffix);
    let Ok(index) = number.parse::<u32>() else {
        return false;
    };
    if number.len() != suffix.len() {
        chapters.entry(index).or_default().1 = Some(value.to_string());
    } else if let Some(at) = timestamp(value) {
        chapters.entry(index).or_default().0 = Some(at);
    } else {
        return false;
    }
    return true;
}

/// Parse the length-prefixed comment block after the codec signature.
/// The declared count never determines allocation.
/// A partial suffix cannot
/// invalidate an already complete key/value pair.
pub(crate) fn read(
    mut bytes: &[u8],
    facts: &mut AudioFileFacts,
) {
    let Some(vendor) = little(&mut bytes) else {
        return;
    };
    if take(&mut bytes, vendor).is_none() {
        return;
    }
    let Some(count) = little(&mut bytes) else {
        return;
    };
    let mut chapters = BTreeMap::new();
    for _ in 0..count.min(MAX_TAG_RECORDS) {
        let Some(size) = little(&mut bytes) else {
            break;
        };
        let Some(field) = take(&mut bytes, size) else {
            break;
        };
        let Some(index) = field.iter().position(|byte| return *byte == b'=') else {
            continue;
        };
        let Ok(key) = std::str::from_utf8(&field[..index]) else {
            continue;
        };
        let raw = &field[index + 1..];
        if key.eq_ignore_ascii_case("METADATA_BLOCK_PICTURE") {
            if raw.len() <= VISUAL_BYTES_LIMIT.div_ceil(3) * 4
                && let Ok(decoded) = STANDARD_PAD_INDIFFERENT.decode(raw)
                && let Some(image) = picture(&decoded)
            {
                facts.pictures.push(image);
            }
            continue;
        }
        let value = String::from_utf8_lossy(raw);
        if !chapter(key, &value, &mut chapters) {
            add_text(&mut facts.tag_records, key, &value);
        }
    }
    for (index, (time, title)) in chapters {
        if let Some(start_secs) = time {
            facts.chapters.push(ChapterFacts {
                start_secs,
                title,
            });
        } else if let Some(name) = title {
            add_text(
                &mut facts.tag_records,
                &format!("CHAPTER{index:03}NAME"),
                &name,
            );
        }
    }
}
