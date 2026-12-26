//! The pieces of one measuring song follow each other on imitated storage:
//! a card that pays for every change of file,
//! a drive that answers at once with a decoder that takes time,
//! music asked for in the middle,
//! and readers that hang,
//! end early or pause with their memory full.
//!
//! Counts stand where a count can show the answer;
//! the timing tests use the imitated delays in turns over three rounds.

/// Import the turns a measuring read takes.
/// What:
///     `ReadingTurns` is the shared order of both jobs' measuring reads.
///     Its siblings are the `Turn` one reader holds and `TakingTurns`,
/// which wraps a file.
/// Why:
///     The tests drive readers through these turns and ask whether music goes first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReadingTurns } from './measuring_reads_take_turns';
/// ```
use super::{
    ReadingTurns,
    STALLED_AFTER,
    TakingTurns,
};
/// Import the real invented WAV files and the held-file reader.
/// What:
///     `wav_track` makes a WAV file of given samples and returns it open;
///     `hold_drive` reads a `Drive` ahead into memory.
/// Why:
///     Songs are invented bytes on a real file and a playing song is held the way the player holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wav_track } from './engine_worker/test_output';
/// import { hold_drive } from './read_ahead';
/// ```
use crate::{
    engine_worker::test_output::wav_track,
    read_ahead::hold_drive,
};
/// Import the drive the held file reads from and the piece size it asks in.
/// What:
///     `Drive` is what a held file reads pieces through;
///     `Stamp` is a file's size and time of change;
///     `HeldFile` is a file read into memory ahead of its decoder.
///     Their siblings are `HeldReader` and `HeldSource`,
/// which read the held bytes.
/// Why:
///     The imitated card is a `Drive` and the playing song is held in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Drive, HeldFile, Stamp } from 'monochromatic-file-read-ahead';
/// ```
use monochromatic_file_read_ahead::{
    Drive,
    HeldFile,
    Stamp,
};
/// Import the standard library's file type.
/// What:
///     `File` is an open file of the operating system.
///     Its sibling `OwnedFd` is the bare descriptor without the file's operations.
/// Why:
///     Each imitated file reads the bytes of one real invented song file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.openSync returns a number
/// ```
use std::fs::File;
/// Import the positioned read of a file.
/// What:
///     `FileExt` is the Unix trait whose `read_at` reads a piece at a byte offset.
///     Its sibling `Read` reads at the moving cursor.
/// Why:
///     The drive returns the invented song's bytes for each piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fs.readSync(fd, buffer, 0, length, position)
/// ```
use std::os::unix::fs::FileExt;
/// Import shared ownership and the tools threads wait on.
/// What:
///     `Arc` shares one value between threads;
///     `Barrier` starts threads together;
///     `Condvar` sleeps a thread and wakes it;
///     `Mutex` lets one thread at a time use a value;
///     `mpsc` is the multi-producer channel.
///     Their siblings are `Rc` (one thread only),
/// a plain flag,
/// and a single-producer channel.
/// Why:
///     Readers run on threads,
/// the card serves one read at a time and threads tell the test they started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: shared references, promises and MessageChannel
/// ```
use std::sync::{
    Arc,
    Barrier,
    Condvar,
    Mutex,
    mpsc,
};
/// Import the time types.
/// What:
///     `Instant` is a moment that only moves forward;
///     `Duration` is a span between two moments.
///     Their siblings are `SystemTime` (may go back) and `u64` milliseconds.
/// Why:
///     A test bounds its waits and measures a card's time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now() and milliseconds as numbers
/// ```
use std::time::{
    Duration,
    Instant,
};

/// How long a test waits for something that has to come.
use crate::music_folder_cache_tests::A_HANG;

/// Songs the set holds.
const SONGS: usize = 8;
/// Pieces one song is read in.
const PIECES: usize = 32;
/// Bytes in one read piece.
const PIECE_BYTES: usize = 1024;
/// Time the imitated card takes for one read.
const ONE_READ: Duration = Duration::from_millis(3);
/// A reader's work between two pieces,
/// shorter than the millisecond a reader keeps its turn without asking.
/// It lets a waiting reader go first in the old order of one turn per read.
const BETWEEN_PIECES: Duration = Duration::from_micros(100);
/// The file id of the playing song on the imitated card.
const PLAYING_SONG: usize = SONGS;
/// Room the playing song is held in,
/// larger than its whole invented file.
const PLAYING_ROOM: usize = 4 * 1024 * 1024;
/// How often a poll looks whether a condition came true.
const LOOK: Duration = Duration::from_millis(2);
/// How many readers the wide case uses.
const FOUR_READERS: usize = 4;
/// File changes a hang may add.
const HANG_SWITCHES: usize = 2;
/// File changes a full memory may add.
const FULL_MEMORY_SWITCHES: usize = 2;

