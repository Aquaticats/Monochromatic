# OpenZFS `2.4.5` can delete snapshots before refusing a held member of a batch

Codex checked the released sources and disposable guests at `2026-12-11T17:26:10-05:00`.
This report is unapproved.
The next release containing the upstream change has not been tested here.

## Symptom

Send the ordered names `s1`,
`s2`,
`s3`,
`s4` from one clone in one
`ZFS_IOC_DESTROY_SNAPS` request without `defer`.
Only `s2` has a user hold.
Both kernels returned `EBUSY` and named only `s2` in the error list.

- Linux `6.8.0-136-generic` with `2.4.4-1` retained all four snapshots.
- Linux `7.3.8-1-cachyos` with `2.4.5-1` retained `s2`,
`s3` and `s4`.
  The pool history recorded the hold in transaction group 32 and deletion of `s1` in group 33.
  The wrapper test expecting every snapshot to survive failed.

Both runs used `2.4.4-1` userspace.
The wrapper sent the request through the kernel device.
This observation concerns names already submitted for deletion.
It does not show the kernel deleting an unrequested snapshot or the held snapshot.

## Root cause

The [userspace contract][contract] in `lib/libzfs_core/libzfs_core.c:454` to `456`
still promises no deletion after a failure.

```c
// lib/libzfs_core/libzfs_core.c, zfs-2.4.5
 * Otherwise the return value will be the errno of a (unspecified) snapshot
 * that failed, no snapshots will be destroyed, and the errlist will have an
 * entry for each snapshot that failed.  The value in the errlist will be
```

The [older kernel][checks] in `module/zfs/dsl_destroy.c:637` to `650` checks every name,
returns its errors if any,
then starts the deletion loop.
These are the calls in source order.

```c
// module/zfs/dsl_destroy.c, zfs-2.4.4
"    errno = zfs.check.destroy{snap, defer=defer}\n"
"if has_errors then\n"
"    return errors\n"
"    errno = zfs.sync.destroy{snap, defer=defer}\n"
```

The [released replacement][per-name] in `module/zfs/dsl_destroy.c:610` to `630`
runs a sync task for each pair in the loop.
On the first failure it adds that name and returns.
Any completed deletion remains in effect.

```c
// module/zfs/dsl_destroy.c, zfs-2.4.5
int error = dsl_sync_task(pool, dsl_destroy_snapshot_check,
    dsl_destroy_snapshot_sync, &ddsa, 0,
    ZFS_SPACE_CHECK_DESTROY);
/* The error branch in the same loop. */
if (error != 0) {
    fnvlist_add_int32(errlist, ddsa.ddsa_name,
        (int32_t)error);
    return (error);
}
```

## Reproduction and controls

Use the repository's [disposable fixture](../../package/zfs/request-to-openzfs-kernel-device/e2e/README.md)
on a guest whose pool name and directory are reserved for this test.
The standard preparation installs `2.4.4`.
Codex also ran the same Rust test binary selection in the
[current-kernel guest](../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md).
Neither procedure targets a working checkout.

```sh
# package/zfs/request-to-openzfs-kernel-device/mise.toml, from the repository root
mise run //package/zfs/request-to-openzfs-kernel-device:e2e -- zfs-batch-arm --backend ovh --name "$guest"
```

Read the `MEASUREMENT held-snapshot=` line for the submitted and live names,
then compare them with the hold.
A request without a hold deleted the requested snapshots and left the clone standing.
The reduced-budget control submitted six names in three requests.
The interrupted test kept its hold until the next run listed its snapshots and released its own tag.
On both builds the corrected selection passed all 28 targeted checks,
including the saved-plan control.

## Verified workaround

In the wrapper's `snapshot_batch_answer.rs:218` to `224`,
the matched error stays `refused` with its own number and every missing individual answer is `unknown`.
A failure with a truncated list already uses that same state.
The recorded word `intact` requires a fresh check.
The implementation is in
[the snapshot reader](../../package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/taking_snapshots_for_the_zfs_clone_route/snapshot_batch_answer.rs).

The test `a_partial_batch_is_unknown_on_disk_until_a_retry_checks_each_identity` reopens a saved refusal.
If the first recorded identity is absent,
only the surviving name remains eligible for another request.
If both are present with the recorded names and creation groups,
both are intact.
Cancellation still refuses a plan with unresolved outcomes.
A normal removal retry can resolve the identities.
This guards the report and the retry.
It cannot bring back a deleted snapshot or make separate kernel tasks atomic.

## What does not work

A complete error list and the userspace comment cannot prove which other snapshots remain.
A live read of names alone also cannot distinguish a replacement that reused a name.
Keep the existing GUID and creation group checks.

## Upstream filing decision

No filing was sent.
The kernel regression is upstream,
the maintainers can repair it,
and the request is a supported operation.
They already accepted the relevant change in `openzfs/zfs#19865`.
Its [batch sync task][repaired] in `module/zfs/dsl_destroy.c:677` to `678`
is an implemented fix,
so a duplicate proposal has no clear benefit.

```c
// module/zfs/dsl_destroy.c, preserve atomic batch snapshot destruction
int error = dsl_sync_task(pool, dsl_destroy_snapshots_check,
    dsl_destroy_snapshots_sync, &ddsa, 0, ZFS_SPACE_CHECK_DESTROY);
```

`gh release list --repo openzfs/zfs` still marked `zfs-2.4.5` latest at the time of this check.
Codex checked each linked line range against its text in the browser.

[checks]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/zfs/dsl_destroy.c#L637-L650
[per-name]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_destroy.c#L610-L630
[contract]: https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/lib/libzfs_core/libzfs_core.c#L451-L457
[repaired]: https://github.com/openzfs/zfs/blob/81753509fc8d4e502739fe3584160844c9bf6bad/module/zfs/dsl_destroy.c#L664-L691
