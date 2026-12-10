//! What:
//!  The three limit rules of the clone rung:
//! a source with changes whose clones would copy fewer bytes than its filesystem's whole-tree size threshold takes
//! Git's own checkout,
//! a clean source on ZFS whose tracked files average too few bytes a file takes it too,
//! and so does a
//!  source with more changed files than a cut derived from its tracked path count.
//! Why:
//!  A clone of a tree of small files costs more than Git's write of the same files,
//! because one clone a
//!  file costs more than Git's one write of it,
//! and a source with many changed paths pays the write step per path,
//! so the
//!  rung must decline both shapes,
//! or a clone would be slower than Git's own write of the same files.
//! A clean source is judged by its mean file size rather than its total,
//! because a clean tree of a few
//!  large files clones far quicker than Git's write of them
//! (`doc/decision/cli-git-clone-rung-partial-clone-of-a-dirty-source.md`,
//!  "The size limit on a clean source").
//! The mean rule has no value on btrfs:
//! no btrfs mean was measured to lose,
//! and the project answered "Clone as main does on btrfs;
//! keep the rule on ZFS and on filesystems nobody measured"
//! (the same record,
//! "No size rule on btrfs").
//! Neither has the whole-tree rule there:
//! the guest round that measured the dirty shapes on btrfs found the clone no slower than Git's own checkout on
//! every shape it ran,
//! 0.41 on this repository's tree,
//! 0.55,
//! 0.73,
//! 0.54 and 0.24 on the others,
//! which is the condition the project's answer set for dropping the limit on btrfs
//! (`doc/planning/cli-git-clone-rung-dirty-shapes-on-btrfs-measured.md`).
//! Every limit sends the add to Git's own checkout,
//! and a declined add costs what `main` paid for the same source:
//! the source check and then Git's own checkout,
//! never less and never much more.
//!
//! Since 2026-12-02 every value here is judged by the ratio to the checkout a declined add runs,
//! which is Git with the wrapper's own `-c checkout.workers=0` and so checks out in parallel,
//! and the ratio to plain Git is reported beside it
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "The run a clone limit is judged against").
//! The round that measured all three again,
//! with both ratios,
//! on XFS,
//! btrfs and ZFS,
//! is `doc/planning/cli-git-clone-rung-limits-judged-by-the-declined-adds-checkout-measured.md`:
//! it moved the mean edge and gave the changed-path cut a count of its own on every filesystem but ZFS,
//! and it left the whole-tree size and ZFS's quarter of the tracked paths where they were.
//! A clean tree this rung declines measured 1.07 to 1.24 times Git's own checkout in the recheck's guest,
//! the source check and,
//! on some,
//! a Git call inside the ladder;
//! a dirty tree it declines measured 0.94 to 1.04 of it,
//! inside the round's spread
//! (`~/temp/agent/integration-recheck-clone-rung-partial-clone-2026-11-22/keep/review.md`,
//! "RM2" and "The owner's requirement per shape").
//! What a declined add loses is the clone's gain.
//! Every value is
//!  provisional and open to the project's veto:
//! the decision record accepted the proposal's option "clone with limits",
//! and left the values to this build,
//! to be pinned at a measured edge with the measurement beside each
//!  (`doc/decision/cli-git-clone-rung-partial-clone-of-a-dirty-source.md`,
//!  "Left to the build").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const entries = storedStats(source.indexBytes, source.hashLength);
//! const reason = entries && (source.dirty ? tooSmallATree(entries) : tooSmallAFilesMean(entries) ?? tooManyChangedPaths(source, entries));
//! ```

