//! When the levels measured so far are due to be written into the folder.
//!
//! One write adds to the facts file,
//! and a drive that only knows whole files sends all of it again.
//! So the wait between two writes grows with the file:
//! ten times what a link of 10 Mbit/s needs to send it,
//! which keeps such a link busy for a tenth of the time.
//! A player that is killed loses what it measured since the last write and no more.
//! A write is also due when more levels wait than the phone can hold beside its list,
//! so a fast measuring run is bounded in memory and in what a kill loses.

/// Import the type of a length of time.
/// What:
///     `Duration` is a length of time (seconds and nanoseconds),
///     from Rust's standard library.
///     Its sibling `Instant` is a point on a clock that only runs forward.
/// Why:
///     The rule compares how long ago the last write was with how long to wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, a number of milliseconds: const wait: number = 2_000;
/// ```
use std::time::Duration;

/// The speed of the link the wait is computed for.
/// It is a choice and not a measurement of the drive,
/// which the player cannot make.
const ASSUMED_LINK_BITS_PER_SECOND: u64 = 10_000_000;

/// How many times as long as one upload takes the player waits before the next write.
/// Also a choice:
/// ten keeps the assumed link busy a tenth of the time.
const WAIT_PER_UPLOAD_TIME: u64 = 10;

/// What:
///     `const MIN_WAIT_BETWEEN_WRITES: Duration` is the shortest wait the time rule allows,
///     half a minute.
/// Why:
///     Measured on the owner's Pixel 6 on 2026-12-25 while measuring ran
///     (`/home/user/temp/agent/music-player-start-level-integration-2026-12-22/keep/phone-2026-12-25/measure-9.out`):
///     with one measuring thread 42 songs a minute and 70 scans a minute with Android's media service at 76% of a
///     core;
///     with four threads 113 songs a minute and 76 scans a minute at 114% of a core.
///     A scan costs about half a second of a core,
///     so eight scans every six seconds take about 56% of a core for
///     nothing,
///     and one scan a write leaves about 7%.
///     Even with one opening per write,
///     writing sooner than every half minute would ask for a scan too often;
///     a player killed then loses at most half a minute's measured songs,
///     which are measured again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIN_WAIT_BETWEEN_WRITES = 30_000;
/// ```
pub const MIN_WAIT_BETWEEN_WRITES: Duration = Duration::from_secs(30);

/// What:
///     `const WRITE_AFTER_WAITING_LEVELS: usize` is the most measured levels that wait for one write.
///     `usize` is the unsigned integer wide enough to count items in memory on this platform
///     (its siblings are `u32` and `u64`,
///     while `Vec::len` and `HashMap::len` answer `usize`).
/// Why:
///     The time rule holds a fast measuring run's levels for half an hour at a million songs.
///     Android's `MusicFolderKnownLevels.local` and `MusicFolderMeasuring.unwritten` keep every waiting level,
///     and the heap dump at 226 MB held some 188,500 of them before the phone's 256 MB limit.
///     Measured 2026-12-25:
///     Android's JVM heap test holds 378 bytes a waiting level in one run and 368 in a repeat
///     (6,050,128 and 5,891,056 bytes for 16,000),
///     so 32,768 levels take about 12 MB of the phone's 256 MB heap.
///     The trial at a million songs crashed at 285,561 of 900,000 songs with its 256 MB heap;
///     a pending facts note appeared at 18:31 and still stood at the crash at 18:39,
///     and the heap did not fall after it appeared.
///     One write of waiting levels onto a million-song in-memory file (`waiting_levels_write_tests`)
///     asked for 1 opening for reading,
///     1 for appending,
///     0 new files,
///     3 reads of 524,340 bytes (the start and two last frames),
///     4,850,176 bytes in pieces of 1 MiB for 32,768 levels,
///     and 1 sync.
///     One append every 2 to 3 minutes at a phone's 12,000 to 16,000 songs a minute.
///     A cloud drive at 2 songs a second reaches the time rule first,
///     because 32,768 levels take 4.5 hours there while the time wait is shorter.
///     After a refused write the count does not ask again sooner:
///     the five-minute failure wait holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITE_AFTER_WAITING_LEVELS = 32_768;
/// ```
pub const WRITE_AFTER_WAITING_LEVELS: usize = 32_768;

