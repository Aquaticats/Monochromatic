//! Controls for the ZFS clone decisions:
//! which file is cloned,
//! where one portion of cloned blocks ends,
//! when the pause for its write round ends,
//! and how a pause that cannot tell skips itself once.

use super::{
    WriteRoundPause,
    ZFS_BLOCK_BYTES,
    ZFS_CLONE_MINIMUM_FILE_BYTES,
    ZFS_CLONE_PORTION_BLOCK_BOUND,
    cloned_blocks_in_file,
    file_is_cloned_on_zfs,
    portion_ends_before_adding,
    portion_ranges,
    round_has_committed,
    say_skipped_pause_once,
    transaction_groups,
    wait_for_committed_round,
    wait_for_write_round_end,
};
use std::cell::Cell;
use std::path::Path;
use std::time::Duration;

/// What:
///  The header line of `/proc/spl/kstat/zfs/<pool>/txgs`.
/// Why:
///  The parser skips it,
///  and the text is built with the columns OpenZFS prints
///  (`module/zfs/spa_stats.c:208-212` of zfs-2.4.4).
const TXGS_HEADER: &str = "txg      birth            state ndirty       nread        nwritten     reads    writes   otime        qtime        wtime        stime\n";

/// Build a txgs record from row states in the format OpenZFS prints
/// (`module/zfs/spa_stats.c:251-257` of zfs-2.4.4),
/// so a control reads the states the producer writes.
fn txgs_record(rows: &[(u64, char)]) -> String {
    let mut text: String = String::from(TXGS_HEADER);
    for (round, state) in rows {
        text.push_str(
            format!(
                "{round:<8} {:<16} {state:<5} 0            0            0            0        0        0            0            0            0\n",
                1000
            )
            .as_str(),
        );
    }
    return text;
}

/// What:
///  A file at the measured threshold is filled by its bytes and a larger one is cloned.
/// Why:
///  The threshold exists so a one-block file adds no table entry to the pool's write round.
#[test]
fn a_file_is_cloned_only_above_the_measured_threshold() {
    // Source: ZFS_CLONE_MINIMUM_FILE_BYTES in worktree_copy_zfs_clone_memory_bound.rs, measured on the rented ZFS guest.
    assert!(!file_is_cloned_on_zfs(ZFS_CLONE_MINIMUM_FILE_BYTES));
    assert!(!file_is_cloned_on_zfs(ZFS_CLONE_MINIMUM_FILE_BYTES - 1));
    assert!(!file_is_cloned_on_zfs(0));
    assert!(file_is_cloned_on_zfs(ZFS_CLONE_MINIMUM_FILE_BYTES + 1));
    assert!(file_is_cloned_on_zfs(1024 * 1024 * 1024));
}

/// What:
///  Cloned blocks are counted from bytes in ZFS record-size units,
/// and a file copied by bytes adds none.
/// Why:
///  The bound counts table entries,
///  not files,
///  so one 1 GiB file must count as every block it clones.
#[test]
fn cloned_blocks_are_counted_from_the_file_size() {
    // Source: ZFS_BLOCK_BYTES in worktree_copy_zfs_clone_memory_bound.rs, the checkout's recordsize=32K.
    assert_eq!(cloned_blocks_in_file(ZFS_CLONE_MINIMUM_FILE_BYTES), 0);
    assert_eq!(cloned_blocks_in_file(ZFS_CLONE_MINIMUM_FILE_BYTES + 1), 2);
    assert_eq!(cloned_blocks_in_file(ZFS_CLONE_MINIMUM_FILE_BYTES * 2), 2);
    assert_eq!(
        cloned_blocks_in_file(1024 * 1024 * 1024),
        (1024 * 1024 * 1024) / ZFS_BLOCK_BYTES
    );
}

/// What:
///  A portion ends exactly when adding the next file would pass the bound,
/// and an empty portion never ends.
/// Why:
///  Every portion stays within the measured bound,
///  while a single file larger than the bound still gets a portion of its own rather than an empty flush before it.
#[test]
fn a_portion_ends_when_the_next_file_would_pass_the_bound() {
    // Source: ZFS_CLONE_PORTION_BLOCK_BOUND in worktree_copy_zfs_clone_memory_bound.rs, measured on the rented ZFS guest.
    assert!(!portion_ends_before_adding(
        0,
        ZFS_CLONE_PORTION_BLOCK_BOUND
    ));
    assert!(!portion_ends_before_adding(
        0,
        ZFS_CLONE_PORTION_BLOCK_BOUND + 1
    ));
    assert!(!portion_ends_before_adding(
        ZFS_CLONE_PORTION_BLOCK_BOUND - 1,
        1
    ));
    assert!(portion_ends_before_adding(
        ZFS_CLONE_PORTION_BLOCK_BOUND - 1,
        2
    ));
    assert!(portion_ends_before_adding(ZFS_CLONE_PORTION_BLOCK_BOUND, 1));
    assert!(!portion_ends_before_adding(
        ZFS_CLONE_PORTION_BLOCK_BOUND,
        0
    ));
}

