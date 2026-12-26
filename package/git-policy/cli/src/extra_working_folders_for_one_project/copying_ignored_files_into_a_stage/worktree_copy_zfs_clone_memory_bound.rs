//! What:
//!  The decisions that keep the ignored-file copy's ZFS block clones from filling memory:
//!  whether one file is cloned at all,
//!  when one portion of cloned files pauses before the next,
//!  and how the pause reads the pool's transaction-group record.
//! Why:
//!  On ZFS each cloned block adds one entry to the pool's block reference table (called the BRT),
//!  and those entries wait in memory until the write round that holds them commits;
//!  a round of hundreds of thousands of entries made the pool read gigabytes of metadata and stretched one write round
//!  past two minutes on 2026-12-25,
//!  while the desktop's kernel caches stood at 23 GB beside 4 GB of programs.
//!  Copying a file of at most one measured threshold by its bytes avoids the table entry a one-block file would add,
//!  and before a portion would cross the block bound the copy waits until the write round that holds it has committed,
//!  so the next portion starts with an empty table change set.
//!  A pause that cannot tell when the round committed is skipped with one log line,
//!  never a failed add.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const isCloned = (size) => size > ZFS_CLONE_MINIMUM_FILE_BYTES;
//! const portionEnds = (heldBlocks, nextBlocks) => heldBlocks > 0 && heldBlocks + nextBlocks > ZFS_CLONE_PORTION_BLOCK_BOUND;
//! ```

use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::read_mount_facts;
use std::ops::Range;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  The largest file size,
///  in bytes,
/// that the ZFS copy fills by its own bytes instead of cloning.
/// Why:
///  One ZFS block of the checkout's measured `recordsize=32K`
///  (`package/git-policy/cli/doc/what-makes-a-write-cycle-of-the-pool-take-half-a-minute.md`,
///  the `zfs get` output of 2026-12-24T18:00-05:00) is 32 KiB,
///  so cloning a file at or below it saves one block's write at most,
///  while every clone adds a table entry and a metadata lookup to the pool's write round.
///  Measured on a rented ZFS guest on 2026-12-25 over the 197,342-file tree of 26.22 GiB:
///  the old all-clone copy added 1,031,596 table entries and this threshold's new copy added 861,435.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZFS_CLONE_MINIMUM_FILE_BYTES = 32768n;
/// ```
pub(crate) const ZFS_CLONE_MINIMUM_FILE_BYTES: u64 = 32 * 1024;

/// What:
///  The ZFS record size,
///  in bytes,
/// that a cloned file's block count is estimated from.
/// Why:
///  The checkout dataset the ignored state comes from uses `recordsize=32K` and `compression=zstd-3`
///  (`package/git-policy/cli/doc/what-makes-a-write-cycle-of-the-pool-take-half-a-minute.md`,
///  the `zfs get` output of 2026-12-24T18:00-05:00),
///  and ZFS adds one table entry per non-hole,
///  non-embedded block,
///  so a larger file needs one entry for each 32 KiB span.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZFS_BLOCK_BYTES = 32768n;
/// ```
pub(crate) const ZFS_BLOCK_BYTES: u64 = 32 * 1024;

/// What:
///  The largest number of cloned blocks one portion may hold before the copy pauses before the next.
/// Why:
///  A write round holds its new table entries in memory until it commits,
///  so the bound keeps one round's pending entries small.
///  Measured on a rented ZFS guest on 2026-12-25 over the same 197,342-file tree in two turns:
///  the old copy took 18.59 s and 18.11 s with longest write rounds of 2.86 s and 2.44 s,
///  the bounded copy took 82.15 s and 82.64 s with longest write rounds of 1.04 s and 1.07 s,
///  adding 861,435 entries against the old copy's 1,031,596,
///  and its 14 waits per copy cost 66.40 s and 66.46 s in total (longest 5.03 s and 5.23 s).
///  A larger bound would wait fewer times;
///  this bound kept every wait at the pool's five-second
///  transaction-group timeout and its rounds about 2.5 times shorter than the old copy's.
///  Measured again on 2026-12-25 on a rented ZFS guest with the built wrapper over 197,342 files,
///  a bound of 262,144 held the longest round at 1.967 s against 1.774 to 1.885 s at 65,536,
///  while cutting pauses from 13 (64.67 s) to 3 (14.23 s) and the add from about 91 s to 42.7 s;
///  a bound of 16,384 took 290.5 s with 53 pauses.
///  Those numbers ask for a larger bound if this change is kept,
///  and the same guest showed no lower memory than the parent's and a 200-file add about 10 ms slower
///  (`doc/zfs-copy-memory-bound-measured-on-a-guest-2026-12-25.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZFS_CLONE_PORTION_BLOCK_BOUND = 65536n;
/// ```
pub(crate) const ZFS_CLONE_PORTION_BLOCK_BOUND: u64 = 65_536;

