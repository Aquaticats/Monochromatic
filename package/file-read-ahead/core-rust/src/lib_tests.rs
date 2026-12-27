//! A held file over a drive the test pretends:
//! it counts and orders reads,
//! holds them back,
//! stops answering,
//! fails and changes.

/// Everything of the crate under test.
use super::*;
use std::io::{
    Seek,
    SeekFrom,
};
/// A lock,
/// its signal and a shared pointer for the pretended drive.
use std::sync::{
    Condvar,
    Mutex,
};
/// Moments and spans of time,
/// for waiting with an end.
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

/// What the pretended drive does and has done.
struct Book {
    /// The file's bytes.
    bytes: Vec<u8>,
    /// The offset of every read,
    /// in order.
    reads: Vec<u64>,
    /// How many more reads are answered;
    /// a read beyond them waits.
    permits: usize,
    /// Whether reads fail.
    failing: bool,
    /// The first byte from which every read fails.
    fail_from: u64,
    /// How many of the next reads fail,
    /// after which they work again.
    fail_next: usize,
    /// How long each read takes.
    delay: Duration,
    /// How long the drive takes before it says that a read failed.
    refusal_takes: Duration,
    /// Stands for the file's time:
    /// a change of it is a changed file.
    version: i128,
}

/// The pretended drive;
/// `Clone` copies the pointer to one book.
#[derive(Clone)]
struct Pretended {
    /// The book and the signal that reads may go on.
    book: Arc<(Mutex<Book>, Condvar)>,
}

impl Pretended {
    /// A drive with a file of `length` bytes,
    /// each telling its place,
    /// answering every read.
    fn new(length: usize) -> Self {
        let bytes = (0..length).map(byte_at).collect();
        return Pretended {
            book: Arc::new((
                Mutex::new(Book {
                    bytes,
                    reads: Vec::new(),
                    permits: usize::MAX,
                    failing: false,
                    fail_from: u64::MAX,
                    fail_next: 0,
                    delay: Duration::ZERO,
                    refusal_takes: Duration::ZERO,
                    version: 1,
                }),
                Condvar::new(),
            )),
        };
    }

    /// Changes the book and wakes a waiting read.
    fn set(
        &self,
        permits: usize,
        failing: bool,
    ) {
        let mut book = self.book.0.lock().expect("book");
        book.permits = permits;
        book.failing = failing;
        self.book.1.notify_all();
    }

    /// Makes every read from the byte `from` on fail,
    /// and the next `next` reads wherever they are.
    fn fail(
        &self,
        from: u64,
        next: usize,
    ) {
        let mut book = self.book.0.lock().expect("book");
        book.fail_from = from;
        book.fail_next = next;
    }

    /// The offsets read so far.
    fn reads(&self) -> Vec<u64> {
        return self.book.0.lock().expect("book").reads.clone();
    }

    /// A held file over this drive.
    fn held(
        &self,
        room_bytes: usize,
    ) -> HeldFile {
        return self.held_under(room_bytes, Box::new(|| return Box::new(())));
    }

    /// A held file over this drive that raises `raise_sign` while it reads.
    fn held_under(
        &self,
        room_bytes: usize,
        raise_sign: RaiseSign,
    ) -> HeldFile {
        let drive = self.clone();
        return HeldFile::start(
            Box::new(move || return Ok(Box::new(drive) as Box<dyn Drive>)),
            room_bytes,
            raise_sign,
        );
    }
}

/// The byte the pretended file has at `place`.
fn byte_at(place: usize) -> u8 {
    return (place % 251) as u8;
}

impl Drive for Pretended {
    /// Size and version of the book.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        let book = self.book.0.lock().expect("book");
        return Ok(Stamp {
            size: book.bytes.len() as u64,
            modified_nanos: book.version,
        });
    }

    /// Waits for a permit,
    /// records the read,
    /// then fails or answers.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        let mut book = self.book.0.lock().expect("book");
        while book.permits == 0 {
            book = self.book.1.wait(book).expect("book");
        }
        book.permits -= 1;
        book.reads.push(offset);
        std::thread::sleep(book.delay);
        let once = book.fail_next > 0;
        book.fail_next = book.fail_next.saturating_sub(1);
        if book.failing || once || offset >= book.fail_from {
            let takes = book.refusal_takes;
            // The test can look at the book while the drive takes its time.
            drop(book);
            std::thread::sleep(takes);
            return Err(Error::other("the pretended drive fails"));
        }
        let from = usize::try_from(offset).expect("small");
        let count = into.len().min(book.bytes.len().saturating_sub(from));
        into[..count].copy_from_slice(&book.bytes[from..from + count]);
        return Ok(count);
    }
}

