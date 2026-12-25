//! What:
//!  The two decisions that keep the ignored-file copy's ZFS block clones from filling memory:
//!  whether one file is cloned at all,
//!  and when one portion of cloned files must be flushed so its new block reference table entries leave memory.
//! Why:
//!  On ZFS each cloned block adds one entry to the pool's block reference table (called the BRT),
//!  and those entries wait in memory until the write round that holds them commits;
//!  a round of hundreds of thousands of entries made the pool read gigabytes of metadata and stretched one write round
//!  past two minutes on 2026-12-25,
//!  while the desktop's kernel caches stood at 23 GB beside 4 GB of programs.
//!  Copying a file of at most one measured threshold by its bytes avoids the table entry a one-block file would add,
//!  and fsyncing one file of a portion ends its write round so the next portion starts with an empty table change set.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const isCloned = (size) => size > ZFS_CLONE_MINIMUM_FILE_BYTES;
//! const portionEnds = (heldBlocks, nextBlocks) => heldBlocks > 0 && heldBlocks + nextBlocks > ZFS_CLONE_PORTION_BLOCK_BOUND;
//! ```

use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::read_mount_facts;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    failure_with_cause,
};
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
///  The largest number of cloned blocks one portion may hold before it is flushed.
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
///  Whether the portion that already holds `held_blocks` must be flushed before adding `next_file_blocks`.
/// Why:
///  Starting a new write round before the bound is crossed keeps every round's table changes inside the bound;
///  an empty portion never ends,
///  because flushing before any file would add a sync with nothing to commit.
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
///  How long one portion waits for its ZFS write round to commit before the copy names the wait as a failure.
/// Why:
///  Four times the longest write round recorded in the 2026-12-25 incident,
///  135 s,
///  rounded up to ten minutes;
///  a pool that stopped committing must end the copy with the round named rather than wait forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZFS_WRITE_ROUND_WAIT_LIMIT = 600_000n;
/// ```
pub(crate) const ZFS_WRITE_ROUND_WAIT_LIMIT: Duration = Duration::from_secs(600);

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
pub(crate) const ZFS_TXGS_RECORD_READ_LIMIT: usize = 64 * 1024;

/// What:
///  The newest transaction group and its state from one read of `/proc/spl/kstat/zfs/<pool>/txgs`.
/// Why:
///  A transaction group in state `O` is open and accepting the portion's clones;
///  once its number is replaced by a newer one,
///  the round it held committed and its new table entries reached disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const latestTxg = (text) => text.split("\n").slice(1).map(line => line.split(/\s+/)).filter(p => p.length >= 3).map(p => [BigInt(p[0]), p[2]]).reduce((a, b) => b[0] > a[0] ? b : a);
/// ```
fn latest_transaction_group(text: &str) -> Option<(u64, char)> {
    let mut latest: Option<(u64, char)> = None;
    for line in text.lines().skip(1) {
        let mut fields = line.split_whitespace();
        let Some(number) = fields.next().and_then(|field| field.parse::<u64>().ok()) else {
            continue;
        };
        let Some(state) = fields.nth(1).and_then(|field| field.chars().next()) else {
            continue;
        };
        if latest.is_none_or(|(seen, _)| number > seen) {
            latest = Some((number, state));
        }
    }
    return latest;
}

/// What:
///  The path of the pool's transaction-group record for a path on a ZFS dataset.
/// Why:
///  An unprivileged program learns that a write round ended from this world-readable kstat file;
///  its directory is the pool's name,
///  the first component of the dataset name the mount table reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const txgsPath = (path) => `/proc/spl/kstat/zfs/${mountOf(path).source.split("/")[0]}/txgs`;
/// ```
fn transaction_group_record_path(path: &Path) -> Result<PathBuf, WorktreeCopyError> {
    let facts = match read_mount_facts(path) {
        Ok(Some(found)) => found,
        Ok(None) => {
            return Err(failure_with_cause(
                format!(
                    "{} has no mount in the mount table to name its ZFS pool",
                    path.display()
                )
                .as_str(),
                None,
            ));
        }
        Err(error) => {
            return Err(failure_with_cause(
                format!(
                    "{} cannot be placed in a ZFS pool ({error})",
                    path.display()
                )
                .as_str(),
                None,
            ));
        }
    };
    let pool: &str = facts
        .source
        .split('/')
        .next()
        .unwrap_or(facts.source.as_str());
    if pool.is_empty() {
        return Err(failure_with_cause(
            format!("{} is on a ZFS mount with no pool name", path.display()).as_str(),
            None,
        ));
    }
    return Ok(Path::new("/proc/spl/kstat/zfs").join(pool).join("txgs"));
}

/// What:
///  Read the pool's transaction-group record with the crate's bounded plain-file reader.
/// Why:
///  The file is procfs state another program's namespace cannot grow past the kernel's 100 rows,
///  and the bounded read names a failure rather than waiting on a file that could be stuck.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readTxgs = (path) => readFileSync(path, { encoding: 'utf8', maxBytes: ZFS_TXGS_RECORD_READ_LIMIT });
/// ```
fn read_transaction_groups(path: &Path) -> Result<String, WorktreeCopyError> {
    let text: Vec<u8> = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(path, ZFS_TXGS_RECORD_READ_LIMIT) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Err(failure_with_cause(
                format!("cannot read the ZFS write round record {} ({error})", path.display()).as_str(),
                None,
            ));
        }
    };
    return Ok(String::from_utf8_lossy(text.as_slice()).into_owned());
}

/// What:
///  Wait until the ZFS write round that holds this portion's clones has committed,
///  reading the pool's transaction-group record without root.
/// Why:
///  A file fsync on ZFS calls `zil_commit` and returns after the intent log write,
///  which leaves the cloned blocks' new block reference table entries in the open transaction group;
///  the pool's world-readable txgs record shows when that group is replaced by a newer one,
///  and waiting for that keeps the next portion in a new write round.
///  The cost is up to the pool's transaction-group timeout when the pool is idle,
///  and the measured costs of the old and new copies are in this change's commit message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitForWriteRoundEnd = async (stageRoot) => { const path = txgsPath(stageRoot); const round = latestTxg(read(path))[0]; while (true) { await sleep(100); if (latestTxg(read(path))[0] > round) return; } };
/// ```
pub(crate) fn wait_for_write_round_end(stage_root: &Path) -> Result<(), WorktreeCopyError> {
    let path: PathBuf = transaction_group_record_path(stage_root)?;
    let Some((round, _state)) =
        latest_transaction_group(read_transaction_groups(path.as_path())?.as_str())
    else {
        return Err(failure_with_cause(
            format!(
                "the ZFS write round record {} holds no transaction group",
                path.display()
            )
            .as_str(),
            None,
        ));
    };
    let started: std::time::Instant = std::time::Instant::now();
    loop {
        if started.elapsed() >= ZFS_WRITE_ROUND_WAIT_LIMIT {
            return Err(failure_with_cause(
                format!(
                    "the ZFS write round {round} holding a copy portion did not commit within {} seconds",
                    ZFS_WRITE_ROUND_WAIT_LIMIT.as_secs()
                )
                .as_str(),
                None,
            ));
        }
        std::thread::sleep(ZFS_WRITE_ROUND_POLL_INTERVAL);
        let Some((current, state)) =
            latest_transaction_group(read_transaction_groups(path.as_path())?.as_str())
        else {
            continue;
        };
        if current > round || (current == round && state == 'C') {
            return Ok(());
        }
    }
}

/// The bound's controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_zfs_clone_memory_bound_tests.rs"]
mod tests;
