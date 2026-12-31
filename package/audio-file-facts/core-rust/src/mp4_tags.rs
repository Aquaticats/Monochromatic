//! Apple QuickTime metadata item lists and iTunes freeform values.
//! Compare FFmpeg n9.1 libavformat/mov.c mov_read_keys,
//! mov_read_udta_string
//! and mov_read_covr,
//! and the previous player's atoms/ilst.rs.
//! Keep unknown names and share the display dictionary with the other formats.

use super::{
    body::Body,
    invalid,
};
use crate::{
    AudioFileFacts,
    picture_facts::{
        PictureFacts,
        dimensions,
    },
    reading::VISUAL_BYTES_LIMIT,
    tags::{
        MAX_TAG_RECORDS,
        MAX_TAG_TEXT_BYTES,
        add_text,
    },
};
use monochromatic_audio_decode::mp4::boxes::{
    field,
    next,
    word,
};
use std::{
    borrow::Cow,
    io::{
        self,
        Read,
        Seek,
    },
};

const FULL: usize = size_of::<u32>();
const DATA_HEADER: usize = 2 * FULL;

/// The metadata key index is one-based.
/// The namespace is the box type.
fn names(data: &[u8]) -> io::Result<Vec<String>> {
    let count = word(data, FULL)? as usize;
    let mut fields = &data[DATA_HEADER..];
    let mut keys = Vec::new();
    while let Some((_, key)) = next(&mut fields)? {
        if keys.len() == MAX_TAG_RECORDS {
            return Ok(keys);
        }
        keys.push(String::from_utf8_lossy(key).into_owned());
    }
    if keys.len() != count {
        return Err(invalid("MP4 key count disagrees with the metadata list"));
    }
    return Ok(keys);
}

/// Text metadata uses UTF-8 or UTF-16BE.
/// A chapter title can carry a BOM.
pub(super) fn utf16(
    bytes: &[u8],
    little: bool,
) -> String {
    let values = bytes.as_chunks::<2>().0.iter().map(|&pair| {
        return if little {
            u16::from_le_bytes(pair)
        } else {
            u16::from_be_bytes(pair)
        };
    });
    return char::decode_utf16(values)
        .map(|character| return character.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect();
}

/// Numeric value types follow QuickTime Metadata Data Type Codes.
/// Sign extend only signed entries whose first byte has its high bit set.
fn text(
    kind: u32,
    bytes: &[u8],
) -> Option<Cow<'_, str>> {
    let value = match kind {
        1 | 4 => return Some(String::from_utf8_lossy(bytes)),
        2 | 5 => utf16(bytes.strip_prefix(&[0xfe, 0xff]).unwrap_or(bytes), false),
        21 | 22 | 65..=67 | 74..=78 if (1..=8).contains(&bytes.len()) => {
            let signed = matches!(kind, 21 | 65..=67 | 74);
            let negative = signed && bytes[0] & 0x80 != 0;
            let mut raw = [if negative { u8::MAX } else { 0 }; size_of::<u64>()];
            let skip = raw.len() - bytes.len();
            raw[skip..].copy_from_slice(bytes);
            if signed {
                i64::from_be_bytes(raw).to_string()
            } else {
                u64::from_be_bytes(raw).to_string()
            }
        }
        23 => f32::from_be_bytes(bytes.try_into().ok()?).to_string(),
        24 => f64::from_be_bytes(bytes.try_into().ok()?).to_string(),
        _ => return std::str::from_utf8(bytes).ok().map(Cow::Borrowed),
    };
    return Some(Cow::Owned(value));
}

fn picture(
    kind: u32,
    data: &[u8],
) -> PictureFacts {
    let format = match data {
        [0xff, 0xd8, ..] => "JPEG",
        [0x89, b'P', b'N', b'G', ..] => "PNG",
        [b'G', b'I', b'F', ..] => "GIF",
        _ if data.get(8..12) == Some(b"WEBP") => "WebP",
        _ => match kind {
            13 => "JPEG",
            14 => "PNG",
            27 => "BMP",
            _ => "Unknown format",
        },
    };
    let (width, height) = dimensions(data);
    return PictureFacts {
        kind: "Front cover".to_string(),
        format: format.to_string(),
        bytes: data.len(),
        width,
        height,
    };
}