/// Reads `length` bytes at `from` and checks each is the file's.
fn check_bytes(
    reader: &mut HeldReader,
    from: usize,
    length: usize,
) {
    reader.seek(SeekFrom::Start(from as u64)).expect("seek");
    let mut got = vec![0_u8; length];
    reader.read_exact(&mut got).expect("read");
    for (index, byte) in got.iter().enumerate() {
        assert_eq!(*byte, byte_at(from + index), "byte at {}", from + index);
    }
}

/// What a read of `length` bytes at `from` answers,
/// on a thread of its own,
/// or nothing when it has not answered within `limit`.
fn read_within(
    held: &HeldFile,
    from: usize,
    length: usize,
    limit: Duration,
) -> Option<std::io::Result<Vec<u8>>> {
    let mut reader = held.leading_reader();
    let (answered, answer) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        reader.seek(SeekFrom::Start(from as u64)).expect("seek");
        let mut got = vec![0_u8; length];
        let outcome = reader.read_exact(&mut got);
        // The test may have stopped listening.
        let _ = answered.send(outcome.map(|()| return got));
    });
    return answer.recv_timeout(limit).ok();
}

/// How often the drive was asked for the piece that starts at `from`.
fn reads_of(
    drive: &Pretended,
    from: usize,
) -> usize {
    return drive
        .reads()
        .iter()
        .filter(|offset| return **offset == from as u64)
        .count();
}

/// A file of ten pieces and a half.
const LENGTH: usize = PIECE_BYTES * 10 + PIECE_BYTES / 2;
/// Room for more than that file.
const AMPLE: usize = LENGTH * 2;

#[test]
fn every_reader_takes_the_same_bytes_and_the_drive_gives_them_once() {
    let drive = Pretended::new(LENGTH);
    let held = drive.held(AMPLE);
    let mut leading = held.leading_reader();
    let mut second = held.reader();
    let mut third = held.reader();
    check_bytes(&mut second, PIECE_BYTES * 7, 100);
    check_bytes(&mut leading, 0, LENGTH);
    check_bytes(&mut third, 0, LENGTH);
    check_bytes(&mut second, 3, 100);
    let mut reads = drive.reads();
    reads.sort_unstable();
    let pieces: Vec<u64> = (0..11)
        .map(|index| return index * PIECE_BYTES as u64)
        .collect();
    assert_eq!(reads, pieces, "each piece is read from the drive once");
}

#[test]
fn a_reader_waits_only_for_the_piece_it_needs() {
    let drive = Pretended::new(LENGTH);
    drive.set(1, false);
    let held = drive.held(AMPLE);
    check_bytes(&mut held.leading_reader(), 0, 10);
    assert_eq!(drive.reads(), vec![0], "the first bytes needed one read");
    assert_eq!(held.readiness(PIECE_BYTES), Readiness::Waiting);
    drive.set(usize::MAX, false);
}

#[test]
fn a_seek_reads_its_place_first_and_the_rest_afterwards() {
    let drive = Pretended::new(LENGTH);
    drive.set(0, false);
    let held = drive.held(AMPLE);
    let mut leading = held.leading_reader();
    // The place of the leading reader moves before the drive answers anything.
    leading
        .seek(SeekFrom::Start(PIECE_BYTES as u64 * 6))
        .expect("seek");
    drive.set(usize::MAX, false);
    check_bytes(&mut leading, PIECE_BYTES * 6, 10);
    wait_until("the held file is whole", || return held.is_whole());
    let reads = drive.reads();
    let place = PIECE_BYTES as u64 * 6;
    // The first read may already have been under way for byte 0 when the seek came.
    let at = reads
        .iter()
        .position(|offset| return *offset == place)
        .expect("the place was read");
    assert!(at <= 1, "the place is read first: {reads:?}");
    assert_eq!(reads.len(), 11, "and each piece once");
    // What lies ahead of the place comes before what lies behind it.
    let last = reads
        .iter()
        .position(|offset| return *offset == PIECE_BYTES as u64 * 10)
        .expect("the last piece");
    let behind = reads
        .iter()
        .position(|offset| return *offset == PIECE_BYTES as u64)
        .expect("the second piece");
    assert!(last < behind, "{reads:?}");
    // Back to a place that is there: no further read.
    check_bytes(&mut leading, 0, 10);
    assert_eq!(drive.reads().len(), 11);
}