use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::{
    FilesystemKind,
    filesystem_kind,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::StatEntry;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use std::path::Path;

/// The fewest tracked bytes a source with changes must hold for the clone rung to serve its add.
///
/// Provenance:
/// pinned at the winning edge of the measured bracket.
/// On the fenced rung,
/// in position-balanced rounds against Git's own checkout with an identical-binary control,
/// a dirty source lost at every size below this repository's tree:
/// 1.30 at 10,001 files of 2,600 bytes (about 26,000,028 bytes),
/// and 1.32 (1.03 to 1.71,
/// identical control 1.40,
/// 8 counted rounds) at 10,001 files of 26,000 bytes (260,000,028 bytes,
/// measured 2026-11-21 for this pin);
/// this repository's own tree of 24,621 files and 763,289,228 bytes,
/// the tree that round measured,
/// won at 0.73 to 0.81 of it.
/// The rung's fence reads cost about as much whatever the tree holds
/// (`git ls-tree` alone is 275 ms at 24,621 paths,
/// 110 ms at 10,001),
/// while Git's own checkout grows with the bytes,
/// so the rung loses wherever Git's checkout is shorter than those reads.
/// No size between 260 MB and this tree was measured a win,
/// so the pin sits at the top of the bracket,
/// just under the tree that won,
/// and no unmeasured size is cloned.
///
/// The limit applies only to a source with changes,
/// where every measurement above was taken.
/// A clean source is judged by `the_smallest_mean_tracked_file`,
/// so a clean tree of a few large files clones whatever its total.
///
/// The Btrfs round measured the same three shapes again in one guest,
/// its own file system a 12 GiB loop-backed image mounted at `/mnt/dirty-shapes`,
/// with the identical-binary control and Git's own checkout as the arms,
/// and the clone was no slower there on any of them:
/// 0.73 (0.60 to 1.13) on the 26 MB tree,
/// 0.55 (0.49 to 0.98) on the 260 MB tree,
/// and 0.41 (0.32 to 0.70) on this repository's tree,
/// and it added the shape the release pass found costly,
/// twenty files of 8,000,000 bytes with one untracked file,
/// at 0.54 (0.34 to 0.96),
/// with its clean twin at 0.24 (0.19 to 0.28)
/// (`doc/planning/cli-git-clone-rung-dirty-shapes-on-btrfs-measured.md`,
/// "The shapes,
/// ratio by ratio").
/// So btrfs takes no whole-tree rule
/// (`the_fewest_tracked_bytes_that_keep_the_clone_rung`),
/// and this value is the ZFS one and the one an unmeasured filesystem takes.
///
/// The deciding comparison,
/// measured 2026-12-02:
/// this value does not move.
/// The project's answer of 2026-12-02 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// "The run a clone limit is judged against") judges every limit by the ratio to the checkout a declined add runs,
/// which is Git with the wrapper's own `-c checkout.workers=0` and so checks out in parallel.
/// On a rented `c3-16-flex` machine
/// (`doc/planning/cli-git-clone-rung-limits-judged-by-the-declined-adds-checkout-measured.md`),
/// the copy of a source with three changed paths took 2.486 times that checkout at 26,002,607 bytes
/// (2.121 to 2.928,
/// 0 of 8 rounds at or below 1.0) and 2.060 times it at 260,026,007 bytes
/// (1.791 to 2.260,
/// 0 of 8) on XFS,
/// 1.933 (1.768 to 3.028) and 1.418 (0.400 to 2.257) on ZFS,
/// and 0.910 times it (0.849 to 0.960,
/// 8 of 8) on this repository's tree of 878,333,266 bytes and 33,994 paths on XFS,
/// 0.601 (0.461 to 0.826,
/// 8 of 8) on ZFS.
/// So every measured size below this pin loses to the deciding checkout and the one measured size above it wins,
/// which is the edge this pin was already placed at.
///
/// Provisional and open to the project's veto,
/// and to a lower value once a size below this tree is measured a win on ZFS.
pub const THE_FEWEST_TRACKED_BYTES_THAT_KEEP_THE_CLONE_RUNG: u64 = 762_000_000;

/// What:
///  The fewest bytes a source with changes must have its clones carry for this filesystem's clone to be quicker than
/// Git's own checkout,
/// or nothing for a filesystem whose sources with changes are cloned whatever their size.
/// Why:
///   The measurements differ by filesystem as the clean rule's do:
/// on ZFS the clone lost below this repository's tree,
/// while on btrfs it won on every dirty shape the round ran,
/// and the project answered "Yes,
/// after one Btrfs round" to dropping the limit there once that round showed no loss
/// (`doc/decision/cli-git-clone-rung-four-answers-after-the-alpha-45-release-pass.md`,
/// "The dirty-tree limit on Btrfs (D2)",
/// and the round itself,
/// `doc/planning/cli-git-clone-rung-dirty-shapes-on-btrfs-measured.md`).
/// A filesystem nobody measured takes the safest measured limit,
/// which is the ZFS one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limit = kind === 'btrfs' ? undefined : kind === 'zfs' ? ZFS : safest();
/// ```
pub fn the_fewest_tracked_bytes_that_keep_the_clone_rung(kind: FilesystemKind) -> Option<u64> {
    return match kind {
        // The project's answer stands on the round that measured the dirty shapes on btrfs and found no loss there
        // (`doc/planning/cli-git-clone-rung-dirty-shapes-on-btrfs-measured.md`), so a btrfs source with changes is
        // cloned whatever its size, as a clean one is.
        FilesystemKind::Btrfs => None,
        FilesystemKind::Zfs => Some(THE_FEWEST_TRACKED_BYTES_THAT_KEEP_THE_CLONE_RUNG),
        FilesystemKind::Overlayfs | FilesystemKind::Other => {
            Some(THE_FEWEST_TRACKED_BYTES_THAT_KEEP_THE_CLONE_RUNG)
        }
    };
}

/// The smallest mean tracked file size a clean source on ZFS may have and still be cloned.
///
/// Before 2026-12-02 this was 2,600,
/// and the argument for it was the recheck's pooled points of this round's ZFS
/// rounds,
/// each the copy's time over plain Git's own checkout in the same round:
/// 2,599 read 1.23 with 11 of 12
/// rounds above 1.0 and was the one mean with a clear loss,
/// so the edge sat just above it,
/// as the project's answer
/// "lower it to about 3,000 bytes a file ... decline only below,
/// where the clone clearly loses" asked
/// (`doc/planning/cli-git-clone-rung-partial-clone-of-a-dirty-source.md`,
/// "The measured clean-source mean-file edge").
///
/// The deciding comparison,
/// measured 2026-12-02,
/// moved this edge from 2,600.
/// Judged by the checkout a declined add runs
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// "The run a clone limit is judged against"),
/// which is Git with the wrapper's own `-c checkout.workers=0`,
/// a clean tree of 10,002 paths on ZFS took 1.769 times that checkout at a mean of 2,600 bytes a file
/// (1.593 to 1.836,
/// 0 of 8 rounds at or below 1.0),
/// 1.595 times it at 8,000 bytes a file
/// (1.335 to 1.704,
/// 0 of 8),
/// and 0.779 times it at 26,000 bytes a file (0.319 to 1.374,
/// 4 of 8),
/// which is not told apart from parity.
/// So the edge sits at the smallest whole number of bytes above the last mean the copy lost every round at,
/// 8,000,
/// and a clean tree averaging that or more is cloned.
/// On the old edge a clean tree copied 1.769 times as long as the checkout,
/// so the old value cloned the slower
/// route (`doc/planning/cli-git-clone-rung-limits-judged-by-the-declined-adds-checkout-measured.md`).
///
/// Provisional and open to the project's veto.
pub const THE_SMALLEST_MEAN_TRACKED_FILE_ON_ZFS: u64 = 8_001;

/// What:
///  The mean edge of one filesystem,
/// or nothing for a filesystem whose clean sources are cloned whatever their mean.
/// Why:
///   The measured filesystems differ:
/// ZFS's copy of a tree of small files costs more than Git's write of it,
/// while no btrfs mean measured lost,
/// and the pin of 49 bytes made a clean btrfs tree under it 1.36 to 1.62 times `main` in the recheck's guest
/// (its finding RH1,
/// and the project's answer "No size rule on btrfs").
/// A filesystem nobody measured takes the safest measured edge,
/// which is the higher of the two (see `the_safest_mean_tracked_file`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const edge = kind === 'btrfs' ? undefined : kind === 'zfs' ? ZFS : safest();
/// ```
pub fn the_smallest_mean_tracked_file(kind: FilesystemKind) -> Option<u64> {
    return match kind {
        // The project answered "Clone as main does on btrfs; keep the rule on ZFS and on filesystems nobody measured"
        // (`doc/decision/cli-git-clone-rung-partial-clone-of-a-dirty-source.md`, "No size rule on btrfs").
        FilesystemKind::Btrfs => None,
        FilesystemKind::Zfs => Some(THE_SMALLEST_MEAN_TRACKED_FILE_ON_ZFS),
        FilesystemKind::Overlayfs | FilesystemKind::Other => Some(the_safest_mean_tracked_file()),
    };
}

/// What:
///  The smallest mean tracked file a clean source may have and still be cloned on a filesystem nobody measured,
/// which is the safest of the measured edges.
/// Why:
///   overlayfs is not measured,
/// and the two measured edges differ:
/// ZFS declines a clean source below 8,001 bytes a file,
/// while XFS with reflink,
///  which the code reads as `FilesystemKind::Other`,
///  declines it below 26,001.
/// An unmeasured filesystem takes the higher of the two,
/// so that no clean tree is cloned on a filesystem that could copy files as slowly as the slowest measured one.
/// The alternative,
/// no rule on an unmeasured filesystem,
/// is put to the project in `SPEC.md` and is not decided.
///
/// The XFS edge,
/// measured 2026-12-02 against the checkout a declined add runs
/// (`doc/planning/cli-git-clone-rung-limits-judged-by-the-declined-adds-checkout-measured.md`):
/// a clean tree of 10,002 paths took 2.119 times that checkout at a mean of 2,600 bytes a file
/// (1.748 to 2.552,
/// 0 of 8 rounds at or below 1.0),
/// 2.092 at 8,000 (1.927 to 2.315,
/// 0 of 8)
/// and 1.773 at 26,000 (1.589 to 2.068,
/// 0 of 8),
/// so the edge sits at the smallest whole number above 26,000.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const safest = Math.max(THE_SMALLEST_MEAN_TRACKED_FILE_ON_ZFS, THE_SMALLEST_MEAN_TRACKED_FILE_ON_XFS);
/// ```
pub fn the_safest_mean_tracked_file() -> u64 {
    let zfs: u64 = THE_SMALLEST_MEAN_TRACKED_FILE_ON_ZFS;
    let xfs: u64 = THE_SMALLEST_MEAN_TRACKED_FILE_ON_XFS;
    return if zfs > xfs { zfs } else { xfs };
}

/// The smallest mean tracked file a clean source may have and still be cloned on XFS with reflink.
///
/// Measured 2026-12-02 against the checkout a declined add runs,
/// on a loop-backed XFS image:
/// the copy took 2.119 times the checkout at a mean of 2,600 bytes a file (0 of 8 rounds at or below 1.0),
/// 2.092 at 8,000 (0 of 8) and 1.773 at 26,000 (0 of 8),
/// so 26,001 is the smallest whole number above the last mean the copy lost every round at
/// (`doc/planning/cli-git-clone-rung-limits-judged-by-the-declined-adds-checkout-measured.md`).
/// The code reads XFS as `FilesystemKind::Other`,
/// so this edge is the one `the_safest_mean_tracked_file`
/// gives a filesystem whose own mean was never measured.
///
/// Provisional and open to the project's veto.
const THE_SMALLEST_MEAN_TRACKED_FILE_ON_XFS: u64 = 26_001;

/// What:
///  The changed paths the clone rung still clones a source with,
/// chosen by the source's filesystem:
/// a quarter of its tracked paths on ZFS,
///  which the round of 2026-12-02 left as it stood,
/// and a hundredth of them,
///  never fewer than 500,
///  elsewhere,
/// where the copy lost every counted round at 1,000 changed paths of this repository's tree.
/// Why:
///   In the round's two XFS states separated by 997 changed paths,
/// the deciding comparison's copy paid about half a millisecond for each,
/// while the checkout it is judged against grows with the filesystem's own speed,
/// so the count a copy still serves differs by filesystem as the mean edge does.
/// On ZFS the checkout of this repository's tree took 3,832 ms against XFS's 2,059,
/// and the round measured the copy up to 4,249 changed paths,
/// which is an eighth of that tree:
///  0.717 at 250,
/// 0.923 at 500,
///  0.880 at 1,000,
///  0.956 at 2,000 and 0.936 at 4,249,
/// 8,
///  8,
///  7,
///  6 and 6 of 8 rounds at or below 1.0.
/// The quarter the code keeps on ZFS,
/// 8,498 of the tree,
/// is the value it stood at before that round and is not changed by it,
/// and the span from 4,250 to 8,498 changed paths was not measured.
/// Every other filesystem takes the more careful
/// XFS measurement,
///  which is also the one btrfs's single reading requires
/// (a quarter of this repository's tree copied 1.219 times the checkout there,
///  0 of 8 rounds at or below 1.0).
///
/// The quarter itself is older than that round:
/// 6,000 changed paths of 24,620 cloned at 1.00 to 1.05 of plain Git's own checkout,
/// 20,000 of 24,620 (81 per cent) lost at 1.68 to 1.74 of it,
/// and a quarter of 24,620 is 6,155,
/// which keeps the measured parity point and declines the measured loss
/// (`doc/decision/cli-git-clone-rung-partial-clone-of-a-dirty-source.md`,
/// "The measurements it rests on").
///
/// The round that measured both is
/// `doc/planning/cli-git-clone-rung-limits-judged-by-the-declined-adds-checkout-measured.md`.
///
/// Provisional and open to the project's veto.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cut = kind === 'zfs' ? tracked / 4 : Math.max(tracked / 100, 500);
/// ```
pub fn the_changed_file_cut(
    tracked: usize,
    kind: FilesystemKind,
) -> usize {
    if kind == FilesystemKind::Zfs {
        return tracked / THE_SHARE_OF_TRACKED_PATHS_A_CLONE_STILL_SERVES_ON_ZFS_DIVISOR;
    }
    let share: usize = tracked / THE_SHARE_OF_TRACKED_PATHS_A_CLONE_STILL_SERVES_DIVISOR;
    return if share > THE_CHANGED_PATHS_A_CLONE_STILL_SERVES {
        share
    } else {
        THE_CHANGED_PATHS_A_CLONE_STILL_SERVES
    };
}

/// The changed tracked paths the clone rung still serves however few paths a source has,
/// on a filesystem that is not ZFS.
///
/// Measured 2026-12-02 on this repository's tree,
/// where the copy took 1.089 times the checkout at 500 changed paths
/// (2 of 8 counted rounds at or below 1.0) and 1.151 at 1,000 (0 of 8),
/// so 500 is the last count the copy did not clearly lose at
/// (`doc/planning/cli-git-clone-rung-limits-judged-by-the-declined-adds-checkout-measured.md`).
/// The floor also keeps a tree of few paths and many bytes cloning,
/// which a share alone would decline at its first changed path:
/// twenty files of 8,000,000 bytes with nothing changed copied at 0.208 of plain Git's checkout
/// (`doc/planning/cli-git-clone-rung-shapes-on-xfs-measured.md`).
const THE_CHANGED_PATHS_A_CLONE_STILL_SERVES: usize = 500;

/// The share of a tree's tracked paths the clone rung still serves on a filesystem that is not ZFS,
/// as `1 / this`.
///
/// A hundredth,
/// measured 2026-12-02:
/// the copy's write of the changed paths is what makes it slower,
/// so a tree that changes a hundredth of its paths copies about what it saves.
const THE_SHARE_OF_TRACKED_PATHS_A_CLONE_STILL_SERVES_DIVISOR: usize = 100;

/// The share of a tree's tracked paths the clone rung still serves on ZFS,
/// as `1 / this`,
/// which is the conversion fence's own decline share.
///
/// Measured 2026-12-02 on this repository's tree,
/// up to 4,249 changed paths,
/// an eighth of it:
/// the copy took 0.717 times the deciding checkout at 250 changed
/// paths,
/// 0.923 at 500,
/// 0.880 at 1,000,
/// 0.956 at 2,000 and 0.936 at 4,249,
/// 8,
/// 8,
/// 7,
/// 6 and 6 of 8 rounds at or below 1.0.
/// The quarter this share keeps is the value that stood before that round and is not changed by it,
/// and the span from 4,250 to 8,498 changed paths was not measured.
const THE_SHARE_OF_TRACKED_PATHS_A_CLONE_STILL_SERVES_ON_ZFS_DIVISOR: usize = 4;

/// What:
///  The source's index entries with their recorded stat data,
/// read once for every limit and for the rung itself.
/// Why:
///   The limits and the copies all read the same entries,
/// and each parse of this repository's 24,648-entry index costs about 2 ms,
/// so one read is shared rather than repeated
/// (the integration pass's low L1).
/// An index this reader cannot read is nothing here,
/// and the rung refuses it later with its own reason.
///
/// The index records a tracked file's size in 32 bits,
/// so a file of 4 GiB or more counts modulo 2^32,
/// exactly as Git's own index records it,
/// and a tree dominated by such files can read as small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = storedStats(source.clean.indexBytes, source.clean.hashLength) ?? undefined;
/// ```
pub fn tracked_entries(source: &SnapshotSource) -> Option<Vec<StatEntry>> {
    return stored_stats(
        source.clean.index_bytes.as_slice(),
        source.clean.hash_length,
    );
}

/// What:
///  The bytes the source's index records for its tracked files.
/// Why:
///   The size limits sum the sizes the index already holds,
/// so they cost no Git run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const total = entries.reduce((sum, entry) => sum + entry.stored.size, 0);
/// ```
pub fn tracked_bytes(entries: &[StatEntry]) -> u64 {
    let total: u64 = entries
        .iter()
        .map(|entry| {
            return u64::from(entry.stored.size);
        })
        .sum();
    return total;
}

/// What:
///  The mean tracked file size the index records,
/// or nothing for a tree of no tracked paths.
/// Why:
///   A clean source is declined or cloned by this mean,
/// and an empty tree is a state the source check has already refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mean = Math.floor(total / entries.length);
/// ```
pub fn mean_tracked_file(entries: &[StatEntry]) -> Option<u64> {
    if entries.is_empty() {
        return None;
    }
    return Some(tracked_bytes(entries) / entries.len() as u64);
}

/// What:
///  The sentence a limit sends an add to Git's own checkout with,
///  for a source with changes whose copies would carry too few bytes to be quicker than Git's write.
/// Why:
///   The add's own line is the route's lead followed by one of these sentences,
/// and the sentence is built here rather than inside the limit
/// so that a control can read the words on a filesystem that has no such limit:
/// two of the three limits apply on no btrfs source,
/// which is the fixture root of every control on a rented machine.
/// The words say what the wrapper did not do (copy the tracked files)
/// and why (Git writing them was quicker),
/// and carry the two numbers the limit compared,
/// which is what a person deciding whether the limit should move needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = (root, carried, limit) => `copying the tracked files of ${root} would have been slower than Git writing them: they come to ${carried} bytes, and a copy needs ${limit} bytes or more to be quicker (an edge measured on ZFS)`;
/// ```
fn a_copy_of_a_tree_below_the_whole_tree_limit_would_have_been_slower(
    root: &Path,
    bytes_the_clones_carry: u64,
    limit: u64,
) -> String {
    return format!(
        "copying the tracked files of {} would have been slower than Git writing them: they come to {} bytes, and a copy needs {} bytes or more to be quicker (an edge measured on ZFS)",
        shown(root),
        bytes_the_clones_carry,
        limit
    );
}

/// What:
///  The sentence a limit sends an add to Git's own checkout with,
///  for a clean source whose mean tracked file is too small for a copy to be quicker than Git's write.
/// Why:
///   It is the mean limit's own words,
///  and it is built here for the reason the whole-tree sentence is:
/// a control reads it on a filesystem that has no such edge,
/// and the words say what was not done,
///  why,
///  and the two numbers compared.
/// The edge differs by filesystem since 2026-12-02,
///  so the sentence names the filesystem whose measurement it is:
/// an overlayfs source takes XFS's edge,
///  and a sentence that claimed ZFS there would name a measurement that
/// never ran on that source's filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = (root, mean, edge, measuredOn) => `copying the tracked files of ${root} would have been slower than Git writing them: they average ${mean} bytes a file, and a copy needs ${edge} bytes a file or more to be quicker (an edge measured on ${measuredOn})`;
/// ```
fn a_copy_of_a_tree_below_the_mean_file_edge_would_have_been_slower(
    root: &Path,
    mean: u64,
    edge: u64,
    measured_on: &str,
) -> String {
    return format!(
        "copying the tracked files of {} would have been slower than Git writing them: they average {} bytes a file, and a copy needs {} bytes a file or more to be quicker (an edge measured on {})",
        shown(root),
        mean,
        edge,
        measured_on
    );
}

/// What:
///  The filesystem whose measurement a clean source's mean edge is,
/// in the words the sentence carries.
/// Why:
///   The two measured edges differ (8,001 bytes a file on ZFS,
///  26,001 on XFS),
/// and every other filesystem takes the higher of them,
/// so a sentence that named one filesystem for every source would be false on the others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const measuredOn = kind === 'zfs' ? 'ZFS' : 'XFS with reflink';
/// ```
fn the_filesystem_a_mean_edge_was_measured_on(kind: FilesystemKind) -> &'static str {
    return match kind {
        FilesystemKind::Zfs => "ZFS",
        FilesystemKind::Btrfs | FilesystemKind::Overlayfs | FilesystemKind::Other => {
            "XFS with reflink"
        }
    };
}