/// What:
///  Whether a file of `size_bytes` is cloned on ZFS rather than copied by its bytes.
/// Why:
///  A file at or below the measured threshold saves at most one block by cloning,
///  while the clone adds a table entry that costs a lookup in the pool's write round;
///  a larger file saves many blocks and is cloned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileIsClonedOnZfs = (sizeBytes) => sizeBytes > ZFS_CLONE_MINIMUM_FILE_BYTES;
/// ```
pub(crate) fn file_is_cloned_on_zfs(size_bytes: u64) -> bool {
    return size_bytes > ZFS_CLONE_MINIMUM_FILE_BYTES;
}

/// What:
///  How many block reference table entries cloning a file of `size_bytes` adds.
/// Why:
///  The portion bound counts blocks rather than files,
///  because one 1 GiB file adds thousands of entries,
///  and a file copied by its bytes adds none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clonedBlocksInFile = (sizeBytes) => fileIsClonedOnZfs(sizeBytes) ? Math.ceil(sizeBytes / ZFS_BLOCK_BYTES) : 0n;
/// ```
pub(crate) fn cloned_blocks_in_file(size_bytes: u64) -> u64 {
    if !file_is_cloned_on_zfs(size_bytes) {
        return 0;
    }
    return size_bytes.div_ceil(ZFS_BLOCK_BYTES);
}

/// What:
///  Whether the portion that already holds `held_blocks` must be paused on before adding `next_file_blocks`.
/// Why:
///  Starting a new write round before the bound is crossed keeps every round's table changes inside the bound;
///  an empty portion never pauses,
///  because pausing before any file would wait with nothing to commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const portionEndsBeforeAdding = (heldBlocks, nextFileBlocks) => heldBlocks > 0 && heldBlocks + nextFileBlocks > ZFS_CLONE_PORTION_BLOCK_BOUND;
/// ```
pub(crate) fn portion_ends_before_adding(
    held_blocks: u64,
    next_file_blocks: u64,
) -> bool {
    return held_blocks > 0
        && held_blocks.saturating_add(next_file_blocks) > ZFS_CLONE_PORTION_BLOCK_BOUND;
}

/// What:
///  The contiguous ranges of entries the ZFS copy hands to its existing side-by-side copy,
///  one range per portion,
///  with a pause only between ranges.
/// Why:
///  Cutting entries into portions first lets every portion use the parallel copy beside this decision,
///  keeps the order of stamps and gone entries that of the manifest,
///  and leaves no pause after the last portion,
///  so a copy that never fills a portion never pauses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const portionRanges = (blocks) => { const out = []; let start = 0; let held = 0; for (let at = 0; at < blocks.length; at++) { if (portionEndsBeforeAdding(held, blocks[at])) { out.push([start, at]); start = at; held = 0; } if (blocks[at] > 0) held += blocks[at]; } if (start < blocks.length) out.push([start, blocks.length]); return out; };
/// ```
pub(crate) fn portion_ranges(blocks_per_entry: &[u64]) -> Vec<Range<usize>> {
    let mut portions: Vec<Range<usize>> = Vec::new();
    let mut start: usize = 0;
    let mut held_blocks: u64 = 0;
    for (at, next_blocks) in blocks_per_entry.iter().enumerate() {
        if portion_ends_before_adding(held_blocks, *next_blocks) {
            portions.push(start..at);
            start = at;
            held_blocks = 0;
        }
        if *next_blocks > 0 {
            held_blocks = held_blocks.saturating_add(*next_blocks);
        }
    }
    if start < blocks_per_entry.len() {
        portions.push(start..blocks_per_entry.len());
    }
    return portions;
}