/// What:
///     `Duration::from_secs(5 * 60)` is five minutes.
/// Why:
///     A folder that refused the last write is asked again,
///     but not after every song of a small library:
///     each refusal wakes a warning and looks at the folder.
pub const WAIT_AFTER_A_FAILED_WRITE: Duration = Duration::from_secs(5 * 60);

/// What:
///     `fn wait_between_writes(file_bytes: u64) -> Duration`,
///     the wait after a write of a file that will have `file_bytes` bytes.
///     `u64` is an unsigned 64-bit whole number (not `u32`,
///     which ends at 4 GB).
/// Why:
///     Small libraries would write every few seconds,
///     which on a phone asks for a media scan on every write;
///     the wait never falls below `MIN_WAIT_BETWEEN_WRITES`,
///     while a million songs wait about half an hour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitBetweenWrites(fileBytes: bigint): number
/// ```
pub fn wait_between_writes(file_bytes: u64) -> Duration {
    // What:     `saturating_mul` multiplies and stays at the largest number instead of wrapping around.
    //           Microseconds keep the fraction of a second that seconds would cut off.
    // Why:      bits to send, times the waits per upload, divided by the bits a second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const micros = (fileBytes * 8n * WAIT_PER_UPLOAD_TIME * 1_000_000n) / ASSUMED_LINK_BITS_PER_SECOND;
    // ```
    let micros: u64 = file_bytes.saturating_mul(8 * WAIT_PER_UPLOAD_TIME * 1_000_000)
        / ASSUMED_LINK_BITS_PER_SECOND;
    // What:     `Duration::from_micros(micros).max(MIN_WAIT_BETWEEN_WRITES)` keeps the larger of the computed wait
    //           and half a minute.
    // Why:      One scan per write still costs half a second of a core, so small libraries wait at least that long.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.max(micros / 1000, MIN_WAIT_BETWEEN_WRITES);
    // ```
    return Duration::from_micros(micros).max(MIN_WAIT_BETWEEN_WRITES);
}

/// What:
///     `fn write_is_due(file_bytes, since_last_write: Option<Duration>, last_write_failed, waiting_levels) -> bool`.
///     `Option<Duration>` is either `Some(duration)` or `None`,
///     TS's `number | undefined`;
///     `None` says nothing was written since the folder was opened.
///     `waiting_levels: usize` is how many measured levels are waiting for this write
///     (its siblings are `u32` and `u64`,
///     while a record count in memory is `usize`).
/// Why:
///     The time and the count are handed in,
///     so a test of the rule waits for nothing.
///     The count bounds memory and what a kill loses when measuring is fast;
///     a refused write ignores the count so it is not asked again at every level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeIsDue(fileBytes: bigint, sinceLastWrite: number | undefined, lastWriteFailed: boolean, waitingLevels: number): boolean
/// ```
pub fn write_is_due(
    file_bytes: u64,
    since_last_write: Option<Duration>,
    last_write_failed: bool,
    waiting_levels: usize,
) -> bool {
    // What:     `let Some(since) = ... else` takes the value out, or leaves the function when there is none.
    // Why:      The first level of an opening is written at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sinceLastWrite === undefined) return true;
    // ```
    let Some(since) = since_last_write else {
        return true;
    };
    // What:     `mut` makes the variable changeable.
    // Why:      A refused folder is asked less often.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let wait = waitBetweenWrites(fileBytes); if (lastWriteFailed) wait = Math.max(wait, WAIT_AFTER_A_FAILED_WRITE);
    // ```
    let mut wait: Duration = wait_between_writes(file_bytes);
    if last_write_failed {
        wait = wait.max(WAIT_AFTER_A_FAILED_WRITE);
    }
    // What:     `waiting_levels > WRITE_AFTER_WAITING_LEVELS` asks for a write even before the time passes,
    //           but only when the last write worked.
    // Why:      The count bounds measured levels in memory;
    //           after a refusal the time rule's five-minute wait keeps the folder from being asked at every level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!lastWriteFailed && waitingLevels > WRITE_AFTER_WAITING_LEVELS) return true;
    // return since >= wait;
    // ```
    if !last_write_failed && waiting_levels > WRITE_AFTER_WAITING_LEVELS {
        return true;
    }
    return since >= wait;
}
