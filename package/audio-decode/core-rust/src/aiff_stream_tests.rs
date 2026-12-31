// SPDX-License-Identifier: LGPL-3.0-or-later
//! Exercise SSND boundaries,
//! held-file delivery and failed positioning.

use super::{
    Access,
    Opened,
    common,
    form,
    open,
    reject,
    sound,
};
use std::{
    io::{
        self,
        Cursor,
        ErrorKind,
        Read,
        Seek,
        SeekFrom,
    },
    sync::{
        Arc,
        atomic::{
            AtomicUsize,
            Ordering,
        },
    },
};

#[test]
fn alignment_and_chunk_order_do_not_change_the_valid_frames() {
    let format = common(1, 3, 8);
    let mut data = 2_u32.to_be_bytes().to_vec();
    data.extend_from_slice(&8_u32.to_be_bytes());
    // Two leading alignment bytes, three valid samples, three trailing alignment bytes.
    data.extend_from_slice(&[1, 2, 0x80, 0, 0x40, 3, 4, 5]);
    let sound_first = form(b"AIFF", &[(b"SSND", &data), (b"COMM", &format)]);
    reject(&sound_first, Access::Held);
    let typical = form(
        b"AIFF",
        &[(b"NAME", b"odd"), (b"COMM", &format), (b"SSND", &data)],
    );
    let prefix = b"container";
    for file in [typical, sound_first] {
        let mut cursor = Cursor::new([prefix.as_slice(), &file].concat());
        cursor.set_position(prefix.len() as u64);
        let mut track = open(cursor, Access::Complete);
        let frame = 1.0 / f64::from(track.rate());
        track
            .seek_seconds(frame * 1.6)
            .expect("round to the last frame");
        assert_eq!(track.next_chunk().expect("last frame"), [0.5]);
        assert!(track.next_chunk().expect("end").is_empty());
        track.seek_seconds(frame * 10.0).expect("clamped seek");
        assert!(track.next_chunk().expect("after end").is_empty());
        track.seek_seconds(-frame).expect("rewind");
        assert_eq!(
            track.next_chunk().expect("aligned samples"),
            [-1.0, 0.0, 0.5]
        );
        assert_eq!(
            track
                .seek_seconds(f64::NAN)
                .expect_err("invalid seek")
                .kind(),
            ErrorKind::InvalidInput
        );
    }
}

/// What:
///     The held input can stop on a byte boundary inside a frame.
/// Why:
///     Both read_exact and seek may move the underlying position before failing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (cursor >= visible) throw wouldBlock();
/// ```
struct Held {
    bytes: Cursor<Vec<u8>>,
    visible: Arc<AtomicUsize>,
}

impl Read for Held {
    fn read(
        &mut self,
        target: &mut [u8],
    ) -> io::Result<usize> {
        let remaining = self
            .visible
            .load(Ordering::Relaxed)
            .saturating_sub(self.bytes.position() as usize);
        if remaining == 0 {
            return Err(ErrorKind::WouldBlock.into());
        }
        // Split multibyte fields and frames across device requests.
        let count = target.len().min(remaining).min(3);
        return self.bytes.read(&mut target[..count]);
    }
}

impl Seek for Held {
    fn seek(
        &mut self,
        target: SeekFrom,
    ) -> io::Result<u64> {
        let at = self.bytes.seek(target)?;
        if at > self.visible.load(Ordering::Relaxed) as u64 {
            return Err(ErrorKind::WouldBlock.into());
        }
        return Ok(at);
    }
}

#[test]
fn held_input_recovers_after_short_reads_and_failed_seeks() {
    let values: Vec<i16> = (0..4800).collect();
    let pcm: Vec<u8> = values
        .iter()
        .flat_map(|value| return value.to_be_bytes())
        .collect();
    let file = form(
        b"AIFF",
        &[
            (b"COMM", &common(1, values.len() as u32, 16)),
            (b"SSND", &sound(&pcm)),
        ],
    );
    let end = file.len();
    let audio = end - pcm.len();
    let visible = Arc::new(AtomicUsize::new(audio + pcm.len() / 3 + 1));
    let source = Held {
        bytes: Cursor::new(file),
        visible: visible.clone(),
    };
    let mut track = open(source, Access::Held);
    assert_eq!(track.duration_secs(), 0.1);
    let error = track
        .seek_seconds(track.duration_secs())
        .expect_err("held tail");
    assert_eq!(error.kind(), ErrorKind::WouldBlock);
    let mut output = track.next_chunk().expect("retained prime");
    assert!(!output.is_empty());
    let interrupted = track.next_chunk().expect_err("partial second packet");
    assert_eq!(interrupted.kind(), ErrorKind::WouldBlock);
    visible.store(end, Ordering::Relaxed);
    loop {
        let chunk = track.next_chunk().expect("continued packet");
        if chunk.is_empty() {
            break;
        }
        output.extend(chunk);
    }
    let expected: Vec<f32> = values
        .iter()
        .map(|&sample| return f32::from(sample) / -f32::from(i16::MIN))
        .collect();
    assert_eq!(output, expected);
}

#[test]
fn an_interrupted_probe_is_a_device_error() {
    let bytes = form(
        b"AIFF",
        &[(b"COMM", &common(1, 1, 8)), (b"SSND", &sound(&[1]))],
    );
    for limit in [b"FORM".len(), bytes.len() - 2] {
        let source = Held {
            bytes: Cursor::new(bytes.clone()),
            visible: Arc::new(AtomicUsize::new(limit)),
        };
        let Err(error) = Opened::open(source, Access::Held) else {
            panic!("device error disappeared");
        };
        assert_eq!(error.kind(), ErrorKind::WouldBlock);
    }
}
