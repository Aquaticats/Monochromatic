// SPDX-License-Identifier: LGPL-3.0-or-later
//! ID3v2.2,
//! v2.3 and v2.4 frame interpretation.
//! Adapted from FFmpeg n9.1 libavformat/id3v2.c,
//! copyright (c) 2003 Fabrice Bellard.
//! Raw frame sizes,
//! text encodings and the CHAP fields follow the ID3 specifications.

use super::frames;
use crate::{
    chapter_facts::ChapterFacts,
    id3v1::genre,
    picture_facts::add_picture,
    public_types::AudioFileFacts,
    tags::{
        add_described,
        add_text,
    },
};

/// ISO-8859-1 represents a character with the same numeric value as each byte.
pub(super) fn latin(bytes: &[u8]) -> String {
    return bytes.iter().copied().map(char::from).collect();
}

/// Encoding 1 permits a byte order mark.
/// Preserve that byte order when
/// the next value in a frame omits a second mark.
fn text(
    encoding: u8,
    bytes: &[u8],
    little: bool,
) -> String {
    let decoded = match encoding {
        0 => latin(bytes),
        3 => String::from_utf8_lossy(bytes).into_owned(),
        1 | 2 => {
            let (body, le) = if let Some(rest) = bytes.strip_prefix(&[0xff, 0xfe]) {
                (rest, true)
            } else if let Some(rest) = bytes.strip_prefix(&[0xfe, 0xff]) {
                (rest, false)
            } else {
                (bytes, little)
            };
            let units = body.as_chunks::<2>().0.iter().map(|&unit| {
                return if le {
                    u16::from_le_bytes(unit)
                } else {
                    u16::from_be_bytes(unit)
                };
            });
            char::decode_utf16(units)
                .map(|unit| return unit.unwrap_or(char::REPLACEMENT_CHARACTER))
                .collect()
        }
        _ => return String::new(),
    };
    return decoded.trim_end_matches('\0').to_string();
}

/// What:
/// Read a string terminated by one zero code point.
/// Why:
/// A UTF-16 character often contains a zero byte without ending the text.
/// In TypeScript,
/// `return [firstField, bytesAfterTerminator]`.
fn split(
    encoding: u8,
    bytes: &[u8],
) -> (&[u8], &[u8]) {
    let width = if matches!(encoding, 1 | 2) { 2 } else { 1 };
    let Some(position) = bytes
        .chunks_exact(width)
        .position(|part| return part.iter().all(|b| return *b == 0))
    else {
        return (bytes, &[]);
    };
    let end = position * width;
    return (&bytes[..end], &bytes[end + width..]);
}

fn picture(
    data: &[u8],
    short: bool,
    facts: &mut AudioFileFacts,
) {
    let Some((&encoding, bytes)) = data.split_first() else {
        return;
    };
    let (media, fields) = if short {
        let Some(parts) = bytes.split_at_checked(3) else {
            return;
        };
        parts
    } else {
        split(0, bytes)
    };
    let Some((&role, body)) = fields.split_first() else {
        return;
    };
    let (_, image) = split(encoding, body);
    let mime = latin(media);
    // The special "-->" media type describes an external URL, never a file to fetch.
    if mime != "-->" {
        add_picture(facts, image, &mime, role);
    }
}

/// CHAP starts with a zero-terminated element ID and four 32-bit positions.
/// Only the nested title matters,
/// so never recurse into another chapter.
fn chapter(
    version: u8,
    data: &[u8],
    facts: &mut AudioFileFacts,
    remaining: &mut usize,
) {
    let (_, body) = split(0, data);
    let Some((positions, subframes)) = body.split_at_checked(16) else {
        return;
    };
    let start = u32::from_be_bytes(positions[..4].try_into().expect("CHAP timestamp"));
    let mut title = None;
    frames(version, subframes, false, remaining, |key, bytes, _| {
        if key == "TIT2"
            && title.is_none()
            && let Some((&encoding, value)) = bytes.split_first()
        {
            let name = text(encoding, value, false);
            if !name.is_empty() {
                title = Some(name);
            }
        }
    });
    facts.chapters.push(ChapterFacts {
        start_secs: f64::from(start) / 1000.0,
        title,
    });
}

