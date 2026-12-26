//! Tests of finding a held file from a second open of the same file,
//! and of the estimate and the measuring reading its bytes.

use super::{
    FileIdentity,
    joined_for_file,
    probe_inputs_from_reader,
    register,
};
use crate::engine::Engine;
use crate::engine_worker::test_output::{
    FakeSpeaker,
    wav_track,
};
use crate::read_ahead::ReadAhead;
use monochromatic_file_read_ahead::{
    Drive,
    PIECE_BYTES,
    Stamp,
};
use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::fs::FileExt;
use std::path::PathBuf;
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    atomic::{
        AtomicBool,
        AtomicUsize,
        Ordering,
    },
    mpsc,
};
use std::time::{
    Duration,
    Instant,
};
use truepeak_core::{
    Policy,
    ReadAt,
    TrackProvenance,
    default_policy,
    probe_inputs_from_bytes,
};

/// Time one imitated drive read takes.
const ONE_READ: Duration = Duration::from_millis(3);

/// How long a test waits for something that should happen.
const PATIENCE: Duration = Duration::from_secs(30);

/// A fixed sample value for the song on disk.
const ON_DISK: i16 = 8_000;

/// A different fixed sample value for the held stand-in.
const IN_HELD: i16 = -8_000;

/// A file's bytes written under a unique name in the build scratch folder,
/// with two opens of it.
fn two_opens(bytes: &[u8]) -> (PathBuf, File, File) {
    static MADE: AtomicUsize = AtomicUsize::new(0);
    let number = MADE.fetch_add(1, Ordering::Relaxed);
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-scratch");
    std::fs::create_dir_all(&folder).expect("the scratch folder is made");
    let path = folder.join(format!("held-file-{}-{number}.bin", std::process::id()));
    std::fs::write(&path, bytes).expect("the fixture is written");
    let first = File::open(&path).expect("the first open");
    let second = File::open(&path).expect("the second open");
    return (path, first, second);
}

/// The minimal FLAC bytes a fixture builds,
/// the same shape the shared inputs tests build.
fn crc8(bytes: &[u8]) -> u8 {
    let mut crc = 0_u8;
    for &byte in bytes {
        crc ^= byte;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 {
                (crc << 1) ^ 0x07
            } else {
                crc << 1
            };
        }
    }
    return crc;
}

/// A FLAC byte vector with one frame per payload length.
fn synthetic_flac(payload_sizes: &[usize]) -> Vec<u8> {
    let mut buf: Vec<u8> = Vec::new();
    buf.extend_from_slice(b"fLaC");
    buf.extend_from_slice(&[0x80, 0x00, 0x00, 0x22]);
    let mut streaminfo = [0_u8; 34];
    streaminfo[0] = 0x10;
    streaminfo[2] = 0x10;
    streaminfo[10] = 0x0a;
    streaminfo[11] = 0xc4;
    streaminfo[12] = 0x40;
    buf.extend_from_slice(&streaminfo);
    for (frame_number, payload) in payload_sizes.iter().enumerate() {
        let header = [0xff, 0xf8, 0xc0, 0x18, frame_number as u8];
        buf.extend_from_slice(&header);
        buf.push(crc8(&header));
        buf.extend(std::iter::repeat_n(0x00, *payload));
    }
    return buf;
}

/// A drive over a real file that counts bytes and serializes with the estimate through one imitated slow storage.
struct SharedSlow {
    /// One read at a time,
    /// as a slow card answers.
    turn: Mutex<()>,
    /// Bytes the drive gave together.
    bytes: AtomicUsize,
}

impl SharedSlow {
    fn new() -> Self {
        return Self {
            turn: Mutex::new(()),
            bytes: AtomicUsize::new(0),
        };
    }

    fn read_at(
        &self,
        file: &File,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        let _turn = self.turn.lock().expect("the slow drive's turn");
        std::thread::sleep(ONE_READ);
        let got = file.read_at(into, offset)?;
        self.bytes.fetch_add(got, Ordering::SeqCst);
        return Ok(got);
    }
}

/// A drive for the engine's read-ahead over the shared slow storage.
struct SlowDrive {
    /// The file whose bytes are read.
    file: File,
    /// The shared slow storage.
    slow: Arc<SharedSlow>,
    /// The stamp this drive reports.
    stamp: Stamp,
}

impl Drive for SlowDrive {
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return Ok(self.stamp);
    }

    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        return self.slow.read_at(&self.file, offset, into);
    }
}

