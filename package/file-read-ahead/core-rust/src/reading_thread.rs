//! The thread that reads one held file from its drive.

/// Import what is read from.
use super::drive::{
    Drive,
    Opener,
    RaiseSign,
    Stamp,
    Why,
};
/// Import the shared record.
use super::held_pieces::{
    PIECE_BYTES,
    Shared,
    State,
};
/// Import the shared pointer.
use std::sync::Arc;
/// Import the description of a thread that is about to start.
/// What:
///     `Builder` holds a new thread's name and stack size,
/// and `spawn` answers an error when the system gives none
///     (`std::thread::spawn`,
/// its sibling,
/// ends the program instead).
/// Why:
///     A refused thread has to reach the readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: new Worker(file, { name }), which can throw
/// ```
use std::thread::Builder;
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
/// Import a moment.
/// What:
///     `Instant` is a moment of a clock that never goes back (`Duration` is the span between two).
/// Why:
///     The time a drive takes to refuse a read is measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now()
/// ```
use std::time::Instant;

/// The wait after the first failed read of a piece;
/// it doubles with each further one of that piece.
const FIRST_RETRY: Duration = Duration::from_millis(100);

/// The longest wait between tries:
/// a drive that is back is noticed within this.
const LONGEST_RETRY: Duration = Duration::from_secs(1);

/// Starts the thread.
/// It ends when nobody holds the file.
pub(super) fn spawn(
    shared: Arc<Shared>,
    opener: Opener,
    raise_sign: RaiseSign,
) {
    spawn_from(Builder::new(), shared, opener, raise_sign);
}

/// Starts the thread the way `builder` says,
/// so that a test can ask for one the system refuses.
pub(super) fn spawn_from(
    builder: Builder,
    shared: Arc<Shared>,
    opener: Opener,
    raise_sign: RaiseSign,
) {
    // `Arc::clone(&shared)` copies the pointer, so one stays here for the case that no thread comes.
    let for_thread = Arc::clone(&shared);
    // `move || ...` is a function that takes its variables with it to the new thread.
    let spawned = builder
        .name("read-ahead".to_owned())
        .spawn(move || return run(&for_thread, opener, &raise_sign));
    // `if let Err(e)` runs only when the system gave no thread.
    if let Err(error) = spawned {
        tracing::error!(%error, "no thread to read a file ahead");
        // Nobody will ever read the file: say so, or its readers would wait for ever.
        give_up(&shared, error.kind(), error.to_string());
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
    held.spent = Some(Why {
        kind,
        words,
    });
    if let Some(waker) = held.waker.as_ref() {
        waker.unpark();
    }
    shared.moved.notify_all();
}

/// Opens the file and then reads piece after piece.
fn run(
    shared: &Shared,
    opener: Opener,
    raise_sign: &RaiseSign,
) {
    // The sign goes up before the open: an open is a round trip to the drive or more,
    // and another reader's next piece would be asked for in it, to share the line with the first piece.
    // `Some(...)` hands the raised sign on to `fill`; returning early drops it.
    let raised = Some(raise_sign());
    // `match` on success or failure.
    let opened = match opener() {
        Ok(mut drive) => match drive.stamp() {
            Ok(stamp) => Ok((drive, stamp)),
            Err(error) => Err(error),
        },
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
    fill(shared, drive, stamp, raise_sign, raised);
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
    raise_sign: &RaiseSign,
    raised: Option<Box<dyn Send>>,
) {
    let mut open_drive: Option<Box<dyn Drive>> = Some(drive);
    // The raised sign, held only while there is something to read.
    let mut filling: Option<Box<dyn Send>> = raised;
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
                filling = None;
                held = shared.wait(held);
            }
        }
        if filling.is_none() {
            filling = Some(raise_sign());
        }
        // Only a file that was whole has no drive, and a whole file has nothing to read.
        let Some(reading) = open_drive.as_mut() else {
            give_up(
                shared,
                std::io::ErrorKind::Other,
                "the file is closed".to_owned(),
            );
            return;
        };
        let asked = Instant::now();
        let outcome = read_piece(reading.as_mut(), stamp, index);
        // `elapsed` is the time since then.
        let took = asked.elapsed();
        let mut held = shared.lock();
        let mut pause = None;
        match outcome {
            Ok(Some(piece)) => {
                held.hold(index, piece);
                // The drive answers: no piece is taken to fail any more.
                held.failing.clear();
                held.make_room();
            }
            Ok(None) => {
                tracing::warn!(
                    "a file changed on the drive while it was read; no more of it is taken"
                );
                drop(held);
                give_up(
                    shared,
                    std::io::ErrorKind::Other,
                    "the file changed on the drive".to_owned(),
                );
                return;
            }
            Err(error) => {
                tracing::warn!(%error, piece = index, "a read ahead failed; it is tried again");
                let why = Why {
                    kind: error.kind(),
                    words: error.to_string(),
                };
                let tries = held.note_failed(index, why, took);
                pause = Some((index, wait_after(tries)));
            }
        }
        if let Some(waker) = held.waker.as_ref() {
            waker.unpark();
        }
        shared.moved.notify_all();
        // `if let Some((failed, wait))` runs only after a failed read and takes the pair apart.
        if let Some((failed, wait)) = pause {
            filling = None;
            // What:     `wait_timeout_while` gives the record back and sleeps for at most `wait`, and wakes
            //           earlier when the record changed and the last function answers false. It answers with the
            //           record taken again, which `drop` at the end of this block gives back.
            // Why:      A reader of another piece, or a seek to one, must not wait out the pause of a failing
            //           one. A plain sleep could not be ended.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await Promise.race([sleep(wait), until(() => !goesOnWaiting())]);
            // ```
            let deadline: Instant = Instant::now() + wait;
            let mut guard = held;
            loop {
                if !pause_goes_on(&guard, failed) {
                    #[cfg(test)]
                    {
                        guard.pauses_ended_early += 1;
                    }
                    break;
                }
                let left: Duration = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    break;
                }
                let (next, _) = shared
                    .moved
                    .wait_timeout(guard, left)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                guard = next;
            }
        }
    }
}

/// How long to wait after a piece failed `tries` times in a row.
fn wait_after(tries: u32) -> Duration {
    // `1 << n` is 2 to the power n. The cap on n keeps it inside `u32`; `LONGEST_RETRY` is reached long before.
    let doublings = tries.saturating_sub(1).min(16);
    return LONGEST_RETRY.min(FIRST_RETRY * (1_u32 << doublings));
}

/// Whether the pause after `failed` goes on:
/// somebody still holds the file,
/// and there is nothing to read but the piece that just failed
/// and pieces known to fail.
fn pause_goes_on(
    state: &State,
    failed: u64,
) -> bool {
    if state.stop {
        return false;
    }
    if let Some(next) = state.next_to_read() {
        return next == failed || state.known_to_fail(next).is_some();
    }
    return true;
}