/// A stalled read shortened to a hundredth of [`STALLED_AFTER`].
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stalledSoon = STALLED_AFTER / 100;
/// ```
fn stalled_soon() -> Duration {
    return STALLED_AFTER / 100;
}

/// Wait until `done` answers true,
/// bounded by [`A_HANG`].
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function until(what: string, done: () => boolean): void {
///   const start = performance.now();
///   while (!done()) {
///     if (performance.now() - start >= A_HANG) throw new Error('never saw ' + what);
///     sleep(LOOK);
///   }
/// }
/// ```
fn until(
    what: &str,
    done: impl FnMut() -> bool,
) {
    let start = Instant::now();
    let mut check = done;
    // What:     `while !check()` repeats until the closure answers true.
    // Why:      a test waits for an observable state instead of a fixed extra delay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (!check()) { ... }
    // ```
    while !check() {
        assert!(start.elapsed() < A_HANG, "never saw {what}");
        std::thread::sleep(LOOK);
    }
}

/// What the imitated card has seen.
#[derive(Default)]
struct Seen {
    /// For each read in arrival order,
    /// whether a measuring reader asked it.
    asked: Vec<bool>,
    /// How many of them have been served.
    served: usize,
    /// The file served last,
    /// or nothing before the first read.
    open_file: Option<usize>,
    /// How many times the card changed file between reads.
    changes: usize,
    /// For each playing read:
    /// how many measuring reads were ahead of it.
    ahead: Vec<usize>,
}

/// An imitated drive that serves one read after another and counts file changes.
struct Card {
    /// What the card has seen,
    /// under one lock.
    seen: Mutex<Seen>,
    /// Wakes the reader of the next piece.
    served: Condvar,
    /// Time one piece takes;
    /// zero when a count is all the test needs.
    read_time: Duration,
    /// Time changing file takes;
    /// zero when a count is all the test needs.
    change_time: Duration,
}

/// Making a card with or without its imitated delays.
impl Card {
    /// A card that takes `read_time` per piece and `change_time` per change of file.
    fn new(
        read_time: Duration,
        change_time: Duration,
    ) -> Arc<Self> {
        return Arc::new(Self {
            seen: Mutex::new(Seen::default()),
            served: Condvar::new(),
            read_time,
            change_time,
        });
    }

    /// A card whose reads and changes cost only counts.
    fn counting() -> Arc<Self> {
        // What:     `Duration::ZERO` is a span of no time.
        // Why:      a count test waits on no real delay.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Card.new(0, 0);
        // ```
        return Self::new(Duration::ZERO, Duration::ZERO);
    }

    /// Takes the read of `file` into the queue and waits for its place.
    /// Answers whether it changed the file.
    fn begin_read(
        &self,
        file: usize,
        measuring: bool,
    ) -> bool {
        let mut seen = self.seen.lock().expect("the card's record");
        let mine = seen.asked.len();
        if !measuring {
            // What:     `[..]` takes the reads not yet served, and `filter` + `count` counts measuring ones.
            // Why:      a playing read waits behind at most the measuring reads already in flight.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // seen.ahead.push(seen.asked.slice(seen.served).filter(a => a.measuring).length);
            // ```
            let ahead = seen.asked[seen.served..]
                .iter()
                .filter(|asked_measuring| return **asked_measuring)
                .count();
            seen.ahead.push(ahead);
        }
        seen.asked.push(measuring);
        // What:     `while` with `Condvar::wait` sleeps until this reader's number is the one served.
        // Why:      one card answers one read at a time, in the order asked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (seen.served !== mine) seen = await card.served(seen);
        // ```
        while seen.served != mine {
            seen = self.served.wait(seen).expect("the card's record");
        }
        // What:     `Some(file)` wraps the file id as the last file served.
        // Why:      a read of another file after it is a change the card pays for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const changed = seen.openFile !== file;
        // ```
        let changed = seen.open_file != Some(file);
        if changed {
            seen.changes += 1;
            seen.open_file = Some(file);
        }
        return changed;
    }

    /// Lets the next read in the queue be served.
    fn end_read(&self) {
        let mut seen = self.seen.lock().expect("the card's record");
        seen.served += 1;
        self.served.notify_all();
    }

    /// How many times the card changed file between reads.
    fn changes(&self) -> usize {
        return self.seen.lock().expect("the card's record").changes;
    }

    /// The most measuring reads that stood ahead of one playing read.
    fn most_ahead(&self) -> usize {
        let seen = self.seen.lock().expect("the card's record");
        return seen.ahead.iter().copied().max().unwrap_or(0);
    }

    /// Measuring reads that were served between the first and last read of the playing song.
    fn measuring_during_playing(&self) -> usize {
        let seen = self.seen.lock().expect("the card's record");
        // What:     `position` finds the first playing read.
        // Why:      measuring reads after it and before the last one ran while the song was read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = seen.asked.findIndex(a => !a.measuring);
        // ```
        let Some(first) = seen.asked.iter().position(|measuring| return !*measuring) else {
            return 0;
        };
        // What:     `rposition` finds the last playing read.
        // Why:      the slice between the first and last playing read holds the reads that ran during it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const last = seen.asked.findLastIndex(a => !a.measuring);
        // ```
        let Some(last) = seen.asked.iter().rposition(|measuring| return !*measuring) else {
            return 0;
        };
        return seen.asked[first..last]
            .iter()
            .filter(|measuring| return **measuring)
            .count();
    }

    /// How many reads have been served.
    fn served(&self) -> usize {
        return self.seen.lock().expect("the card's record").served;
    }
}

/// One file of the imitated card.
struct CardFile {
    /// The invented song's bytes.
    file: Arc<File>,
    /// The card that serves its reads.
    card: Arc<Card>,
    /// Which file this is on the card.
    id: usize,
    /// Whether a measuring reader reads it.
    measuring: bool,
}

/// Reading one file of the card.
impl Drive for CardFile {
    /// As the system says about the open file,
    /// which is no read of its bytes.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        // What:     `Ok(Stamp::of(&metadata))` wraps the file's size and time in a success answer.
        // Why:      a held file asks for a stamp before and after each piece.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Stamp.of(statSync(file));
        // ```
        return Ok(Stamp::of(&self.file.metadata()?));
    }

    /// One piece at `offset`,
    /// served through the card's queue.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        let changed = self.card.begin_read(self.id, self.measuring);
        // What:     `if changed` runs only when this read changed the card's file.
        // Why:      a card that pays for a change pays it here, when timing tests ask it to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (changed) await sleep(card.change_time);
        // ```
        if changed && !self.card.change_time.is_zero() {
            std::thread::sleep(self.card.change_time);
        }
        if !self.card.read_time.is_zero() {
            std::thread::sleep(self.card.read_time);
        }
        // What:     `FileExt::read_at(&*self.file, ...)` reads bytes at `offset` without moving a cursor.
        // Why:      a held file asks for pieces at places of its choosing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const got = fs.readSync(file.fd, into, 0, into.length, offset);
        // ```
        let got = FileExt::read_at(&*self.file, into, offset);
        self.card.end_read();
        return got;
    }
}