/// What:
///  Entries are cut into contiguous portions only where the next file would pass the bound,
///  a copy of only byte-filled files is one portion,
///  and a file larger than the bound gets a portion of its own.
/// Why:
///  One portion with no boundary means the copy never pauses between portions,
///  and each portion is a contiguous range so stamps and gone entries keep manifest order.
#[test]
fn entries_are_cut_into_portions_at_the_bound() {
    let only_byte_filled: Vec<u64> = vec![0, 0, 0];
    assert_eq!(portion_ranges(only_byte_filled.as_slice()), vec![0..3]);
    let just_at_bound: Vec<u64> = vec![ZFS_CLONE_PORTION_BLOCK_BOUND - 1, 1];
    assert_eq!(portion_ranges(just_at_bound.as_slice()), vec![0..2]);
    let crossing: Vec<u64> = vec![ZFS_CLONE_PORTION_BLOCK_BOUND, 1];
    assert_eq!(portion_ranges(crossing.as_slice()), vec![0..1, 1..2]);
    let oversized_then_small: Vec<u64> = vec![ZFS_CLONE_PORTION_BLOCK_BOUND + 1, 0];
    assert_eq!(
        portion_ranges(oversized_then_small.as_slice()),
        vec![0..1, 1..2]
    );
    let empty: Vec<u64> = Vec::new();
    let no_portions: Vec<std::ops::Range<usize>> = Vec::new();
    assert_eq!(portion_ranges(empty.as_slice()), no_portions);
}

/// What:
///  A newer transaction group does not end the pause while the portion's own row is still open,
///  and the pause ends when that row is committed or has left the record beside a newer one.
/// Why:
///  ZFS opens the next round while the round holding the portion is still quiescing or syncing,
///  so three portions could stand in memory if a newer number alone ended the wait.
#[test]
fn a_newer_round_does_not_end_the_pause_until_the_portion_round_commits() {
    // Sources: the state letters and row states in module/zfs/spa_stats.c:223-230 of OpenZFS zfs-2.4.4.
    let still_open: String = txgs_record(&[(100, 'O')]);
    assert!(!round_has_committed(
        transaction_groups(still_open.as_str()).as_slice(),
        100
    ));
    let quiescing_beside_newer: String = txgs_record(&[(100, 'Q'), (101, 'O')]);
    assert!(!round_has_committed(
        transaction_groups(quiescing_beside_newer.as_str()).as_slice(),
        100
    ));
    let syncing_beside_newer: String = txgs_record(&[(100, 'S'), (101, 'O')]);
    assert!(!round_has_committed(
        transaction_groups(syncing_beside_newer.as_str()).as_slice(),
        100
    ));
    let committed: String = txgs_record(&[(100, 'C'), (101, 'O')]);
    assert!(round_has_committed(
        transaction_groups(committed.as_str()).as_slice(),
        100
    ));
    let left_history: String = txgs_record(&[(101, 'O'), (102, 'O')]);
    assert!(round_has_committed(
        transaction_groups(left_history.as_str()).as_slice(),
        100
    ));
}

/// What:
///  The wait returns only after the portion's row reaches committed,
///  through a newer open round that alone would have ended the old wait.
/// Why:
///  This is the sequence a ZFS pool produces during a pause,
///  and ending at the second read would let the next portion into memory too early.
#[test]
fn the_pause_waits_through_the_newer_round_until_the_row_is_committed() {
    let reads: Vec<String> = vec![
        txgs_record(&[(100, 'O')]),
        txgs_record(&[(100, 'Q'), (101, 'O')]),
        txgs_record(&[(100, 'C'), (101, 'O')]),
    ];
    let at: Cell<usize> = Cell::new(0);
    let mut read_record = || -> Result<String, String> {
        let index: usize = at.get();
        at.set(index + 1);
        return Ok(reads[index].clone());
    };
    let mut sleep = |_duration: Duration| {};
    let mut elapsed = || -> Duration {
        return Duration::ZERO;
    };
    let outcome: WriteRoundPause = wait_for_committed_round(
        &mut read_record,
        &mut sleep,
        &mut elapsed,
        Duration::from_secs(30),
        Duration::from_millis(100),
    );
    assert_eq!(outcome, WriteRoundPause::Waited);
    assert_eq!(at.get(), 3);
}