/// What:
/// Preserve every recognized value,
/// including both parts of each pair.
/// Why:
/// The iTunes track and disc tags store two u16 counters in binary.
/// The app uses its ordinary text-pair reader to combine those labels.
/// In TypeScript,
/// `addText(key, number + "/" + total)`.
fn value(
    facts: &mut AudioFileFacts,
    name: &[u8; 4],
    key: &str,
    data: &[u8],
) -> io::Result<()> {
    let kind = word(data, 0)? & 0x00ff_ffff;
    let bytes = data
        .get(DATA_HEADER..)
        .ok_or_else(|| return invalid("short MP4 metadata value"))?;
    if name == b"covr" {
        if !bytes.is_empty() && facts.pictures.len() < MAX_TAG_RECORDS {
            facts.pictures.push(picture(kind, bytes));
        }
        return Ok(());
    }
    let records = &mut facts.tag_records;
    if matches!(name, b"trkn" | b"disk") && bytes.len() >= 6 {
        let number = u16::from_be_bytes(field(bytes, 2)?);
        let total = u16::from_be_bytes(field(bytes, 4)?);
        let (part, all) = if name == b"trkn" {
            ("TRACK", "TRACKTOTAL")
        } else {
            ("DISC", "DISCTOTAL")
        };
        if number != 0 {
            add_text(records, part, &number.to_string());
        }
        if total != 0 {
            add_text(records, all, &total.to_string());
        }
    } else if name == b"gnre" && bytes.len() == 2 {
        let index = u16::from_be_bytes(field(bytes, 0)?);
        if let Some(genre) = index
            .checked_sub(1)
            .and_then(|number| return u8::try_from(number).ok())
            .and_then(crate::id3v1::genre)
        {
            add_text(records, "GENRE", genre);
        }
    } else if let Some(text) = text(kind, bytes) {
        add_text(records, key, &text);
    }
    return Ok(());
}

/// iTunes uses a namespace (mean),
/// a field name and one or more data entries.
fn freeform<R: Read + Seek>(
    source: &mut R,
    entry: &Body<'_>,
) -> io::Result<String> {
    let mut component = |kind: &[u8; 4]| -> io::Result<String> {
        let Some(mut part) = entry.child(source, kind)? else {
            return Ok(String::new());
        };
        part.skip(FULL)?;
        let bytes = part.data(source, MAX_TAG_TEXT_BYTES)?;
        return Ok(String::from_utf8_lossy(&bytes).into_owned());
    };
    let namespace = component(b"mean")?;
    let name = component(b"name")?;
    if namespace.is_empty() {
        return Ok(name);
    }
    return Ok(format!("{namespace}:{name}"));
}

pub(super) fn read<R: Read + Seek>(
    source: &mut R,
    mut metadata: Body<'_>,
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    metadata.skip(FULL)?;
    let Some(mut list) = metadata.child(source, b"ilst")? else {
        return Ok(());
    };
    let keys = if let Some(table) = metadata.child(source, b"keys")? {
        names(&table.data(source, MAX_TAG_TEXT_BYTES)?)?
    } else {
        Vec::new()
    };
    while let Some((name, mut entry)) = list.next(source)? {
        let number = u32::from_be_bytes(name);
        let key = if &name == b"----" {
            freeform(source, &entry)?
        } else if &name == b"\xa9enc" {
            String::from("ENCODEDBY")
        } else if let Some(index) = number
            .checked_sub(1)
            .and_then(|id| return keys.get(id as usize))
        {
            index.clone()
        } else {
            name.iter().map(|&byte| return char::from(byte)).collect()
        };
        let limit = if &name == b"covr" {
            VISUAL_BYTES_LIMIT
        } else {
            MAX_TAG_TEXT_BYTES
        };
        while let Some((kind, data)) = entry.next(source)? {
            if &kind != b"data" || data.len() > (limit + DATA_HEADER) as u64 {
                continue;
            }
            let bytes = data.data(source, limit + DATA_HEADER)?;
            value(facts, &name, &key, &bytes)?;
        }
    }
    return Ok(());
}
