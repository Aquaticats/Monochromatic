//! Clock conversion and edit checks independent of an audio decoder or a file probe.

use super::{
    Packet,
    Tables,
};
use std::io::ErrorKind;

fn stts(rows: &[(u32, u32)]) -> Vec<u8> {
    let mut bytes = 0_u32.to_be_bytes().to_vec();
    bytes.extend((rows.len() as u32).to_be_bytes());
    for (count, step) in rows {
        bytes.extend(count.to_be_bytes());
        bytes.extend(step.to_be_bytes());
    }
    return bytes;
}

fn edits(
    wide: bool,
    rows: &[(u64, i64)],
) -> Vec<u8> {
    let mut bytes = vec![u8::from(wide), 0, 0, 0];
    bytes.extend((rows.len() as u32).to_be_bytes());
    for &(length, start) in rows {
        if wide {
            bytes.extend(length.to_be_bytes());
            bytes.extend(start.to_be_bytes());
        } else {
            bytes.extend((length as u32).to_be_bytes());
            bytes.extend((start as i32).to_be_bytes());
        }
        bytes.extend(1_i16.to_be_bytes());
        bytes.extend(0_i16.to_be_bytes());
    }
    return bytes;
}

fn input(bytes: &[u8]) -> Tables<'_> {
    return Tables {
        movie_rate: 1_000,
        media_rate: 1_000,
        output_rate: 1_000,
        time_to_sample: bytes,
        edit_list: None,
        itunes_gapless: None,
        pre_skip: 0,
    };
}

#[test]
fn leading_empty_edit_does_not_consume_sound_and_partial_packets_intersect_once() {
    // A short final 50-tick packet still decodes 1000 frames.
    let bytes = stts(&[(3, 1000), (1, 50)]);
    for wide in [false, true] {
        let edit = edits(wide, &[(400, -1), (2025, 1000)]);
        let clock = Tables {
            edit_list: Some(&edit),
            pre_skip: 1000,
            ..input(&bytes)
        }
        .clock()
        .expect("edit");
        assert_eq!(clock.packet_count(), 4);
        assert_eq!(clock.frames(), 2025);
        assert_eq!(
            clock.packet(0, 1000).expect("priming"),
            Packet {
                timestamp: -1000,
                trim_start: 1000,
                frames: 0,
                trim_end: 0,
            }
        );
        assert_eq!(
            clock.packet(3, 1000).expect("fixed tail"),
            Packet {
                timestamp: 2000,
                trim_start: 0,
                frames: 25,
                trim_end: 975,
            }
        );
        assert_eq!(clock.packet(3, 50).expect("variable tail").trim_end, 25);
        assert_eq!(clock.packet_at(0), Some(1));
        assert_eq!(clock.packet_at(1999), Some(2));
        assert_eq!(clock.packet_at(2000), Some(3));
        assert_eq!(clock.packet_at(2025), None);
        assert!(clock.packet(4, 1000).is_err());
        assert!(clock.packet(0, 999).is_err());
        assert!(clock.packet(0, 1001).is_err());
    }
}

#[test]
fn absolute_boundaries_do_not_drift_when_audio_and_media_rates_differ() {
    let bytes = stts(&[(1000, 1)]);
    let clock = Tables {
        output_rate: 44_100,
        ..input(&bytes)
    }
    .clock()
    .expect("fractional spacing");
    let mut time = 0;
    for packet in 0..clock.packet_count() {
        let length = if packet % 10 == 9 { 45 } else { 44 };
        let timing = clock.packet(packet, length).expect("boundary");
        assert_eq!(timing.timestamp, i128::from(time));
        assert_eq!(clock.packet_at(time), Some(packet));
        time += u64::from(length);
        assert_eq!(clock.packet_at(time - 1), Some(packet));
    }
    assert_eq!(time, 44_100);
    assert_eq!(time, clock.frames());
    assert_eq!(clock.packet_at(u64::MAX), None);
}