/// The old order:
/// one turn for every single read,
/// as before a reader kept the drive.
struct APieceAtATurn<F> {
    /// The file read.
    file: F,
    /// The turns each piece takes.
    turns: Arc<ReadingTurns>,
}

/// Reading in a turn for each piece.
impl<F: Drive> Drive for APieceAtATurn<F> {
    /// As the file says.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return self.file.stamp();
    }

    /// Takes a turn for this one read,
    /// then gives it back.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        // What:     `_turn` is the guard whose drop gives the turn back after the read.
        // Why:      this stands in for the order before a reader kept its turn between pieces.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const turn = this.turns.take();
        // try { return this.file.readAt(offset, into); } finally { turn.release(); }
        // ```
        let _turn = self.turns.take();
        return self.file.read_at(offset, into);
    }
}

/// One invented song file every CardFile shares.
fn invented_song() -> Arc<File> {
    // What:     `Arc::new(wav_track(...))` shares one open invented WAV file between threads.
    // Why:      every imitated file reads real invented music bytes without one temp file each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Shared(wavTrack(new Int16Array(500_000).fill(1000)));
    // ```
    return Arc::new(wav_track(&vec![1000_i16; 500_000]));
}

/// Reads every piece of one song through `drive`.
fn read_one_song(drive: &mut dyn Drive) {
    let mut piece = [0_u8; PIECE_BYTES];
    // What:     `for _ in 0..PIECES` repeats the body once for each piece of the song.
    // Why:      one reader asks the card for every piece of the song.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let piece = 0; piece < PIECES; piece += 1) drive.readAt(0, buffer);
    // ```
    for _ in 0..PIECES {
        drive.read_at(0, &mut piece).expect("the drive answers");
        // What:     `sleep(BETWEEN_PIECES)` rests the reader for a moment between pieces.
        // Why:      a reader's work between pieces lets a waiting reader ask, as decoding does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await new Promise((resolve) => setTimeout(resolve, 0));
        // ```
        std::thread::sleep(BETWEEN_PIECES);
    }
}

