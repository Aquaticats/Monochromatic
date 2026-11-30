# The btrfs controls in a guest of 2026-11-30, as a caller without `CAP_SYS_ADMIN`, and the top-level control shown red

Status:
unapproved and non-final.
Written by the round for issue 6408,
which asks for the ground these controls stand on to be measured where a btrfs root exists,
and for the package's pages to be corrected to what the run shows.
The owner declares completion.
The source the four runs measured is `28452df67b`,
which holds the two control fixes;
the archive was built from it and from the same tree with the landed-removal control unfixed.

## The guest and its two roots

The guest was one machine rented through `mvm`'s OVHcloud backend
(`MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise exec -- mvm ...`),
of the size `b3-8-flex` (2 vCPUs,
8000 MiB,
50 GB of disk),
named `ze-btrfs-1` and therefore `mvm-ze-btrfs-1` in the project,
made at 2026-11-30T09:52:24-05:00 and destroyed at 2026-11-30T12:08:53-05:00,
and the project's listing held no machine of the round's prefix after that.
Its image was Ubuntu 26.04,
its kernel `7.0.0-28-generic`,
its `btrfs-progs` 6.17.1,
its `git` 2.43.0,
and it had no Rust toolchain.

Two btrfs filesystems were made in it,
each a loop file formatted with `mkfs.btrfs --force` and mounted by root,
so no device of the host was touched:

- `/mnt/btrfs-fixtures`,
  a 25 GiB loop file mounted `mount --options loop,user_subvol_rm_allowed`,
  which `findmnt` reports as
  `btrfs rw,relatime,discard=async,space_cache=v2,user_subvol_rm_allowed,subvolid=5,subvol=/`,
  so the mount point is the filesystem's top-level subvolume (id 5);
- `/mnt/btrfs-no-option`,
  a 12 GiB loop file mounted `mount --options loop`,
  which `findmnt` reports as `btrfs rw,relatime,discard=async,space_cache=v2,subvolid=5,subvol=/`.

The second account was `btrfsctl` (uid 1001,
`useradd --create-home`),
with a directory of its own under each root,
and it created and destroyed a subvolume of its own before any control ran:

```text
Create subvolume '/mnt/btrfs-fixtures/account-run/probe'
Delete subvolume 256 (no-commit): '/mnt/btrfs-fixtures/account-run/probe'
```

`/mnt/btrfs-fixtures` itself is mode 0777,
so each caller makes its own fixtures below a directory of its own
(`root-run` and `account-run`).

The tests came from the archive the package makes for a guest,
`mise run //package/git-policy/cli:native:test:archive`
(`cargo nextest archive --locked --offline --lib --features test-only-switches`),
72,384,205 bytes.
The guest had `cargo-nextest` 0.9.152,
installed from this machine's own binary (the same release that made the archive),
and the archive ran with `--workspace-remap` at a directory holding a manifest-only copy of
`package/git-policy/cli/Cargo.toml`,
because `nextest` reads the workspace root manifest before it runs an archive.
The population was `-E 'test(/btrfs/)'`:
192 controls of the library target,
which is the target the archive carries.

No acknowledgement variable was set,
so a btrfs control that could not run would have failed rather than printed a line:
`CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED` was unset,
and `CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED=1` was set because the guest has no ZFS pool.

## What each run answered

Four runs of the same 192 controls,
two callers by two mounts:

- the mount with `user_subvol_rm_allowed`,
  as root:
  190 passed,
  2 failed;
- the mount with `user_subvol_rm_allowed`,
  as `btrfsctl`:
  191 passed,
  1 failed;
- the mount without the option,
  as root:
  186 passed,
  6 failed;
- the mount without the option,
  as `btrfsctl`:
  189 passed,
  3 failed.

The failure of `worktree::worktree_ladder_finish::tests::btrfs_a_rung_two_fall_through_does_not_wait_for_the_read_before_its_copies`
was in every run and was a defect of the control;
`worktree::worktree_landed_removal::tests::btrfs_a_swept_worktree_takes_a_pool_a_killed_clear_left_with_it`
failed on the mount without the option for either caller,
and was a defect of that control too.
Both are fixed in this round,
and the section "After the two fixes" gives the runs that show it.

