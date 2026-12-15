# OpenZFS 2.4.5 answers a snapshot request with success and still lists the `EAGAIN` of its own first run

Unapproved and non-final:
written by a Claude Code session on 2026-12-15 for issue 6969.
The owner asked that day that the issue be fixed and has reviewed nothing here.

## Symptom

Several `git worktree add` commands on the managed ZFS route start together,
and one of them stops:

```text
# git-policy-cli 0.6.1-alpha.106, identifiers masked
the snapshot was refused for <checkout dataset>@git-worktree-clone-origin-<nonce>:
Resource temporarily unavailable (os error 11); nothing was retried.
```

The same add run again answers for ever:

```text
the snapshot <checkout dataset>@git-worktree-clone-origin-<nonce> was refused
(SNAPSHOT on <pool> failed: File exists (os error 17) (already exists)
```

## Root cause

The snapshot was taken both times it was called refused.

OpenZFS allows a dataset one snapshot in a transaction group and answers a second one `EAGAIN`
([`dsl_dataset.c` lines 1538 to 1539](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_dataset.c#L1538-L1539)):

```c
// module/zfs/dsl_dataset.c
if (dsl_dataset_phys(ds)->ds_prev_snap_txg >= tx->tx_txg)
	return (SET_ERROR(EAGAIN));
```

The check writes that number into the caller's list of per-name errors
([lines 1712 to 1716](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_dataset.c#L1712-L1716)).
The kernel then waits for later groups and runs the whole request again by itself
([`dsl_synctask.c` lines 103 to 106](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_synctask.c#L103-L106)):

```c
// module/zfs/dsl_synctask.c
if (dst.dst_error == EAGAIN) {
	txg_wait_synced(dp, dst.dst_txg + TXG_DEFER_SIZE);
	goto top;
}
```

Nothing empties the list between the two runs.
So the call returns 0,
the snapshot stands,
and the list still names it with `EAGAIN`.

The header of `lzc_snapshot` says which of the two to believe
([`libzfs_core.c` lines 401 to 405](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/lib/libzfs_core/libzfs_core.c#L401-L405)):
the return value is 0 if all snapshots were created.
The wrapper believed the list.

The second message is the wrapper's own gap.
The add had ended before it recorded the snapshot's GUID,
so the next run asked for the same name again and met what its first run had made.
A wrapper killed between the snapshot and the record leaves the same state.

## Verification

Version under test:
OpenZFS 2.4.5-1 on this workstation,
source read at tag `zfs-2.4.5`.

The incident of 2026-12-15T10:37:27-05:00 shows both halves:
the first message is written only after the kernel's call returned success
(`refuse_any_element` in
`package/git-policy/cli/src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_zfs_pool_answers.rs`
gets the reply of a successful call and no other),
and the second says the snapshot exists.

Works:
one add at a time.
Fails:
two adds whose snapshots fall in one transaction group.

The controls need no pool:
`the_again_of_a_run_the_kernel_repeated_itself_is_no_refusal` and
`a_snapshot_that_stands_is_this_adds_only_beside_an_older_capture`.

## Workaround

Start worktree adds one after another:
eight agents' worktrees were made so on 2026-12-15 with no refusal.
Tradeoff:
an add takes about a minute here,
so many of them take as many minutes.

## The repair in the wrapper

It passes over an `EAGAIN` entry beside a successful call
and reads the snapshot's identity back,
which is what proves it.
It takes a standing snapshot for its own when the name holds the add's own nonce
and a frozen capture stood before the run.

### Proven on this workstation with `0.6.1-alpha.107`

- At 2026-12-15T17:14:55-05:00 eleven adds started within 0.1 s of each other.
  All eleven worktrees were ZFS clones 93 s later and none was refused.
  Their snapshots were taken inside about one second,
  most of them three transaction groups after the one before:
  the two groups the kernel waits before it runs a refused request again,
  and one more.
  So the collision did happen,
  and the kernel's own retry carried it.
- The add that the first release had left stuck at 10:37 that morning was run again word for word.
  It took the standing snapshot for its own and ended with status 0.

The root handler on the workstation stayed `0.6.1-alpha.106`:
the repair is in the program a person runs,
and the handler has no part in the snapshot.

## What does not work

- Running the same add again on a release without the repair.
- Another form of the add for the same slot
  (`git worktree add <path> <branch>` after `git worktree add -b <branch> <path> main`):
  the slot's record names the form it was written by and refuses the other.
- `git worktree remove` without force on the slot it left:
  the registration is locked for the clone.

## Upstream filing decision

Nothing is filed.
Two searches of the OpenZFS tracker on 2026-12-15,
`EAGAIN snapshot errlist` and `lzc_snapshot EAGAIN`,
returned no issue.
The list kept across the retry contradicts the header's own sentence that it holds an entry for each snapshot that failed,
so it is OpenZFS's to mend,
and a caller that trusts the return value is not harmed.
No prototype of an upstream fix has been built,
so the draft is not ready,
and filing is the owner's decision.