#[test]
fn a_drive_that_stops_answering_is_not_noticed_while_bytes_are_ahead() {
    let drive = Pretended::new(LENGTH);
    let held = drive.held(AMPLE);
    wait_until("the held file is whole", || return held.is_whole());
    drive.set(0, true);
    assert_eq!(held.readiness(PIECE_BYTES), Readiness::Ready);
    check_bytes(&mut held.leading_reader(), 0, LENGTH);
}

#[test]
fn a_failed_read_is_tried_again_and_what_is_there_stays() {
    let drive = Pretended::new(LENGTH);
    drive.set(2, false);
    let held = drive.held(AMPLE);
    wait_until("the held bytes reach two pieces", || {
        return held.held_bytes() == PIECE_BYTES * 2;
    });
    drive.set(usize::MAX, true);
    let mut leading = held.leading_reader();
    check_bytes(&mut leading, 0, PIECE_BYTES * 2);
    let mut beyond = [0_u8; 1];
    assert!(
        leading.read(&mut beyond).is_err(),
        "a read that fails is told"
    );
    assert_eq!(held.readiness(PIECE_BYTES), Readiness::Failing);
    // One read succeeds again: the drive no longer counts as failing, though more is to come.
    drive.set(1, false);
    wait_until("the held bytes reach three pieces", || {
        return held.held_bytes() == PIECE_BYTES * 3;
    });
    assert_eq!(held.readiness(PIECE_BYTES * 3), Readiness::Waiting);
    drive.set(usize::MAX, false);
    wait_until("the held file is whole", || return held.is_whole());
    assert_eq!(held.readiness(PIECE_BYTES), Readiness::Ready);
    check_bytes(&mut leading, 0, LENGTH);
}

#[test]
fn a_small_room_keeps_what_lies_ahead_and_gives_the_right_bytes() {
    let drive = Pretended::new(LENGTH);
    let room = PIECE_BYTES * 4;
    let held = drive.held(room);
    let mut leading = held.leading_reader();
    for start in 0..10 {
        check_bytes(&mut leading, start * PIECE_BYTES, PIECE_BYTES);
        assert!(held.held_bytes() <= room, "held {}", held.held_bytes());
    }
    // Far ahead of the place leading, another reader is served and the room holds.
    check_bytes(&mut held.reader(), 0, 100);
    wait_until("the held bytes fit the room", || {
        return held.held_bytes() <= room;
    });
    assert!(!held.is_whole());
}

#[test]
fn a_filled_room_leaves_the_reading_thread_nothing_to_read() {
    let drive = Pretended::new(LENGTH);
    drive.set(0, false);
    let held = drive.held(PIECE_BYTES * 4);
    wait_until("the file is open", || return held.stamp().is_some());
    assert!(
        !held.has_nothing_to_read(),
        "the first piece is still wanted"
    );
    drive.set(usize::MAX, false);
    wait_until("the room is full", || {
        return held.held_bytes() == PIECE_BYTES * 3;
    });
    wait_until("the reading thread has nothing to read", || {
        return held.has_nothing_to_read();
    });
    assert!(!held.is_whole(), "the room is smaller than the file");
    held.allow(AMPLE, true);
    wait_until("the held file is whole", || return held.is_whole());
    assert!(
        held.has_nothing_to_read(),
        "a whole file has nothing left to read"
    );
}

#[test]
fn a_file_that_no_longer_comes_first_reads_only_what_is_asked() {
    let drive = Pretended::new(LENGTH);
    drive.set(1, false);
    let held = drive.held(AMPLE);
    wait_until("the held bytes reach one piece", || {
        return held.held_bytes() == PIECE_BYTES;
    });
    held.allow(AMPLE, false);
    drive.set(usize::MAX, false);
    check_bytes(&mut held.reader(), PIECE_BYTES * 5, 10);
    std::thread::sleep(Duration::from_millis(50));
    // At most the read that was under way when it was told, and the one asked for.
    assert!(drive.reads().len() <= 3, "{:?}", drive.reads());
}