## The controls that answer differently by the caller

Read first,
then measured.
The reading looked for the two things a root caller skips on btrfs:

- the mount option `user_subvol_rm_allowed`,
  which the kernel checks before it destroys a subvolume for an unprivileged caller
  and does not check for root
  (`fs/btrfs/ioctl.c`,
  `btrfs_ioctl_snap_destroy`);
- the permission bits of a directory,
  which the kernel checks for a caller without `CAP_DAC_READ_SEARCH` and not for root.

That reading found the controls whose assertion turns on either,
and the four runs named the ones that actually answer differently:

- `subvolume::fs_btrfs_ioctl::tests::btrfs_create_snapshot_and_destroy_each_work_once`
  (`src/native/subvolume/fs_btrfs_ioctl_tests.rs` line 270)
  expects `EPERM` from the destroy where the mount lacks `user_subvol_rm_allowed`.
  As root it failed,
  on the mount without the option,
  with `the mount option is absent: ()`;
  as `btrfsctl` it passed on both mounts.
- `subvolume::fs_btrfs_ioctl::tests::btrfs_the_destroy_by_id_removes_the_subvolume_whose_id_it_is_given`
  (line 632) has the same two answers,
  with the same line.
- `worktree::worktree_trash::tests::safety::btrfs_a_subtree_the_sweep_cannot_examine_is_left_where_it_is_and_named`
  (`src/native/worktree/worktree_trash_safety_tests.rs` line 1312) makes a directory mode `0600`,
  which a root caller can look inside.
  As root it failed on both mounts with
  `pruning must refuse a subtree it cannot examine, but it returned Ok(Pruned { ... })`;
  as `btrfsctl` it passed on both.

The other 189 controls of the library target answered the same for both callers.

So the seven the issue names are not the library target's count.
Seven was measured by a run of `native:test:host:btrfs`,
whose command passes `--all-targets`,
and the archive the package makes for a guest carries `--lib` only.
A read of the binary target's btrfs controls
(they are the ones calling `on_btrfs_or_acknowledged`) finds one more of this shape,
`a_registration_left_after_the_destroy_fails_the_command_with_the_repair_steps`
(`src/native/binary/binary_worktree_ladder_tests.rs` line 644),
which makes the registrations mode `0555` and expects the removal to fail,
and it did not run here.

## The top-level subvolume's control, green and red

`subvolume::fs_btrfs_ioctl::tests::btrfs_the_top_level_subvolumes_answer_of_zero_is_read_as_a_record`
ran on the mount point of `/mnt/btrfs-fixtures`,
which is the top-level subvolume (`subvolid=5`),
as root,
and its own words were:

```text
    test subvolume::fs_btrfs_ioctl::tests::btrfs_the_top_level_subvolumes_answer_of_zero_is_read_as_a_record ... ok

    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11774 filtered out; finished in 0.00s
```

The control printed no `TOP-LEVEL FIXTURE NOT REACHED` line in any of the four runs,
so the fixture root was in the top-level subvolume each time,
and the answer the kernel gave it was 0.

The planted red is in the section "The planted red".

## The landed removal's hand-over failure

`worktree::worktree_landed_removal::tests::btrfs_a_swept_worktree_takes_a_pool_a_killed_clear_left_with_it`
failed on the mount without `user_subvol_rm_allowed`,
for root and for `btrfsctl` alike,
and passed on the mount that carries it.
Its own words were:

```text
    thread 'worktree::worktree_landed_removal::tests::btrfs_a_swept_worktree_takes_a_pool_a_killed_clear_left_with_it' (18192) panicked at src/native/worktree/worktree_landed_removal_tests.rs:3042:5:
    assertion `left == right` failed: one landed worktree is removed: LandedSweep { landed_branch: "main", removed: [], removed_around: [], removed_emptied: [], handed_over: [HandedOverWorktree { ... }], kept: [], unproven: [], unfinished: [], refused: [], kept_commits: [], rescue_problems: [], refused_commits: false, failed: None }
      left: 0
     right: 1
```