/// Wraps one song file in the reader of the chosen order.
fn reader_of(
    card: &Arc<Card>,
    file: &Arc<File>,
    song: usize,
    turns: &Arc<ReadingTurns>,
    before: bool,
) -> Box<dyn Drive> {
    let card_file = CardFile {
        file: Arc::clone(file),
        card: Arc::clone(card),
        id: song,
        measuring: true,
    };
    // What:     `if before` chooses the old per-read turn or the kept turn.
    // Why:      the timing tests measure both orders in turns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return before ? new APieceAtATurn(cardFile, turns) : new TakingTurns(cardFile, turns);
    // ```
    if before {
        return Box::new(APieceAtATurn {
            file: card_file,
            turns: Arc::clone(turns),
        });
    }
    return Box::new(TakingTurns::new(card_file, Arc::clone(turns)));
}

/// Reads `songs` with `readers` threads,
/// each thread taking its share in order.
fn read_songs_with(
    card: &Arc<Card>,
    file: &Arc<File>,
    turns: &Arc<ReadingTurns>,
    songs: &[usize],
    readers: usize,
    before: bool,
) {
    // What:     `Barrier::new(readers)` holds every reader until all have started.
    // Why:      the readers ask together, as they do when a sweep begins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = new Barrier(readers);
    // ```
    let start = Arc::new(Barrier::new(readers));
    let per_reader = songs.len() / readers;
    let mut handles = Vec::new();
    // What:     `for reader in 0..readers` starts one thread for each reader's share of the songs.
    // Why:      one, two and four readers read the same set of songs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let reader = 0; reader < readers; reader += 1) { ... }
    // ```
    for reader in 0..readers {
        let share = songs[reader * per_reader..(reader + 1) * per_reader].to_vec();
        let thread_card = Arc::clone(card);
        let thread_file = Arc::clone(file);
        let thread_turns = Arc::clone(turns);
        let gate = Arc::clone(&start);
        // What:     `move || { ... }` is a closure that takes its copies of the handles onto the thread.
        // Why:      each reader runs on a thread of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handles.push(thread(() => { ... })); // closest: new Worker
        // ```
        let handle = std::thread::spawn(move || {
            gate.wait();
            for song in share {
                let mut drive = reader_of(&thread_card, &thread_file, song, &thread_turns, before);
                read_one_song(drive.as_mut());
            }
        });
        handles.push(handle);
    }
    // What:     `join` waits for each reader thread to end.
    // Why:      the test judges the card's counts only after every reader finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const handle of handles) await handle.join();
    // ```
    for handle in handles {
        handle.join().expect("a reader ends");
    }
}

/// The songs a test reads.
fn songs() -> Vec<usize> {
    // What:     `collect` builds a `Vec` from the iterator 0..SONGS.
    // Why:      every test reads the same set of invented songs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Array.from({ length: SONGS }, (_, index) => index);
    // ```
    return (0..SONGS).collect();
}

/// One held playing song on `card`,
/// read ahead whole.
fn play_a_song(
    card: &Arc<Card>,
    file: &Arc<File>,
) -> HeldFile {
    let playing = CardFile {
        file: Arc::clone(file),
        card: Arc::clone(card),
        id: PLAYING_SONG,
        measuring: false,
    };
    // What:     `hold_drive(..., room).0` keeps the held file from the pair it answers.
    // Why:      the playing song raises what is heard while its thread reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = holdDrive(playing, undefined, PLAYING_ROOM).held;
    // ```
    let held = hold_drive(Box::new(playing), None, PLAYING_ROOM).0;
    until("the playing song is whole", || return held.is_whole());
    return held;
}

/// A gate a test opens to let a thread continue.
struct Gate {
    /// Whether the gate is open.
    open: Mutex<bool>,
    /// Wakes threads waiting for it.
    changed: Condvar,
}