#[test]
fn tag_must_agree_with_total_and_with_both_edit_boundaries() {
    let bytes = stts(&[(10, 100)]);
    let base = Tables {
        movie_rate: 100,
        itunes_gapless: Some("0 64 64 320"),
        ..input(&bytes)
    };
    // 0x64 + 0x320 + 0x64 equals 1000. One movie tick covers ten frames.
    for (start, length, expected) in [(90, 81, 800), (89, 81, 810), (100, 82, 820), (100, 0, 900)] {
        let edit = edits(false, &[(length, start)]);
        assert_eq!(
            Tables {
                edit_list: Some(&edit),
                ..base
            }
            .clock()
            .expect("edited")
            .frames(),
            expected
        );
    }
    assert_eq!(base.clock().expect("gapless").frames(), 800);
    for tag in [
        "missing",
        "0 0 0",
        "0 64 64 321",
        "0 ffffffffffffffff 0 1",
        "0 0 3e8 0",
    ] {
        assert_eq!(
            Tables {
                itunes_gapless: Some(tag),
                ..base
            }
            .clock()
            .expect("ignore stale comment")
            .frames(),
            1000
        );
    }
    let rounded = edits(false, &[(99, 5)]);
    let exact = Tables {
        edit_list: Some(&rounded),
        itunes_gapless: None,
        ..base
    }
    .clock()
    .expect("coarse end");
    assert_eq!(exact.frames(), 995);
}

#[test]
fn long_tracks_keep_wide_timestamps_without_expanding_the_run() {
    let bytes = stts(&[(u32::MAX, u32::MAX)]);
    let offset = i64::from(u32::MAX) + 1;
    let edit = edits(true, &[(0, offset)]);
    let clock = Tables {
        edit_list: Some(&edit),
        ..input(&bytes)
    }
    .clock()
    .expect("64-bit start");
    assert_eq!(clock.packet_count(), u32::MAX);
    assert_eq!(clock.frames(), u64::from(u32::MAX).pow(2) - offset as u64);
    assert_eq!(clock.packet_at(0), Some(1));
    assert_eq!(clock.packet_at(clock.frames() - 1), Some(u32::MAX - 1));
    assert!(
        Tables {
            output_rate: u32::MAX,
            media_rate: 1,
            ..input(&bytes)
        }
        .clock()
        .is_err()
    );
}

#[test]
fn malformed_tables_and_unsupported_presentations_cannot_create_a_clock() {
    let bytes = stts(&[(3, 1000)]);
    let base = input(&bytes);
    for broken in [
        Tables {
            movie_rate: 0,
            ..base
        },
        Tables {
            media_rate: 0,
            ..base
        },
        Tables {
            output_rate: 0,
            ..base
        },
        Tables {
            pre_skip: 3000,
            ..base
        },
    ] {
        assert!(broken.clock().is_err());
    }
    for bad in [
        stts(&[]),
        stts(&[(1, 0)]),
        stts(&[(0, 1)]),
        stts(&[(u32::MAX, 1), (1, 1)]),
    ] {
        assert!(input(&bad).clock().is_err());
    }
    for prefix in 0..bytes.len() {
        assert!(input(&bytes[..prefix]).clock().is_err());
    }
    let mut rate = edits(false, &[(100, 0)]);
    *rate.last_mut().expect("rate fraction") = 1;
    let mut version = rate.clone();
    version[0] = 2;
    let mut flags = rate.clone();
    flags[1] = 1;
    for bad in [
        version,
        flags,
        rate,
        edits(false, &[(1, -1)]),
        edits(false, &[(1, -2)]),
        edits(false, &[(1, 0), (1, -1)]),
        edits(false, &[(1, 0), (1, 2)]),
    ] {
        let Err(error) = (Tables {
            edit_list: Some(&bad),
            ..base
        })
        .clock() else {
            panic!("unsupported edit accepted");
        };
        assert_eq!(error.kind(), ErrorKind::Unsupported);
    }
    for bad in [
        edits(false, &[(0, 3000)]),
        edits(false, &[(3001, 0)]),
        edits(true, &[(u64::MAX, 1)]),
    ] {
        let Err(error) = (Tables {
            edit_list: Some(&bad),
            ..base
        })
        .clock() else {
            panic!("invalid edit accepted");
        };
        assert_eq!(error.kind(), ErrorKind::InvalidData);
    }
}