/// What:
///  An unreadable record,
///  an empty record,
///  a read that fails during the wait,
///  and a passed limit each answer a skipped pause naming its reason instead of an error.
/// Why:
///  A thing that only protects memory must never fail an add,
///  and the logged reason must tell the person which of these happened.
#[test]
fn every_unreadable_empty_or_uncommitted_record_skips_the_pause_with_its_reason() {
    let mut unreadable = || -> Result<String, String> {
        return Err("cannot read the ZFS write round record (No such file)".to_owned());
    };
    let mut sleep = |_duration: Duration| {};
    let mut elapsed = || -> Duration {
        return Duration::ZERO;
    };
    let absent: WriteRoundPause = wait_for_committed_round(
        &mut unreadable,
        &mut sleep,
        &mut elapsed,
        Duration::from_secs(30),
        Duration::from_millis(100),
    );
    assert!(
        matches!(&absent, WriteRoundPause::Skipped(reason) if reason.contains("cannot read")),
        "{absent:?}"
    );

    let mut empty = || -> Result<String, String> {
        return Ok(String::from(TXGS_HEADER));
    };
    let empty_outcome: WriteRoundPause = wait_for_committed_round(
        &mut empty,
        &mut sleep,
        &mut elapsed,
        Duration::from_secs(30),
        Duration::from_millis(100),
    );
    assert!(
        matches!(&empty_outcome, WriteRoundPause::Skipped(reason) if reason.contains("no transaction group")),
        "{empty_outcome:?}"
    );

    let failed_later: Vec<Result<String, String>> = vec![
        Ok(txgs_record(&[(100, 'O')])),
        Err("gone while waiting".to_owned()),
    ];
    let at: Cell<usize> = Cell::new(0);
    let mut read_fails_later = || -> Result<String, String> {
        let index: usize = at.get();
        at.set(index + 1);
        return failed_later[index].clone();
    };
    let later: WriteRoundPause = wait_for_committed_round(
        &mut read_fails_later,
        &mut sleep,
        &mut elapsed,
        Duration::from_secs(30),
        Duration::from_millis(100),
    );
    assert!(
        matches!(&later, WriteRoundPause::Skipped(reason) if reason.contains("gone while waiting")),
        "{later:?}"
    );

    let clock: Cell<Duration> = Cell::new(Duration::ZERO);
    let open_forever: String = txgs_record(&[(100, 'O')]);
    let mut never_commits = || -> Result<String, String> {
        return Ok(open_forever.clone());
    };
    let mut advance = |duration: Duration| {
        clock.set(clock.get() + duration);
    };
    let mut now = || -> Duration {
        return clock.get();
    };
    let timed_out: WriteRoundPause = wait_for_committed_round(
        &mut never_commits,
        &mut advance,
        &mut now,
        Duration::from_secs(30),
        Duration::from_secs(10),
    );
    assert!(
        matches!(&timed_out, WriteRoundPause::Skipped(reason) if reason.contains("did not commit within 30 seconds")),
        "{timed_out:?}"
    );
}

/// What:
///  A path that cannot be placed in a ZFS pool skips the pause instead of failing.
/// Why:
///  The entry point an add calls must answer,
///  never return an error,
///  when the mount table or the pool's record is not there.
#[test]
fn a_path_without_a_zfs_pool_skips_the_pause_instead_of_failing() {
    let outcome: WriteRoundPause =
        wait_for_write_round_end(Path::new("/nonexistent-for-zfs-pause-control"));
    assert!(
        matches!(&outcome, WriteRoundPause::Skipped(_)),
        "{outcome:?}"
    );
}

/// What:
///  A skipped pause is said once with its reason,
///  and a pause that waited says nothing.
/// Why:
///  Repeating the same reason for every later portion would bury the copy's summary,
///  while one line tells the person the copy went on without pausing and why.
#[test]
fn a_skipped_pause_is_said_once_with_its_reason() {
    let mut said: bool = false;
    let mut lines: Vec<String> = Vec::new();
    let outcome: WriteRoundPause = WriteRoundPause::Skipped(
        "the ZFS write round record holds no transaction group".to_owned(),
    );
    say_skipped_pause_once(&mut said, &outcome, &mut |line: &str| {
        lines.push(line.to_owned());
    });
    say_skipped_pause_once(&mut said, &outcome, &mut |line: &str| {
        lines.push(line.to_owned());
    });
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("goes on without pausing") && lines[0].contains("no transaction group"),
        "{lines:?}"
    );
    let mut waited_said: bool = false;
    let mut waited_lines: Vec<String> = Vec::new();
    say_skipped_pause_once(
        &mut waited_said,
        &WriteRoundPause::Waited,
        &mut |line: &str| {
            waited_lines.push(line.to_owned());
        },
    );
    assert!(waited_lines.is_empty(), "{waited_lines:?}");
}