#[test]
fn another_room_alone_does_not_start_the_reading_ahead_again() {
    let drive = Pretended::new(LENGTH);
    drive.set(1, false);
    let held = drive.held(AMPLE);
    wait_until("the held bytes reach one piece", || {
        return held.held_bytes() == PIECE_BYTES;
    });
    held.allow(AMPLE, false);
    let smaller = AMPLE - PIECE_BYTES;
    held.set_room_bytes(smaller);
    assert_eq!(held.room_bytes(), smaller);
    assert!(
        held.has_nothing_to_read(),
        "a file that stopped reading ahead stays stopped"
    );
    held.allow(smaller, true);
    assert!(
        !held.has_nothing_to_read(),
        "the missing pieces are wanted once it reads ahead again"
    );
}

#[test]
fn a_file_changed_in_the_middle_is_not_mixed_with_its_older_bytes() {
    let drive = Pretended::new(LENGTH);
    drive.set(2, false);
    let held = drive.held(AMPLE);
    wait_until("the held bytes reach two pieces", || {
        return held.held_bytes() == PIECE_BYTES * 2;
    });
    {
        let mut book = drive.book.0.lock().expect("book");
        book.version = 2;
        book.bytes.fill(0);
    }
    drive.set(usize::MAX, false);
    wait_until("the held file is spent", || return held.is_spent());
    assert_eq!(
        held.held_bytes(),
        PIECE_BYTES * 2,
        "nothing of the new file was taken"
    );
    let mut leading = held.leading_reader();
    check_bytes(&mut leading, 0, PIECE_BYTES * 2);
    let mut beyond = [0_u8; 1];
    assert!(leading.read(&mut beyond).is_err());
}

#[test]
fn a_file_that_does_not_open_says_so() {
    let held = HeldFile::start(
        Box::new(|| return Err(Error::from(ErrorKind::NotFound))),
        AMPLE,
        Box::new(|| return Box::new(())),
    );
    let failure = held.leading_reader().size().expect_err("no file");
    assert_eq!(failure.kind(), ErrorKind::NotFound);
}

#[test]
fn a_file_without_a_reading_thread_fails_and_does_not_keep_its_reader_waiting() {
    let shared = Arc::new(held_pieces::Shared::new(AMPLE));
    // No system gives a stack of half the address space, so this thread never starts.
    reading_thread::spawn_from(
        std::thread::Builder::new().stack_size(usize::MAX / 2),
        Arc::clone(&shared),
        Box::new(|| return Err(Error::from(ErrorKind::NotFound))),
        Box::new(|| return Box::new(())),
    );
    assert!(shared.lock().spent.is_some(), "the refusal is recorded");
}

#[test]
fn the_reading_stops_and_the_drive_is_closed_when_nobody_holds_the_file() {
    let drive = Pretended::new(LENGTH);
    drive.set(1, false);
    // A room too small for the file, so that the thread would sleep with its drive open.
    let held = drive.held(PIECE_BYTES * 4);
    wait_until("the held bytes reach one piece", || {
        return held.held_bytes() == PIECE_BYTES;
    });
    let weak = held.downgrade();
    drop(held);
    assert!(weak.upgrade().is_none());
    drive.set(usize::MAX, false);
    // The thread's copy of the drive goes away: only the test's pointer to the book is left.
    wait_until("the reading thread lets its drive go", || {
        return Arc::strong_count(&drive.book) == 1;
    });
}

#[test]
fn a_whole_file_closes_its_drive() {
    let drive = Pretended::new(LENGTH);
    let held = drive.held(AMPLE);
    wait_until("the held file is whole", || return held.is_whole());
    wait_until("the reading thread lets its drive go", || {
        return Arc::strong_count(&drive.book) == 1;
    });
    check_bytes(&mut held.reader(), 0, LENGTH);
}

