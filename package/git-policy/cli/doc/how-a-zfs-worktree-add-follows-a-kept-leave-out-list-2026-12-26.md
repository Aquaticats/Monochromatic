# How a ZFS worktree add follows a kept leave-out list

**Written by Claude**.
Unapproved and non-final.
This page records the kept list,
the pool's difference as changed paths,
the function that produces the new list or answers walk,
and the route that wires them into a ZFS add.
The real checkout measurement is blocked by the missing `diff` permission on its dataset;
the real OpenZFS 2.4.4 guest request counts and the last twenty add timing records stand beside it.

## The wired route

`worktree_leave_outs_follow_a_list.rs` runs in the add through `prune_snapshot_for_a_zfs_add`.
It reads the newest few lists beside the slot's binding record
and follows one whose name carries the slot,
whose snapshot GUID and creation transaction group match the add's origin snapshot,
and whose snapshot starts with the checkout dataset's name.
It asks the pool only while the time spent asking stays under a quarter of the walk time the list recorded,
then produces the new list from the kept list and the changes and writes it beside the
binding record keyed by the origin snapshot.
Before trusting a list it asks `snapshot_that_stands` again after the last pool question,
so a snapshot destroyed meanwhile ends in the walk.
An unreadable,
foreign,
other-rules or gone list falls through to the next newest,
at most three tries.
A refused `diff` permission walks silently and adds one timing note naming the
`zfs allow -d -u <account> diff <the main checkout's dataset>` command.
The slot's lists are removed with its binding record.
The doctor reports the missing `diff` permission as a hint carrying the same command.
Its check name is `diff-permission`.
The timing record notes `leaveOutWay`,
`leaveOutListSlot`,
`leaveOutListAgeMs`,
`leaveOutPoolRequests`,
`leaveOutPoolObjectsAsked`,
`leaveOutAskingMs`,
`leaveOutListWalkReason`,
`leaveOutWalkMs`,
`leaveOutFoldersListed`,
`leaveOutEntriesListed` and `leaveOutEntryLookups`.
When the recorded walk was too short for a quarter of it to be a whole millisecond,
the walk reason says that a full search is quicker here,
not that asking passed 0 ms.

## The capture from the snapshot and the leave-out list

The tracked-folder set that a list must match is
`tracked_paths(source)` from the main checkout's own index as read at this add's preflight
(`SnapshotSource.clean.index_bytes`,
the index Git proved equal to `HEAD` and the files),
compared with the `tracked_dirs_digest` the earlier add wrote into its kept list from its own such set.
It is not the new worktree's index and not an index from the snapshot mount.
A list may be used only while that digest is unchanged.
When a folder becomes tracked between the adds,
the new file is in the checkout's index,
the digest differs,
the old list is skipped,
and the full walk runs without leaving the now-tracked folder out.
When a folder is no longer tracked,
the digest also differs and the full walk leaves the folder out.

The capture is read from the add's own origin snapshot,
mounted read-only by the root half at the nonce's private path.
The leave-out list route compares the earlier add's origin snapshot,
named by its kept list and its slot's binding,
with this add's own origin snapshot.
Both the capture and the pool difference therefore describe the same origin snapshot of this add.
The walk that writes a new list walks the mounted clone at the add's destination,
which is a clone of that origin snapshot,
and asks the pool for each left-out folder's identity in the add's own origin snapshot.
After the walk or the kept-list route and its list write,
and before any folder moves,
the copied nested worktrees registered inside the source are set aside into the trash;
only their moves are left out of this add,
while their entries stay in the kept list,
so a worktree whose registration goes while its folder stays is set aside by the next add.
The add's own destination is not one of them,
even on a resumed add whose registration already names the slot.
The kept list is written before the trash folder is made,
so an add killed at that list write leaves the clone unchanged;
the same add run again writes the list the full walk gives.
A kept list entry whose folder is already gone from the clone after that is dropped from the new list and its move,
so a second add beside an earlier worktree fails no add;
an entry still present is handled as before.
The real-pool control compares the new list with a full walk of the second origin snapshot,
which includes the registered worktree entries.
A resumed add keeps the kept list its earlier run wrote before the first move:
it neither follows the list in its own pruned clone nor writes a shorter one over it.

## The killed add at its list write

On the rented Google Cloud guest on 2026-12-26 at commit `cb23826e7be`,
all four kill cases ran on the big tree,
and the four pairs of adds left out the same 502 folders as their full walks.

- `first-kill-before-list-write`:
  walk,
  502 entries over 66,007 folders walked;
  no trash parent,
  trash,
  manifest or left-out record,
  and no temporary list.
- `first-kill-during-list-write`:
  walk,
  502 entries over 66,007 folders walked;
  no trash parent,
  trash,
  manifest or left-out record,
  and one temporary list.
- `second-kill-before-list-write`:
  list,
  502 entries over 66,007 folders walked;
  no trash parent,
  trash,
  manifest or left-out record,
  and no temporary list.
- `second-kill-during-list-write`:
  list,
  502 entries over 66,007 folders walked;
  no trash parent,
  trash,
  manifest or left-out record,
  and one temporary list.

The temporary snapshot a proof takes is named `cli-git-changed-<ticks>`
and carries the hold `%cli-git-changed`.
OpenZFS releases that hold when the cleanup descriptor of `/dev/zfs` closes.
On this guest the holder was the live commit service's unfinished-add look,
with four `/dev/zfs` descriptors open,
asking the facts of every object of the clone for about 131 s;
the hold went when that try returned.
The object loop now checks for a removal's give-way word every 64 objects,
so a person's removal lets the try release its temporary snapshot and claim at once.
A kept list found and followed writes no walk;
the new list is the old list reconciled with the changed paths.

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
The module asks about objects only while the time spent asking stays under a quarter of the walk time the kept list recorded;
it sets no bound on the count of objects in the ranges against the list's folder count.