/// Making,
/// opening and waiting on a gate.
impl Gate {
    /// A closed gate.
    fn closed() -> Arc<Self> {
        return Arc::new(Self {
            open: Mutex::new(false),
            changed: Condvar::new(),
        });
    }

    /// Opens it for every waiter.
    fn open(&self) {
        let mut open = self.open.lock().expect("the gate");
        *open = true;
        self.changed.notify_all();
    }

    /// Waits until the gate is open.
    fn wait(&self) {
        let mut open = self.open.lock().expect("the gate");
        // What:     `while !*open` dereferences the lock guard's boolean.
        // Why:      a spurious wake must not let the waiter through early.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (!open.value) open = await this.changed(open);
        // ```
        while !*open {
            open = self.changed.wait(open).expect("the gate");
        }
    }
}

/// A drive whose first read starts and then hangs until a gate opens.
struct HangingDrive {
    /// Tells the test the read started.
    started: mpsc::Sender<()>,
    /// Holds the read until the test lets it end.
    gate: Arc<Gate>,
}

/// One hanging read.
impl Drive for HangingDrive {
    /// No stamp is needed for a hanging read.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        // What:     `Ok(Stamp { size: 0, ... })` builds a zero stamp for a drive with no bytes.
        // Why:      the `Drive` trait requires a stamp answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { size: 0, modifiedNanos: 0 };
        // ```
        return Ok(Stamp {
            size: 0,
            modified_nanos: 0,
        });
    }

    /// Tells the test it started,
    /// then hangs.
    fn read_at(
        &mut self,
        _offset: u64,
        _into: &mut [u8],
    ) -> std::io::Result<usize> {
        // What:     `send(()).expect(...)` tells the test this read reached the drive.
        // Why:      the test starts the other readers after the hang has taken the turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.started.postMessage(undefined);
        // ```
        self.started.send(()).expect("the test listens");
        self.gate.wait();
        return Ok(0);
    }
}

/// A reader that reads `songs` on its own thread;
/// its receiver answers its wait time and processor time.
fn one_reader(
    card: &Arc<Card>,
    file: &Arc<File>,
    turns: &Arc<ReadingTurns>,
    songs: Vec<usize>,
) -> mpsc::Receiver<(Duration, Duration)> {
    let reader_card = Arc::clone(card);
    let reader_file = Arc::clone(file);
    let reader_turns = Arc::clone(turns);
    let (sender, receiver) = mpsc::channel();
    // What:     `move ||` runs the reader's songs on the new thread and sends back the two measured times.
    // Why:      the hang test shows a waiting reader costs no processor time worth naming.
    let _detached = std::thread::spawn(move || {
        let wall_start = Instant::now();
        let cpu_start = thread_cpu_time();
        for song in songs {
            let mut drive = reader_of(&reader_card, &reader_file, song, &reader_turns, false);
            read_one_song(drive.as_mut());
        }
        let _ignored = sender.send((wall_start.elapsed(), thread_cpu_time() - cpu_start));
    });
    return receiver;
}

/// Processor time this thread has used so far.
fn thread_cpu_time() -> Duration {
    // What:     `timespec { ... }` is a C record of whole seconds and nanoseconds the clock fills in.
    // Why:      `clock_gettime` writes the thread's processor time into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const time = { sec: 0, nsec: 0 };
    // ```
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // What:     `unsafe { libc::clock_gettime(...) }` calls the C clock for this thread's processor time.
    // Why:      a sleeping or waiting thread's processor time stays near zero while a spinning one grows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // No direct equivalent: performance.now() measures wall time, not this thread's CPU time.
    // ```
    let called = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut time) };
    assert_eq!(called, 0, "the thread's processor time is readable");
    let seconds = u64::try_from(time.tv_sec).expect("seconds are not negative");
    let nanos = u32::try_from(time.tv_nsec).expect("nanoseconds fit in 32 bits");
    return Duration::new(seconds, nanos);
}

#[test]
fn pieces_of_one_song_follow_each_other_with_four_readers() {
    let song_file = invented_song();
    let one_card = Card::counting();
    let one_turns = Arc::new(ReadingTurns::new(A_HANG));
    read_songs_with(&one_card, &song_file, &one_turns, &songs(), 1, false);
    let one_reader_changes = one_card.changes();

    let four_card = Card::counting();
    let four_turns = Arc::new(ReadingTurns::new(A_HANG).with_moment(A_HANG));
    read_songs_with(
        &four_card,
        &song_file,
        &four_turns,
        &songs(),
        FOUR_READERS,
        false,
    );
    let four_reader_changes = four_card.changes();

    assert!(
        four_reader_changes <= one_reader_changes,
        "four readers changed file {four_reader_changes} times where one changed it {one_reader_changes} times",
    );
}