#[test]
fn the_sign_is_up_while_there_is_something_to_read_and_down_afterwards() {
    let drive = Pretended::new(LENGTH);
    drive.set(1, false);
    // Whoever holds a clone of the pointer holds the sign up.
    let sign = Arc::new(());
    let raised = Arc::clone(&sign);
    let held = drive.held_under(
        AMPLE,
        Box::new(move || return Box::new(Arc::clone(&raised))),
    );
    // Two pointers are this test's and the function's; a third one is the raised sign.
    wait_until("the held bytes reach one piece", || {
        return held.held_bytes() == PIECE_BYTES;
    });
    wait_until("the sign is raised", || {
        return Arc::strong_count(&sign) == 3;
    });
    drive.set(usize::MAX, false);
    wait_until("the held file is whole", || return held.is_whole());
    wait_until("the sign is down", || return Arc::strong_count(&sign) < 3);
}

/// A click starts to read a song ahead,
/// and opening it takes a round trip to the drive:
/// another reader that asks for its own next piece only while the sign is down gets none in that time.
#[test]
fn no_other_reader_takes_a_piece_while_the_song_is_being_opened() {
    let drive = Pretended::new(LENGTH);
    // Whoever holds a clone of the pointer holds the sign up.
    let sign = Arc::new(());
    let raised = Arc::clone(&sign);
    let other_reads = Arc::new(Mutex::new(0_usize));
    let (seen, counted) = (Arc::clone(&sign), Arc::clone(&other_reads));
    let held = HeldFile::start(
        Box::new(move || {
            // Two pointers are the test's and the raising function's; this one is this closure's.
            // With no more than these the sign is down, and the other reader takes its piece.
            if Arc::strong_count(&seen) == 3 {
                *counted.lock().expect("counted") += 1;
            }
            return Ok(Box::new(drive) as Box<dyn Drive>);
        }),
        AMPLE,
        Box::new(move || return Box::new(Arc::clone(&raised))),
    );
    wait_until("the held file is whole", || return held.is_whole());
    assert_eq!(
        *other_reads.lock().expect("counted"),
        0,
        "another reader read while the song was opened"
    );
}

/// Letting a file go closes it for every holder of it:
/// held bytes can still be read and others are an error.
#[test]
fn a_file_that_is_let_go_is_read_no_more() {
    let drive = Pretended::new(LENGTH);
    drive.set(1, false);
    let held = drive.held(AMPLE);
    let mut reader = held.reader();
    check_bytes(&mut reader, 0, 10);
    held.let_go();
    assert!(held.is_spent());
    check_bytes(&mut reader, 0, 10);
    reader
        .seek(SeekFrom::Start(PIECE_BYTES as u64 * 5))
        .expect("seek");
    let mut one = [0_u8; 1];
    assert!(
        reader.read(&mut one).is_err(),
        "no more of the file is read"
    );
}

#[test]
fn a_piece_known_to_fail_answers_a_read_at_once_without_asking_the_drive_again() {
    let drive = Pretended::new(LENGTH);
    drive.fail(PIECE_BYTES as u64 * 5, 0);
    let held = drive.held(AMPLE);
    held.allow(AMPLE, false);
    let from = PIECE_BYTES * 7;
    let first = read_within(&held, from, 100, A_HANG).expect("an answer");
    assert!(first.is_err(), "a piece that cannot be read is told");
    assert!(
        reads_of(&drive, from) >= 3,
        "it was given more than one try"
    );
    // The drive now answers nothing, so a reader that waited for another try would wait for ever.
    drive.set(0, false);
    let again = read_within(&held, from, 100, A_HANG).expect("an answer at once");
    assert!(again.is_err());
    assert_eq!(held.readiness(100), Readiness::Failing);
    drive.set(usize::MAX, false);
}

#[test]
fn a_read_that_fails_once_or_twice_and_then_works_reaches_no_reader() {
    for failures in [1, 2] {
        let drive = Pretended::new(LENGTH);
        drive.fail(u64::MAX, failures);
        let held = drive.held(AMPLE);
        held.allow(AMPLE, false);
        let got = read_within(&held, 0, 100, A_HANG).expect("an answer");
        assert_eq!(
            got.expect("the hiccup is not told").len(),
            100,
            "after {failures} failures"
        );
        assert_eq!(reads_of(&drive, 0), failures + 1);
    }
}

