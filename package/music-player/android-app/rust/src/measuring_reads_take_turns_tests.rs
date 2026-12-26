//! The order of reads on imitated slow storage:
//! a drive that serves one read after another,
//! each taking a while.
//!
//! What a playing song waits for is counted in reads ahead of it,
//! not in time,
//! so a busy computer changes nothing.

use super::{
    Heard,
    ReadingTurns,
    TakingTurns,
    give_way_on_this_thread,
    turns_of_this_thread,
};
use crate::engine_worker::test_output::wav_track;
use monochromatic_file_read_ahead::{
    Drive,
    Stamp,
};
use std::fs::File;
use std::io::Read;
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
    mpsc,
};
use std::time::{
    Duration,
    Instant,
};

/// Time the imitated drive takes for one read.
const ONE_READ: Duration = Duration::from_millis(3);

/// Readers of a measuring job on a phone with eight cores.
const SEVERAL: usize = 8;

/// How long a test watches for something that should not happen.
const WATCH: Duration = Duration::from_millis(100);

/// How long a test waits for something that has to come.
use crate::music_folder_cache_tests::A_HANG;

/// Songs that are read one after another,
/// as at a song change.
const SONGS: usize = 2;

/// Who asked the drive.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Who {
    /// A playing song,
    /// by its number from 0.
    Playing(usize),
    Measuring,
}

/// The reads the drive was asked for,
/// served in the order asked.
#[derive(Default)]
struct Queue {
    asked: Vec<Who>,
    served: usize,
    /// For each read of the playing song:
    /// the measuring reads it found ahead of itself.
    ahead: Vec<usize>,
}

#[derive(Default)]
struct SlowDrive {
    queue: Mutex<Queue>,
    served: Condvar,
}

impl SlowDrive {
    fn serve(
        &self,
        who: Who,
    ) {
        let mut queue = self.queue.lock().expect("the queue");
        let mine = queue.asked.len();
        if matches!(who, Who::Playing(_)) {
            let ahead = queue.asked[queue.served..]
                .iter()
                .filter(|other| return **other == Who::Measuring)
                .count();
            queue.ahead.push(ahead);
        }
        queue.asked.push(who);
        while queue.served != mine {
            queue = self.served.wait(queue).expect("the queue");
        }
        drop(queue);
        std::thread::sleep(ONE_READ);
        self.queue.lock().expect("the queue").served += 1;
        self.served.notify_all();
    }

    /// Measuring reads asked for between the first and the last read of one playing song,
    /// of the song that had the most.
    /// What is read after one song is whole and before the next one begins makes no song wait,
    /// and on a busy computer that can be a while.
    fn measuring_during_playing(&self) -> usize {
        let queue = self.queue.lock().expect("the queue");
        let mut most = 0;
        for song in 0..SONGS {
            let playing = Who::Playing(song);
            let first = queue
                .asked
                .iter()
                .position(|who| return *who == playing)
                .expect("the song was read");
            let last = queue
                .asked
                .iter()
                .rposition(|who| return *who == playing)
                .expect("the song was read");
            let between = queue.asked[first..last]
                .iter()
                .filter(|who| return **who == Who::Measuring)
                .count();
            most = most.max(between);
        }
        return most;
    }

    fn most_ahead(&self) -> usize {
        return *self
            .queue
            .lock()
            .expect("the queue")
            .ahead
            .iter()
            .max()
            .expect("the song was read");
    }
}

/// A file on the slow drive.
struct SlowFile {
    file: File,
    drive: Arc<SlowDrive>,
    who: Who,
}

impl Drive for SlowFile {
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return self.file.stamp();
    }

    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        self.drive.serve(self.who);
        return self.file.read_at(offset, into);
    }
}

/// A song of about a megabyte,
/// so it is read in several pieces.
fn song() -> File {
    return wav_track(&vec![1000_i16; 500_000]);
}

/// Measuring readers that read the drive until told to stop.
struct Measuring {
    stop: Arc<AtomicBool>,
    readers: Vec<std::thread::JoinHandle<()>>,
}

impl Measuring {
    /// `readers` of them,
    /// taking turns when `turns` is given.
    fn start(
        drive: &Arc<SlowDrive>,
        readers: usize,
        turns: Option<Arc<ReadingTurns>>,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let threads = (0..readers)
            .map(|_| {
                let file = SlowFile {
                    file: song(),
                    drive: Arc::clone(drive),
                    who: Who::Measuring,
                };
                let mut reading: Box<dyn Drive> = match &turns {
                    Some(order) => Box::new(TakingTurns::new(file, Arc::clone(order))),
                    None => Box::new(file),
                };
                let stopped = Arc::clone(&stop);
                return std::thread::spawn(move || {
                    let mut piece = [0; 1024];
                    while !stopped.load(Ordering::Acquire) {
                        reading.read_at(0, &mut piece).expect("the drive answers");
                    }
                });
            })
            .collect();
        // They are all at the drive before the song starts.
        let start = Instant::now();
        while drive.queue.lock().expect("the queue").served < readers * 2 {
            assert!(start.elapsed() < A_HANG, "the readers did not start");
            std::thread::sleep(ONE_READ);
        }
        return Self {
            stop,
            readers: threads,
        };
    }