/// What:
///  How long one portion waits for its ZFS write round to commit before the copy skips that pause and goes on.
/// Why:
///  The first rented-guest measurement on 2026-12-25 over 197,342 ignored files measured the longest wait at 5.23 s
///  (the other turn's longest was 5.03 s);
///  thirty seconds is about six times that,
///  long enough for a busy pool's transaction-group timeout,
///  and far shorter than the 135 s write round of the 2026-12-25 incident,
///  because a pause only protects memory and must not hold an add still for ten minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZFS_WRITE_ROUND_WAIT_LIMIT = 30_000n;
/// ```
pub(crate) const ZFS_WRITE_ROUND_WAIT_LIMIT: Duration = Duration::from_secs(30);

/// What:
///  How long the copy sleeps between reads of the pool's transaction-group record while it waits for a round to commit.
/// Why:
///  The record is a procfs file of the last 100 transaction groups;
///  polling it a few times a second notices the commit promptly without busy-waiting or adding host load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZFS_WRITE_ROUND_POLL_INTERVAL = 100n;
/// ```
pub(crate) const ZFS_WRITE_ROUND_POLL_INTERVAL: Duration = Duration::from_millis(100);

/// What:
///  The most bytes the copy reads from the pool's transaction-group record,
///  which holds its last 100 rounds.
/// Why:
///  The kernel bounds that record at `zfs_txg_history = 100` (`module/zfs/spa_stats.c:42` of OpenZFS),
///  and 100 rows of the columns the kernel prints take well under 64 KiB;
///  a larger or unreadable record is refused as a bounded read rather than read whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZFS_TXGS_RECORD_READ_LIMIT = 65536n;
/// ```
pub(crate) const ZFS_TXGS_RECORD_READ_LIMIT: u64 = 64 * 1024;

/// What:
///  The state character a transaction-group row carries when that round has committed.
/// Why:
///  OpenZFS 2.4.4 (`module/zfs/spa_stats.c:223-230`) writes `B` for birth,
///  `O` for open,
///  `Q` for quiesced,
///  `W` for waiting for sync,
///  `S` for synced and `C` for committed;
///  only `C` says the round's new table entries have left memory,
///  while a newer open round appears already at the round's quiescing or syncing states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZFS_ROUND_COMMITTED_STATE = 'C';
/// ```
const ZFS_ROUND_COMMITTED_STATE: char = 'C';

/// What:
///  What one pause between copy portions did:
///  waited for the round to commit,
///  or skipped with the reason.
/// Why:
///  A missing or unreadable transaction-group record,
///  a record holding no round,
///  or a round that did not commit within the limit must never fail an add;
///  the copy carries the reason to its own log line and goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WriteRoundPause = { kind: 'waited' } | { kind: 'skipped'; reason: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum WriteRoundPause {
    /// The portion's write round reached the committed state.
    Waited,
    /// The pause was skipped,
    /// and this text says why.
    Skipped(String),
}

/// What:
///  The transaction-group rows of one read of `/proc/spl/kstat/zfs/<pool>/txgs`.
/// Why:
///  Each row's first column is the transaction group and its third is the state character;
///  the header line is skipped,
///  and a malformed row is left out rather than failing the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const transactionGroups = (text) => text.split("\n").slice(1).flatMap(line => { const p = line.trim().split(/\s+/); const n = BigInt(p[0]); return isNaN(n) || !p[2] ? [] : [[n, p[2][0]]]; });
/// ```
fn transaction_groups(text: &str) -> Vec<(u64, char)> {
    let mut rows: Vec<(u64, char)> = Vec::new();
    for line in text.lines().skip(1) {
        let mut fields = line.split_whitespace();
        let Some(number) = fields.next().and_then(|field| field.parse::<u64>().ok()) else {
            continue;
        };
        let Some(state) = fields.nth(1).and_then(|field| field.chars().next()) else {
            continue;
        };
        rows.push((number, state));
    }
    return rows;
}

