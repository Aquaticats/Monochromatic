//! The player keeps the sound of complete,
//! consecutive Ogg Opus pages when their clocks drift.
//! The strict packet API still rejects these files.

/// Use verified pages with a separate sequence number and checksum for each change.
use super::{
    CRC_BYTE,
    Cursor,
    DURATION,
    END,
    FIRST_AUDIO,
    OpusReader,
    RATE,
    SILENCE,
    headers,
    one,
};
/// The seek test needs a stream larger than the search window.
use crate::ogg::page::MAX_PAGE;
/// Test the same entry point as the two applications.
use crate::playback::{
    Access,
    Opened,
    Track,
};

/// Each page has a single packet.
/// Keep a nonzero initial position to exercise cropping.
fn recording(shifts: &[i64]) -> Vec<u8> {
    let mut data = headers(0);
    let crop = i64::from(DURATION / 3);
    for (index, shift) in shifts.iter().enumerate() {
        let end = index + 1;
        let flags = if end == shifts.len() { END } else { 0 };
        let stamp = crop + end as i64 * i64::from(DURATION) + shift;
        data.extend(one(flags, stamp, FIRST_AUDIO + index as u32, SILENCE));
    }
    return data;
}

/// Pull complete interleaved frames until EOF and require the duration to settle.
fn drain(player: &mut Track<Cursor<&[u8]>>) -> usize {
    let mut frames = 0;
    let width = usize::from(player.channels());
    loop {
        let chunk = player.next_chunk().expect("intact Opus data");
        if chunk.is_empty() {
            return frames;
        }
        assert!(chunk.len().is_multiple_of(width));
        frames += chunk.len() / width;
    }
}

#[test]
fn playback_uses_packet_lengths_and_only_the_final_page_can_trim_samples() {
    let packet = i64::from(DURATION);
    // One frame of rounding either way and a forward jump larger than one packet.
    let gap = packet + packet / 3;
    let padding = packet / 4;
    for (offsets, trimmed) in [
        ([0, 0, 0, 1], 0),
        ([0, 1, 1, 1], 0),
        ([0, 1, 0, 0], 0),
        ([0, 1, 1, 0], 1),
        ([0, gap, gap, gap - padding], padding),
    ] {
        let file = recording(&offsets);
        let mut strict = OpusReader::open(file.as_slice()).expect("headers");
        while let Ok(next) = strict.next_packet() {
            assert!(next.is_some(), "strict parsing accepted a mismatched clock");
        }
        let count = offsets.len() * DURATION as usize - trimmed as usize;
        for access in [Access::Complete, Access::Held] {
            let Opened::Ready(mut player) =
                Opened::open(Cursor::new(file.as_slice()), access).expect("open")
            else {
                panic!("valid Opus setup");
            };
            assert_eq!(drain(&mut player), count);
            assert_eq!(player.duration_secs(), count as f64 / f64::from(RATE));
            player.seek_seconds(0.0).expect("restart");
            assert_eq!(drain(&mut player), count);
        }
    }
}

#[test]
fn seeking_after_drift_returns_exactly_the_remaining_frames() {
    let page_bytes = one(0, 0, FIRST_AUDIO, SILENCE).len();
    let search_window = MAX_PAGE * 2;
    let count = (search_window * 2).div_ceil(page_bytes);
    for error in [1, -1, i64::from(DURATION + DURATION / 3)] {
        let mut shifts = vec![error; count];
        shifts[0] = 0;
        let file = recording(&shifts);
        let frames = count * DURATION as usize;
        let target = frames - RATE as usize;
        let Opened::Ready(mut player) =
            Opened::open(Cursor::new(file.as_slice()), Access::Complete).expect("open")
        else {
            panic!("valid Opus setup");
        };
        player
            .seek_seconds(target as f64 / f64::from(RATE))
            .expect("seek before the final second");
        assert_eq!(drain(&mut player), frames - target);
        assert_eq!(player.duration_secs(), frames as f64 / f64::from(RATE));
    }
}

#[test]
fn playback_still_rejects_backward_positions_and_bad_checksums() {
    let mut broken = recording(&[0, 0, 1]);
    let end = broken.len() - one(END, 0, FIRST_AUDIO, SILENCE).len();
    broken[end + CRC_BYTE] ^= 1;
    for file in [broken, recording(&[0, 0, -i64::from(DURATION) - 1])] {
        let Opened::Ready(mut player) =
            Opened::open(Cursor::new(file), Access::Held).expect("open")
        else {
            panic!("valid first page");
        };
        for _ in 0..2 {
            assert!(!player.next_chunk().expect("good page").is_empty());
        }
        assert!(player.next_chunk().is_err());
    }
}
