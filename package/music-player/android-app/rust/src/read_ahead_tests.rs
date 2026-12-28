//! Tests of the held files:
//! the playing track,
//! the track that follows,
//! and the tracks being measured.

/// The player of held files under test.
use super::ReadAhead;
/// The function under test for a measured track,
/// and the start of one held file without a player.
use super::{
    for_measuring,
    start_held,
};
/// A real WAV file of the given samples,
/// returned open.
use crate::engine_worker::test_output::wav_track;
/// The look at whether a held file is a film.
use crate::read_ahead_held_file::limit_picture_room_of_held;
/// The drive,
/// the piece size and the stamp the held files read through.
use monochromatic_file_read_ahead::{
    Drive,
    PIECE_BYTES,
    Stamp,
};
/// Rust's file type.
use std::fs::File;
/// Rust's reading interface.
use std::io::Read;
/// A shared counter and the values that threads change together.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    atomic::{
        AtomicBool,
        AtomicUsize,
        Ordering,
    },
};
/// How long to wait for the reading thread,
/// and how long a look between two waits is.
use std::time::{
    Duration,
    Instant,
};

/// How long a test waits for something that has to come,
/// and the wait that gives up at it.
use monochromatic_waiting_in_tests::{
    A_HANG,
    wait_until,
};
/// How long a check that nothing more comes watches.
const QUIET: Duration = Duration::from_millis(50);

/// Whether any of this process's open files is `path`.
fn is_open(path: &std::path::Path) -> bool {
    let open = std::fs::read_dir("/proc/self/fd").expect("the open files are listed");
    return open.flatten().any(|entry| {
        return std::fs::read_link(entry.path()).is_ok_and(|target| return target == path);
    });
}

/// A WAV file of about `bytes` bytes,
/// returned open.
fn wav_holding(bytes: usize) -> File {
    let samples = (bytes - 44) / 2;
    return wav_track(&vec![1000_i16; samples]);
}

/// A drive over a real file that counts the reads asked of it.
struct Counting {
    /// The file the bytes come from.
    file: File,
    /// How many reads were asked for.
    reads: Arc<AtomicUsize>,
}

/// Reading the real file and counting.
impl Drive for Counting {
    /// Its size and time.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return self.file.stamp();
    }

    /// Some bytes and one more read counted.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        return self.file.read_at(offset, into);
    }
}

/// A drive that gives its first reads at once and holds back the rest
/// until the test lets it go.
struct HeldBack {
    /// The file the bytes come from.
    file: File,
    /// How many reads are answered before the rest wait.
    allow_after: usize,
    /// How many reads were asked for.
    reads: Arc<AtomicUsize>,
    /// Where each read began.
    offsets: Arc<Mutex<Vec<u64>>>,
    /// Whether a read is waiting now.
    entered: Arc<AtomicBool>,
    /// Set when the rest may come.
    gate: Arc<(Mutex<bool>, Condvar)>,
}

/// Reading the real file,
/// holding back after the allowed reads.
impl Drive for HeldBack {
    /// Its size and time.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return self.file.stamp();
    }

    /// Some bytes,
    /// after a wait when the read is past the allowed ones.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        let number = self.reads.fetch_add(1, Ordering::SeqCst);
        self.offsets.lock().expect("offsets").push(offset);
        if number >= self.allow_after {
            self.entered.store(true, Ordering::SeqCst);
            let (lock, signalled) = &*self.gate;
            let mut released = lock.lock().expect("gate");
            let end = Instant::now() + A_HANG;
            while !*released && Instant::now() < end {
                let wait =
                    Duration::from_millis(10).min(end.saturating_duration_since(Instant::now()));
                released = signalled.wait_timeout(released, wait).expect("gate").0;
            }
            if !*released {
                return Err(std::io::Error::other("the drive was never let go"));
            }
        }
        return self.file.read_at(offset, into);
    }
}

/// A drive that answers its first read and then waits in the second,
/// reporting when it is thrown away and its file closed.
struct HalfRead {
    /// The file the bytes come from.
    file: File,
    /// How many reads were asked for.
    reads: Arc<AtomicUsize>,
    /// Whether the second read is waiting now.
    entered: Arc<AtomicBool>,
    /// Set when the drive may answer the waiting read.
    gate: Arc<(Mutex<bool>, Condvar)>,
    /// Set when the drive is dropped and its file closed.
    closed: Arc<AtomicBool>,
}

