//! Package existing ALAC packets as deterministic fragmented MP4 without an
//! encoder.
//! Both reader tests and the speed comparison use this same media.
//! The layout follows FFmpeg n9.1's empty_moov + default_base_moof output.
//! Retain the known media duration so the previous player can also seek.

const WORD: usize = size_of::<u32>();
const HEAD: usize = WORD * 2;

fn word(
    bytes: &[u8],
    offset: usize,
) -> u32 {
    return u32::from_be_bytes(*bytes[offset..].first_chunk().expect("fixture word"));
}

fn atom(
    tag: &[u8; 4],
    body: &[u8],
) -> Vec<u8> {
    let size = (HEAD + body.len()) as u32;
    return [&size.to_be_bytes()[..], tag, body].concat();
}

fn fields(
    tag: &[u8; 4],
    values: &[u32],
) -> Vec<u8> {
    let bytes = values
        .iter()
        .flat_map(|number| return number.to_be_bytes())
        .collect::<Vec<_>>();
    return atom(tag, &bytes);
}

/// The input has one audio track,
/// one mdat and one stsd entry.
fn find<'a>(
    bytes: &'a [u8],
    tag: &[u8; 4],
) -> &'a [u8] {
    let at = bytes
        .windows(tag.len())
        .position(|name| return name == tag)
        .expect("fixture atom")
        - WORD;
    return &bytes[at..at + word(bytes, at) as usize];
}

/// Replace the progressive index by empty stbl entries and movie defaults.
/// All sample descriptions and packet bytes come from the original fixture.
fn init(
    input: &[u8],
    track: u32,
    delta: u32,
) -> Vec<u8> {
    let part = |id: &[u8; 4]| return find(input, id);
    let table = atom(
        b"stbl",
        &[
            part(b"stsd"),
            &fields(b"stts", &[0, 0]),
            &fields(b"stsc", &[0, 0]),
            &fields(b"stsz", &[0, 0, 0]),
            &fields(b"stco", &[0, 0]),
        ]
        .concat(),
    );
    let information = atom(b"minf", &[part(b"smhd"), part(b"dinf"), &table].concat());
    let media = atom(
        b"mdia",
        &[part(b"mdhd"), part(b"hdlr"), &information].concat(),
    );
    let audio = atom(b"trak", &[part(b"tkhd"), &media].concat());
    let defaults = fields(b"trex", &[0, track, 1, delta, 0, 0]);
    let movie = atom(
        b"moov",
        &[part(b"mvhd"), &audio, &atom(b"mvex", &defaults)].concat(),
    );
    return [part(b"ftyp"), &movie].concat();
}

/// A full run names only sizes.
/// A short final packet overrides its duration.
/// All data offsets are relative to the beginning of moof.
fn segment(
    sequence: u32,
    track: u32,
    tick: u32,
    rows: &[(u32, u32)],
    delta: u32,
) -> Vec<u8> {
    const DEFAULT_BASE_IS_MOOF: u32 = 0x020000;
    const OFFSET_AND_SIZE: u32 = 0x0201;
    const DURATIONS: u32 = 0x0100;
    const TIME_VERSION_ONE: u32 = 1 << 24;
    let head = fields(b"tfhd", &[DEFAULT_BASE_IS_MOOF, track]);
    let time = fields(b"tfdt", &[TIME_VERSION_ONE, 0, tick]);
    let variable = rows.iter().any(|&(duration, _)| return duration != delta);
    let flags = if variable {
        OFFSET_AND_SIZE | DURATIONS
    } else {
        OFFSET_AND_SIZE
    };
    let mut values = vec![flags, rows.len() as u32, 0];
    for &(duration, size) in rows {
        if variable {
            values.push(duration);
        }
        values.push(size);
    }
    let movie = fields(b"mfhd", &[0, sequence]);
    let bytes = HEAD + movie.len() + HEAD + head.len() + time.len() + HEAD + WORD * values.len();
    values[2] = (bytes + HEAD) as u32;
    let audio = atom(b"traf", &[head, time, fields(b"trun", &values)].concat());
    return atom(b"moof", &[movie, audio].concat());
}

pub(super) fn fragmented(input: &[u8]) -> Vec<u8> {
    let track = word(find(input, b"tkhd"), HEAD + 3 * WORD);
    let times = find(input, b"stts");
    let sizes = find(input, b"stsz");
    let delta = word(times, HEAD + 3 * WORD);
    let mut rows = Vec::new();
    for row in times[HEAD + 2 * WORD..].as_chunks::<{ 2 * WORD }>().0 {
        for _ in 0..word(row, 0) {
            let position = HEAD + (3 + rows.len()) * WORD;
            rows.push((word(row, WORD), word(sizes, position)));
        }
    }
    let mut file = init(input, track, delta);
    let mut media = &find(input, b"mdat")[HEAD..];
    let mut tick = 0;
    // Pair packets to exercise both single- and multi-packet final fragments.
    for (index, group) in rows.chunks(2).enumerate() {
        file.extend(segment(index as u32 + 1, track, tick, group, delta));
        let length = group
            .iter()
            .map(|&(_, size)| return size as usize)
            .sum::<usize>();
        file.extend(atom(b"mdat", &media[..length]));
        media = &media[length..];
        for (duration, _) in group {
            tick += duration;
        }
    }
    assert!(media.is_empty());
    return file;
}
