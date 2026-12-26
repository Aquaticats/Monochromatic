//! A seek into a part of the file that cannot be read,
//! through the held file the app plays from,
//! with a drive that fails from one place on.

/// Import the stand-in for the sound output.
/// What:
///     `FakeSpeaker` keeps what the worker hands to the output.
/// Why:
///     A load opens an output,
/// and the test has no device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FakeSpeaker } from "./engine_worker_test_output";
/// ```
use super::test_output::FakeSpeaker;
/// Import the worker whose seek is tried.
/// What:
///     `super` is the module this test module sits in,
///     and `*` is every name it can see.
/// Why:
///     The test drives the worker's own load,
/// seek and decode steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as worker from "./engine_worker";
/// ```
use super::*;
/// Import the trait of a thing that is read like a drive.
/// What:
///     `Drive` is what the read-ahead library reads from,
///     and `Stamp` the size and time it tells.
/// Why:
///     The test gives the library a drive that fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Drive, Stamp } from "file-read-ahead";
/// ```
use monochromatic_file_read_ahead::{
    Drive,
    FEWEST_PIECES,
    PIECE_BYTES,
    Stamp,
};
/// Import numbers several threads change without a lock.
/// What:
///     `AtomicU64` is a 64-bit number,
///     `AtomicUsize` one of the machine's word size;
///     both can be changed through a shared pointer.
/// Why:
///     The test tells the drive on the reading thread when to fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a field of a shared object
/// ```
use std::sync::atomic::{
    AtomicU64,
    AtomicUsize,
};
/// Import a span of time and a moment.
/// What:
///     `Duration` is a length of time and `Instant` a moment.
/// Why:
///     The seek is timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now()
/// ```
use std::time::Duration;

/// Samples in one frame of the test track.
const FRAME_SAMPLES: usize = 4096;
/// Frames of one second of sound:
/// FLAC has its own short code for this rate.
const RATE: u32 = 8000;
/// Long enough for some twenty pieces of the read-ahead,
/// so that a seek has places to look at.
const SECONDS: usize = 200;

/// What:
///     A check number of `bytes`,
///     as FLAC computes it:
///     `width` bits long,
///     with the divisor `polynomial`.
///     `u32` holds either width.
/// Why:
///     The demuxer drops a frame whose numbers are wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkNumber(bytes: Uint8Array, width: number, polynomial: number): number
/// ```
fn check_number(
    bytes: &[u8],
    width: u32,
    polynomial: u32,
) -> u32 {
    let top = 1_u32 << (width - 1);
    let mut value = 0_u32;
    // `for &byte in bytes` walks the borrowed bytes and copies each one out.
    for &byte in bytes {
        // `u32::from` widens the byte; `<<` shifts it to the top of the check number.
        value ^= u32::from(byte) << (width - 8);
        for _ in 0..8 {
            let carried = value & top != 0;
            value <<= 1;
            if carried {
                value ^= polynomial;
            }
        }
    }
    // The mask keeps the low `width` bits.
    return value & ((top << 1) - 1);
}

/// What:
///     A FLAC file of one channel with its samples stored as they are
///     (no compression),
///     and no table of places,
///     so a seek has to look around in the file.
///     `Vec<u8>` is a growable byte array.
/// Why:
///     The committed tracks fit in one piece of the read-ahead,
///     so no part of them alone can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flacTrack(): Uint8Array
/// ```
fn flac_track() -> Vec<u8> {
    let total = RATE as usize * SECONDS;
    let frames = total / FRAME_SAMPLES;
    let mut bytes: Vec<u8> = Vec::new();
    // `b"fLaC"` is the four ASCII bytes. `0x80` marks the last header block, of type 0 and length 34.
    bytes.extend_from_slice(b"fLaC");
    bytes.extend_from_slice(&[0x80, 0, 0, 34]);
    // Smallest and largest samples per frame, then frame sizes in bytes, which may be 0 for "unknown".
    // `to_be_bytes` gives the number's bytes, highest first.
    bytes.extend_from_slice(&(FRAME_SAMPLES as u16).to_be_bytes());
    bytes.extend_from_slice(&(FRAME_SAMPLES as u16).to_be_bytes());
    bytes.extend_from_slice(&[0; 6]);
    // 20 bits of rate, 3 of channels less one, 5 of bits per sample less one, 36 of samples.
    let facts = (u64::from(RATE) << 44) | (15_u64 << 36) | (frames * FRAME_SAMPLES) as u64;
    bytes.extend_from_slice(&facts.to_be_bytes());
    // A check number of the sound, 0 for "none".
    bytes.extend_from_slice(&[0; 16]);
    for number in 0..frames {
        let start = bytes.len();
        // The frame's mark, then "4096 samples at 8 kHz", then "one channel of 16 bits".
        bytes.extend_from_slice(&[0xFF, 0xF8, 0xC4, 0x08]);
        // The frame's number, written the way UTF-8 writes a character (`char` does it for numbers this small).
        let mut written = [0_u8; 4];
        let as_character = char::from_u32(number as u32).expect("a small number");
        bytes.extend_from_slice(as_character.encode_utf8(&mut written).as_bytes());
        // `&bytes[start..]` borrows the frame's part of the array.
        let header_check = check_number(&bytes[start..], 8, 0x07);
        bytes.push(header_check as u8);
        // "The samples follow as they are".
        bytes.push(0x02);
        for place in 0..FRAME_SAMPLES {
            // Small positive values, which cannot look like the frame's mark.
            let sample = ((place * 31) % 2000) as u16;
            bytes.extend_from_slice(&sample.to_be_bytes());
        }
        let frame_check = check_number(&bytes[start..], 16, 0x8005);
        bytes.extend_from_slice(&(frame_check as u16).to_be_bytes());
    }
    return bytes;
}