#[test]
fn a_reader_of_another_piece_does_not_wait_out_the_pause_of_a_failing_one() {
    let drive = Pretended::new(LENGTH);
    drive.fail(PIECE_BYTES as u64 * 5, 0);
    let held = drive.held(AMPLE);
    // Read ahead: the pieces before the fifth arrive, then the fifth fails again and again.
    let failing = PIECE_BYTES * 5;
    // After five tries the pauses between them have grown to their longest, one second.
    wait_until("the failing piece is tried five times", || {
        return reads_of(&drive, failing) >= 5;
    });
    let ended_before = held.handle.shared.lock().pauses_ended_early;
    let got = read_within(&held, PIECE_BYTES * 9, 100, A_HANG).expect("an answer");
    assert!(got.is_err(), "the ninth piece cannot be read either");
    assert!(
        held.handle.shared.lock().pauses_ended_early > ended_before,
        "the failing piece's pause was waited out instead of ended by the other reader"
    );
}

#[test]
fn a_refused_piece_that_is_not_read_ahead_is_tried_again_until_the_drive_is_back() {
    let drive = Pretended::new(LENGTH);
    drive.fail(PIECE_BYTES as u64 * 5, 0);
    let held = drive.held(AMPLE);
    held.allow(AMPLE, false);
    // A reader that is not the leading one leaves no trace of its place once it was refused.
    let mut reader = held.reader();
    reader
        .seek(SeekFrom::Start(PIECE_BYTES as u64 * 7))
        .expect("seek");
    assert!(reader.read(&mut [0_u8; 100]).is_err());
    assert_eq!(held.held_bytes(), 0);
    drive.fail(u64::MAX, 0);
    // Nobody asks: the thread goes on trying by itself.
    wait_until("the held bytes reach one piece", || {
        return held.held_bytes() == PIECE_BYTES;
    });
    check_bytes(&mut reader, PIECE_BYTES * 7, 100);
}

#[test]
fn a_drive_slow_to_refuse_is_told_once_its_tries_took_about_a_second() {
    // A slow refusal is not tried three times once its tries took a second or more.
    // Three tries of the first would take 3.9 s and of the second 2.1 s.
    for (refusal, most_tries) in [(1200, 1), (600, 2)] {
        let drive = Pretended::new(LENGTH);
        drive.book.0.lock().expect("book").refusal_takes = Duration::from_millis(refusal);
        drive.fail(0, 0);
        let held = drive.held(AMPLE);
        let got = read_within(&held, 0, 100, A_HANG).expect("an answer");
        assert!(got.is_err(), "a piece that cannot be read is told");
        let tries = reads_of(&drive, 0);
        assert!(
            tries <= most_tries,
            "a refusal of {refusal} ms was tried {tries} times"
        );
    }
}

/// On a slow drive that readers share,
/// a reader that does not come first is answered only when the leading one has a reserve ahead,
/// and then at once:
/// its place far in the file does not make the drive jump while the sound has little to go on.
#[test]
fn another_reader_waits_until_the_leading_one_has_a_reserve() {
    let delay = Duration::from_millis(20);
    let far = PIECE_BYTES * 9;
    let reserve = usize::try_from(held_pieces::PIECES_BEFORE_OTHERS).expect("small");
    let drive = Pretended::new(LENGTH);
    drive.set(0, false);
    drive.book.0.lock().expect("book").delay = delay;
    let held = drive.held(AMPLE);
    let mut other = held.reader();
    let (answered_tx, answered_rx) = std::sync::mpsc::channel();
    let asking = std::thread::spawn(move || {
        check_bytes(&mut other, far, 10);
        let _ignored = answered_tx.send(Instant::now());
    });
    // The first read is still waiting for its permit, so the ask is there before anything was read.
    wait_until("a reader wants a piece", || {
        return !held.handle.shared.lock().wanted.is_empty();
    });
    let asked = Instant::now();
    drive.set(usize::MAX, false);
    let answered = answered_rx
        .recv_timeout(A_HANG)
        .expect("the other reader answers");
    let _ignored = asking.join();
    let waited = answered.duration_since(asked);
    let reads = drive.reads();
    let place = reads
        .iter()
        .position(|offset| return *offset == far as u64)
        .expect("read");
    assert_eq!(place, reserve, "pieces read before the far one: {reads:?}");
    // It waited for the reserve and its own piece, and not for the rest of the file.
    assert!(waited >= delay * 9, "{waited:?}");
}

