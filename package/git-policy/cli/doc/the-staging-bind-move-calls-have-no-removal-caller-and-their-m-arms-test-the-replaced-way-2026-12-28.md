# The staging bind and move calls have no removal caller, 2026-12-28T12:45:30-05:00

## What was measured

Run 52341421935 of `git-wrapper-zfs-worktree-tests.yml` ran the module `zfs_step9_m_arms` in share 16.
Its log is the job log of job `161886183568`.

- `m3_private_bind`,
  `m4_unbind_and_rmdir` and `m6_interruption_and_cleanup` failed at `LiveStagingCalls.move_clone`.
  The failing message was `StagingCallRefusal { call: Move, errno: 22, detail: "Invalid argument (os error 22)" }`,
  at `binary_zfs_step9_m_arms_tests.rs:880:10` for `m4` and at `:1066:10` for `m6`.
- `m7_two_removals` failed because both handler sweeps refused with
  `removal-request: no staging claim and no destruction plan stands for this request`.
  The job log also prints the handler's checkout propagation line:
  `checkout propagation: already-shared for /home/zfs-other-guest-modules/sweep-checkout-m7 mount 2147485266 ... shared to shared; 2 shared mounts beneath it`.
- `m5_ordering`,
  `m8_root_made_target` and `m9_namespace_teardown` passed in that share.

## Why `move_mount(2)` answered `EINVAL`

`LiveStagingCalls.move_clone` in
`package/git-policy/cli/src/making_and_mounting_a_worktree_clone/unmounting_a_zfs_clone_folder/staging_calls.rs:177`
calls `move_mount` with `MOVE_MOUNT_F_EMPTY_PATH | MOVE_MOUNT_T_EMPTY_PATH`
from the clone descriptor at its slot to the staging bind descriptor.

`LiveStagingCalls.make_private` at `staging_calls.rs:145` calls `mount_setattr` on the bind descriptor only.
It makes the staging bind private and never touches the clone mount's parent mount.

In Linux `fs/namespace.c`,
`do_move_mount` initializes `err = -EINVAL` and returns that value at:

```c
/* fs/namespace.c */
/* Don't move a mount residing in a shared parent. */
if (attached && IS_MNT_SHARED(parent))
    goto out;
```

`parent` there is `old->mnt_parent`,
the mount that holds the moved clone's mountpoint.
The clone at its slot hangs below the checkout mount,
and the guest run shows that checkout mount is shared.
The current root handler deliberately leaves the checkout shared:
commit `3913b4685b328a247b086b5f4cbffa545837f27f` on 2026-12-16 is
`fix(git-policy-cli): unmount a clone at its slot and leave the checkout shared`.
The test fixture `world()` in `binary_zfs_step9_m_arms_tests.rs` runs `mount --make-private <checkout>`,
but each `scene()` runs a sweep,
and the current sweep sets the checkout propagation back to shared,
which the guest log above confirms.

So `move_mount` refuses with `EINVAL` because the clone's parent mount is shared,
while the program made only the destination bind private.

## Who still calls these staging calls

The current unmount turn is
`package/git-policy/cli/src/making_and_mounting_a_worktree_clone/unmounting_a_zfs_clone_folder/unmount_turn.rs`.
Since commit `3913b4685b328a247b086b5f4cbffa545837f27f`,
first released in `monochromatic-git-policy-cli-v0.6.1-alpha.110`,
`unmount_the_clone` does not call `bind_the_folder`,
`make_private` or `move_clone`.
It calls `LiveStagingCalls.unmount_at_slot(&parent, request.slot)` at `unmount_turn.rs:278`,
which runs `umount2("/proc/self/fd/<parent descriptor>/<slot>", UMOUNT_NOFOLLOW)`.
`SPEC.md` at "Unmount,
staging and reattach of a ZFS worktree clone" states:
"The staging folder,
its record and its private bind no longer take part in a removal's unmount turn."

The same commit removed the move from the turn,
so no program path removes a worktree by binding the staging folder
and moving the clone onto it today.

`reattach::roll_back_to_slot` at
`package/git-policy/cli/src/making_and_mounting_a_worktree_clone/unmounting_a_zfs_clone_folder/reattach.rs:142`
still calls `move_clone`,
but no program file calls `roll_back_to_slot`.
Its only callers are `reattach_tests.rs`.

The remaining callers of `bind_the_folder`,
`make_private` and `move_clone` are tests:

- `binary_zfs_step9_m_arms_tests.rs` (the M3,
  M4,
  M6 and M8 arms);
- `reattach_tests.rs`;
- `staged_unmount_tests.rs` (the busy staged-unmount arm builds its old state with them);
- `binary_zfs_unmount_guest_tests.rs` and `binary_zfs_removal_force_guest_arms_tests.rs`
  (they build the old-release staged state those recovery arms read).

The recovery path that remains is `staged_unmount_recovery.rs`,
which uses `open_by_name`,
`mount_id`,
`mount_facts`,
`unmount_top` and `open_from_handle`,
and the turn uses `unmount_at_slot`.
Those calls have production callers.

Real removals here work on a host whose `/` is shared (`findmnt -o TARGET,PROPAGATION /` prints
`/ shared`) because they call `umount2` at the slot under a shared parent,
not `move_mount`.
A shared parent is exactly what lets the unmount reach copies in other mount namespaces.
`move_mount` has the opposite rule and refuses a mount whose parent is shared.

## Why `m7_two_removals` was refused

`m7_two_removals` sets only an `unmount` intent on each clone (`ask` in
`binary_zfs_step9_m_arms_tests.rs`) and starts two handler sweeps.
The current handler requires either a destruction plan with the same nonce or a staging claim whose owner still waits
before answering an unmount intent,
because answering a request whose command ended is issue 7031.
The refusal comes from
`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/running_the_root_handler_and_the_sweep_it_begins/sweep_unmount_request_may_be_answered.rs:102`.
A real removal makes its staging claim and writes its plan before the handler answers,
so the arm builds a state no current removal leaves.
The program is right;
this arm is stale in the same way as the arms that call the replaced bind-and-move calls.

## Verdict

The program is right on the unmount path since `v0.6.1-alpha.110`.
The M arms and `reattach.rs` test the replaced staging bind-and-move design.

If the calls are removed as the task asks,
the pieces that exist only for them are:

- `StagingCalls::bind_the_folder`,
  `make_private` and `move_clone` in `staging_calls_contract.rs`;
- their `LiveStagingCalls` implementations in `staging_calls.rs`;
- the `Bind`,
  `MakePrivate` and `Move` names in `staging_call_words.rs`;
- the matching recording and stated test doubles in `staging_calls_control.rs` and
  `shutdown_unmount_pass_test_doubles.rs`;
- `reattach.rs` and `reattach_tests.rs`,
  which have no caller outside tests;
- the M3,
  M4,
  M6,
  M7 and M8 arms in `binary_zfs_step9_m_arms_tests.rs`;
- the test-only construction of the old staged state in `staged_unmount_tests.rs`,
  `binary_zfs_unmount_guest_tests.rs` and `binary_zfs_removal_force_guest_arms_tests.rs`,
  which has to either use shell mount calls as those guest arms already do elsewhere or go with the calls.

`open_by_name`,
`unmount_top`,
`unmount_at_slot`,
`name_handle`,
`open_from_handle`,
`mount_id`,
`observed_path`,
`mount_facts`,
`mount_table`,
`namespace_pair` and `boot` stay:
the current turn and the recovery of old staged state still call them.

This round left the B code unchanged and records these findings so the A fix ships verified first.