#[test]
fn music_asked_for_in_the_middle_waits_behind_one_piece_at_most() {
    let song_file = invented_song();
    let baseline_card = Card::new(ONE_READ, Duration::ZERO);
    let baseline_turns = ReadingTurns::shared();
    read_songs_with(
        &baseline_card,
        &song_file,
        &baseline_turns,
        &songs(),
        1,
        false,
    );
    let one_reader_changes = baseline_card.changes();

    let music_card = Card::new(ONE_READ, Duration::ZERO);
    let music_turns = ReadingTurns::shared();
    let playing = Arc::clone(&music_card);
    let playing_file = Arc::clone(&song_file);
    let playing_turns = Arc::clone(&music_turns);
    // What:     `move ||` runs the reading set on a thread while the test asks for music in the middle.
    // Why:      the playing song starts after the readers have asked the card for a piece.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readers = thread(() => readSongsWith(card, file, turns, songs, 4, false));
    // ```
    let reading = std::thread::spawn(move || {
        read_songs_with(
            &playing,
            &playing_file,
            &playing_turns,
            &songs(),
            FOUR_READERS,
            false,
        );
    });
    until("a measuring read is served", || {
        return music_card.served() >= 1;
    });
    let held = play_a_song(&music_card, &song_file);
    reading.join().expect("the readers end");
    drop(held);

    assert!(
        music_card.most_ahead() <= 1,
        "music waited behind {} measuring reads",
        music_card.most_ahead(),
    );
    assert!(
        music_card.measuring_during_playing() <= 1,
        "{} measuring reads ran while the playing song was read",
        music_card.measuring_during_playing(),
    );
    assert!(
        music_card.changes() <= one_reader_changes * FOUR_READERS,
        "four readers with music changed file {} times against {one_reader_changes} with one reader",
        music_card.changes(),
    );
}

#[test]
fn a_hanging_reader_keeps_nobody_from_reading() {
    let file = invented_song();
    let card = Card::counting();
    let turns = Arc::new(ReadingTurns::new(stalled_soon()).with_moment(stalled_soon() / 10));
    let gate = Gate::closed();
    let (started_sender, started_receiver) = mpsc::channel();
    let hanging_turns = Arc::clone(&turns);
    let hanging_gate = Arc::clone(&gate);
    // What:     `move ||` starts the hanging reader, which takes the turn and blocks inside its read.
    // Why:      the other readers then wait behind a stalled read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hanging = thread(() => {
    //   const drive = new TakingTurns(new HangingDrive(started, gate), turns);
    //   drive.readAt(0, piece);
    // });
    // ```
    let hanging = std::thread::spawn(move || {
        let mut drive = TakingTurns::new(
            HangingDrive {
                started: started_sender,
                gate: hanging_gate,
            },
            hanging_turns,
        );
        let mut piece = [0_u8; PIECE_BYTES];
        drive.read_at(0, &mut piece).expect("the hanging read ends");
    });
    started_receiver
        .recv_timeout(A_HANG)
        .expect("the hanging read started");

    let baseline_card = Card::counting();
    let baseline_turns = Arc::new(ReadingTurns::new(stalled_soon()));
    read_songs_with(
        &baseline_card,
        &file,
        &baseline_turns,
        &songs()[..FOUR_READERS - 1],
        1,
        false,
    );
    let one_reader_changes = baseline_card.changes();

    let mut handles = Vec::new();
    // What:     `for song in 0..FOUR_READERS - 1` starts one reader for each of the other songs.
    // Why:      they wait behind the hanging read and must go on after it stalls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const song of [0, 1, 2]) handles.push(oneReader(card, file, turns, [song]));
    // ```
    for song in 0..FOUR_READERS - 1 {
        let reader_card = Arc::clone(&card);
        let reader_file = Arc::clone(&file);
        let reader_turns = Arc::clone(&turns);
        handles.push(one_reader(
            &reader_card,
            &reader_file,
            &reader_turns,
            vec![song],
        ));
    }
    let mut most_cpu = Duration::ZERO;
    let mut most_wall = Duration::ZERO;
    // What:     `for handle in handles` waits for each of the other readers to finish.
    // Why:      the hanging reader must not keep them from reading their songs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const handle of handles) { const [wall, cpu] = await handle.join(); ... }
    // ```
    for handle in handles {
        let (wall, cpu) = handle
            .recv_timeout(crate::music_folder_cache_tests::A_HANG)
            .expect("a reader ends");
        most_cpu = most_cpu.max(cpu);
        most_wall = most_wall.max(wall);
    }
    gate.open();
    hanging.join().expect("the hanging read ends");

    assert!(
        card.changes() <= one_reader_changes + HANG_SWITCHES,
        "the others changed file {} times against {one_reader_changes} with one reader",
        card.changes(),
    );
    assert!(
        most_cpu * 4 <= most_wall,
        "a waiting reader used {most_cpu:?} of processor time over {most_wall:?}",
    );
}

