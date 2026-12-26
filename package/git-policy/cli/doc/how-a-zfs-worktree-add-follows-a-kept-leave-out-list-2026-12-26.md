# How a ZFS worktree add follows a kept leave-out list

**Written by Claude**.
Unapproved and non-final.
This page records the part that stands by itself:
the kept list,
the pool's difference as changed paths,
and the function that produces the new list or answers walk.
It is not wired into the add yet.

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

The guest measured one real pair with one new file and one renamed folder.
`ZFS_IOC_DIFF` wrote seven records in 168 bytes:
`INUSE 1..4`,
`INUSE 128..130`,
the bogus full-space free record and three hole ranges.
Two of the seven in-use objects were changed;
the other five shared a rewritten meta-dnode block and matched in both snapshots' path,
time and identity.
So the add asks one diff request and fourteen object requests for that pair.
On the real checkout the block neighbours add at most the other dnode slots of a rewritten meta-dnode block.
A snapshot pair whose earlier snapshot was older than the last write wrote no records at all.
The bogus full-space free record from OpenZFS 2.4 is skipped;
the quirk is in [the troubleshooting note](../../../../doc/troubleshooting/zfs-ioc-diff-free-records-name-holes-and-removed-objects.md).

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