/// A drive that reports another file's stamp
/// and reads a stand-in's bytes,
/// for showing which bytes a measuring source takes.
struct StandInDrive {
    /// The file whose bytes are read.
    file: File,
    /// The stamp of the open file the engine holds.
    stamp: Stamp,
}

impl Drive for StandInDrive {
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return Ok(self.stamp);
    }

    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        return self.file.read_at(into, offset);
    }
}

/// A `ReadAt` over the shared slow storage,
/// read by the fallback whole-file probe.
struct SlowReadAt {
    /// The file the descriptor would read.
    file: File,
    /// The shared slow storage.
    slow: Arc<SharedSlow>,
    /// The file's length.
    size: u64,
}

impl ReadAt for SlowReadAt {
    fn size(&self) -> u64 {
        return self.size;
    }

    fn read_at(
        &self,
        offset: u64,
        buf: &mut [u8],
    ) -> std::io::Result<()> {
        let mut done = 0;
        while done < buf.len() {
            let got = self
                .slow
                .read_at(&self.file, offset + done as u64, &mut buf[done..])?;
            if got == 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "short read",
                ));
            }
            done += got;
        }
        return Ok(());
    }
}

/// A drive that answers the first read and waits in the second,
/// so a test can show an estimate does not wait for the whole file.
struct GatedDrive {
    /// The file whose bytes are read.
    file: File,
    /// How many reads are answered at once.
    allow: usize,
    /// How many reads were asked.
    reads: Arc<AtomicUsize>,
    /// Whether a later read is waiting now.
    entered: Arc<AtomicBool>,
    /// Set when the later reads may come.
    gate: Arc<(Mutex<bool>, Condvar)>,
}

impl Drive for GatedDrive {
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return self.file.stamp();
    }

    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        let number = self.reads.fetch_add(1, Ordering::SeqCst);
        if number >= self.allow {
            self.entered.store(true, Ordering::SeqCst);
            let (lock, signalled) = &*self.gate;
            let mut released = lock.lock().expect("gate");
            let end = Instant::now() + PATIENCE;
            while !*released && Instant::now() < end {
                let wait =
                    Duration::from_millis(10).min(end.saturating_duration_since(Instant::now()));
                released = signalled.wait_timeout(released, wait).expect("gate").0;
            }
            if !*released {
                return Err(std::io::Error::other("the drive was never let go"));
            }
        }
        return self.file.read_at(into, offset);
    }
}

/// A read-only `ReadAt` that fails the test if anything reads it,
/// proving the held path never touched the descriptor.
struct NeverRead;

impl ReadAt for NeverRead {
    fn size(&self) -> u64 {
        panic!("the held path must not ask the descriptor its size");
    }

    fn read_at(
        &self,
        _offset: u64,
        _buf: &mut [u8],
    ) -> std::io::Result<()> {
        panic!("the held path must not read the descriptor");
    }
}

/// The held file found for the same open file,
/// and none for a file changed after registration.
#[test]
fn a_held_file_is_found_by_the_same_open_file_and_not_by_a_changed_one() {
    let bytes: Vec<u8> = vec![7_u8; 4096];
    let (path, first, second) = two_opens(&bytes);
    let identity = FileIdentity::of_file(&first).expect("the first file has an identity");
    let stamp = Stamp::of(&first.metadata().expect("metadata"));
    let mut player = ReadAhead::default();
    player.set_room(64 * PIECE_BYTES);
    let _source = player.play_drive_with_identity(
        1,
        Box::new(StandInDrive {
            file: first,
            stamp,
        }),
        Some(bytes.len() as u64),
        Some(identity),
    );
    assert!(
        joined_for_file(&second).is_some(),
        "the same open file finds the held bytes"
    );

    // Rewriting the file gives it new bytes, size and time; a new open must not match.
    let path_copy = path.clone();
    std::fs::write(&path_copy, vec![9_u8; 5000]).expect("the file is rewritten");
    let changed = File::open(&path_copy).expect("the changed file opens");
    assert!(
        joined_for_file(&changed).is_none(),
        "a changed file does not find the old held bytes"
    );
    std::fs::remove_file(&path_copy).expect("the fixture is removed");
}

