# How a ZFS worktree add can find its leave-outs without listing every folder

**Written by Claude**.
Unapproved and non-final.
Design only on 2026-12-26T00:43:11+00:00;
no production code changed.
What is done:
the walk was measured against a kept-list check on a rented ZFS guest.
What is open:
the best way needs more than about 300 changed lines and leaves snapshot retention open.

## What the step does now

`zfsLeaveOuts` calls `walk_for_left_out` in
[the walk](../src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_trash_leave_out_walk.rs).
It lists every kept folder of the clone and asks the inode number of every folder child.
The rules it applies are in
[the rules](../src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_prune.rs):
a folder holding `.git` is another checkout,
names such as `.cache`,
`target` caches,
run records and stage containers are left out,
and an index-tracked path is never left out.

The recorded adds of 2026-12-25 list 65,268 folders and 254,892 entries,
and look up 65,695 inodes by 8 workers,
to find about 524 folders.
Every add repeats that work,
also when two adds run in the same minute.
The owner's decision of 2026-12-24 keeps the filling of build folders,
so this page changes only how the wrapper finds the folders to move
([owner answers](../../../../doc/decision/owner-answers-of-2026-12-24-on-the-file-index-containers-test-builds-and-the-report-to-git.md)).

## Measured work on the guest

A rented Google Cloud guest had 16 vCPUs,
32 GiB of memory and kernel `7.0.0-1022-gcp`,
with the matching OpenZFS 2.4.1 kernel module and ZFS userspace 2.2.2.
Its file-backed pool had `recordsize=32K`,
`compression=zstd-3` and `atime=off`.
The tree held 66,052 folders,
294,602 entries and 530 left-outs,
at least the recorded checkout counts for folders and entries.
A temporary C probe measured the same traversal and a kept-list validation;
the probe is not committed and the host checkout,
datasets and snapshots were not touched.

- Full walk:
  66,052 folders listed,
  294,602 entries read,
  66,562 stats,
  66,052 folder opens,
  530 left-outs found,
  921 ms on the quiet guest.
- Kept-list validation,
  unchanged tree and a fresh clone of the same snapshot:
  0 folders listed,
  0 entries read,
  0 folder opens,
  66,562 cached-folder stats plus 530 left-out recheck stats,
  530 left-outs found,
  137 to 141 ms,
  with one 560 ms first run while the clone was new.
- One new file in a kept folder:
  1 folder listed,
  7 entries read,
  1 folder open,
  67,093 stats,
  530 left-outs found.
- New leave-out folders after the cached walk:
  4 folders listed,
  33,056 entries read,
  4 folder opens,
  67,097 stats,
  532 left-outs found,
  about 26.7 s once because one new checkout was walked whole.
- Cache file:
  5,253,551 bytes for 66,562 folder records;
  one file open to read it,
  and one atomic rewrite after the add.

`zfs diff -H` between two snapshots printed 0 lines for no change,
2 lines for one file created in a kept folder:
`M` for its parent folder and `+` for the file.

## Ways weighed

### Kept list checked by folder change times

Stores one record per folder in the common Git directory or wrapper state:
relative path,
inode,
mode,
size,
modification time,
change time,
and whether the folder is kept or left out.
A header records the wall clock when the list was written.
Validation stats every cached folder,
reuses the classification of a folder whose record still matches,
re-lists only a folder whose record differs,
walks a new folder whole,
and drops a removed folder and its subtree.

What makes it wrong:
a file or folder made between the walk and the snapshot changes its parent's change time and is caught on re-list;
a renamed folder changes both parent records,
so the old subtree drops and the new one is walked;
a clock that jumps backwards could make a new change time equal an old one,
so a cache whose written clock is later than the current clock is refused;
a service killed in the middle leaves the previous complete cache,
because the new one is written to a temporary file and renamed.
The measure still scales with folder count:
66,562 stats and one 5.25 MB cache read remain in every unchanged add.

### Snapshot difference with a prewalked list

Stores a source snapshot and its left-out list made by the commit service while no add waits,
or reuses a recent existing snapshot of the source with its list keyed by snapshot GUID.
The add takes its own snapshot and asks ZFS for the paths that changed between the snapshots
(`zfs diff` or the existing ZFS device calls in
[add_proof_asking_the_pool_which_objects_changed.rs](../src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_asking_the_pool_which_objects_changed.rs)).
Changed paths update the list,
and only changed or new folders are listed.

What makes it wrong:
the previous snapshot or list may be missing or destroyed,
a service killed before publishing leaves no list,
a heavily changed tree can produce many diff paths,
and a changed path that is a rename or a new folder must be classified exactly as a full walk does.
A missing snapshot,
missing or invalid list,
or failed diff falls back to the full walk.
The add costs 0 folder stats,
0 folder opens and 0 folder reads when unchanged,
with one ZFS request and 0 diff lines,
or 2 diff lines for one created file.
The cost is snapshot lifetime and code that handles renames,
deletions and new folders.

### Walk only matching folders

Stores nothing.
It is unsafe:
the checkout rule matches a folder holding `.git`,
and any folder can hold one,
so skipping a folder that has no cache name can leave a nested checkout behind.
Git's own ignore listing collapses ignored trees and still cannot prove that no `.git` sits inside one,
so it has the same gap.
A correct version must still list every folder to find every `.git`,
which is the present cost:
66,052 folders listed,
294,602 entries read,
66,562 stats and 66,052 folder opens.

### Walk the clone after the add returns

Stores nothing and takes the walk off the waiting path,
but its walk still costs 66,052 folders listed,
294,602 entries read,
66,562 stats and 66,052 folder opens after return,
and the person then sees and can use another checkout's copied `.git` pointer,
another worktree's stage container,
and caches before they are moved.
A killed service leaves them in place,
and a person writing into the folder races the move.
A folder that must never be visible before return makes this way wrong.

## The check that makes a wrong list fail safe

Before the kept-list path or the snapshot-diff path is trusted,
the wrapper checks that the cache or list belongs to this tree and is complete:
readable header and records,
not written in the future relative to the current clock,
and every folder record still a directory whose inode,
mode,
size,
modification time and change time match.
Any failed read,
parse,
clock check,
or mismatched ancestor makes the step run the full walk;
no partial list is used.
Every left-out path is then applied again to the current index-tracked set and the current prune rule,
and must still be a directory.
A path the index tracks is never moved,
so a wrong or old list can leave work for the full walk but cannot move something a full walk would keep.

## Ranking

Ranking:
snapshot difference > kept list by folder change times > walk only matching folders > walk after return,
because snapshot difference removes every per-folder stat from the add while staying tied to the exact snapshot,
the kept list still stats every folder and reads 5.25 MB per add though it needs no retained snapshot,
a narrowed walk cannot safely find arbitrary `.git` folders,
and walking after return exposes the pointer,
credentials and caches that the step exists to remove.

The ranking's first way needs snapshot lifetime,
a service-side walk and path classification,
and the kept-list way still needs a cache module,
its layout row,
controls for every wrongness and ZFS add controls.
Either passes the 300 changed-line bound for this run,
so the change is left as this design.