/// Reading the first piece at once and waiting in the second.
impl Drive for HalfRead {
    /// Its size and time.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return self.file.stamp();
    }

    /// The first piece at once;
    /// the rest after the test lets it go.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        let number = self.reads.fetch_add(1, Ordering::SeqCst);
        if number > 0 {
            self.entered.store(true, Ordering::SeqCst);
            let (lock, signalled) = &*self.gate;
            let mut released = lock.lock().expect("gate");
            let end = Instant::now() + A_HANG;
            while !*released && Instant::now() < end {
                let wait =
                    Duration::from_millis(10).min(end.saturating_duration_since(Instant::now()));
                released = signalled.wait_timeout(released, wait).expect("gate").0;
            }
            if !*released {
                return Err(std::io::Error::other("the drive was never let go"));
            }
        }
        return self.file.read_at(offset, into);
    }
}

/// Reports that the file was closed when the drive is dropped.
impl Drop for HalfRead {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::SeqCst);
    }
}

// The measuring reads on from memory after its file is gone, every byte of it.
#[test]
fn a_track_being_measured_is_closed_once_it_is_in_memory_whole() {
    let track = wav_track(&vec![1000_i16; 500_000]);
    let path = std::fs::read_link(format!(
        "/proc/self/fd/{}",
        std::os::fd::AsRawFd::as_raw_fd(&track)
    ))
    .expect("the track is open");
    let length = track.metadata().expect("its length").len();
    let mut source = for_measuring(track);
    let start = Instant::now();
    while is_open(&path) {
        assert!(start.elapsed() < A_HANG, "the file stayed open");
        std::thread::sleep(Duration::from_millis(2));
    }
    let mut bytes = Vec::new();
    source
        .read_to_end(&mut bytes)
        .expect("all of it is in memory");
    assert_eq!(bytes.len() as u64, length);
}

// The next track is held only once the playing one is whole; before that the file given is refused.
#[test]
fn the_next_is_held_only_once_the_playing_one_is_whole() {
    let mut player = ReadAhead::default();
    player.set_room(64 * PIECE_BYTES);
    let playing_gate: Arc<(Mutex<bool>, Condvar)> = Arc::new((Mutex::new(false), Condvar::new()));
    let playing_entered = Arc::new(AtomicBool::new(false));
    let playing_file = wav_holding(3 * PIECE_BYTES);
    let playing_length = playing_file.metadata().expect("its length").len();
    let _playing_source = player.play(
        1,
        Box::new(HeldBack {
            file: playing_file,
            allow_after: 1,
            reads: Arc::new(AtomicUsize::new(0)),
            offsets: Arc::new(Mutex::new(Vec::new())),
            entered: Arc::clone(&playing_entered),
            gate: Arc::clone(&playing_gate),
        }),
        Some(playing_length),
    );
    wait_until("the playing file waiting for its second piece", || {
        return playing_entered.load(Ordering::SeqCst);
    });
    let early_reads = Arc::new(AtomicUsize::new(0));
    let early_file = wav_holding(2 * PIECE_BYTES);
    let next_length = early_file.metadata().expect("its length").len();
    assert!(
        !player.hold_next(
            2,
            Box::new(Counting {
                file: early_file,
                reads: Arc::clone(&early_reads),
            }),
            Some(next_length),
        ),
        "the next track is refused while the playing one is not whole",
    );
    assert_eq!(
        early_reads.load(Ordering::SeqCst),
        0,
        "nothing of the next is read while the playing one is open"
    );
    assert!(player.held()[1].is_none());
    let (lock, signalled) = &*playing_gate;
    *lock.lock().expect("gate") = true;
    signalled.notify_all();
    wait_until("the playing file whole", || {
        return player.playing_is_whole();
    });
    let next_reads = Arc::new(AtomicUsize::new(0));
    let next_file = wav_holding(2 * PIECE_BYTES);
    assert!(player.hold_next(
        2,
        Box::new(Counting {
            file: next_file,
            reads: Arc::clone(&next_reads),
        }),
        Some(next_length),
    ));
    wait_until("the next track whole", || {
        return player.held()[1]
            .as_ref()
            .is_some_and(|kept| return kept.1.is_whole());
    });
    assert!(
        next_reads.load(Ordering::SeqCst) > 0,
        "the next track is read once the playing one is whole"
    );
}