/// The estimate of a held file reads no descriptor,
/// returns the same inputs as the whole file for an untagged lossy file,
/// and the control that reads whole asks the driver for every byte again.
#[test]
fn a_held_estimate_reads_no_second_copy_and_agrees_with_the_whole_file() {
    let length = 4 * PIECE_BYTES;
    let mut bytes: Vec<u8> = vec![0_u8; length];
    bytes[..4].copy_from_slice(b"OggS");
    let (path, first, second) = two_opens(&bytes);
    std::fs::remove_file(&path).expect("the fixture is removed at once");
    let identity = FileIdentity::of_file(&first).expect("identity");
    let stamp = Stamp::of(&first.metadata().expect("metadata"));
    let slow = Arc::new(SharedSlow::new());
    let mut player = ReadAhead::default();
    player.set_room(64 * PIECE_BYTES);
    let _source = player.play_drive_with_identity(
        1,
        Box::new(SlowDrive {
            file: first,
            slow: Arc::clone(&slow),
            stamp,
        }),
        Some(length as u64),
        Some(identity),
    );
    let held = joined_for_file(&second).expect("the held file is found");
    let start = Instant::now();
    while !held.is_whole() {
        assert!(start.elapsed() < PATIENCE, "the held file became whole");
        std::thread::sleep(Duration::from_millis(1));
    }
    let bytes_before = slow.bytes.load(Ordering::SeqCst);
    let policy: Policy = default_policy();
    let from_held = probe_inputs_from_reader(&NeverRead, Some(&held), &policy);
    assert_eq!(
        slow.bytes.load(Ordering::SeqCst),
        bytes_before,
        "the held estimate reads no drive byte"
    );
    let (whole_provenance, whole_bones) = probe_inputs_from_bytes(&bytes, &policy);
    let (held_provenance, held_bones) = from_held;
    assert_eq!(
        held_provenance, whole_provenance,
        "an Opus file has the same provenance"
    );
    assert!(held_provenance == TrackProvenance::unknown());
    assert_eq!(
        held_bones, whole_bones,
        "an Opus file has no bones either way"
    );

    // The control: with no held file, the whole descriptor is read again.
    let reader = SlowReadAt {
        file: second,
        slow: Arc::clone(&slow),
        size: length as u64,
    };
    let from_descriptor = probe_inputs_from_reader(&reader, None, &policy);
    assert_eq!(from_descriptor.0, whole_provenance);
    assert_eq!(
        slow.bytes.load(Ordering::SeqCst),
        bytes_before + length,
        "the fallback reads every byte through the descriptor",
    );
}

