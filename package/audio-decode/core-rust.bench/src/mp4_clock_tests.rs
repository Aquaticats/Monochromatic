//! Compare independent MP4 timing with every packet from the player's pinned fork.
//! Fixture extraction is limited to the ordinary 32-bit boxes in these files.
//! The player itself never uses this test-only extractor.

use monochromatic_audio_decode::mp4_clock::Tables;
use std::{
    io::Cursor,
    time::Instant,
};
use symphonia::core::{
    formats::{
        TrackType,
        probe::Hint,
    },
    io::MediaSourceStream,
};

/// What:
/// Follow a fixed path in a known fixture,
/// including only complete boxes.
/// Why:
/// Searching for a byte sequence can match an atom name inside compressed sound.
/// In TypeScript,
/// `return path.reduce((parent, key) => child(parent, key), bytes)`.
fn payload<'a>(
    mut bytes: &'a [u8],
    path: &[&[u8; 4]],
) -> &'a [u8] {
    for &kind in path {
        loop {
            let (header, _) = bytes.split_at(size_of::<[u32; 2]>());
            let length = u32::from_be_bytes(header[..4].try_into().expect("box length")) as usize;
            assert!(length >= header.len(), "fixture uses an extended box");
            let (atom, next) = bytes.split_at(length);
            if &header[4..] == kind {
                bytes = &atom[header.len()..];
                break;
            }
            bytes = next;
        }
    }
    return bytes;
}

/// The time scale follows the FullBox word and the creation and modification times.
fn rate(header: &[u8]) -> u32 {
    assert_eq!(header[0], 0, "fixture header version");
    let mut words = header.as_chunks::<4>().0.iter();
    return u32::from_be_bytes(*words.nth(3).expect("time scale"));
}

/// The dOps field stores pre-skip in big endian after version and channel count.
fn skip(stbl: &[u8]) -> u32 {
    let description = payload(stbl, &[b"stsd"]);
    let entries = &description[size_of::<[u32; 2]>()..];
    if &entries[4..8] != b"Opus" {
        return 0;
    }
    let opus = payload(entries, &[b"Opus"]);
    // ISO AudioSampleEntry has 28 bytes before child boxes.
    let config = payload(&opus[28..], &[b"dOps"]);
    return u32::from(u16::from_be_bytes([config[2], config[3]]));
}

fn check(
    name: &str,
    bytes: &[u8],
    output_rate: u32,
    expected_frames: u64,
) -> u64 {
    let movie = payload(bytes, &[b"moov"]);
    let track = payload(movie, &[b"trak"]);
    let stbl = payload(track, &[b"mdia", b"minf", b"stbl"]);
    let tables = Tables {
        movie_rate: rate(payload(movie, &[b"mvhd"])),
        media_rate: rate(payload(track, &[b"mdia", b"mdhd"])),
        output_rate,
        time_to_sample: payload(stbl, &[b"stts"]),
        edit_list: Some(payload(track, &[b"edts", b"elst"])),
        itunes_gapless: None,
        pre_skip: skip(stbl),
    };
    let clock = tables.clock().expect("progressive track");
    assert_eq!(clock.frames(), expected_frames, "{name}: FFmpeg length");
    assert_eq!(
        tables.media_rate, output_rate,
        "{name}: one media tick per frame"
    );
    let media = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    let mut old = symphonia::default::get_probe()
        .probe(&Hint::new(), media, Default::default(), Default::default())
        .expect("reference MP4 reader");
    let audio = old
        .first_track_known_codec(TrackType::Audio)
        .expect("sound");
    let id = audio.id;
    let mut number = 0;
    let mut heard = 0;
    while let Some(packet) = old.next_packet().expect("valid reference") {
        if packet.track_id != id {
            continue;
        }
        // AAC-LC decodes a whole block even when stts shortens the final
        // packet. ALAC stores a genuinely short final packet on these files.
        // The Opus fixtures use 2.5 ms and 20 ms frames, respectively.
        let decoded = match name {
            "ticks.he-aac-v2.m4a" | "tone.he-aac.m4a" => 2048,
            "tone-opus.mp4" => output_rate / 50,
            "tone-short-2.5.mp4" => output_rate / 400,
            "seek.alac.m4a" | "tone.alac.m4a" => {
                const BLOCK: u64 = 4096;
                (expected_frames - u64::from(number) * BLOCK).min(BLOCK) as u32
            }
            _ => 1024,
        };
        assert_eq!(
            packet.block_dur().get(),
            u64::from(decoded),
            "{name}: decoded packet {number}"
        );
        let timing = clock.packet(number, decoded).expect("packet clock");
        assert_eq!(
            timing.timestamp,
            i128::from(packet.pts.get()),
            "{name} PTS at {number}"
        );
        assert_eq!(
            u64::from(timing.trim_start),
            packet.trim_start.get(),
            "{name} front at {number}"
        );
        assert_eq!(
            u64::from(timing.trim_end),
            packet.trim_end.get(),
            "{name} back at {number}"
        );
        assert_eq!(
            u64::from(timing.frames),
            packet.dur.get(),
            "{name} kept at {number}"
        );
        // Each audible frame must seek to the packet that produced it.
        let end = heard + packet.dur.get();
        for position in heard..end {
            assert_eq!(
                clock.packet_at(position),
                Some(number),
                "{name}: seek at {position}"
            );
        }
        heard = end;
        number += 1;
    }
    assert_eq!(clock.packet_count(), number);
    assert_eq!(clock.packet_at(heard), None);
    assert_eq!(heard, expected_frames);
    let start = Instant::now();
    for target in (0..heard).rev() {
        std::hint::black_box(clock.packet_at(std::hint::black_box(target)));
    }
    eprintln!(
        "{name}: {number} packets, {heard} audible frames, reverse lookups in {:?}",
        start.elapsed()
    );
    return heard;
}

/// Counts are independently measured using FFmpeg's full f32le output bytes divided by
/// the channel count and size of f32.
/// Both 1.2 s files are mono,
/// the rest stereo.
#[test]
fn mp4_edit_lists_and_clocks_match_every_packet_and_every_audible_seek() {
    macro_rules! compare {
        ($file:literal, $rate:expr, $frames:expr) => {
            check(
                $file,
                include_bytes!(concat!("../../../music-player/desktop-app/fixture/", $file)),
                $rate,
                $frames,
            )
        };
    }
    let tone = 14_400;
    let seek = 26_460;
    compare!("seek.aac.m4a", 22_050, seek);
    compare!("seek.alac.m4a", 22_050, seek);
    compare!("tone.aac.m4a", 48_000, tone);
    compare!("tone-cover.m4a", 48_000, tone);
    compare!("tone.alac.m4a", 48_000, tone);
    compare!("tone-opus.mp4", 48_000, tone);
    compare!("tone-short-2.5.mp4", 48_000, tone);
    compare!("ticks.he-aac-v2.m4a", 48_000, 106_496);
    compare!("tone.he-aac.m4a", 44_100, 88_064);
}
