//! APEv2 fields before and after audio,
//! plus ID3v1 footers.
//! ID3v1 may follow an APE footer.
//! Its fixed fields only fill missing display labels.

use crate::{
    id3v1::genre,
    picture_facts::add_picture,
    public_types::AudioFileFacts,
    reading::VISUAL_BYTES_LIMIT,
    tags::{
        MAX_TAG_RECORDS,
        add_text,
        add_text_from,
    },
    wave_info::TAG_BYTES_LIMIT,
};
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// ID3v1.1 replaces the last two comment bytes with a separator and track number.
const ID3_BYTES: usize = 128;
/// APEv2 footer length,
/// including the APETAGEX signature and reserved bytes.
const APE_FOOTER: usize = 32;

fn legacy(
    tags: &[u8],
    facts: &mut AudioFileFacts,
) {
    // Preserve explicit zero as the previous reader did for a padded
    // ID3v1.1 comment. The separator distinguishes it from free text.
    let indexed = tags[125] == 0;
    let comment_end = if indexed { 125 } else { 127 };
    for (key, bytes) in [
        ("TITLE", &tags[3..33]),
        ("ARTIST", &tags[33..63]),
        ("ALBUM", &tags[63..93]),
        ("YEAR", &tags[93..97]),
        ("COMMENT", &tags[97..comment_end]),
    ] {
        let end = bytes
            .iter()
            .position(|byte| return *byte == 0)
            .unwrap_or(bytes.len());
        let field = &bytes[..end];
        if field.is_empty() {
            continue;
        }
        // ID3v1 uses Latin-1. Borrow the common ASCII case but still
        // interpret bytes above 127 individually even for valid UTF-8.
        if field.is_ascii() {
            let ascii = std::str::from_utf8(field).expect("ASCII field");
            add_text_from(&mut facts.tag_records, key, ascii, true);
        } else {
            let text = field.iter().copied().map(char::from).collect::<String>();
            add_text_from(&mut facts.tag_records, key, &text, true);
        }
    }
    if indexed {
        add_text_from(
            &mut facts.tag_records,
            "TRACK",
            &tags[126].to_string(),
            true,
        );
    }
    if let Some(name) = genre(tags[127]) {
        add_text_from(&mut facts.tag_records, "GENRE", name, true);
    }
}

fn word(bytes: &[u8]) -> u32 {
    return u32::from_le_bytes(bytes[..4].try_into().expect("checked footer field"));
}

/// What:
/// Read length-prefixed APE values from the already bounded tag.
/// Why:
/// A key terminator or value length cannot consume bytes from the next file region.
/// In TypeScript,
/// `const [key, value, rest] = splitItem(bytes)`.
fn items(
    mut bytes: &[u8],
    count: u32,
    facts: &mut AudioFileFacts,
) {
    for _ in 0..count {
        if bytes.len() < 8 || facts.tag_records.len() >= MAX_TAG_RECORDS {
            break;
        }
        let len = word(bytes) as usize;
        let kind = (word(&bytes[4..]) >> 1) & 3;
        let fields = &bytes[8..];
        let Some(end) = fields.iter().position(|byte| return *byte == 0) else {
            break;
        };
        let Some((value, rest)) = fields[end + 1..].split_at_checked(len) else {
            break;
        };
        bytes = rest;
        let Ok(key) = std::str::from_utf8(&fields[..end]) else {
            continue;
        };
        match kind {
            0 | 2 if len <= TAG_BYTES_LIMIT => {
                for part in value.split(|b| return *b == 0) {
                    let label = if key.eq_ignore_ascii_case("year") {
                        "RELEASE_DATE"
                    } else {
                        key
                    };
                    add_text(
                        &mut facts.tag_records,
                        label,
                        &String::from_utf8_lossy(part),
                    );
                }
            }
            1 if key.to_ascii_lowercase().starts_with("cover art") => {
                let Some(name_end) = value.iter().position(|b| return *b == 0) else {
                    continue;
                };
                let picture = &value[name_end + 1..];
                let role = if key.eq_ignore_ascii_case("cover art (front)") {
                    3
                } else if key.eq_ignore_ascii_case("cover art (back)") {
                    4
                } else {
                    0
                };
                add_picture(facts, picture, "", role);
            }
            1 => add_text(&mut facts.tag_records, key, &format!("{len} bytes")),
            _ => {}
        }
    }
}

/// Validate the matching footer before reading a leading tag's fields.
/// Leave the cursor exactly at the next record.
pub(crate) fn leading(
    input: &mut (impl Read + Seek),
    start: u64,
    facts: &mut AudioFileFacts,
) -> io::Result<Option<u64>> {
    let Some(tag) = monochromatic_audio_decode::prefix::read_ape_header(input, start)? else {
        return Ok(None);
    };
    let Some(end) = start.checked_add(tag.bytes) else {
        return Ok(None);
    };
    input.seek(SeekFrom::Start(start + APE_FOOTER as u64))?;
    let mut data = vec![0; tag.payload_bytes as usize];
    input.read_exact(&mut data)?;
    items(&data, tag.items, facts);
    input.seek(SeekFrom::Start(end))?;
    return Ok(Some(end));
}

/// What:
/// Inspect both possible footers with a single tail read in the usual case.
/// Why:
/// A slow device should not receive a separate seek and read for each absent tag.
/// In TypeScript,
/// `const footer = tailBeforeOptionalId3v1(input)`.
pub(crate) fn read(
    input: &mut (impl Read + Seek),
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    let end = input.seek(SeekFrom::End(0))?;
    let mut tail = [0; ID3_BYTES + APE_FOOTER];
    let start = end.saturating_sub(tail.len() as u64);
    let length = (end - start) as usize;
    input.seek(SeekFrom::Start(start))?;
    input.read_exact(&mut tail[..length])?;
    let bytes = &tail[..length];
    let id3 = bytes
        .last_chunk::<ID3_BYTES>()
        .filter(|v| return v.starts_with(b"TAG"));
    let prefix = if id3.is_some() {
        &bytes[..length - ID3_BYTES]
    } else {
        bytes
    };
    if let Some(footer) = prefix.last_chunk::<APE_FOOTER>()
        && footer.starts_with(b"APETAGEX")
        && let Some(size) = (word(&footer[12..]) as usize).checked_sub(APE_FOOTER)
        && size <= VISUAL_BYTES_LIMIT + TAG_BYTES_LIMIT
        && let Some(begin) = (start + prefix.len() as u64).checked_sub((size + APE_FOOTER) as u64)
    {
        input.seek(SeekFrom::Start(begin))?;
        let mut data = vec![0; size];
        input.read_exact(&mut data)?;
        items(&data, word(&footer[16..]), facts);
    }
    if let Some(tags) = id3 {
        legacy(tags, facts);
    }
    return Ok(());
}
