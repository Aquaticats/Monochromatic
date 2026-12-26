# How a ZFS worktree add follows a kept leave-out list

**Written by Claude**.
Unapproved and non-final.
This page records the part that stands by itself:
the kept list,
the pool's difference as changed paths,
and the function that produces the new list or answers walk.
It is not wired into the add yet.
The real checkout measurement is blocked by the missing `diff` permission on its dataset;
the real OpenZFS 2.4.4 guest request counts and the last twenty add timing records stand beside it.

## The kept list

`worktree_leave_out_kept_list.rs` holds a versioned binary list.
Its header records the magic,
the leave-out rules version,
the snapshot's GUID and creation transaction group,
how many folders the full walk listed,
and how many left-out folders follow.
Each record holds the path as exact bytes,
whether the folder is another checkout,
the object number,
the generation,
and the mode bits that prove it is the same folder.
The object number is the inode number from `stat` on a plain filesystem
and the ZFS object number the service writes.
A plain filesystem has no generation,
so its records carry zero there.

The file ends with a SHA-256 checksum of every byte before it.
`encode_kept_list` refuses an empty,
absolute,
overlong or unnormalised path,
an unsorted list,
and one entry below another.
`decode_kept_list` refuses the whole file on a length over 8 MiB,
a short file,
a bad checksum,
a wrong magic,
a bad field,
a count that does not match,
or trailing bytes.
`write_kept_list_atomically` writes a private temporary file beside the target,
then renames it into place,
and removes the temporary file when either step fails.
`read_kept_list` passes the whole bytes through the same refusal.

## What the pool already answers

`add_proof_asking_the_pool_which_objects_changed.rs` sends three requests.
`ZFS_IOC_TMP_SNAPSHOT` takes a temporary snapshot,
`ZFS_IOC_DIFF` writes ranges of object numbers only,
and `ZFS_IOC_OBJ_TO_STATS` answers one object's change time and path.
The diff records are `DDR_INUSE` or `DDR_FREE`,
with a first and last object number.
They carry no paths,
no old names for renames,
and no names of removed objects.

`worktree_leave_out_pool_changes.rs` keeps that shape and turns it into changed paths.
For each in-use object it asks the later snapshot and the earlier snapshot:
the later path,
generation and mode are its new identity,
and a differing earlier path is a rename with both names.
A removed object is in a free range and its earlier snapshot answer names its old path.
An object with the same path and change time in both snapshots is skipped.
So the pool answers object numbers first and needs one request per object in the ranges,
two for an in-use object.
The module checks the number of objects in the ranges before asking about any object:
at or above the `folders_walked` count of the list it answers walk with no object requests.

The measured counts in `worktree_leave_out_pool_changes_tests.rs`:

- No change:
  one diff request and no record bytes when the snapshot pair wrote none,
  zero object requests.
- One changed file:
  one diff request with one in-use record and two object requests for that object.
- A folder made with 100,000 files:
  the in-use ranges name 100,001 objects,
  so one diff request and its records answer walk with zero object requests.
- A folder removed with 100,000 files:
  free ranges are walked with `ZFS_IOC_NEXT_OBJ` on the earlier snapshot until the count reaches the list's folder count,
  then walk,
  with no `OBJ_TO_STATS` requests for the removed objects.

The real OpenZFS 2.4.4 guest controls in `binary_zfs_leave_out_pool_guest_tests.rs` measured one
changed file at 64 pool requests:
a rewritten meta-dnode block reports its unchanged neighbours in the in-use ranges,
so each reported neighbour costs its two `ZFS_IOC_OBJ_TO_STATS` requests beside the changed object's two.
Two snapshots far apart,
whose in-use ranges named 183 objects against 108 folders of the kept list,
chose the walk after the one diff request and asked no object.
A non-bogus free range with no removed object costs one `ZFS_IOC_NEXT_OBJ` request and no `ZFS_IOC_OBJ_TO_STATS`;
the bogus full-space free record from OpenZFS 2.4 is skipped and costs no request.
The quirk is in [the troubleshooting note](../../../../doc/troubleshooting/zfs-ioc-diff-free-records-name-holes-and-removed-objects.md).

## Measured cost on the real checkout

**Written by Claude**.
Unapproved and non-final.
The probe was built on a rented machine and attempted on the real checkout;
the host refused the direct request at the ZFS permission check.

### The probe and where it ran

A scratch Cargo project outside the package depends on the branch's `git_policy_cli` library and
calls `LiveTwoSnapshots::open`,
`difference_records` and `changes_from_pool_records`.
It prints the snapshots,
each diff record,
the in-use ranges and the object numbers they name,
the counts of the object phase in requests and milliseconds,
the changes,
the bytes read,
and which answer the threshold gives.
The probe was built in release mode on a rented Beam machine from the branch's pushed commit
between 2026-12-26T04:28Z and 2026-12-26T04:32Z
(8 vCPUs,
7.25 GiB peak memory,
2m17s compile),
and the binary was pulled back.
Nothing was compiled on this computer.

### The direct request is refused here

The probe ran here as the account in a `systemd-run --user --scope` with `MemoryMax=1G`,
`CPUQuota=100%`,
`TasksMax=64` and `RuntimeMaxSec=120` at 2026-12-26T04:32Z and again at 2026-12-26T04:35Z,
on a pair of snapshots of the checkout dataset about five minutes apart.
Both runs ended at the first `ZFS_IOC_DIFF` request with
`DIFF_ERROR the pool cannot say what changed between the snapshots (Operation not permitted (os error 1))`.