// A skip during the fetch reuses what is already held of the next track,
// asks the new descriptor for nothing,
// and lets the track that played before go.
#[test]
fn a_skip_during_the_fetch_reuses_the_held_next() {
    let mut player = ReadAhead::default();
    player.set_room(64 * PIECE_BYTES);
    let playing_reads = Arc::new(AtomicUsize::new(0));
    let playing_file = wav_holding(2 * PIECE_BYTES);
    let playing_length = playing_file.metadata().expect("its length").len();
    let _playing_source = player.play(
        1,
        Box::new(Counting {
            file: playing_file,
            reads: Arc::clone(&playing_reads),
        }),
        Some(playing_length),
    );
    wait_until("the playing track whole", || {
        return player.playing_is_whole();
    });

    let next_reads = Arc::new(AtomicUsize::new(0));
    let next_offsets = Arc::new(Mutex::new(Vec::new()));
    let next_entered = Arc::new(AtomicBool::new(false));
    let next_gate: Arc<(Mutex<bool>, Condvar)> = Arc::new((Mutex::new(false), Condvar::new()));
    let next_file = wav_holding(4 * PIECE_BYTES);
    let next_length = next_file.metadata().expect("its length").len();
    assert!(player.hold_next(
        2,
        Box::new(HeldBack {
            file: next_file,
            allow_after: 1,
            reads: Arc::clone(&next_reads),
            offsets: Arc::clone(&next_offsets),
            entered: Arc::clone(&next_entered),
            gate: Arc::clone(&next_gate),
        }),
        Some(next_length),
    ));
    wait_until("the next track waiting for its second piece", || {
        return next_entered.load(Ordering::SeqCst);
    });
    assert_eq!(player.held()[1].as_ref().map(|kept| return kept.0), Some(2));

    let new_reads = Arc::new(AtomicUsize::new(0));
    let new_file = wav_holding(4 * PIECE_BYTES);
    let mut held_next_source = player.play(
        2,
        Box::new(Counting {
            file: new_file,
            reads: Arc::clone(&new_reads),
        }),
        Some(next_length),
    );
    assert_eq!(
        new_reads.load(Ordering::SeqCst),
        0,
        "the new descriptor is asked for nothing"
    );
    let (first_tx, first_rx) = std::sync::mpsc::channel();
    let reading_first = std::thread::spawn(move || {
        let mut first = vec![0_u8; PIECE_BYTES];
        held_next_source
            .read_exact(&mut first)
            .expect("the first piece is already in memory");
        let _ignored = first_tx.send(first);
        return held_next_source;
    });
    let _first = first_rx
        .recv_timeout(A_HANG)
        .expect("the held piece answers while its drive stays closed");
    assert!(
        !*next_gate.0.lock().expect("gate"),
        "the next drive is still closed when the held piece answers"
    );
    let mut source = reading_first.join().expect("the first read ends");
    let [playing, next] = player.held();
    assert_eq!(playing.expect("the next track now plays").0, 2);
    assert!(next.is_none(), "the track that played before is let go");

    let (lock, signalled) = &*next_gate;
    *lock.lock().expect("gate") = true;
    signalled.notify_all();
    let mut rest = Vec::new();
    source
        .read_to_end(&mut rest)
        .expect("the rest of the track arrives");
    assert_eq!(rest.len() as u64 + PIECE_BYTES as u64, next_length);
    wait_until("the next track whole", || return player.playing_is_whole());
    let offsets = next_offsets.lock().expect("offsets").clone();
    assert_eq!(
        offsets.iter().filter(|at| return **at == 0).count(),
        1,
        "the first piece is not read twice",
    );
    assert_eq!(
        offsets.len(),
        4,
        "every piece of the next track is read once"
    );
}