    fn end(self) {
        self.stop.store(true, Ordering::Release);
        for reader in self.readers {
            reader.join().expect("a reader ends");
        }
    }
}

/// Reads two songs,
/// the second starting while the first is still held,
/// as at a song change.
/// They are held the way the player holds what is heard.
fn play_two_songs(drive: &Arc<SlowDrive>) {
    let songs: Vec<_> = (0..SONGS)
        .map(|number| {
            let file = SlowFile {
                file: song(),
                drive: Arc::clone(drive),
                who: Who::Playing(number),
            };
            return crate::read_ahead::hold_drive(Box::new(file), None, 4 * 1024 * 1024);
        })
        .collect();
    let start = Instant::now();
    while !songs.iter().all(|(held, _)| return held.is_whole()) {
        assert!(start.elapsed() < A_HANG, "a song was not read whole");
        std::thread::sleep(ONE_READ);
    }
}

#[test]
fn a_song_waits_behind_one_measuring_read_at_most_with_one_reader_and_with_several() {
    for readers in [1, SEVERAL] {
        let drive = Arc::new(SlowDrive::default());
        let measuring = Measuring::start(&drive, readers, Some(ReadingTurns::shared()));
        play_two_songs(&drive);
        measuring.end();
        assert!(
            drive.most_ahead() <= 1,
            "{readers} readers: {} reads ahead of the song",
            drive.most_ahead()
        );
        assert!(
            drive.measuring_during_playing() <= 1,
            "{readers} readers: {} measuring reads while one song was read",
            drive.measuring_during_playing(),
        );
    }
}

/// The control:
/// without turns the same drive makes the song wait behind the readers.
#[test]
fn without_turns_a_song_waits_behind_the_readers() {
    let drive = Arc::new(SlowDrive::default());
    let measuring = Measuring::start(&drive, SEVERAL, None);
    play_two_songs(&drive);
    measuring.end();
    assert!(
        drive.most_ahead() > 1,
        "the drive did not queue: {}",
        drive.most_ahead()
    );
    assert!(drive.measuring_during_playing() > 1);
}

/// A thread that tries to take a turn;
/// its receiver answers when it has one.
fn gets_a_turn(turns: &Arc<ReadingTurns>) -> mpsc::Receiver<()> {
    let (sender, receiver) = mpsc::channel();
    let waiting = Arc::clone(turns);
    let _detached = std::thread::spawn(move || {
        let _turn = waiting.take();
        let _ignored = sender.send(());
    });
    return receiver;
}

#[test]
fn no_turn_is_given_while_what_is_heard_is_read() {
    let turns = Arc::new(ReadingTurns::new(A_HANG));
    let first: Heard = turns.raise();
    let second: Heard = turns.raise();
    let waiting = gets_a_turn(&turns);
    drop(first);
    assert!(
        waiting.recv_timeout(WATCH).is_err(),
        "one reader of what is heard is left"
    );
    drop(second);
    waiting
        .recv_timeout(A_HANG)
        .expect("the turn after the last reader");
}

#[test]
fn a_stalled_read_is_passed_over_and_its_late_end_frees_nothing() {
    let turns = Arc::new(ReadingTurns::new(WATCH / 2));
    let stalled = turns.take();
    let next = turns.take();
    drop(stalled);
    assert!(
        turns.asking.lock().expect("asking").holds(next.number),
        "the turn is still the second reader's"
    );
    let waiting = gets_a_turn(&turns);
    drop(next);
    waiting
        .recv_timeout(A_HANG)
        .expect("the turn after the second reader");
}

/// Reading `open` on a thread that gives way waits while what is heard is read;
/// one that does not goes on while the sign is still up.
fn waits_for_what_is_heard(
    gives_way: bool,
    open: fn(File),
) {
    let heard = ReadingTurns::shared().raise();
    let (sender, receiver) = mpsc::channel();
    let _detached = std::thread::spawn(move || {
        if gives_way {
            give_way_on_this_thread();
        }
        assert_eq!(turns_of_this_thread().is_some(), gives_way);
        open(song());
        let _ignored = sender.send(());
    });
    if gives_way {
        let early = receiver.recv_timeout(WATCH).is_ok();
        drop(heard);
        assert!(
            !early,
            "the measuring read ran while what is heard was read"
        );
        receiver
            .recv_timeout(A_HANG)
            .expect("it reads once the sign is down");
        return;
    }
    receiver
        .recv_timeout(A_HANG)
        .expect("it reads while the sign is up");
    drop(heard);
}

/// The file of a chosen folder being measured.
fn read_as_the_folder_measuring_does(file: File) {
    let mut bytes = Vec::new();
    crate::read_ahead::for_measuring(file)
        .read_to_end(&mut bytes)
        .expect("the file is read");
}

/// The file measured into the private cache.
fn read_as_the_private_measuring_does(file: File) {
    let fd = std::os::fd::AsRawFd::as_raw_fd(&file);
    crate::decode::open_borrowed_fd(fd).expect("the song opens");
}

#[test]
fn the_measuring_threads_wait_and_others_read_as_before() {
    for open in [
        read_as_the_folder_measuring_does,
        read_as_the_private_measuring_does,
    ] {
        waits_for_what_is_heard(true, open);
        waits_for_what_is_heard(false, open);
    }
}