#[test]
fn a_reader_that_ends_early_lets_the_others_go_on() {
    let file = invented_song();
    let card = Card::counting();
    let turns = Arc::new(ReadingTurns::new(A_HANG).with_moment(A_HANG));

    let baseline_card = Card::counting();
    let baseline_turns = Arc::new(ReadingTurns::new(A_HANG));
    read_songs_with(
        &baseline_card,
        &file,
        &baseline_turns,
        &songs()[..FOUR_READERS],
        1,
        false,
    );
    let one_reader_changes = baseline_card.changes();

    let early_card = Arc::clone(&card);
    let early_file = Arc::clone(&file);
    let early_turns = Arc::clone(&turns);
    let early_song = FOUR_READERS - 1;
    let (early_done_tx, early_done_rx) = mpsc::channel();
    // What:     `move ||` runs the early reader, which reads one piece and ends.
    // Why:      its turn must be given up when its file is dropped.
    let _detached = std::thread::spawn(move || {
        let mut drive = reader_of(&early_card, &early_file, early_song, &early_turns, false);
        let mut piece = [0_u8; PIECE_BYTES];
        drive.read_at(0, &mut piece).expect("the drive answers");
        let _ignored = early_done_tx.send(());
    });
    let mut handles = Vec::new();
    // What:     `for song in 0..FOUR_READERS - 1` starts the other readers' songs.
    // Why:      they must go on once the early reader's file is gone.
    for song in 0..FOUR_READERS - 1 {
        let reader_card = Arc::clone(&card);
        let reader_file = Arc::clone(&file);
        let reader_turns = Arc::clone(&turns);
        handles.push(one_reader(
            &reader_card,
            &reader_file,
            &reader_turns,
            vec![song],
        ));
    }
    early_done_rx
        .recv_timeout(crate::music_folder_cache_tests::A_HANG)
        .expect("the early reader ends");
    for handle in handles {
        let _ignored = handle
            .recv_timeout(crate::music_folder_cache_tests::A_HANG)
            .expect("a reader ends");
    }
    assert!(
        card.changes() <= one_reader_changes + 1,
        "the others changed file {} times against {one_reader_changes} with one reader",
        card.changes(),
    );
}