// A skip to another track lets the wrong next go,
// and a repeat of the playing track is held once and plays again from memory.
#[test]
fn a_repeat_holds_one_copy_and_a_skip_lets_the_wrong_next_go() {
    let mut player = ReadAhead::default();
    player.set_room(64 * PIECE_BYTES);
    let playing_reads = Arc::new(AtomicUsize::new(0));
    let playing_file = wav_holding(2 * PIECE_BYTES);
    let playing_length = playing_file.metadata().expect("its length").len();
    let _playing_source = player.play(
        1,
        Box::new(Counting {
            file: playing_file,
            reads: Arc::clone(&playing_reads),
        }),
        Some(playing_length),
    );
    wait_until("the playing track whole", || {
        return player.playing_is_whole();
    });

    let next_reads = Arc::new(AtomicUsize::new(0));
    let next_file = wav_holding(2 * PIECE_BYTES);
    let next_length = next_file.metadata().expect("its length").len();
    assert!(player.hold_next(
        2,
        Box::new(Counting {
            file: next_file,
            reads: Arc::clone(&next_reads),
        }),
        Some(next_length),
    ));
    wait_until("the next track held", || return player.held()[1].is_some());
    let kept_next = player.held()[1].clone().expect("the next track is held");
    wait_until("the next track whole", || return kept_next.1.is_whole());
    drop(kept_next);

    // Repeat one: the track that follows is the one that plays.
    let repeat_reads = Arc::new(AtomicUsize::new(0));
    let repeat_file = wav_holding(2 * PIECE_BYTES);
    assert!(!player.hold_next(
        1,
        Box::new(Counting {
            file: repeat_file,
            reads: Arc::clone(&repeat_reads),
        }),
        Some(playing_length),
    ));
    assert_eq!(
        repeat_reads.load(Ordering::SeqCst),
        0,
        "no second copy is read"
    );
    assert!(
        player.held()[1].is_none(),
        "nothing else follows, and no second copy is kept"
    );

    let reads_before = playing_reads.load(Ordering::SeqCst);
    let mut again = player.play_again().expect("the held bytes play again");
    let mut heard = Vec::new();
    again
        .read_to_end(&mut heard)
        .expect("all of it comes from memory");
    assert_eq!(heard.len() as u64, playing_length);
    assert_eq!(
        playing_reads.load(Ordering::SeqCst),
        reads_before,
        "the drive is not read again"
    );

    let second_reads = Arc::new(AtomicUsize::new(0));
    let second_file = wav_holding(2 * PIECE_BYTES);
    let mut second_again = player.play(
        1,
        Box::new(Counting {
            file: second_file,
            reads: Arc::clone(&second_reads),
        }),
        Some(playing_length),
    );
    let mut again_heard = Vec::new();
    second_again
        .read_to_end(&mut again_heard)
        .expect("all of it comes from memory");
    assert_eq!(
        second_reads.load(Ordering::SeqCst),
        0,
        "the new descriptor is asked for nothing"
    );
    assert_eq!(
        playing_reads.load(Ordering::SeqCst),
        reads_before,
        "the playing drive is not read again"
    );

    // A skip to another track lets the wrong next go.
    let other_file = wav_holding(2 * PIECE_BYTES);
    let other_length = other_file.metadata().expect("its length").len();
    let wrong_file = wav_holding(2 * PIECE_BYTES);
    let wrong_length = wrong_file.metadata().expect("its length").len();
    assert!(player.hold_next(
        3,
        Box::new(Counting {
            file: wrong_file,
            reads: Arc::new(AtomicUsize::new(0)),
        }),
        Some(wrong_length),
    ));
    wait_until("the next track held again", || {
        return player.held()[1].is_some();
    });
    let other_reads = Arc::new(AtomicUsize::new(0));
    let _other_source = player.play(
        4,
        Box::new(Counting {
            file: other_file,
            reads: Arc::clone(&other_reads),
        }),
        Some(other_length),
    );
    let [playing_after, next_after] = player.held();
    assert_eq!(playing_after.expect("the other track now plays").0, 4);
    assert!(next_after.is_none(), "the wrong next track is let go");
}

