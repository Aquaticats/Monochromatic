//! Compare independent MP4 timing with every packet from the player's pinned fork.
//! Verify the independent reader's compressed bytes before and after seeking.

use monochromatic_audio_decode::mp4::{
    Codec,
    Reader,
};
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

fn check(
    name: &str,
    bytes: &[u8],
    output_rate: u32,
    expected_frames: u64,
) -> u64 {
    let mut source = Reader::try_open(Cursor::new(bytes), bytes.len())
        .unwrap_or_else(|(_, error)| panic!("{name}: {error}"));
    assert_eq!(
        source.clock().frames(),
        expected_frames,
        "{name}: FFmpeg length"
    );
    assert_eq!(source.description().rate, output_rate, "{name}: rate");
    assert!(!source.has_video());
    let media = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    let mut old = symphonia::default::get_probe()
        .probe(&Hint::new(), media, Default::default(), Default::default())
        .expect("reference MP4 reader");
    let audio = old
        .first_track_known_codec(TrackType::Audio)
        .expect("sound");
    let id = audio.id;
    let old_data = audio
        .codec_params
        .as_ref()
        .and_then(|p| return p.audio())
        .and_then(|info| return info.extra_data.as_deref())
        .expect("configuration");
    let config = source.description();
    let expected_data = if config.codec == Codec::Opus {
        old_data.strip_prefix(b"OpusHead").expect("MP4 Opus prefix")
    } else {
        old_data
    };
    assert_eq!(&*config.config, expected_data, "{name}: decoder setup");
    let mut seen = Vec::new();
    let mut number = 0;
    let mut heard = 0;
    while let Some(packet) = old.next_packet().expect("valid reference") {
        if packet.track_id != id {
            continue;
        }
        let current = source
            .next_packet()
            .expect("read")
            .expect("matching packet");
        assert_eq!(current.number, number);
        assert_eq!(current.bytes, &*packet.data, "{name} bytes at {number}");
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
        let timing = source
            .clock()
            .packet(number, decoded)
            .expect("packet clock");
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
                source.clock().packet_at(position),
                Some(number),
                "{name}: seek at {position}"
            );
        }
        if end > heard {
            seen.push((end - 1, packet.data));
        }
        heard = end;
        number += 1;
    }
    assert!(source.next_packet().expect("EOF").is_none());
    for (frame, old_bytes) in seen.iter().rev() {
        source.seek_to_frame(*frame);
        let after = source.next_packet().expect("seek").expect("packet");
        assert_eq!(
            after.bytes,
            old_bytes.as_ref(),
            "{name}: bytes after seek to {frame}"
        );
    }
    source.seek_to_frame(heard);
    assert!(source.next_packet().expect("seek to end").is_none());
    source.seek_to_frame(0);
    assert_eq!(
        source
            .next_packet()
            .expect("restart")
            .expect("priming")
            .number,
        0
    );
    let clock = source.clock();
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