#[test]
fn a_reader_whose_memory_is_full_lets_the_others_go_on() {
    let file = invented_song();
    let card = Card::counting();
    let turns =
        Arc::new(ReadingTurns::new(A_HANG).with_moment(Duration::from_millis(10)));
    let full_gate = Gate::closed();
    let (paused_sender, paused_receiver) = mpsc::channel();
    let (full_done_tx, full_done_rx) = mpsc::channel();
    let full_song = FOUR_READERS - 1;

    let baseline_card = Card::counting();
    let baseline_turns = Arc::new(ReadingTurns::new(A_HANG));
    read_songs_with(
        &baseline_card,
        &file,
        &baseline_turns,
        &songs()[..FOUR_READERS],
        1,
        false,
    );
    let one_reader_changes = baseline_card.changes();

    let full_card = Arc::clone(&card);
    let full_file = Arc::clone(&file);
    let full_turns = Arc::clone(&turns);
    let full_gate_for_thread = Arc::clone(&full_gate);
    // What:     `move ||` runs the full-memory reader, which pauses between two pieces.
    // Why:      another reader must go on after a moment without an ask.
    let _detached = std::thread::spawn(move || {
        let mut drive = reader_of(&full_card, &full_file, full_song, &full_turns, false);
        let mut piece = [0_u8; PIECE_BYTES];
        drive.read_at(0, &mut piece).expect("the drive answers");
        paused_sender.send(()).expect("the test listens");
        full_gate_for_thread.wait();
        for _ in 1..PIECES {
            drive.read_at(0, &mut piece).expect("the drive answers");
        }
        let _ignored = full_done_tx.send(());
    });
    paused_receiver
        .recv_timeout(A_HANG)
        .expect("the full memory started");

    let mut handles = Vec::new();
    // What:     `for song in 0..FOUR_READERS - 1` starts the other readers' songs.
    // Why:      they must go on while one reader's memory is full.
    for song in 0..FOUR_READERS - 1 {
        let reader_card = Arc::clone(&card);
        let reader_file = Arc::clone(&file);
        let reader_turns = Arc::clone(&turns);
        handles.push(one_reader(
            &reader_card,
            &reader_file,
            &reader_turns,
            vec![song],
        ));
    }
    for handle in handles {
        let _ignored = handle
            .recv_timeout(A_HANG)
            .expect("a reader ends");
    }
    full_gate.open();
    full_done_rx
        .recv_timeout(A_HANG)
        .expect("the full-memory reader ends");

    assert!(
        card.changes() <= one_reader_changes + FULL_MEMORY_SWITCHES,
        "the others changed file {} times against {one_reader_changes} with one reader",
        card.changes(),
    );
}

/// Runs `readers` readers over a fresh card once and answers how often it changed file.
fn card_changes(
    file: &Arc<File>,
    readers: usize,
    before: bool,
) -> usize {
    let card = Card::counting();
    let turns = Arc::new(ReadingTurns::new(A_HANG));
    read_songs_with(&card, file, &turns, &songs(), readers, before);
    return card.changes();
}

/// Each read has the same cost in every arm,
/// so the file changes the card saw are its cost.
#[test]
fn the_card_costs_no_more_with_four_readers_than_with_one_after() {
    let file = invented_song();
    let after_one = card_changes(&file, 1, false);
    let after_four = card_changes(&file, FOUR_READERS, false);
    let before_four = card_changes(&file, FOUR_READERS, true);
    assert!(
        after_four <= after_one,
        "four readers changed file {after_four} times where one changed it {after_one} times",
    );
    assert!(
        after_four < before_four,
        "the card showed no gain: before four changed {before_four} times, after four {after_four}",
    );
}

/// The fast-drive test:
/// a reader busy decoding lets another reader go on,
/// and a decoder that keeps up still leaves a song's pieces together.
#[test]
fn a_fast_drive_with_a_slow_decoder_lets_others_go_on_and_keeps_pieces_together() {
    let file = invented_song();
    let card = Card::counting();
    let turns = Arc::new(ReadingTurns::new(A_HANG).with_moment(Duration::from_millis(10)));
    let gate = Gate::closed();
    let (paused_sender, paused_receiver) = mpsc::channel();
    let (done_sender, done_receiver) = mpsc::channel();
    let paused_card = Arc::clone(&card);
    let paused_file = Arc::clone(&file);
    let paused_turns = Arc::clone(&turns);
    let paused_gate = Arc::clone(&gate);
    let paused_song = FOUR_READERS - 1;
    let _detached = std::thread::spawn(move || {
        let mut drive = reader_of(
            &paused_card,
            &paused_file,
            paused_song,
            &paused_turns,
            false,
        );
        let mut piece = [0_u8; PIECE_BYTES];
        drive.read_at(0, &mut piece).expect("the drive answers");
        paused_sender.send(()).expect("the test listens");
        paused_gate.wait();
        let _ignored = done_sender.send(());
    });
    paused_receiver
        .recv_timeout(A_HANG)
        .expect("the paused reader started");
    let other = one_reader(&card, &file, &turns, vec![0]);
    let _ignored = other
        .recv_timeout(A_HANG)
        .expect("another reader reads while one decodes");
    gate.open();
    done_receiver
        .recv_timeout(A_HANG)
        .expect("the paused reader ends");

    let grouping_card = Card::counting();
    let grouping_turns = Arc::new(ReadingTurns::new(A_HANG).with_moment(A_HANG));
    read_songs_with(
        &grouping_card,
        &file,
        &grouping_turns,
        &songs(),
        FOUR_READERS,
        false,
    );
    assert!(
        grouping_card.changes() <= SONGS,
        "a fast drive with pieces back to back changed file {} times for {SONGS} songs",
        grouping_card.changes(),
    );
}