/// What:
///  The sentence a limit sends an add to Git's own checkout with,
///  for a source whose changed paths are more than a copy still serves.
/// Why:
///   It is the changed-path cut's own words,
///  built here so a control reads them on any filesystem,
/// and it names the two counts and the cut
/// because a person reading it decides whether the next measurement should move the cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = (root, changed, tracked, cut) => `copying the tracked files of ${root} would have been slower than Git writing them: ${changed} of its ${tracked} tracked files have changes, and a copy needs no more than ${cut} of them changed to be quicker`;
/// ```
fn a_copy_of_more_changed_paths_than_the_cut_would_have_been_slower(
    root: &Path,
    changed: usize,
    tracked: usize,
    cut: usize,
) -> String {
    return format!(
        "copying the tracked files of {} would have been slower than Git writing them: {} of its {} tracked files have changes, and a copy needs no more than {} of them changed to be quicker",
        shown(root),
        changed,
        tracked,
        cut
    );
}

/// What:
///  The reason the whole-tree size limit sends a source with changes to Git's own checkout,
/// in words,
/// or nothing when the rung may clone it.
/// Why:
///   A declined add costs what `main` paid for the same source:
/// the source check and then Git's own checkout,
/// so the person is owed the numbers the decision was made on rather than a bare refusal
/// (`AGENTS.md`,
/// rule `DGT`).
/// The limit is chosen by the source's filesystem
/// (`the_fewest_tracked_bytes_that_keep_the_clone_rung`),
/// and nothing is asked where it has none:
/// a btrfs source with changes is cloned whatever its size,
/// as the round that measured those shapes found the clone no slower than Git's own checkout on every one
/// (`doc/planning/cli-git-clone-rung-dirty-shapes-on-btrfs-measured.md`).
/// The words name the input and what happens,
/// and the route's own lead says who wrote the worktree
/// (the integration pass's low L4).
/// `bytes_the_clones_carry` is the sum the caller read from the fence's attributes
/// (`AttributeFence::bytes_the_clones_carry`),
///  not the index's total:
/// the project answered "Sum only what it clones"
/// (`doc/decision/cli-git-clone-rung-four-answers-after-the-alpha-45-release-pass.md`,
/// "What the whole-tree limit sums (D3)"),
///  so a path an attribute rule hands to Git is not counted.
/// The figure was measured on ZFS,
/// and the sentence says so rather than stating a speed as a fact about the person's filesystem
/// (the release pass over alpha.45's finding M3).
/// The words themselves are
/// `a_copy_of_a_tree_below_the_whole_tree_limit_would_have_been_slower`,
///  beside the limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limit = theFewestTrackedBytes(kindOf(source)); const reason = limit !== undefined && carried < limit ? `...` : undefined;
/// ```
pub fn reason_the_tree_is_too_small(
    source: &SnapshotSource,
    bytes_the_clones_carry: u64,
) -> Option<String> {
    let kind: FilesystemKind =
        filesystem_kind(source.root.as_path()).unwrap_or(FilesystemKind::Other);
    let limit: u64 = the_fewest_tracked_bytes_that_keep_the_clone_rung(kind)?;
    if bytes_the_clones_carry >= limit {
        return None;
    }
    return Some(
        a_copy_of_a_tree_below_the_whole_tree_limit_would_have_been_slower(
            source.root.as_path(),
            bytes_the_clones_carry,
            limit,
        ),
    );
}