// The room is the playing track's first and the next track's from what it leaves;
// short memory refuses the next one so the playing one keeps its room.
#[test]
fn the_room_is_kept_and_short_memory_lets_the_next_one_go_first() {
    let mut player = ReadAhead::default();
    player.set_room(8 * PIECE_BYTES);
    let playing_file = wav_holding(2 * PIECE_BYTES);
    let playing_length = playing_file.metadata().expect("its length").len();
    let _playing_source = player.play(
        1,
        Box::new(Counting {
            file: playing_file,
            reads: Arc::new(AtomicUsize::new(0)),
        }),
        Some(playing_length),
    );
    wait_until("the playing track whole", || {
        return player.playing_is_whole();
    });

    let big_reads = Arc::new(AtomicUsize::new(0));
    let big_file = wav_holding(10 * PIECE_BYTES);
    let big_length = big_file.metadata().expect("its length").len();
    assert!(player.hold_next(
        2,
        Box::new(Counting {
            file: big_file,
            reads: Arc::clone(&big_reads),
        }),
        Some(big_length),
    ));
    wait_until("the next track held", || return player.held()[1].is_some());
    wait_until("the next track reading", || {
        return big_reads.load(Ordering::SeqCst) > 0;
    });
    let [playing_kept, _next] = player.held();
    let playing_bytes = playing_kept
        .expect("the playing track is held")
        .1
        .held_bytes();
    // One piece is kept back behind what lies ahead, and the leading place is not moved.
    let next_room = 8 * PIECE_BYTES - playing_bytes;
    let next_held = (next_room / PIECE_BYTES).saturating_sub(1) * PIECE_BYTES;
    wait_until("the next track fills its room", || {
        let [_, next] = player.held();
        return next.is_some_and(|kept| return kept.1.held_bytes() >= next_held);
    });
    // The look at whether the next track is a film reads a piece of it on a thread of its own,
    // before or after the room is full.
    // A track that read on past its room would never come to rest.
    wait_until("the next track reads no more", || {
        let before = big_reads.load(Ordering::SeqCst);
        std::thread::sleep(QUIET);
        return big_reads.load(Ordering::SeqCst) == before;
    });
    let held_next = player.held()[1].clone().expect("the next track is held");
    assert!(
        !held_next.1.is_whole(),
        "ten pieces do not fit beside the playing track"
    );
    assert!(
        playing_bytes + held_next.1.held_bytes() <= 8 * PIECE_BYTES,
        "the room holds the playing track and the next track together",
    );

    player.forget_next();
    // Short memory: what is left cannot hold the fewest pieces, so the next is refused.
    player.set_room(4 * PIECE_BYTES);
    let small_reads = Arc::new(AtomicUsize::new(0));
    let small_file = wav_holding(2 * PIECE_BYTES);
    let small_length = small_file.metadata().expect("its length").len();
    assert!(!player.hold_next(
        3,
        Box::new(Counting {
            file: small_file,
            reads: Arc::clone(&small_reads),
        }),
        Some(small_length),
    ));
    std::thread::sleep(Duration::from_millis(50));
    assert!(
        player.held()[1].is_none(),
        "short memory starts no next track"
    );
    assert_eq!(
        small_reads.load(Ordering::SeqCst),
        0,
        "the next track was never read"
    );
    assert!(
        player.playing_is_whole(),
        "the playing track keeps its room"
    );
}

// A card that leaves lets a next track that is only half read go and closes its file.
#[test]
fn a_leaving_volume_lets_a_half_read_next_go_and_closes_its_file() {
    let mut player = ReadAhead::default();
    player.set_room(64 * PIECE_BYTES);
    let playing_file = wav_holding(2 * PIECE_BYTES);
    let playing_length = playing_file.metadata().expect("its length").len();
    let _playing_source = player.play(
        1,
        Box::new(Counting {
            file: playing_file,
            reads: Arc::new(AtomicUsize::new(0)),
        }),
        Some(playing_length),
    );
    wait_until("the playing track whole", || {
        return player.playing_is_whole();
    });
    let next_reads = Arc::new(AtomicUsize::new(0));
    let next_entered = Arc::new(AtomicBool::new(false));
    let next_gate: Arc<(Mutex<bool>, Condvar)> = Arc::new((Mutex::new(false), Condvar::new()));
    let next_closed = Arc::new(AtomicBool::new(false));
    let next_file = wav_holding(4 * PIECE_BYTES);
    let next_length = next_file.metadata().expect("its length").len();
    assert!(player.hold_next(
        2,
        Box::new(HalfRead {
            file: next_file,
            reads: Arc::clone(&next_reads),
            entered: Arc::clone(&next_entered),
            gate: Arc::clone(&next_gate),
            closed: Arc::clone(&next_closed),
        }),
        Some(next_length),
    ));
    wait_until("the next track waiting for its second piece", || {
        return next_entered.load(Ordering::SeqCst);
    });
    assert!(!player.let_go_of_unfinished_next(), "nothing whole remains");
    assert!(
        player.held()[1].is_none(),
        "the half-read next track is let go"
    );
    let (lock, signalled) = &*next_gate;
    *lock.lock().expect("gate") = true;
    signalled.notify_all();
    wait_until("the next track's file closed", || {
        return next_closed.load(Ordering::SeqCst);
    });
    // The look at whether it is a film may have asked for the end of the file before,
    // and that piece still comes.
    let first_two_and_the_end = 3;
    assert!(
        next_reads.load(Ordering::SeqCst) <= first_two_and_the_end,
        "it is not read on after it was let go"
    );
}