/// What:
///     A drive whose reads fail when the test says so.
///     `Arc<T>` is a shared pointer that several threads may hold (its sibling `Rc` stays on one).
/// Why:
///     The reading thread owns the drive,
///     and the test still has to change what it does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Failing = { bytes: Uint8Array; from: { value: number }; once: { value: number } };
/// ```
struct Failing {
    /// The file.
    bytes: Vec<u8>,
    /// The first byte from which every read fails.
    from: Arc<AtomicU64>,
    /// How many of the next reads fail,
    /// after which they work again.
    once: Arc<AtomicUsize>,
}

/// What:
///     `impl Drive for Failing` gives the type the two methods the library calls.
/// Why:
///     It stands in for a card or a provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Failing implements Drive {}
/// ```
impl Drive for Failing {
    /// The file's size,
    /// and a time that never changes.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        // `Ok(...)` is the "it worked" variant of the result.
        return Ok(Stamp {
            size: self.bytes.len() as u64,
            modified_nanos: 0,
        });
    }

    /// Bytes of the file,
    /// or the system's "input/output error".
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        // `try_update` changes the shared number only when the function gives a new one;
        // `checked_sub` gives none at zero, so this answers `is_ok` while failures are left to hand out.
        let once = self
            .once
            .try_update(Ordering::AcqRel, Ordering::Acquire, |left| {
                return left.checked_sub(1);
            })
            .is_ok();
        if once {
            // A read that fails takes a moment, so whoever needs the piece is already waiting for it.
            std::thread::sleep(Duration::from_millis(300));
        }
        if once || offset >= self.from.load(Ordering::Acquire) {
            // 5 is the system's number for an input/output error, which the phone logged.
            return Err(std::io::Error::from_raw_os_error(5));
        }
        let at = offset as usize;
        let count = into.len().min(self.bytes.len().saturating_sub(at));
        // `a[x..y]` is a view of part of an array, like `subarray`.
        into[..count].copy_from_slice(&self.bytes[at..at + count]);
        return Ok(count);
    }
}

/// What a test holds of a worker that has the test track loaded.
struct Playing {
    /// The worker.
    state: WorkerState<FakeSpeaker>,
    /// The flags the worker and the output share.
    control: Arc<Control>,
    /// The output the worker plays into.
    speaker: FakeSpeaker,
    /// See `Failing`.
    from: Arc<AtomicU64>,
    /// See `Failing`.
    once: Arc<AtomicUsize>,
}

/// Loads the test track from a drive that works,
/// held in so little memory that nothing but its start is in it,
/// and decodes until the ring is full.
fn playing() -> Playing {
    let bytes = flac_track();
    let length = bytes.len() as u64;
    let from = Arc::new(AtomicU64::new(u64::MAX));
    let once = Arc::new(AtomicUsize::new(0));
    // `.clone()` copies the pointer, so the drive and the test see one number.
    let drive = Failing {
        bytes,
        from: from.clone(),
        once: once.clone(),
    };
    // `(_held, source)` takes the pair apart; `Box::new` puts the drive behind an owning pointer.
    let (_held, source) =
        crate::read_ahead::hold_drive(Box::new(drive), Some(length), PIECE_BYTES * FEWEST_PIECES);
    let speaker = FakeSpeaker::default();
    let mut state = WorkerState::new(speaker.clone());
    let control = Arc::new(Control::new());
    control.playing.store(true, Ordering::Release);
    // `&mut state` lends the worker to be changed.
    handle_load(&mut state, &control, source, 1.0);
    assert_eq!(
        control.rate.load(Ordering::Acquire),
        RATE,
        "the test track opens"
    );
    while pump(&mut state, &control) {}
    return Playing {
        state,
        control,
        speaker,
        from,
        once,
    };
}

// The provider stops giving the second half of the file, and the person seeks into it.
#[test]
fn a_seek_into_a_part_that_cannot_be_read_ends() {
    let mut playing = playing();
    playing
        .from
        .store(flac_track().len() as u64 / 2, Ordering::Release);
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    let seek = std::thread::spawn(move || {
        handle_seek(
            &mut playing.state,
            &playing.control,
            (SECONDS * 4 / 5) as f64,
        );
        let _ = done_tx.send(());
        return playing;
    });
    done_rx
        .recv_timeout(crate::music_folder_cache_tests::A_HANG)
        .expect("the seek into the unreadable part ends");
    let _playing = seek.join().expect("the seek thread ends");
}

// A card's hiccup while the track plays: one read fails, the next try works. The track goes on.
#[test]
fn one_failed_read_while_the_track_plays_does_not_stop_it() {
    let mut playing = playing();
    playing.once.store(1, Ordering::Release);
    // Far enough past what the small memory holds that the decoder has to wait for the drive.
    let wanted = PIECE_BYTES as u64 * (FEWEST_PIECES as u64 + 3) / 2;
    let mut block_of_sound = 0_u64;
    while block_of_sound < wanted && playing.control.playing.load(Ordering::Acquire) {
        let _ = playing
            .speaker
            .pull(FRAME_SAMPLES)
            .expect("an output is open");
        block_of_sound += FRAME_SAMPLES as u64;
        while pump(&mut playing.state, &playing.control) {}
    }
    assert_eq!(playing.once.load(Ordering::Acquire), 0, "the read did fail");
    assert!(
        !playing.control.read_failed.load(Ordering::Acquire),
        "one failed read is told as a failure"
    );
    assert!(
        playing.control.playing.load(Ordering::Acquire),
        "one failed read stopped the track"
    );
}