/// A FLAC that is not whole yet gives its lossless provenance without bones and
/// does not wait for the gated later piece;
/// once whole it gives the same bones as the whole file.
#[test]
fn an_unfinished_held_flac_gives_no_bones_without_waiting_for_the_whole_file() {
    let bytes = synthetic_flac(&[200_000, 300]);
    let length = bytes.len() as u64;
    assert!(
        length > PIECE_BYTES as u64,
        "the fixture has more than one piece"
    );
    let (path, first, second) = two_opens(&bytes);
    std::fs::remove_file(&path).expect("the fixture is removed at once");
    let identity = FileIdentity::of_file(&first).expect("identity");
    let reads = Arc::new(AtomicUsize::new(0));
    let entered = Arc::new(AtomicBool::new(false));
    let gate: Arc<(Mutex<bool>, Condvar)> = Arc::new((Mutex::new(false), Condvar::new()));
    let mut player = ReadAhead::default();
    player.set_room(64 * PIECE_BYTES);
    let _source = player.play_drive_with_identity(
        1,
        Box::new(GatedDrive {
            file: first,
            allow: 1,
            reads: Arc::clone(&reads),
            entered: Arc::clone(&entered),
            gate: Arc::clone(&gate),
        }),
        Some(length),
        Some(identity),
    );
    let start = Instant::now();
    while !entered.load(Ordering::SeqCst) {
        assert!(
            start.elapsed() < PATIENCE,
            "the held file asked for its second piece"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    let policy: Policy = default_policy();
    let (provenance, bones) =
        crate::service_jni_support::probe_inputs_from_fd(second.as_raw_fd(), length);
    let held = joined_for_file(&second).expect("the held file is found");
    assert!(
        !held.is_whole(),
        "the estimate returned before the held file was whole"
    );
    assert!(
        provenance.lossless,
        "a FLAC file is lossless from its first bytes"
    );
    assert!(bones.is_none(), "an unfinished held FLAC has no bones yet");
    let (whole_provenance, whole_bones) = probe_inputs_from_bytes(&bytes, &policy);
    assert!(whole_provenance.lossless);
    assert!(
        whole_bones.is_some(),
        "the whole synthetic FLAC walks to bones"
    );

    let (lock, signalled) = &*gate;
    *lock.lock().expect("gate") = true;
    signalled.notify_all();
    let whole_start = Instant::now();
    while !held.is_whole() {
        assert!(
            whole_start.elapsed() < PATIENCE,
            "the held FLAC became whole"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    let (whole_held_provenance, whole_held_bones) =
        probe_inputs_from_reader(&NeverRead, Some(&held), &policy);
    assert_eq!(whole_held_provenance, whole_provenance);
    assert_eq!(
        whole_held_bones, whole_bones,
        "a whole held FLAC gives the whole-file bones"
    );
}

/// The measuring of a song that plays now opens its source from the held bytes,
/// as both the private-cache and folder-measuring openers do.
#[test]
fn a_song_that_plays_now_is_measured_from_its_held_bytes() {
    let on_disk = wav_track(&[ON_DISK; 64]);
    let in_held = wav_track(&[IN_HELD; 64]);
    let identity = FileIdentity::of_file(&on_disk).expect("identity");
    let stamp = Stamp::of(&on_disk.metadata().expect("metadata"));
    let mut player = ReadAhead::default();
    player.set_room(64 * PIECE_BYTES);
    let length = on_disk.metadata().expect("metadata").len();
    let _source = player.play_drive_with_identity(
        1,
        Box::new(StandInDrive {
            file: in_held,
            stamp,
        }),
        Some(length),
        Some(identity),
    );
    let held = joined_for_file(&on_disk).expect("the held file is found");
    let start = Instant::now();
    while !held.is_whole() {
        assert!(start.elapsed() < PATIENCE, "the held stand-in became whole");
        std::thread::sleep(Duration::from_millis(1));
    }

    let mut private =
        crate::decode::open_borrowed_fd(on_disk.as_raw_fd()).expect("the private opener opens");
    let private_samples = private.next_chunk().expect("the private opener decodes");
    assert!(
        private_samples.iter().any(|sample| return *sample < 0.0),
        "the private measuring decodes the held bytes",
    );
    let mut folder = crate::decode::open_borrowed_fd_for_measuring(on_disk.as_raw_fd())
        .expect("the folder opener opens");
    let folder_samples = folder.next_chunk().expect("the folder opener decodes");
    assert!(
        folder_samples.iter().any(|sample| return *sample < 0.0),
        "the folder measuring decodes the held bytes",
    );
}

/// What one tapped-song run saw.
struct TapRun {
    /// Milliseconds from the tap to the first sound.
    first_sound_ms: f64,
    /// Milliseconds from the tap to the first estimate.
    first_estimate_ms: f64,
    /// Bytes the imitated drive was asked for while the song became whole.
    bytes_asked: usize,
    /// Bytes the drive had given when the estimate answered.
    bytes_at_estimate: usize,
    /// The song's length.
    length: usize,
}

/// Taps one song of about a megabyte on the imitated slow drive,
/// playing it while its estimate runs,
/// with or without the held file sharing its bytes.
fn tap_song(use_held: bool) -> TapRun {
    let song = wav_track(&vec![1000_i16; 500_000]);
    let estimate_file = song.try_clone().expect("the estimate's open file");
    let length = song.metadata().expect("metadata").len() as usize;
    let identity = FileIdentity::of_file(&song).expect("identity");
    let stamp = Stamp::of(&song.metadata().expect("metadata"));
    let slow = Arc::new(SharedSlow::new());
    let speaker = FakeSpeaker::default();
    let mut engine = Engine::spawn_with_output(speaker.clone()).expect("the worker thread starts");
    engine.set_room_for_tests(64 * PIECE_BYTES);
    let tapped = Instant::now();
    engine
        .load_drive_with_token(
            1,
            Box::new(SlowDrive {
                file: song,
                slow: Arc::clone(&slow),
                stamp,
            }),
            Some(length as u64),
            true,
            0.5,
            Some(identity),
        )
        .expect("the load is queued");
    let held = if use_held {
        joined_for_file(&estimate_file)
    } else {
        None
    };
    let estimate_slow = Arc::clone(&slow);
    let (sender, receiver) = mpsc::channel();
    let _estimate = std::thread::spawn(move || {
        let reader = SlowReadAt {
            file: estimate_file,
            slow: estimate_slow,
            size: length as u64,
        };
        let policy: Policy = default_policy();
        let inputs = probe_inputs_from_reader(&reader, held.as_ref(), &policy);
        let bytes = reader.slow.bytes.load(Ordering::SeqCst);
        let _ignored = sender.send((inputs, bytes, Instant::now()));
    });
    let mut first_sound_ms = None;
    let mut first_estimate_ms = None;
    let mut bytes_at_estimate = None;
    let mut answer = None;
    let deadline = Instant::now() + PATIENCE;
    while answer.is_none() || first_sound_ms.is_none() {
        assert!(
            Instant::now() < deadline,
            "the tapped song did not sound and estimate"
        );
        if first_sound_ms.is_none()
            && let Some(block) = speaker.pull(64)
            && block.iter().any(|sample| return *sample != 0.0)
        {
            first_sound_ms = Some(tapped.elapsed().as_secs_f64() * 1000.0);
        }
        if answer.is_none()
            && let Ok(found) = receiver.try_recv()
        {
            bytes_at_estimate = Some(found.1);
            answer = Some(found);
            first_estimate_ms = Some(tapped.elapsed().as_secs_f64() * 1000.0);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let start = Instant::now();
    while !engine.playing_is_whole() {
        assert!(start.elapsed() < PATIENCE, "the playing song became whole");
        std::thread::sleep(Duration::from_millis(1));
    }
    let _ignored = speaker.pull(64);
    return TapRun {
        first_sound_ms: first_sound_ms.expect("the first sound time"),
        first_estimate_ms: first_estimate_ms.expect("the first estimate time"),
        bytes_asked: slow.bytes.load(Ordering::SeqCst),
        bytes_at_estimate: bytes_at_estimate.expect("the bytes at estimate"),
        length,
    };
}

/// On the crate's imitated slow drive,
/// a tapped song without a level asks the drive for its bytes once,
/// not twice,
/// and its estimate answers before the whole file,
/// three runs of each arm.
#[test]
fn a_tapped_song_asks_its_slow_drive_once_and_estimates_before_it_is_whole() {
    for round in 0..3 {
        let before = tap_song(false);
        let after = tap_song(true);
        println!(
            "ROUND_{round} BEFORE_SOUND_MS={:.3} BEFORE_ESTIMATE_MS={:.3} BEFORE_BYTES={} AFTER_SOUND_MS={:.3} AFTER_ESTIMATE_MS={:.3} AFTER_BYTES={} AFTER_BYTES_AT_ESTIMATE={}",
            before.first_sound_ms,
            before.first_estimate_ms,
            before.bytes_asked,
            after.first_sound_ms,
            after.first_estimate_ms,
            after.bytes_asked,
            after.bytes_at_estimate,
        );
        assert_eq!(
            before.bytes_asked,
            before.length * 2,
            "the old path reads the file twice"
        );
        assert_eq!(
            after.bytes_asked, after.length,
            "the held path reads the file once"
        );
        assert!(
            after.bytes_at_estimate < after.length,
            "the estimate answered before the whole file: {} of {}",
            after.bytes_at_estimate,
            after.length,
        );
        assert!(
            after.first_sound_ms < 2000.0,
            "the first sound waited {:.3} ms",
            after.first_sound_ms
        );
        assert!(
            after.first_estimate_ms < 2000.0,
            "the first estimate waited {:.3} ms",
            after.first_estimate_ms
        );
    }
}

/// Registers a held file directly under an identity,
/// kept for the tests that only need the list entry.
#[test]
fn registering_without_an_identity_lists_nothing() {
    let bytes: Vec<u8> = vec![1_u8; 8];
    let (path, first, second) = two_opens(&bytes);
    std::fs::remove_file(&path).expect("the fixture is removed at once");
    let identity = FileIdentity::of_file(&first).expect("identity");
    let stamp = Stamp::of(&first.metadata().expect("metadata"));
    let mut player = ReadAhead::default();
    player.set_room(64 * PIECE_BYTES);
    let _source = player.play_drive_with_identity(
        1,
        Box::new(StandInDrive {
            file: first,
            stamp,
        }),
        Some(bytes.len() as u64),
        None,
    );
    let held = player.held()[0].clone().expect("the held file").1;
    register(None, &held);
    assert!(joined_for_file(&second).is_none());
    assert_eq!(identity, FileIdentity::of_file(&second).expect("identity"));
}