fn text_frame(
    key: &str,
    payload: &[u8],
    facts: &mut AudioFileFacts,
) {
    let Some((&encoding, data)) = payload.split_first() else {
        return;
    };
    let little = encoding == 1 && data.starts_with(&[0xff, 0xfe]);
    let tags = &mut facts.tag_records;
    match key {
        "TXXX" | "WXXX" => {
            let (name, value) = split(encoding, data);
            let label = text(encoding, name, little);
            let content = if key == "WXXX" {
                latin(value)
            } else {
                text(encoding, value, little)
            };
            add_text(tags, &label, &content);
        }
        "COMM" | "USLT" => {
            let Some(rest) = data.get(3..) else {
                return;
            };
            let (name, value) = split(encoding, rest);
            let label = text(encoding, name, false);
            let language = latin(&data[..3]);
            add_described(
                tags,
                key,
                &text(encoding, value, name.starts_with(&[0xff, 0xfe])),
                &[("LANGUAGE", &language), ("SHORT_DESCRIPTION", &label)],
            );
        }
        _ => {
            let content = text(encoding, data, little);
            for value in content.split('\0') {
                if key == "TCON" {
                    let numeric = value.trim_start_matches('(').trim_end_matches(')');
                    if let Some(name) = numeric.parse::<u8>().ok().and_then(genre) {
                        add_text(tags, "GENRE", name);
                        continue;
                    }
                }
                add_text(tags, key, value);
            }
        }
    }
}

/// Interpret one validated frame.
/// The key on v2.2 frames is expanded
/// before deciding whether a value is URL,
/// text,
/// or a binary attachment.
pub(super) fn collect(
    version: u8,
    key: &str,
    data: &[u8],
    facts: &mut AudioFileFacts,
    remaining: &mut usize,
) {
    let id = match key {
        "TT2" => "TIT2",
        "TT1" => "TIT1",
        "TT3" => "TIT3",
        "TP1" => "TPE1",
        "TP2" => "TPE2",
        "TP3" => "TPE3",
        "TP4" => "TPE4",
        "TAL" => "TALB",
        "TRK" => "TRCK",
        "TPA" => "TPOS",
        "TYE" => "TYER",
        "TEN" => "TENC",
        "TSS" => "TSSE",
        "TCM" => "TCOM",
        "TCO" => "TCON",
        "TXT" => "TEXT",
        "TXX" => "TXXX",
        "WXX" => "WXXX",
        "COM" => "COMM",
        "ULT" => "USLT",
        "TBP" => "TBPM",
        "TCR" => "TCOP",
        "TLA" => "TLAN",
        "TPB" => "TPUB",
        "TSR" => "TSRC",
        "POP" => "POPM",
        "CNT" => "PCNT",
        _ => key,
    };
    match id {
        "PIC" | "APIC" => picture(data, id == "PIC", facts),
        "CHAP" => chapter(version, data, facts, remaining),
        "POPM" => {
            let (_, rating) = split(0, data);
            if let Some(mark) = rating.first() {
                let percent = (u32::from(*mark) * 100 + 127) / 255;
                add_text(&mut facts.tag_records, "RATING", &percent.to_string());
            }
        }
        "PCNT" => {
            if data.len() <= 8 {
                let count = data
                    .iter()
                    .fold(0u64, |prev, b| return (prev << 8) | u64::from(*b));
                add_text(&mut facts.tag_records, "PLAY_COUNTER", &count.to_string());
            }
        }
        "WXXX" | "COMM" | "USLT" => text_frame(id, data, facts),
        _ if id.starts_with('T') => text_frame(id, data, facts),
        _ if id.starts_with('W') => add_text(&mut facts.tag_records, id, &latin(data)),
        _ => add_text(
            &mut facts.tag_records,
            id,
            &crate::words::raw_value_text(&crate::words::RawValue::from(data)),
        ),
    }
}