// The look at whether a song is a film runs on a thread of its own,
// so it can get the last piece it asked for and end after the song was let go;
// it must not start the reading again.
#[test]
fn a_late_look_for_a_film_does_not_read_a_song_on_that_was_let_go() {
    let room = 64 * PIECE_BYTES;
    let entered = Arc::new(AtomicBool::new(false));
    let gate: Arc<(Mutex<bool>, Condvar)> = Arc::new((Mutex::new(false), Condvar::new()));
    let file = wav_holding(4 * PIECE_BYTES);
    let length = file.metadata().expect("its length").len();
    let held = start_held(
        Box::new(HalfRead {
            file,
            reads: Arc::new(AtomicUsize::new(0)),
            entered: Arc::clone(&entered),
            gate: Arc::clone(&gate),
            closed: Arc::new(AtomicBool::new(false)),
        }),
        room,
    );
    wait_until("the second piece being read", || {
        return entered.load(Ordering::SeqCst);
    });
    held.allow(room, false);
    let (lock, signalled) = &*gate;
    *lock.lock().expect("gate") = true;
    signalled.notify_all();
    // The look reads the start and the end of the file and leaves a piece between them.
    limit_picture_room_of_held(&held, Some(length));
    // Asked in this order,
    // a piece that is being read fails the first and one that came fails the second.
    assert!(
        held.has_nothing_to_read(),
        "the song that was let go is not read on"
    );
    assert!(!held.is_whole(), "the piece between is left out");
}

// A whole next track holds no file and stays when its card leaves.
#[test]
fn a_whole_next_stays_when_its_volume_leaves() {
    let mut player = ReadAhead::default();
    player.set_room(64 * PIECE_BYTES);
    let playing_file = wav_holding(2 * PIECE_BYTES);
    let playing_length = playing_file.metadata().expect("its length").len();
    let _playing_source = player.play(
        1,
        Box::new(Counting {
            file: playing_file,
            reads: Arc::new(AtomicUsize::new(0)),
        }),
        Some(playing_length),
    );
    wait_until("the playing track whole", || {
        return player.playing_is_whole();
    });
    let next_reads = Arc::new(AtomicUsize::new(0));
    let next_file = wav_holding(2 * PIECE_BYTES);
    let next_length = next_file.metadata().expect("its length").len();
    assert!(player.hold_next(
        2,
        Box::new(Counting {
            file: next_file,
            reads: Arc::clone(&next_reads),
        }),
        Some(next_length),
    ));
    wait_until("the next track whole", || {
        return player.held()[1]
            .as_ref()
            .is_some_and(|kept| return kept.1.is_whole());
    });
    let reads_before = next_reads.load(Ordering::SeqCst);
    assert!(
        player.let_go_of_unfinished_next(),
        "the whole next track stays"
    );
    assert!(
        player.whole_next_file(2).is_some(),
        "the whole next track is still held"
    );
    let mut source = player
        .play_held_next(2)
        .expect("the whole next track plays");
    let mut bytes = Vec::new();
    source
        .read_to_end(&mut bytes)
        .expect("all of it comes from memory");
    assert_eq!(bytes.len() as u64, next_length);
    assert_eq!(
        next_reads.load(Ordering::SeqCst),
        reads_before,
        "the drive is not read again"
    );
}

/// Repeat one:
/// the track that a press on Next reaches stays in memory from round to round.
#[test]
fn the_track_held_next_stays_while_the_playing_one_repeats() {
    let mut player = ReadAhead::default();
    player.set_room(64 * PIECE_BYTES);
    let playing_file = wav_holding(2 * PIECE_BYTES);
    let playing_length = playing_file.metadata().expect("its length").len();
    let _first_round = player.play(1, Box::new(playing_file), Some(playing_length));
    wait_until("the playing track whole", || {
        return player.playing_is_whole();
    });
    let next_reads = Arc::new(AtomicUsize::new(0));
    let next_file = wav_holding(2 * PIECE_BYTES);
    let next_length = next_file.metadata().expect("its length").len();
    assert!(player.hold_next(
        2,
        Box::new(Counting {
            file: next_file,
            reads: Arc::clone(&next_reads),
        }),
        Some(next_length),
    ));
    wait_until("the next track whole", || {
        return player.whole_next_file(2).is_some();
    });
    let reads_before = next_reads.load(Ordering::SeqCst);
    for _round in 0..2 {
        assert!(player.play_again().is_some(), "the held bytes play again");
        assert!(
            player.whole_next_file(2).is_some(),
            "a repeat leaves the next track held"
        );
    }
    assert!(
        player.play_held_next(2).is_some(),
        "Next plays it from memory"
    );
    assert_eq!(
        next_reads.load(Ordering::SeqCst),
        reads_before,
        "its drive is not read again"
    );
}