/// What:
///  The reason the mean-file limit sends a clean source to Git's own checkout,
/// in words,
/// or nothing when the rung may clone it.
/// Why:
///   A clean tree of many small files costs more to clone than to write through Git,
/// and a clean tree of few large files costs far less,
/// so the mean file size decides rather than the total
/// (`doc/decision/cli-git-clone-rung-partial-clone-of-a-dirty-source.md`,
/// "The size limit on a clean source").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = mean < THE_SMALLEST_MEAN ? `...` : undefined;
/// ```
pub fn reason_the_mean_file_is_too_small(
    source: &SnapshotSource,
    entries: &[StatEntry],
) -> Option<String> {
    let mean: u64 = mean_tracked_file(entries)?;
    // An unreadable filesystem takes the safest measured edge, as an unmeasured one does;
    // btrfs has none, and a clean btrfs source is cloned whatever its mean.
    let kind: FilesystemKind =
        filesystem_kind(source.root.as_path()).unwrap_or(FilesystemKind::Other);
    let edge: u64 = the_smallest_mean_tracked_file(kind)?;
    if mean >= edge {
        return None;
    }
    return Some(
        a_copy_of_a_tree_below_the_mean_file_edge_would_have_been_slower(
            source.root.as_path(),
            mean,
            edge,
            the_filesystem_a_mean_edge_was_measured_on(kind),
        ),
    );
}