`zfs allow` on the checkout dataset lists local `snapshot` and descendent `clone`,
`destroy` and `mount`,
and names no `diff`;
a separate clone-datasets parent lists descendent `diff`.
`zfs diff -H` on the same pair fails with `Cannot stat <checkout>/.zfs/shares/: unable to generate diffs`
and exit status 1.
The host module is OpenZFS `2.4.5-1` on kernel `7.3.9-2-cachyos`.
The host listed 66 snapshots of the checkout dataset named `git-worktree-clone-origin-` at 2026-12-26T04:33Z;
no snapshot was made,
held or destroyed here.
Because the first request is refused,
there are no real checkout figures for in-use ranges,
objects,
records,
changes,
requests,
bytes read or milliseconds,
and no pair at any gap was measured.

### The present walk cost in the last twenty adds

From `.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl`,
the last twenty records with route `zfs` and `leaveOutFoldersListed` notes,
all release `0.6.1-alpha.146` and timed between 2026-12-26T03:31:34Z and 2026-12-26T04:29:00Z:

- `zfsLeaveOuts`:
  median 6,412.675 ms,
  range 1,987.962 to 38,661.415 ms.
- `leaveOutWalkMs`:
  median 5,881 ms,
  range 1,793 to 37,061 ms.
- `leaveOutFoldersListed`:
  median 65,357,
  range 65,355 to 65,359.
- `leaveOutEntryLookups`:
  median 65,784,
  range 65,782 to 65,786.
- `leaveOutMoves`:
  median 536,
  range 529 to 540.
- `leaveOutMoveMs`:
  median 198 ms,
  range 36 to 1,468 ms.

The median walk is 90 microseconds per folder;
the range's endpoints are 27 microseconds and 567 microseconds per folder.
The brief's 65,268 folders falls in this range.

### Verdict and the threshold

The threshold in `worktree_leave_out_pool_changes.rs` compares the count of in-use objects with `folders_walked`.
That compares one object request against one folder listing;
the guest shows one changed file costs 64 pool requests in a rewritten dnode block,
and each in-use object asks two `ZFS_IOC_OBJ_TO_STATS` requests.
If one folder listing costs `c_folder` and one pool request costs `c_request`,
the walk is cheaper when `c_folder * folders_walked <= diff_cost + 2 * c_request * objects + c_request * free_ranges`.
The object count where the walk becomes cheaper is `(walk_ms - diff_ms - c_request * free_ranges) / (2 * c_request)`,
not `folders_walked`.
The walk cost measured here is 5.881 s at median for 65,357 folders,
90 microseconds per folder;
the per-request cost was not measured on this host because the first `ZFS_IOC_DIFF` request was refused.
The plain verdict is therefore:
the kept list with the pool's difference pays when `c_request` stays under the walk's per-folder cost,
but the gap from which the walk is cheaper and the replacement object threshold need the measured `c_request`,
so they remain open.
The threshold's one-object-per-folder number is not derived from the measured costs and should be
replaced by the cost formula in this section.
Free-range requests where nothing was removed cost one `ZFS_IOC_NEXT_OBJ` per non-bogus free range,
no `ZFS_IOC_OBJ_TO_STATS`,
and none for the skipped bogus full-space range.

## The new list from the kept list and the changes

`worktree_leave_outs_from_kept_list_and_changes.rs` takes the kept list,
the two snapshot identities,
the changed paths,
the tracked directory set,
the prune rule and a view of the current tree.

- An unchanged left-out folder keeps its path and proof.
- A removed folder and everything below it drop from the list.
- A renamed folder drops its old path and its new path is walked whole.
- A new folder is walked whole.
- A modified kept folder gets one listing to catch a new `.git` marker.
- A modified left-out folder stays left out unless its object number changed,
  in which case it is walked whole.
- A folder that became tracked is walked whole,
  and a tracked path is never left out.
- A changed `.git` or trash path is ignored as the full walk ignores it.

It answers `LeaveOutAnswer::Walk` with a reason on any unclear input:
a list of another snapshot or rules version,
an unsorted list,
an invalid path,
a change whose folder kind is unknown,
a rename without its old path,
an object whose identity disagrees with the kept record,
fewer changes than the walk's folder count being false,
or changes at or above the walk's folder count.
Nothing partial is returned.

## Which snapshot carries it, and its bounds

The snapshot-ahead code in `service_work_drains_a_snapshot_ahead.rs` and
`worktree_snapshot_ahead_job.rs` makes btrfs subvolume snapshots only,
and its pool is capped by `AHEAD_KEPT = 3` and `AHEAD_OLDEST = 10 minutes`.
It cannot carry a ZFS list as it stands:
its `planned` check refuses any source that is not a btrfs subvolume,
and no add claims one since the owner's answer "Fresh snapshot every add".
The service should therefore make the ZFS source snapshot the add will use in the same
job and write the kept list beside it atomically,
keyed by the snapshot's GUID and creation transaction group,
so no second snapshot is made for the list.
The service walks the frozen snapshot while the add has not arrived.
The list adds at most 8 MiB of room.
The snapshot it rides on keeps at most 3 per source and none older than 10 minutes,
and its room bound is the source's own used bytes of deleted or rewritten files
checked against the pool's free room before it is kept,
so the service drops the oldest or refuses another when the pool has less free room
than the source's used bytes.

## What the wiring calls

`make_kept_list_from_a_walk` is not yet a separate function;
the walk fills the entries and `write_kept_list_atomically` writes them.
The add calls `read_kept_list`,
`LiveTwoSnapshots::open` and `difference_records`,
`changes_from_pool_records`,
then `leave_outs_from_kept_list_and_changes`,
and uses `FromList.left_out` or runs `walk_for_left_out` on `Walk`.
The service calls `write_kept_list_atomically` after its walk of the frozen snapshot.
