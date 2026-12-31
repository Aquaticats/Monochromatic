// SPDX-License-Identifier: LGPL-3.0-or-later
//! Nero chapter lists and QuickTime text tracks.
//! Adapted 2026-12-31 from
//! FFmpeg n9.1 libavformat/mov.c mov_read_chpl and mov_read_chapters,
//! Copyright (c) 2001 Fabrice Bellard and 2009 Baptiste Coudurier.
//! Original licence LGPL-2.1-or-later.

use super::{
    body::Body,
    invalid,
    tags::utf16,
};
use crate::{
    chapter_facts::ChapterFacts,
    tags::{
        MAX_TAG_RECORDS,
        MAX_TAG_TEXT_BYTES,
    },
    words::clean_text,
};
use monochromatic_audio_decode::mp4::{
    boxes::{
        child,
        field,
        word,
    },
    text_samples,
};
use std::{
    io::{
        self,
        Read,
        Seek,
    },
    ops::Range,
};

fn title(bytes: &[u8]) -> Option<String> {
    let decoded = match bytes {
        [0xfe, 0xff, rest @ ..] => utf16(rest, false),
        [0xff, 0xfe, rest @ ..] => utf16(rest, true),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    };
    let text = clean_text(&decoded);
    return (!text.is_empty()).then_some(text);
}

/// Version one adds a reserved word before the one-byte count.
/// Both versions use 100-nanosecond ticks and a one-byte title length.
pub(super) fn list(
    data: &[u8],
    chapters: &mut Vec<ChapterFacts>,
) -> io::Result<()> {
    const TICKS_PER_SECOND: f64 = 10_000_000.0;
    let at = if data.first() == Some(&0) {
        size_of::<u32>()
    } else {
        size_of::<u64>()
    };
    let count = field::<1>(data, at)?[0];
    let mut remaining = &data[at + 1..];
    for _ in 0..count {
        if chapters.len() >= MAX_TAG_RECORDS {
            break;
        }
        let ticks = u64::from_be_bytes(field(remaining, 0)?);
        let length = field::<1>(remaining, size_of::<u64>())?[0] as usize;
        let Some((bytes, tail)) = remaining[size_of::<u64>() + 1..].split_at_checked(length) else {
            return Err(invalid("truncated MP4 chapter title"));
        };
        remaining = tail;
        chapters.push(ChapterFacts {
            start_secs: ticks as f64 / TICKS_PER_SECOND,
            title: title(bytes),
        });
    }
    return Ok(());
}

/// What:
/// Read chapter titles only when referenced by a chap track reference.
/// Why:
/// A general subtitle track must never be presented as the chapter list.
/// Reject external references before dereferencing the text packet offsets.
/// In TypeScript,
/// `textTrack.samples.map(sample => readChapter(sample))`.
pub(super) fn text_track<R: Read + Seek>(
    source: &mut R,
    information: Body<'_>,
    rate: u32,
    media: Range<u64>,
    chapters: &mut Vec<ChapterFacts>,
) -> io::Result<()> {
    let Some(dinf) = information.child(source, b"dinf")? else {
        return Ok(());
    };
    let Some(dref) = dinf.child(source, b"dref")? else {
        return Ok(());
    };
    let reference = dref.data(source, MAX_TAG_TEXT_BYTES)?;
    if word(&reference, 0)? != 0
        || word(&reference, 4)? != 1
        || child(&reference[8..], b"url ")? != Some(&1_u32.to_be_bytes()[..])
    {
        return Ok(());
    }
    let Some(table) = information.child(source, b"stbl")? else {
        return Ok(());
    };
    let index = table.data(source, MAX_TAG_TEXT_BYTES)?;
    let Some(description) = child(&index, b"stsd")? else {
        return Ok(());
    };
    if !matches!(description.get(12..16), Some(b"text" | b"tx3g")) || rate == 0 {
        return Ok(());
    }
    let limit = MAX_TAG_RECORDS.saturating_sub(chapters.len());
    for sample in text_samples(&index, media, limit, MAX_TAG_TEXT_BYTES)? {
        let data = Body::File(sample.data).data(source, MAX_TAG_TEXT_BYTES)?;
        let length = u16::from_be_bytes(field(&data, 0)?) as usize;
        let value = data[2..]
            .get(..length)
            .ok_or_else(|| return invalid("truncated MP4 text sample"))?;
        chapters.push(ChapterFacts {
            start_secs: sample.tick as f64 / f64::from(rate),
            title: title(value),
        });
    }
    return Ok(());
}