/// What:
///  The reason the changed-file cut sends this source to Git's own checkout,
/// in words,
/// or nothing when the rung may clone it.
/// Why:
///   The cut is a share of the tracked paths,
///  or a floor of them on every filesystem but ZFS,
/// so the sentence must name both numbers and the cut it applied:
/// a person reading it
///  decides whether the next measurement should move the cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = changed > theChangedFileCut(tracked) ? `...` : undefined;
/// ```
pub fn reason_too_many_changed_paths(
    source: &SnapshotSource,
    entries: &[StatEntry],
) -> Option<String> {
    let tracked: usize = entries.len();
    let changed: usize = source.dirty.as_ref().map_or(0, |changes| {
        return changes.tracked;
    });
    let kind: FilesystemKind =
        filesystem_kind(source.root.as_path()).unwrap_or(FilesystemKind::Other);
    let cut: usize = the_changed_file_cut(tracked, kind);
    if changed <= cut {
        return None;
    }
    return Some(
        a_copy_of_more_changed_paths_than_the_cut_would_have_been_slower(
            source.root.as_path(),
            changed,
            tracked,
            cut,
        ),
    );
}

/// What:
///  The reason the clone rung declines this source for its size or its changes,
/// in words,
/// or nothing when the rung may clone it.
/// Why:
///   The limit is chosen by what the source has changed:
/// a source with a tracked change is judged by its whole-tree size,
/// where every measurement of that limit was taken,
/// and a source with no tracked change by its mean file size,
/// because an untracked file alone is no changed file
/// (`the_cut_declines_one_changed_path_more_than_its_share_and_ignores_untracked_ones`),
/// and the mean is the limit the project chose for a tree it calls clean
/// (`doc/decision/cli-git-clone-rung-four-answers-after-the-alpha-45-release-pass.md`,
/// "A source whose only change is untracked (D1)").
/// Each of those two is chosen again by the source's filesystem:
/// btrfs has neither of them
/// (`the_fewest_tracked_bytes_that_keep_the_clone_rung`,
/// `the_smallest_mean_tracked_file`),
/// so a btrfs source takes only the changed-file cut.
/// The changed-file cut applies to both.
/// Both limits are asked before the rung's fence,
/// its claim on a stage name and its first copy,
/// so a declined add pays none of them.
/// `bytes_the_clones_carry` is the whole-tree sum the caller read from the fence's attributes before it asked
/// (`AttributeFence::bytes_the_clones_carry`):
/// what the clones would copy,
///  not every tracked byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const size = changedTrackedFiles(source) ? tooSmallATree(read.bytesTheClonesCarry()) : tooSmallAFilesMean(entries);
/// const reason = size ?? tooManyChangedPaths(source, entries);
/// ```
pub fn decline_before_cloning(
    source: &SnapshotSource,
    entries: &[StatEntry],
    bytes_the_clones_carry: u64,
) -> Option<String> {
    let by_size: Option<String> = match changed_tracked_files(source) {
        0 => reason_the_mean_file_is_too_small(source, entries),
        _changed => reason_the_tree_is_too_small(source, bytes_the_clones_carry),
    };
    return by_size.or_else(|| {
        return reason_too_many_changed_paths(source, entries);
    });
}

/// What:
///  The tracked files the source's own status changed,
/// which is nothing for a source whose only difference is an untracked file or stale stat data.
/// Why:
///   The two size limits were measured on different shapes:
/// the whole-tree one on sources with changes,
/// the mean one on trees the project calls clean,
/// so the count decides which measurement applies
/// (`decline_before_cloning`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changed = source.dirty?.tracked ?? 0;
/// ```
pub fn changed_tracked_files(source: &SnapshotSource) -> usize {
    return source.dirty.as_ref().map_or(0, |changes| {
        return changes.tracked;
    });
}

/// What:
///  The path as the text of a sentence,
/// with every control character replaced.
/// Why:
///   A path on a terminal or in the journal must not carry an escape sequence or start a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replace(/\p{Cc}/gu, '?')
/// ```
fn shown(path: &Path) -> String {
    return crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_changed_paths::plain(
        path.display().to_string().as_str(),
    );
}

/// Controls for the two limits stay out of the release executable.
#[cfg(test)]
#[path = "worktree_clone_rung_limits_tests.rs"]
mod tests;