/// A room too small for the reserve still answers the other reader.
#[test]
fn a_small_room_still_answers_another_reader() {
    let drive = Pretended::new(LENGTH);
    let held = drive.held(PIECE_BYTES * FEWEST_PIECES);
    check_bytes(&mut held.reader(), PIECE_BYTES * 9, 10);
}

/// An interruptible reader's wait for the file's size can be ended,
/// and the file still opens later.
#[test]
fn an_interruptible_reader_ends_its_wait_for_size_and_the_file_goes_on() {
    let (opened_out, opened) = std::sync::mpsc::channel::<()>();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let held = HeldFile::start(
        Box::new(move || {
            let _ = opened_out.send(());
            let _ = released.recv_timeout(A_HANG);
            return Ok(Box::new(Pretended::new(100)) as Box<dyn Drive>);
        }),
        AMPLE,
        Box::new(|| return Box::new(())),
    );
    opened.recv_timeout(A_HANG).expect("the opener started");
    let (answered_out, answered) = std::sync::mpsc::channel();
    let waiting = held.clone();
    std::thread::spawn(move || {
        let outcome = waiting.leading_reader_that_can_be_interrupted().size();
        let _ = answered_out.send(outcome);
    });
    held.interrupt_waiting_readers();
    let failure = answered
        .recv_timeout(A_HANG)
        .expect("the wait ended")
        .expect_err("the wait was ended");
    assert_eq!(failure.kind(), ErrorKind::WouldBlock);
    assert!(!held.is_spent(), "the file is not spent");
    let _ = release.send(());
    held.let_readers_wait_again();
    assert_eq!(
        held.leading_reader_that_can_be_interrupted()
            .size()
            .expect("the size later"),
        100
    );
}

/// Ending a wait wakes only readers that can be interrupted;
/// the file stays whole and usable.
#[test]
fn an_interruptible_reader_ends_its_wait_for_a_piece_and_an_ordinary_reader_waits_on() {
    let drive = Pretended::new(LENGTH);
    drive.set(1, false);
    let held = drive.held(AMPLE);
    wait_until("the held bytes reach one piece", || {
        return held.held_bytes() == PIECE_BYTES;
    });
    let (ordinary_out, ordinary) = std::sync::mpsc::channel();
    let ordinary_held = held.clone();
    std::thread::spawn(move || {
        let mut reader = ordinary_held.reader();
        reader
            .seek(SeekFrom::Start(PIECE_BYTES as u64 * 7))
            .expect("seek");
        let mut into = [0_u8; 10];
        let outcome = reader
            .read(&mut into)
            .map(|given| return into[..given].to_vec());
        let _ = ordinary_out.send(outcome);
    });
    wait_until("a reader wants the seventh piece", || {
        return held
            .handle
            .shared
            .lock()
            .wanted
            .iter()
            .any(|(index, _)| return *index == 7);
    });
    let (ended_out, ended) = std::sync::mpsc::channel();
    let interrupted_held = held.clone();
    std::thread::spawn(move || {
        let mut reader = interrupted_held.leading_reader_that_can_be_interrupted();
        reader
            .seek(SeekFrom::Start(PIECE_BYTES as u64 * 5))
            .expect("seek");
        let mut into = [0_u8; 10];
        let outcome = reader.read(&mut into);
        let _ = ended_out.send(outcome);
    });
    wait_until("the leading reader wants the fifth piece", || {
        return held
            .handle
            .shared
            .lock()
            .wanted
            .iter()
            .any(|(index, leading)| return *index == 5 && *leading);
    });
    held.interrupt_waiting_readers();
    let failure = ended
        .recv_timeout(A_HANG)
        .expect("the wait ended")
        .expect_err("the wait was ended");
    assert_eq!(failure.kind(), ErrorKind::WouldBlock);
    assert!(!held.is_spent(), "the file is not spent");
    assert!(
        ordinary.recv_timeout(Duration::from_millis(20)).is_err(),
        "an ordinary reader still waits"
    );
    drive.set(usize::MAX, false);
    let got = ordinary
        .recv_timeout(A_HANG)
        .expect("the ordinary reader answered")
        .expect("the bytes");
    let expected: Vec<u8> = (0..10)
        .map(|index| return byte_at(PIECE_BYTES * 7 + index))
        .collect();
    assert_eq!(got, expected);
    held.let_readers_wait_again();
    check_bytes(&mut held.reader(), PIECE_BYTES * 5, 10);
}