The measured counts in `worktree_leave_out_pool_changes_tests.rs`:

- No change:
  one diff request and no record bytes when the snapshot pair wrote none,
  zero object requests.
- One changed file:
  one diff request with one in-use record and two object requests for that object.
- A folder made with 100,000 files:
  the in-use ranges name 100,001 objects,
  so one diff request and its records,
  with the asking time past the quarter-of-the-walk budget,
  answer walk with zero object requests.
- A folder removed with 100,000 files:
  free ranges are walked with `ZFS_IOC_NEXT_OBJ` on the earlier snapshot until the time budget is spent,
  then walk,
  with no `OBJ_TO_STATS` requests for the removed objects.

The real OpenZFS 2.4.4 guest controls in `binary_zfs_leave_out_pool_guest_tests.rs` measured one
changed file at 64 pool requests:
a rewritten meta-dnode block reports its unchanged neighbours in the in-use ranges,
so each reported neighbour costs its two `ZFS_IOC_OBJ_TO_STATS` requests beside the changed object's two.
The old object-count threshold chose the walk after one diff request for two snapshots far apart
whose in-use ranges named 183 objects against 108 folders of the kept list,
asking no object.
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

### Five measured pairs on a real pool

On 2026-12-26 between 11:12Z and 11:14Z,
on a rented Google Cloud machine with 8 vCPUs and 32 GiB,
at commit `04015f7cae0dceb92aa048152129642e89f07a79`,
each pair ran one full-search add and then one list-following add on the same
65,000-folder tree with 502 left-out folders.
The guest ran OpenZFS 2.4.4 and the account held `diff` on the checkout dataset.
The two ways printed the following `LEAVE_OUT_POOL_MEASURE` lines from `binary_zfs_leave_out_pool_guest_tests.rs`.

- Full search,
  all five pairs:
  `folders_listed=66006`,
  `entries_listed=136512`,
  `entry_lookups=66505`,
  `pool_requests=0`,
  `objects_asked=0`,
  `asking_ms=0`,
  `walk_ms=874/889/880/887/905`,
  `left_out=502`.
- List way,
  pairs zero to four:
  `folders_listed=2`,
  `entries_listed=3`,
  `entry_lookups=1`,
  `pool_requests=431/437/433/435/432`,
  `objects_asked=398/402/398/400/398`,
  `asking_ms=33/34/33/33/34`,
  `walk_ms=0`,
  `left_out=502`.

The list way asked the pool 431 to 437 times about 398 to 402 objects,
which is 0.86 requests per left-out folder and 33 to 34 ms,
3.7 % to 3.8 % of the walk's 874 to 905 ms,
against the quarter-of-the-walk budget of 218 to 226 ms.
Both ways left out the same 502 folders in every pair.

### Verdict and the threshold

The old object-count threshold compared the count of in-use objects with `folders_walked`.
That compares one object request against one folder listing;
the guest shows one changed file costs 64 pool requests in a rewritten dnode block,
and each in-use object asks two `ZFS_IOC_OBJ_TO_STATS` requests.
The route therefore gives the pool one quarter of the kept list's recorded walk time:
`asking_budget_ms(walk_ms)` is `walk_ms / 4`.
It checks the budget before asking and after each diff record,
and answers walk with no further object requests when the budget is spent.
The walk cost measured here is 5.881 s at median for 65,357 folders,
90 microseconds per folder.
The five guest pairs on a machine whose account holds `diff`
asked the pool 431 to 437 requests about 398 to 402 objects for 502 left-out folders,
33 to 34 ms against a walk of 874 to 905 ms.
That is 0.86 requests per left-out folder and 3.7 % to 3.8 % of the walk time,
inside the quarter-of-the-walk budget of 218 to 226 ms,
in place of the four-requests-per-folder estimate.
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
- A modified kept folder gets one listing to catch a new `.git` marker,
  and a rule-named folder at a modified path is left out even when the old object number is reused.
- A modified left-out folder stays left out unless its object number changed,
  in which case it is walked whole.
- A folder that became tracked is walked whole,
  and a tracked path is never left out.
- A change is dropped only when every path it names is one the walk never reads;
  a folder moved out of `.git` or the trash is walked at its new path,
  while one moved into either is not walked there.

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

Each add's own origin snapshot carries the list,
keyed to its GUID and creation transaction group,
and the add writes it beside the slot's binding record after its walk.
No extra snapshot and no service job are needed.
The list adds at most 8 MiB of room,
and a slot keeps at most three lists to try until its binding record is removed.
The file name is `{slot}.leave-out-list.{guid}.{txg}`.
The rules version is tied to the rule names by a fingerprint test in `worktree_copy_prune_tests.rs`,
so changing a name without bumping the version fails the test.

## What the wiring calls

The walk fills `KeptList` entries with each folder's inode or object number,
generation and mode,
the walk time,
when the walk ran,
and a digest of the tracked directory set,
then `write_kept_list_atomically` writes them.
A later add calls `follow_an_earlier_list`,
which reads the lists,
opens the snapshots with `LiveTwoSnapshots::open`,
reads `difference_records_detailed` and `changes_from_pool_records_until` under the time budget,
then `leave_outs_from_kept_list_and_changes`,
and uses `FromList.left_out` or runs `walk_for_left_out` on `Walk`.
The mounted snapshot tree answers identities with the live pool request when it can,
and falls back to the local metadata generation otherwise.
