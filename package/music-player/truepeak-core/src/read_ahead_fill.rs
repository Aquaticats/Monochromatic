//! The thread that reads one held file from its drive.

/// Import what is read from.
use super::drive::{
    Drive,
    Opener,
    Stamp,
};
/// Import the shared record.
use super::state::{
    PIECE_BYTES,
    Shared,
    Why,
};
/// Import the shared pointer.
use std::sync::Arc;
/// Import a span of time.
/// What:
///     `Duration` is a length of time (its sibling `Instant` is a moment).
/// Why:
///     A failed read waits before it is tried again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: milliseconds as a number
/// ```
use std::time::Duration;

/// The wait after the first failed read;
/// it doubles with each further one.
const FIRST_RETRY: Duration = Duration::from_millis(100);

/// The longest wait between tries:
/// a drive that is back is noticed within this.
const LONGEST_RETRY: Duration = Duration::from_secs(1);

/// What:
///     The sign that a held file is being read from its drive.
/// Why:
///     Measuring of other files steps aside while this exists.
///     THIS IS THE PLACE for the guard another change makes:
///     hold it in this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FillingSign {} // held while reading, dropped when idle
/// ```
struct FillingSign;

/// Starts the thread.
/// It ends when nobody holds the file.
pub(super) fn spawn(
    shared: Arc<Shared>,
    opener: Opener,
) {
    // `move || ...` is a function that takes its variables with it to the new thread.
    let spawned = std::thread::Builder::new()
        .name("read-ahead".to_owned())
        .spawn(move || return run(&shared, opener));
    // `if let Err(e)` runs only when the system gave no thread.
    if let Err(error) = spawned {
        tracing::error!(%error, "no thread to read a file ahead");
    }
}

/// Records that nothing more will be read,
/// and wakes everybody.
fn give_up(
    shared: &Shared,
    kind: std::io::ErrorKind,
    words: String,
) {
    let mut held = shared.lock();
    held.spent = Some(Why { kind, words });
    held.failures += 1;
    if let Some(waker) = held.waker.as_ref() {
        waker.unpark();
    }
    shared.moved.notify_all();
}

/// Opens the file and then reads piece after piece.
fn run(
    shared: &Shared,
    opener: Opener,
) {
    // `match` on success or failure.
    let opened = match opener() {
        Ok(mut drive) => drive.stamp().map(|stamp| return (drive, stamp)),
        Err(error) => Err(error),
    };
    let (drive, stamp) = match opened {
        Ok(pair) => pair,
        Err(error) => {
            tracing::warn!(%error, "cannot open a file to read it ahead");
            give_up(shared, error.kind(), error.to_string());
            return;
        }
    };
    {
        let mut held = shared.lock();
        held.stamp = Some(stamp);
        shared.moved.notify_all();
    }
    fill(shared, drive, stamp);
}

/// Reads one whole piece.
/// Fewer bytes than the size promises,
/// or another size or time afterwards,
/// mean the file changed.
///
/// What:
///     `Result<Option<Vec<u8>>, std::io::Error>`:
///     the bytes,
///     or "changed" (`None`),
///     or the drive's error.
fn read_piece(
    drive: &mut dyn Drive,
    stamp: Stamp,
    index: u64,
) -> std::io::Result<Option<Vec<u8>>> {
    let from = index * PIECE_BYTES as u64;
    let length = (stamp.size - from).min(PIECE_BYTES as u64) as usize;
    // `vec![0; n]` is `new Uint8Array(n)`.
    let mut piece = vec![0_u8; length];
    let mut filled = 0;
    while filled < length {
        // `&mut piece[filled..]` lends the rest of the array to be written into.
        let got = drive.read_at(from + filled as u64, &mut piece[filled..])?;
        if got == 0 {
            return Ok(None);
        }
        filled += got;
    }
    if drive.stamp()? != stamp {
        return Ok(None);
    }
    return Ok(Some(piece));
}

/// The loop:
/// choose a piece,
/// read it without holding the lock,
/// put it away.
/// The drive is closed as soon as the whole file is in memory,
/// so it does not keep a volume busy.
fn fill(
    shared: &Shared,
    drive: Box<dyn Drive>,
    stamp: Stamp,
) {
    let mut open_drive: Option<Box<dyn Drive>> = Some(drive);
    let mut filling: Option<FillingSign> = None;
    let mut retry = FIRST_RETRY;
    loop {
        let index;
        {
            let mut held = shared.lock();
            loop {
                if held.stop {
                    return;
                }
                if held.is_whole() {
                    open_drive = None;
                }
                if let Some(next) = held.next_to_read() {
                    index = next;
                    break;
                }
                // Nothing to read: the sign goes down and the thread sleeps.
                drop(filling.take());
                held = shared.wait(held);
            }
        }
        // `get_or_insert` raises the sign unless it is up.
        filling.get_or_insert(FillingSign);
        // Only a file that was whole has no drive, and a whole file has nothing to read.
        let Some(reading) = open_drive.as_mut() else {
            give_up(shared, std::io::ErrorKind::Other, "the file is closed".to_owned());
            return;
        };
        let outcome = read_piece(reading.as_mut(), stamp, index);
        let mut held = shared.lock();
        let mut pause = None;
        match outcome {
            Ok(Some(piece)) => {
                held.held_bytes += piece.len();
                held.pieces.insert(index, piece);
                held.failing = None;
                held.make_room();
                retry = FIRST_RETRY;
            }
            Ok(None) => {
                tracing::warn!("a file changed on the drive while it was read; no more of it is taken");
                drop(held);
                give_up(shared, std::io::ErrorKind::Other, "the file changed on the drive".to_owned());
                return;
            }
            Err(error) => {
                tracing::warn!(%error, piece = index, "a read ahead failed; it is tried again");
                held.failures += 1;
                held.failing = Some((index, Why { kind: error.kind(), words: error.to_string() }));
                pause = Some(retry);
                retry = LONGEST_RETRY.min(retry * 2);
            }
        }
        if let Some(waker) = held.waker.as_ref() {
            waker.unpark();
        }
        shared.moved.notify_all();
        drop(held);
        if let Some(wait) = pause {
            drop(filling.take());
            std::thread::sleep(wait);
        }
    }
}