The cause,
in one sentence:
the control asserted the in-place removal at `worktree_landed_removal_tests.rs` line 3042
without asking whether the mount can destroy a subvolume,
and where it cannot,
`remove_here_or_hand_over` returns `Attempt::Handed`
(`src/native/worktree/worktree_landed_removal_one_candidate.rs` line 158,
after `RemoveOutcome::LeftToGit` at line 145)
so the sweep hands the removal to the commit service and `removed` stays empty.
The fix is the branch its sibling at line 2849 already takes:
the destroy route's assertions run only where the mount allows the destroy,
and the pool's fate on any other mount is the commit service's.
That changes neither what the landed removal ends nor the order in which it removes.

## After the two fixes

Both controls were fixed in this round and the population ran again on the same archive task,
with the fixed source (72,563,359 bytes):

- the mount with `user_subvol_rm_allowed`,
  as root:
  191 passed,
  1 failed,
  the one failure being
  `worktree::worktree_trash::tests::safety::btrfs_a_subtree_the_sweep_cannot_examine_is_left_where_it_is_and_named`,
  which is one of the three that need an unprivileged caller;
- the mount with `user_subvol_rm_allowed`,
  as `btrfsctl`:
  192 passed,
  0 failed;
- the mount without the option,
  the two fixed controls only,
  as root:
  both passed;
- the mount without the option,
  the two fixed controls only,
  as `btrfsctl`:
  both passed.

So on a btrfs root whose mount carries what the controls need,
the whole library population is green for a caller without `CAP_SYS_ADMIN`,
and the only control that answers differently by the caller is the one whose subject is a mode root reads through.

## The planted red

The plant is the reading of the answer written back as `answered <= 0` in `record_from_answer`
(`src/native/subvolume/fs_btrfs_ioctl.rs` line 515),
a reader that takes a zero answer for a failure,
built into the same archive task and run as root against `/mnt/btrfs-fixtures`,
whose mount point is the filesystem's top-level subvolume:

```text
    test subvolume::fs_btrfs_ioctl::tests::btrfs_the_top_level_subvolumes_answer_of_zero_is_read_as_a_record ... FAILED

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 11774 filtered out; finished in 0.00s

    thread 'subvolume::fs_btrfs_ioctl::tests::btrfs_the_top_level_subvolumes_answer_of_zero_is_read_as_a_record' (72931) panicked at src/native/subvolume/fs_btrfs_ioctl_tests.rs:519:10:
    the top-level subvolume's answer of zero is a record, not an error: PrimitiveError { operation: "BTRFS_IOC_GET_SUBVOL_INFO", path: "/mnt/btrfs-fixtures/root-run/process-72930/native-unit-72930-0-fs-ioctl-top-level-answer", errno: 22 }
```

With the plant reverted,
the source byte-identical to the one the unplanted archive was built from,
the same control on the same root answered:

```text
        PASS [   0.011s] (1/1) monochromatic-git-policy-cli subvolume::fs_btrfs_ioctl::tests::btrfs_the_top_level_subvolumes_answer_of_zero_is_read_as_a_record
     Summary [   0.020s] 1 test run: 1 passed, 11774 skipped
    test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11774 filtered out; finished in 0.00s
```

One plant of the round before this one did not go red,
and it is worth the line:
written as `answered != 0` it read a zero answer as a success and an answer of 1 as a failure,
which is the opposite of the defect,
and the top-level control passed under it.
So the control's assertion bites exactly where the answer 0 is taken for a failure,
which is the answer a top-level subvolume gives.

## What was not verified

- The binary test target's btrfs controls did not run,
  because the package's archive task carries the library target only.
- No guest of kernel v7.2 or later ran,
  so the reset that version makes is still read from source.
- The guest's own timing:
  the two mounts were loop files on the instance's disk,
  not partitions,
  and nothing measured a partition's transaction waits.