/// What:
///  Whether the transaction group `round` has committed,
///  or has left the record while newer transaction groups stand there.
/// Why:
///  A newer transaction group opens while the round holding the portion is still quiescing or syncing,
///  so a newer number alone is not the commit;
///  the row itself reaching `C` (`module/zfs/spa_stats.c:229` of OpenZFS 2.4.4)
///  or its absence beside a newer row is what proves the round left memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const roundHasCommitted = (rows, round) => rows.some(([n]) => n === round) ? rows.find(([n]) => n === round)[1] === 'C' : rows.some(([n]) => n > round);
/// ```
fn round_has_committed(
    rows: &[(u64, char)],
    round: u64,
) -> bool {
    let mut newer_stands: bool = false;
    for (number, state) in rows {
        if *number == round {
            return *state == ZFS_ROUND_COMMITTED_STATE;
        }
        if *number > round {
            newer_stands = true;
        }
    }
    return newer_stands;
}

/// What:
///  The path of the pool's transaction-group record for a path on a ZFS dataset,
///  or the reason it cannot be named.
/// Why:
///  An unprivileged program learns that a write round committed from this world-readable kstat file;
///  its directory is the pool's name,
///  the first component of the dataset name the mount table reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const txgsPath = (path) => `/proc/spl/kstat/zfs/${mountOf(path).source.split("/")[0]}/txgs`;
/// ```
fn transaction_group_record_path(path: &Path) -> Result<PathBuf, String> {
    let facts = match read_mount_facts(path) {
        Ok(Some(found)) => found,
        Ok(None) => {
            return Err(format!(
                "{} has no mount in the mount table to name its ZFS pool",
                path.display()
            ));
        }
        Err(error) => {
            return Err(format!(
                "{} cannot be placed in a ZFS pool ({error})",
                path.display()
            ));
        }
    };
    let pool: &str = facts
        .source
        .split('/')
        .next()
        .unwrap_or(facts.source.as_str());
    if pool.is_empty() {
        return Err(format!(
            "{} is on a ZFS mount with no pool name",
            path.display()
        ));
    }
    return Ok(Path::new("/proc/spl/kstat/zfs").join(pool).join("txgs"));
}

/// What:
///  Read the pool's transaction-group record with the crate's bounded plain-file reader,
///  or the reason it cannot be read.
/// Why:
///  The file is procfs state another program's namespace cannot grow past the kernel's 100 rows,
///  and the bounded read names a failure rather than waiting on a file that could be stuck.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readTxgs = (path) => readFileSync(path, { encoding: 'utf8', maxBytes: ZFS_TXGS_RECORD_READ_LIMIT });
/// ```
fn read_transaction_groups(path: &Path) -> Result<String, String> {
    let text: Vec<u8> = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(path, ZFS_TXGS_RECORD_READ_LIMIT) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Err(format!(
                "cannot read the ZFS write round record {} ({error})",
                path.display()
            ));
        }
    };
    return Ok(String::from_utf8_lossy(text.as_slice()).into_owned());
}

/// What:
///  Wait until the write round holding a portion commits,
///  using the given record reader,
///  sleep and clock,
///  and never fail:
///  an unreadable or empty record or a passed limit answers a skipped pause with its reason.
/// Why:
///  The state machine is separate from the filesystem so a control can show that a newer round alone does not end
///  the pause,
///  that the portion's own row in state `C` does,
///  and that every unreadable or empty record and the limit skip the pause instead of failing the add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitForCommittedRound = (read, sleep, elapsed, limit, poll) => { const first = read(); if (!first.ok) return skipped(first.reason); const rows = transactionGroups(first.text); if (!rows.length) return skipped("no transaction group"); const round = max(rows.map(r => r[0])); while (true) { if (elapsed() >= limit) return skipped(`round ${round} did not commit within ${limit}`); sleep(poll); const next = read(); if (!next.ok) return skipped(next.reason); const now = transactionGroups(next.text); if (!now.length) return skipped("no transaction group"); if (roundHasCommitted(now, round)) return waited; } };
/// ```
fn wait_for_committed_round(
    read_record: &mut dyn FnMut() -> Result<String, String>,
    sleep: &mut dyn FnMut(Duration),
    elapsed: &mut dyn FnMut() -> Duration,
    limit: Duration,
    poll: Duration,
) -> WriteRoundPause {
    let initial_text: String = match read_record() {
        Ok(text) => text,
        Err(reason) => return WriteRoundPause::Skipped(reason),
    };
    let initial_rows: Vec<(u64, char)> = transaction_groups(initial_text.as_str());
    let Some(round) = initial_rows.iter().map(|(number, _)| *number).max() else {
        return WriteRoundPause::Skipped(
            "the ZFS write round record holds no transaction group".to_owned(),
        );
    };
    loop {
        if elapsed() >= limit {
            return WriteRoundPause::Skipped(format!(
                "the ZFS write round {round} holding a copy portion did not commit within {} seconds",
                limit.as_secs()
            ));
        }
        sleep(poll);
        let text: String = match read_record() {
            Ok(text) => text,
            Err(reason) => return WriteRoundPause::Skipped(reason),
        };
        let rows: Vec<(u64, char)> = transaction_groups(text.as_str());
        if rows.is_empty() {
            return WriteRoundPause::Skipped(
                "the ZFS write round record holds no transaction group".to_owned(),
            );
        }
        if round_has_committed(rows.as_slice(), round) {
            return WriteRoundPause::Waited;
        }
    }
}

/// What:
///  Pause until the ZFS write round that holds this portion's clones has committed,
///  reading the pool's transaction-group record without root,
///  or answer why the pause is skipped.
/// Why:
///  A file fsync on ZFS calls `zil_commit` and returns after the intent log write,
///  which leaves the cloned blocks' new block reference table entries in the open transaction group;
///  the pool's world-readable txgs record shows when that group's row reaches state `C` or leaves history,
///  and waiting for that keeps the next portion in a new write round.
///  A missing,
///  unreadable or empty record and a passed limit skip the pause,
///  because copying files must never fail for a thing that only protects memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitForWriteRoundEnd = async (stageRoot) => { const path = txgsPath(stageRoot); if (!path.ok) return skipped(path.reason); const started = now(); return waitForCommittedRound(read(path), sleep, elapsed, LIMIT, POLL); };
/// ```
pub(crate) fn wait_for_write_round_end(stage_root: &Path) -> WriteRoundPause {
    let path: PathBuf = match transaction_group_record_path(stage_root) {
        Ok(path) => path,
        Err(reason) => return WriteRoundPause::Skipped(reason),
    };
    let started: std::time::Instant = std::time::Instant::now();
    let mut read_record = || -> Result<String, String> {
        return read_transaction_groups(path.as_path());
    };
    let mut sleep = |duration: Duration| {
        std::thread::sleep(duration);
    };
    let mut elapsed = || -> Duration {
        return started.elapsed();
    };
    return wait_for_committed_round(
        &mut read_record,
        &mut sleep,
        &mut elapsed,
        ZFS_WRITE_ROUND_WAIT_LIMIT,
        ZFS_WRITE_ROUND_POLL_INTERVAL,
    );
}

/// What:
///  Say a skipped pause once,
///  in the log the copy already writes,
///  naming its reason.
/// Why:
///  Each later portion meets the same missing record or passed limit,
///  so repeating the line for every portion would bury the copy's own summary;
///  one line tells the person the copy went on without pausing and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saySkippedPauseOnce = (state, outcome, say) => { if (state.said || outcome.kind !== 'skipped') return; state.said = true; say(`the ZFS copy goes on without pausing between portions: ${outcome.reason}`); };
/// ```
pub(crate) fn say_skipped_pause_once(
    said: &mut bool,
    outcome: &WriteRoundPause,
    say: &mut dyn FnMut(&str),
) {
    if *said {
        return;
    }
    let WriteRoundPause::Skipped(reason) = outcome else {
        return;
    };
    *said = true;
    say(format!("the ZFS copy goes on without pausing between portions: {reason}").as_str());
}

/// The bound's controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_zfs_clone_memory_bound_tests.rs"]
mod tests;
