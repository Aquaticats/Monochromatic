# How many write rounds of the pool a worktree add waits for

Unapproved and non-final.
Written by Claude on 2027-01-01T04:15:00-05:00.
Decided by none.
Owner acceptance,
rejection or edit:
none.
Checked by Claude with the commands,
source lines and guest count named here.
Read the worktree of branch `docs/git-policy-cli-how-many-write-rounds-of-the-pool-a-worktree-add-waits-for`
at commit `20d6dcac3c`.
No program file of a package was changed at that commit;
one counting test was added.
After that measurement,
change 1 of the ranking below landed on branch `perf/git-policy-cli-the-written-space-of-a-new-clone-is-read-without-a-pool-sync`:
an ordinary add reads the clone's written space directly after the clone request returns and sends no pool sync.
The code and tests named in the ranking are those of that branch.
Updated by Claude on 2027-01-01T05:21:00-05:00 on branch
`perf/git-policy-cli-two-settings-of-a-new-clone-share-one-write-round`:
the add writes the clone's slot property and origin snapshot mount request in one `ZFS_IOC_SET_PROP` request,
the counting test expects three property requests,
the OpenZFS statements and line numbers below were checked again at tag `zfs-2.4.5`,
and the stop-point guest tests cover the stops between the clone and the mounted origin snapshot.
Merged by Claude on 2027-01-01T05:35:00-05:00:
both branches landed in one add,
so the ordinary add sends no pool sync,
makes three property requests,
and waits for five committed transaction groups.
Updated by Claude on 2027-01-01T06:45:00-05:00 on branch
`perf/git-policy-cli-the-origin-snapshot-is-unmounted-while-the-fill-writes`:
change 4 landed,
so a capture read from the snapshot starts the origin snapshot unmount on a scoped thread beside the fill,
the finish waits for its answer,
and the ordinary add still sends three property requests and waits for five committed transaction groups.
Updated by Claude on 2027-01-01T07:40:00-05:00 on the same branch after review:
change 4 now starts the unmount right after the fill's writer set-aside makes its last read of the snapshot,
the snapshot stays in the inherited places the fill compares,
a resumed mount records the fill tree proof before the mounted phase,
and the ordinary add still sends three property requests and waits for five committed transaction groups.
OpenZFS lines are from tag `zfs-2.4.5`,
the release this host reports as `zfs-2.4.5-1` and `zfs-kmod-2.4.5-1`
(`zfs version` at 2027-01-01T03:18-05:00).
Wrapper source names without a folder stand under `package/git-policy/cli/src/`;
OpenZFS names stand under tag `zfs-2.4.5`.

## The answer in plain words

An ordinary successful `git worktree add` on the ZFS clone route sends write requests
that return only when the pool has finished a transaction group.
The requests are the snapshot,
the clone,
and three property requests:

- one request with the clone's slot property and the origin snapshot mount request on the clone,
- the clone's mount intent,
- and the origin snapshot unmount request,
  sent by the fill right after its last read of the snapshot,
  beside the restore writes,
  conversions,
  exchange,
  repair and finish.

OpenZFS applies every user property of one `zfs_set_prop_nvlist` list in one `dsl_props_set`
(`module/zfs/zfs_ioctl.c:2840` to `:2963`,
`module/zfs/dsl_prop.c:1037` to `:1053`),
so one request with both properties takes one transaction group.
Each single-transaction request waits for its own transaction group through `dsl_sync_task`,
which ends in `txg_wait_synced` (`module/zfs/dsl_synctask.c:101` at tag `zfs-2.4.5`).
The smallest count of finished write rounds an ordinary add waits for is therefore five:
one for the snapshot,
one for the clone,
and one for each of the three property requests.

Before change 1 of the ranking below,
the add also sent a pool sync after the clone.
The pool sync calls `txg_wait_synced(spa_get_dsl(spa), 0)`
(`module/zfs/zfs_ioctl.c:7312`),
which targets the open group plus `TXG_DEFER_SIZE`
(`module/zfs/txg.c:724`);
`TXG_DEFER_SIZE` is 2 (`include/sys/txg.h:49`),
so that request alone waited for the open group and the next two groups to finish,
three rounds that made the count eight with three property requests,
and nine with four property requests before the slot joined the origin snapshot mount request.
With both changes and change 4 the smallest count of finished write rounds an ordinary add waits for is still five:
one for the snapshot,
one for the clone,
and one for each of the three property requests;
change 4 moves the unmount request earlier,
not out of the count.

The reads before and during the add,
the `fsync` calls on records and the index,
and the ordinary file writes of the fill do not wait for a finished transaction group.
They assign transactions into the open group and wait only when that group is full or over its dirty limit
(`module/zfs/dmu_tx.c:1266` to `:1309` and `:1358` to `:1359`),
or when `txg_quiesce` takes `tc_open_lock` (`module/zfs/txg.c:398`).
An `fsync` calls `zil_commit` through `zfs_fsync` (`module/zfs/zfs_vnops.c:114` to `:125`),
which waits for its intent-log block,
not for a transaction group,
and falls back to `txg_wait_synced` only when the log crashed or is suspended
(`module/zfs/zil.c:4098` to `:4115`) or its write failed (`module/zfs/zil.c:4199` to `:4207`).
`syncfs` is not called by an ordinary add;
`sync_the_folder` calls `libc::syncfs` only in a proof retry or settle
(`add_proof_shared_by_the_settle_and_the_comparison.rs:44`,
called from `add_proof_fresh_clone.rs:307` and `add_proof_untouched_clone.rs:257`).

## What the guest counted

The counting test is `how_many_write_rounds_one_add_waits_for` in `binary_zfs_add_guest_tests.rs`.
It runs one whole add in the ZFS guest under `strace`,
reads `/proc/spl/kstat/zfs/<pool>/txgs` before and after the add,
and counts every transaction group that committed inside each traced request's interval.
It asserts the count per request and prints one `WRITE_ROUNDS` line per request kind.

Before the change,
a run on commit `20d6dcac3c` was workflow run `53117986120`
(`gh workflow run git-wrapper-zfs-worktree-tests.yml --repo Aquaticats/Monochromatic --ref docs/git-policy-cli-how-many-write-rounds-of-the-pool-a-worktree-add-waits-for --field commit=20d6dcac3d56b4ae61495a1455ab91512cba73c7 --field suite-only=write_rounds`),
which succeeded and ran only this test.
Its output was:

```text
# package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_guest_tests.rs, output of workflow run 53117986120
WRITE_ROUNDS ioctl SNAPSHOT calls=1 txgs_each=[1] txgs_total=1
WRITE_ROUNDS ioctl CLONE calls=1 txgs_each=[1] txgs_total=1
WRITE_ROUNDS ioctl POOL_SYNC calls=1 txgs_each=[3] txgs_total=3
WRITE_ROUNDS ioctl SET_PROP calls=4 txgs_each=[1, 1, 1, 1] txgs_total=4
WRITE_ROUNDS fsync calls=47 txgs_each=[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] txgs_total=2
WRITE_ROUNDS syncfs calls=0 txgs_each=[] txgs_total=0
WRITE_ROUNDS sync calls=0 txgs_each=[] txgs_total=0
WRITE_ROUNDS summary committed_during_add=11 before_max=Some(23) after_max=Some(34)
```

After change 1,
workflow run `53123096049`
(`gh workflow run git-wrapper-zfs-worktree-tests.yml --repo Aquaticats/Monochromatic --ref perf/git-policy-cli-the-written-space-of-a-new-clone-is-read-without-a-pool-sync --field commit=10f7dbc7808be1684c3d5d92f16e33b009f9bf21 --field suite-only=write_rounds`)
succeeded and ran both the counting test and
`a_fresh_clone_written_space_matches_after_a_pool_sync_without_extra_write_rounds`
in `binary_zfs_add_untouched_clone_guest_tests.rs`.
The counting test's output was:

```text
# package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_guest_tests.rs, output of workflow run 53123096049
WRITE_ROUNDS ioctl SNAPSHOT calls=1 txgs_each=[1] txgs_total=1
WRITE_ROUNDS ioctl CLONE calls=1 txgs_each=[1] txgs_total=1
WRITE_ROUNDS ioctl POOL_SYNC calls=0 txgs_each=[] txgs_total=0
WRITE_ROUNDS ioctl SET_PROP calls=4 txgs_each=[1, 1, 1, 1] txgs_total=4
WRITE_ROUNDS fsync calls=47 txgs_each=[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] txgs_total=2
WRITE_ROUNDS syncfs calls=0 txgs_each=[] txgs_total=0
WRITE_ROUNDS sync calls=0 txgs_each=[] txgs_total=0
WRITE_ROUNDS summary committed_during_add=8 before_max=Some(23) after_max=Some(31)
```

The red run on commit `d13527ea553` was workflow run `53121681987`
(`gh workflow run git-wrapper-zfs-worktree-tests.yml --repo Aquaticats/Monochromatic --ref perf/git-policy-cli-two-settings-of-a-new-clone-share-one-write-round --field commit=d13527ea5533120bcbc886505469e25d1ec93c15 --field suite-only=write_rounds`),
which failed at the three-request assertion with four property requests:

```text
# package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_guest_tests.rs, failed assertion of workflow run 53121681987
WRITE_ROUNDS ioctl SNAPSHOT calls=1 txgs_each=[1] txgs_total=1
WRITE_ROUNDS ioctl CLONE calls=1 txgs_each=[1] txgs_total=1
WRITE_ROUNDS ioctl POOL_SYNC calls=1 txgs_each=[3] txgs_total=3
WRITE_ROUNDS ioctl SET_PROP calls=4 txgs_each=[1, 1, 1, 1] txgs_total=4
assertion `left == right` failed: an ordinary add makes three property requests: the slot and origin mount request together, the mount intent and the origin unmount request
  left: 4
 right: 3
```

The green run on commit `b33f08ea245` was workflow run `53122643044`
(`gh workflow run git-wrapper-zfs-worktree-tests.yml --repo Aquaticats/Monochromatic --ref perf/git-policy-cli-two-settings-of-a-new-clone-share-one-write-round --field commit=b33f08ea2456bc5a931bb4992070c159c36d8222 --field suite-only=write_rounds`),
which succeeded and ran only this test.
Its output was:

```text
# package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_guest_tests.rs, output of workflow run 53122643044
WRITE_ROUNDS ioctl SNAPSHOT calls=1 txgs_each=[1] txgs_total=1
WRITE_ROUNDS ioctl CLONE calls=1 txgs_each=[1] txgs_total=1
WRITE_ROUNDS ioctl POOL_SYNC calls=1 txgs_each=[3] txgs_total=3
WRITE_ROUNDS ioctl SET_PROP calls=3 txgs_each=[1, 1, 1] txgs_total=3
WRITE_ROUNDS fsync calls=47 txgs_each=[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] txgs_total=2
WRITE_ROUNDS syncfs calls=0 txgs_each=[] txgs_total=0
WRITE_ROUNDS sync calls=0 txgs_each=[] txgs_total=0
WRITE_ROUNDS summary committed_during_add=10 before_max=Some(23) after_max=Some(33)
```

With both changes the ordinary add waits for five committed groups:
one for the snapshot,
one for the clone,
and one for each of the three property requests,
with no pool sync.

The test is committed on the branch and stays.
Its assertions count the requests the add sends,
each of which returns only after a write round of its own:
one snapshot,
one clone and three property requests,
five in all.
How many rows of the pool's `txgs` file lie inside one request is printed and judges nothing:
the pool writes a round's row a moment after it wakes the request,
and in workflow run `53125539109` the first property request showed none for that reason
(`txgs_each=[0, 1, 1, 1]`).
An ordinary successful add sends no pool sync,
and it sends no destroy,
no destroy-snaps,
no channel program,
no `syncfs` and no `sync` syscall.
An earlier run on commit `60831e70d08` failed at the then four-property assertion with three
(workflow run `53118978477`):
with a single `strace` output file,
another thread's traced syscall split one `ioctl` line and the first parser skipped its resumed line.
The later separate-file parser was compiled and run in the red and green workflow runs `53121681987` and `53122643044`,
and in workflow run `53123096049` above.
Change 4's counting test reads one trace file again,
with the parser joining each unfinished line to its resumed line by pid,
and uses the line order of that one file to assert that the three property requests,
the origin snapshot unmount request among them,
start before the restore writes its first file,
without comparing a time.

The stop-point guest tests ran green in workflow run `53122798481` on commit `ca0a651b49a`
(`gh workflow run git-wrapper-zfs-worktree-tests.yml --repo Aquaticats/Monochromatic --ref perf/git-policy-cli-two-settings-of-a-new-clone-share-one-write-round --field commit=ca0a651b49aec47f29d4437e3adcd8d08d230de5 --field suite-only=a_kill_at_each`),
which ran three tests and passed all three:
`a_kill_at_each_new_step_then_the_same_add_leaves_a_good_worktree_and_no_leftover`,
`a_kill_at_each_phase_leaves_that_state_and_the_next_add_resumes`,
and `a_kill_at_each_way_back_stop_then_the_same_add_and_remove_leave_nothing`.
The targeted unit tests on commit `f1bbb7cd784` ran through `native.rented.try tests`,
with the words `origin_snapshot`,
`clone_slot`,
`slot_state`,
`add_route_steps_clone`,
`add_route_origin_snapshot_mount`,
`sweep_clone`,
`sweep_one_clone`,
`service_worktree_clone_record_sweep` and `checking_the_source_tree_against_the_rules`,
and ended green:
720 tests run,
719 passed in the first run,
1 failed asking for a btrfs fixture root
(`clone_slot_walk::tests::a_slot_on_another_device_is_refused`),
and that test passed when the try reran it on btrfs.
`native.rented.try compile` on commit `ca0a651b49a` ended green with `FMT 0` and `CLIPPY 0`.

The guest template runs OpenZFS `2.4.4-1`
(`package/zfs/request-to-openzfs-kernel-device/e2e/the-guest-and-openzfs-paths.ts:24`,
`OPENZFS_RELEASE`),
so the guest counts the transaction-group mechanism of the same source family as the host's `2.4.5-1`;
the line numbers cited in this page are the host's installed release,
`zfs-2.4.5`.

## The requests of one ordinary add, in order

The runner enters the steps in the order `add_proof_attempts.rs:132` (`zfsSnapshot`),
`:133` (`zfsClone`),
`:149` (`zfsOriginSnapshotMount`),
`:171` (`zfsCaptureFromSnapshot`),
`:189` (`zfsMount`),
and `:202` (`zfsFill`).
The finish is `add_route_run.rs:353` (`zfsFinish`).

### Preflight and registration

`zfsPreflight` opens the device and reads only:
the pool GUID (`ZFS_IOC_POOL_GET_PROPS`),
dataset facts and identities (`ZFS_IOC_OBJSET_STATS`),
the effective delegation (`ZFS_IOC_GET_FSACL`),
and the container and checkout facts.
None calls `dsl_sync_task` or `txg_wait_synced`,
so none waits for a write round;
each can run beside another read,
and the reads do not wait for a group to finish.
`zfsRegistration` starts one `git worktree add --no-checkout --lock --reason <sentence> <slot> <commit-ish>`
from `add_git_words.rs:48` and `add_git_words.rs:68`.
Git writes its registration files,
and this repository sets no `core.fsync`,
so the step sends no ZFS request and waits for no write round.

### The snapshot

`step_snapshot` calls `snapshot_the_checkout`
(`add_route_steps_snapshot_and_capture.rs:187`);
`add_zfs.rs:215` sends `ZFS_IOC_SNAPSHOT` with a snapshot list and no properties (`add_zfs.rs:221`).
The kernel enters `zfs_ioc_snapshot` (`module/zfs/zfs_ioctl.c:3904`),
calls `dsl_dataset_snapshot` (`module/zfs/dsl_dataset.c:1937`),
and reaches `dsl_sync_task` at `module/zfs/dsl_dataset.c:1991`.
The task joins the open transaction group,
and `dsl_sync_task_common` waits for that group through `txg_wait_synced` (`module/zfs/dsl_synctask.c:101`).

The request waits for its own group.
It cannot go:
the clone's origin must exist before the clone,
and the capture is read from the snapshot.
It cannot run beside the clone because the clone's check holds the origin snapshot by name,
which the snapshot's sync function creates.
It can share a round with the clone only inside one `ZFS_IOC_CHANNEL_PROGRAM`,
which the account may not send (see the questions below).

### The clone and its written-space baseline

`step_clone` calls `clone_the_origin`
(`add_route_steps_clone.rs:101`),
which sends `ZFS_IOC_CLONE` with no properties (`add_zfs.rs:257` to `:280`).
The kernel enters `zfs_ioc_clone` (`module/zfs/zfs_ioctl.c:3848`),
calls `dsl_dataset_clone` (`module/zfs/dsl_dataset.c:3402`),
and reaches `dsl_sync_task` at `module/zfs/dsl_dataset.c:3413`.
The request waits for one transaction group.
It cannot go,
because the proof,
the mount and every later step need the clone;
it cannot run beside the snapshot,
because it needs the origin snapshot to exist;
it can share a round with the snapshot only in one root-half channel program.

Right after the clone,
`record_what_the_new_clone_counts_as_written` (`add_route_steps_clone.rs:107`) calls `written_after_the_clone_request`,
which reads `ZFS_IOC_SPACE_WRITTEN` (`add_zfs.rs:329`) directly without syncing the pool.
The clone request returned only after its own transaction group finished
(`module/zfs/dsl_dataset.c:3413`),
and `dsl_dataset_create_sync` called `dsl_dataset_zero_zil` in that same group
(`module/zfs/dsl_dataset.c:1377` to `:1382`,
`:1294` to `:1312`),
which wrote the clone's zeroed log header when the origin snapshot's was not zero.
Nothing writes into the clone afterwards until it is mounted,
and the mount request is filed later in the add,
so the value read right after the request equals the value after a pool sync,
and the clocks are read after the clone group finished and before anybody can mount the copy.
Before change 1,
the same record called `written_after_a_sync`,
which sent `ZFS_IOC_POOL_SYNC` (`add_zfs.rs:312`) through `sync_pool` (`add_zfs.rs:308`).
OpenZFS's `zfs_ioc_pool_sync` (`module/zfs/zfs_ioctl.c:7291`) calls `txg_wait_synced(spa_get_dsl(spa), 0)` (`:7312`).
With `txg` zero,
`txg_wait_synced_flags` sets the target to `tx_open_txg + TXG_DEFER_SIZE`
(`module/zfs/txg.c:724`),
so it waited for the open group and the two groups after it:
three finished rounds.
Change 1 removed that sync;
the settle and comparison keep `written_after_a_sync` for clones that were mounted.

The clone inventory is read with `ZFS_IOC_SNAPSHOT_LIST_NEXT`,
and the clone inventory and binding records are published with `fsync`.
An add that does not ask for the origin snapshot mount
(an older root half,
or a request refused and turned back to today's order) writes the slot property in `step_clone` with `set_clone_slot`
(`add_route_steps_clone.rs:131` to `:135`,
`add_zfs.rs:288` to `:302`).
That one `ZFS_IOC_SET_PROP` enters `zfs_ioc_set_prop` (`module/zfs/zfs_ioctl.c:3083`),
builds a generic property list in `zfs_set_prop_nvlist` (`:2931`),
and calls `dsl_props_set` (`module/zfs/dsl_prop.c:1037`),
whose `dsl_sync_task` is at `module/zfs/dsl_prop.c:1053`,
and waits for one transaction group.
It only needs the clone dataset to exist,
which the clone request's return already proves,
so it does not need another request's result and can run beside another request.
It also can be put in the clone request's `props` list (see the questions below),
but that list is applied after `dsl_dataset_clone` returns (`module/zfs/zfs_ioctl.c:3864`)
and is still a second transaction group
(`module/zfs/zfs_ioctl.c:3869` to `:3874`).

### The origin snapshot mount request

`step_origin_snapshot_mount` asks the root half for a read-only mount of the origin snapshot.
After the clone's inventory and its record say `cloned`,
the add writes the clone's local slot property `org.monochromatic:git-worktree-clone-slot`
and its local origin snapshot request property `org.monochromatic:git-worktree-origin-snapshot-mount-request`
together in one `ZFS_IOC_SET_PROP` request
(`add_route_origin_snapshot_mount.rs:137`,
`add_zfs.rs:317` to `:331`).
`zfs_ioc_set_prop` passes both user properties to `zfs_set_prop_nvlist` (`module/zfs/zfs_ioctl.c:2840` to `:2963`),
where `zfs_prop_set_special` returns -1 for each user property (`:2640` to `:2644`),
both join `genericnvl` (`:2920` to `:2931`),
and `zfs_set_prop_nvlist` hands both to one `dsl_props_set` (`:2963`).
That is one sync task (`module/zfs/dsl_prop.c:1053`) and one transaction group.
If that batch fails,
`zfs_set_prop_nvlist` falls back to setting each property individually
(`module/zfs/zfs_ioctl.c:2967` to `:3000`).
When the joined request is refused,
`ask_for_the_mount` returns `MountAskEnd::Today` (`add_route_origin_snapshot_mount.rs:143` to `:151`),
and `step_origin_snapshot_mount` sends the add to `fall_back_to_todays_order`.
That function destroys the clone (`add_route_origin_snapshot_capture.rs:158` to `:168`),
writes the capture (`:222`),
publishes the snapshot and origin inventory (`:223`),
and calls `step_clone` (`:224`).
`step_clone` then sees the capture stands,
so `mount_request_follows` is false and it writes the slot property with `set_clone_slot`
(`add_route_steps_clone.rs:128` to `:136`).
If `write_the_capture` fails,
the function returns that refusal at `:222` after the old clone was destroyed,
so no clone stands without a slot.
It needs the clone dataset and its GUID,
which the clone request's return holds,
so it needs neither the clone mount's result nor the written-space read,
and it can run beside another request.
Each property of the list makes its own history event:
`dsl_props_set_sync_impl` calls `dsl_prop_set_sync_impl` for each property (`module/zfs/dsl_prop.c:983` to `:1019`),
each call logs a history record (`module/zfs/dsl_prop.c:896` to `:898`),
and each record calls `spa_history_log_notify` (`module/zfs/spa_history.c:329`)
and `spa_event_notify` (`module/zfs/spa.c:11826` to `:11829`).
Both events name the clone dataset below the clone parent,
so the handler's filter passes both
(`event_filter_scope.rs`,
`decide_about_the_event`),
and each pass reads both properties from the pool.
The first pass mounts the snapshot and files its done receipt;
a later pass for the same nonce finds the record and files the same done receipt
(`origin_snapshot_mount_mount.rs:68` to `:103`),
and a pass after the add process ended returns on the standing receipt.
The handler's code is unchanged.
The root half mounts the snapshot read-only through `attach_with_attributes`
(`origin_snapshot_mount_calls.rs:137`),
which uses `fsopen`,
`fsconfig`,
`fsmount` and `move_mount` (`attach_the_clone.rs:94` to `:96`,
calls in `probe_descriptor_calls.rs:61` to `:198`).
Mounting a snapshot does not call `dsl_sync_task` or wait for a transaction group;
`zfs_domount` writes no transaction,
and the read-only condition in `zfsvfs_teardown` skips its `txg_wait_synced`
(`module/os/linux/zfs/zfs_vfsops.c:1384` to `:1386`,
read-only test at `:88` to `:90`).

Between the clone's record and the joined request,
the clone has no local slot property yet.
The root half's sweep,
on the clone's own history event,
verifies the clone with `verify` (`sweep_clone_check.rs:236`),
whose `the_clones_slot` returns nothing,
falls back to `slot_of` from the dataset's leaf (`:281`),
and derives the same slot for an ordinary clone named `<container>/<slot>`.
That sweep finds no origin snapshot request and no mount intent,
so it asks nothing.
A clone named with the add nonce's suffix derives that suffixed leaf as a slot,
but the sweep finds no origin snapshot request and no mount intent there too,
so it asks nothing and changes nothing;
the joined request's own events read the slot property and its real slot.
The commit service's record sweep does not read the slot property:
`no_clone_dataset` (`service_worktree_clone_record_sweep.rs:137`)
asks the pool for the clone named `<container>/<slot>` from the slot of its record files.
A resumed add adopts the clone by its recorded origin and GUID in `step_clone`,
needs no slot property there,
and writes the slot with the mount request in `step_origin_snapshot_mount`.
`doctor` does not read the slot property either:
`gather_clone_facts` (`clone_facts_gathering.rs:116`) uses the binding record and the dataset name,
and `check_clone_properties` (`zfs_checks_key_and_clones.rs:101`) reads `mountpoint`,
`setuid` and `devices` from the dataset's properties.

### The capture from the snapshot

`zfsCaptureFromSnapshot` reads the snapshot's index and tracked files on the read-only mount
and publishes the capture record (`add_route_origin_snapshot_capture.rs:37` to `:124`).
Publishing flushes the staging file and the record folder with `sync_all`
(`add_capture_store.rs:414`,
`:419` and `:423`).
These are `fsync` calls,
which wait for the intent log and not for a transaction group,
and the reads join no transaction.

### The clone mount request

`step_mount` calls `request_the_mount`
(`add_route_steps.rs:106`),
which writes the clone's local desired-state property through
`CloneIntentWriter::write` (`clone_mount_intent_write.rs:272`).
That is a `ZFS_IOC_SET_PROP` and waits for one transaction group.
The root half attaches the clone with the descriptor mount
(`attach_the_clone.rs:73` to `:160`);
the add waits for the mount table to show the clone at the slot.
The mount does not wait for a transaction group.
The property only needs the clone to exist,
so it can run beside the origin mount request,
though mounting the clone earlier exposes the slot earlier;
the add already mounts before the proof,
so the difference is only how many steps earlier the mount can appear.

### The fill

`zfsFill` runs `zfsReadCapture`,
`zfsProof`,
`zfsLeaveOuts`,
`zfsPrivateIndex`,
`zfsRestore`,
`zfsConversions`,
`zfsCheckWrites`,
`zfsExchange` and the result check
(`add_fill.rs:158` to `:377`).

- `zfsProof` (`add_fill.rs:197`) reads the clone's copied index and every tracked path
  and compares them with the capture (`add_frozen_proof.rs:66`).
  It sends no ZFS request and waits for no group.
- `publish_marker` (`add_fill.rs:209` to `:221`) writes and flushes the proof marker with `sync_all`.
- `zfsLeaveOuts` (`add_fill.rs:260`) walks the clone and renames its leave-out folders into its trash,
  and writes the trash manifest.
  The renames and writes assign transactions into the open group and do not wait for a finished round.
- `zfsPrivateIndex` (`add_fill.rs:314`) writes `index.pending` and flushes it with `sync_all`
  (`add_index.rs:118` to `:136`).
- `zfsRestore` (`add_fill_restore.rs:109` to `:170`) asks the untracked and ignored listings,
  sets aside paths a writer changed,
  runs `git clean --force -d`,
  and runs `git read-tree --reset -u` when its conditions require it.
  All of its writes join the open transaction group;
  none calls a ZFS sync task.
- `zfsConversions` (`add_fill_restore.rs:219`) runs `git check-attr`,
  `git ls-tree`,
  `git update-index` and `git checkout-index`.
  Its writes join the open transaction group.
- `zfsCheckWrites` (`add_fill_restore.rs:229`) compares the index entries with the files,
  and reads no ZFS sync request.
- `zfsExchange` (`add_fill.rs:350`) prepares the pointer entry and the trash manifest with `sync_all`
  (`add_exchange_preparation.rs:287`,
  `:342` and `:359`),
  publishes the private index with a rename and flushes the administration folder
  (`add_index.rs:155` to `:176`),
  exchanges the `.git` entry,
  and flushes the clone root and the trash with `sync_all`
  (`add_exchange.rs:205` and `:210`,
  `add_exchange_trash.rs:242` and `:255`).
  These are `fsync` calls;
  they do not wait for a transaction group.

### The finish and what the commit service does afterwards

Once the fill's writer set-aside has made its last read of the origin snapshot,
`step_fill` starts the prepared origin snapshot unmount request on a scoped thread;
the request runs beside the restore writes,
conversions,
exchange,
repair and finish,
and the finish joins that thread after its repair.
That request is another `ZFS_IOC_SET_PROP` through
`request_the_origin_snapshot_mount` (`add_route_origin_snapshot_mount.rs`),
so it waits for one transaction group,
and it needs nothing from the restore writes,
the conversion write,
the exchange,
the proof or the repair once the writer set-aside has read the snapshot.
An add whose fill has no writer set-aside still forms the request in `finish_the_add`
and asks it beside the package repair.
The root half unmounts the read-only origin snapshot with `umount2`
(`origin_snapshot_mount_calls.rs:180`);
the read-only mount skips the kernel's `txg_wait_synced` in `zfsvfs_teardown`
(`module/os/linux/zfs/zfs_vfsops.c:1384` to `:1386`).

The add hands its trash over to the commit service (`worktree_trash_hand_over.rs:206` to `:222`).
For a kept ZFS clone trash with no removal target,
the hand-over writes no trash work item and wakes no service
(`worktree_trash_hand_over.rs:375` to `:386`);
the kept trash stays until the worktree is removed.
The package repair records its prewarm and relink work for the service,
and the service copies and filters build folders with `FICLONE` and plain file copies;
those writes join open transaction groups and send no ZFS sync request.

The service later does send ZFS requests for the same add's objects in three cases:

- A proof-refused clone that is set aside is looked through by the service
  (`settling_given_up_clones.rs:458` to `:500`,
  `settling_proof_refused_clones.rs:134` to `:147`).
  It destroys the clone's own snapshots with `ZFS_IOC_DESTROY_SNAPS`,
  the clone with `ZFS_IOC_DESTROY`,
  and the origin snapshot with `ZFS_IOC_DESTROY_SNAPS`.
  Each destroy calls `dsl_sync_task` and waits for its group:
  `dsl_destroy_snapshots_nvl` loops one `dsl_sync_task` per snapshot
  (`module/zfs/dsl_destroy.c:610` to `:621`),
  `dsl_destroy_head` ends in `dsl_sync_task` (`:1204`),
  and `dsl_destroy_snapshot` does the same for a single snapshot.
- A worktree removal unmounts the clone and destroys the clone and its snapshots.
  An unmount of a dirty writable dataset waits in `zfsvfs_teardown` with
  `txg_wait_synced(dmu_objset_pool(zfsvfs->z_os), 0)`
  (`module/os/linux/zfs/zfs_vfsops.c:1384` to `:1386`),
  which is the open group plus two (`module/zfs/txg.c:724`).
  A read-only origin snapshot unmount skips that wait.
- The origin cleanup destroys the origin snapshot with `destroy_snaps`
  (`origin_cleanup_attempt.rs:158`),
  which waits for one group per snapshot.

A destroy's request waits only for the transaction group that marks the objects destroyed.
The freeing of the blocks continues in later transaction groups through the asynchronous destroy scan
(`module/zfs/dsl_scan.c:3819` and `:4457`,
called from `spa_sync` at `module/zfs/spa.c:10801`),
and no add waits for that.

## The seven finished transaction groups in the clone step

The measurement read from `/proc/spl/kstat/zfs/zpcachyos/txgs` at 2027-01-01T03:34-05:00
says that while the add's line read `checking or creating the ZFS clone` from 110 s to 230 s,
seven transaction groups finished,
with write times 25.9,
8.8,
11.8,
4.8,
5.7,
8.3 and 48.6 s.
One `dsl_sync_task` request joins the open group and returns when its group is written
(`module/zfs/dsl_synctask.c:61`,
`:64` and `:101`),
and `TXG_CONCURRENT_STATES` is 3,
the open,
quiescing and syncing groups
(`include/sys/txg.h:41`),
so one request explains at most a few finished groups,
not seven.

What stood in the clone step before change 1,
in order,
is:

1. `ZFS_IOC_CLONE` through `add_route_steps_clone.rs:101` and `add_zfs.rs:271`,
   which ends in `dsl_sync_task` at `module/zfs/dsl_dataset.c:3413`.
   It waits for the group its clone transaction joined.
2. `ZFS_IOC_POOL_SYNC` through `written_after_a_sync`
   (`add_proof_clone_written_record.rs` and `add_zfs.rs:341`),
   which calls `txg_wait_synced(spa_get_dsl(spa), 0)` at `module/zfs/zfs_ioctl.c:7312`.
   With `txg` zero that target is the open group plus two
   (`module/zfs/txg.c:724` and `include/sys/txg.h:49`),
   so this one request alone accounts for up to three finished groups,
   and more if the pool was already behind.
   Change 1 removed it.
3. On the commit measured (`20d6dcac3c`),
   `ZFS_IOC_SET_PROP` for the slot property through `add_route_steps_clone.rs:126` and `add_zfs.rs:293`,
   which ends in `dsl_props_set` and `dsl_sync_task`
   (`module/zfs/dsl_prop.c:1053`),
   and waits for its own group.
   Change 1 removed item 2;
   the change above moves item 3 into the joined request,
   so the clone step now holds item 1 only.

The measured clone step therefore did hold several waits in a row,
not one.
The other two ways the page's question names still stand as alternatives to rule out:

- an internal retry of one request when its sync function returns `EAGAIN`
  (`module/zfs/dsl_synctask.c:103` to `:105`),
  which waits for `dst_txg + TXG_DEFER_SIZE` and loops back to `top`;
- a wait for something another ZFS command holds,
  such as `dsl_pool_config_enter` in the check function (`module/zfs/dsl_synctask.c:73` to `:75`),
  `dmu_tx_assign` in `dsl_sync_task_common` (`:61`),
  or `tc_open_lock` in `txg_quiesce` (`module/zfs/txg.c:398` to `:399`).

How to tell them apart is to trace each request's start and end around the add and read the `txgs` file
at the same time:

- our guest counting test does exactly this for the requests above:
  each `ioctl` line from `strace --syscall-times` holds its start and duration,
  and each newly committed txg row has its finish time,
  so the test prints the number of finished groups inside each request's interval.
  A count of three or more inside the pool-sync interval is that request's own `tx_open_txg + TXG_DEFER_SIZE` wait.
- a count of groups that outruns the three requests' own waits,
  while the request's `txgs` row for the waiting group is not yet the request's own `dst_txg`,
  points to an internal `EAGAIN` retry or to a lock hold.
  An `EAGAIN` retry repeats the same ioctl wait without a second ioctl call and waits for `dst_txg + TXG_DEFER_SIZE`;
  a lock hold blocks before the request's transaction is assigned,
  in `dsl_pool_config_enter` or `dmu_tx_assign`,
  and leaves `txg_wait_synced` untouched until the holder lets go.
- a guest probe can make the distinction direct with a kernel tracepoint or kprobe on
  `dsl_sync_task_common` and `txg_wait_synced_flags`:
  one `dsl_sync_task_common` call per ioctl with one `txg_wait_synced_flags` entry is the ordinary wait,
  two entries with `dst_error == EAGAIN` between them is the retry,
  and time spent before `dmu_tx_assign` returns is the hold.
- on the host,
  the `txgs` file alone cannot say which of the seven groups belonged to which request,
  because it has no request timestamps;
  the count of seven is consistent with the clone,
  pool-sync and slot-property waits plus groups another writer of the shared pool opened and closed in the same two minutes.
  The guest's idle pool removes that other-writer part,
  which is why the count belongs in the guest.

## Which requests can go, run beside another, or share a round

- The snapshot cannot go and needs the origin name to exist before the clone.
  It can share a round with the clone only in one `ZFS_IOC_CHANNEL_PROGRAM`.
- The clone cannot go and needs the snapshot.
  It can share a round with the snapshot only in one channel program.
- The pool sync went with change 1,
  which reads the new clone's written space directly after the clone request.
- The slot property cannot go unless the root half gets the slot by another name,
  and it now travels in one `ZFS_IOC_SET_PROP` request with the origin snapshot mount request,
  so both user properties reach one `dsl_props_set` and wait for one transaction group.
- The origin snapshot mount request cannot go because the capture is read from that mount.
  It now shares one request and one transaction group with the slot property;
  two separate property requests sent at the same time share a round only when both join the open group,
  which is not guaranteed if the group quiesces between them.
- The mount intent cannot go,
  because the root half mounts from it.
  It can run beside the origin mount request,
  and it can share a round with another property sent at the same time.
- The origin snapshot unmount request can go only if the mount is left for the root half's next sweep,
  and it can run beside the restore writes,
  conversions,
  exchange,
  repair and finish once the fill's writer set-aside has made its last read of the snapshot.
  It can share a round with the mount intent if both are sent together.
- The reads wait for no round and can run beside one another and beside a waiting request.
- An `fsync` waits for no round under a healthy log;
  it can run beside another request and its group is the open group the next sync will write.
- `syncfs` belongs to the proof-retry and settle path only,
  not to an ordinary add.
- A destroy in the service or the removal waits for its own round;
  several snapshot destroys in one batch run one `dsl_sync_task` per snapshot,
  so they do not share a round unless sent concurrently.
  The clone and origin snapshot's ordinary removal happens later and is not on the add's path.
- The root half's read-only snapshot mount and its unmount wait for no round;
  the clone mount waits for no round;
  the unmount of a dirty clone waits for the open group plus two before the removal can destroy it.

## The questions answered from the source

### Can a snapshot and its clone be made in one transaction group?

Yes,
in one `ZFS_IOC_CHANNEL_PROGRAM` run with `sync=TRUE`.
Tag `zfs-2.4.5` registers the request at `module/zfs/zfs_ioctl.c:7671` to `:7675`,
and its synctask library contains `clone` (`module/zfs/zcp_synctask.c:118` to `:131`)
and `snapshot` (`module/zfs/zcp_synctask.c:282` to `:295`).
`zcp_eval` runs the whole program inside one `dsl_sync_task_sig`
(`module/zfs/zcp.c:1161` to `:1162`),
so one wait covers every change the program makes in that group.
Both functions run their check and sync functions against the same transaction
(`module/zfs/zcp_synctask.c:84` to `:115`,
the check and sync calls at `:90` and `:102`,
and the functions' calls to that helper at `:145` and `:328`).

The account the add runs as may not send it.
`ZFS_IOC_CHANNEL_PROGRAM` is registered with `zfs_secpolicy_config`
(`module/zfs/zfs_ioctl.c:7672` to `:7675`),
which calls `secpolicy_sys_config` and refuses with `EPERM` when it fails
(`module/zfs/zfs_ioctl.c:1160` to `:1168`).
Only root,
or a process with that privilege,
passes.
The wrapper's own binding has the operation (`operation.rs` and `program_requests.rs`),
but its documentation says nothing in the repository sends it and it exists for the disposable VM only
(`program_requests.rs:1` to `:12`).

### Can properties be given with the clone request instead of after it?

Yes,
the request accepts them,
but they are not in the clone's transaction group.
`zfs_ioc_clone` reads the optional `props` list (`module/zfs/zfs_ioctl.c:3854` to `:3855`),
calls `dsl_dataset_clone` first (`:3864`),
and then calls `zfs_set_prop_nvlist` (`:3869` to `:3874`).
The comment there says it would be nice to do this atomically (`:3866` to `:3868`).
So a clone with properties still waits for two groups:
the clone's own `dsl_sync_task` and the property list's `dsl_props_set` wait;
all user properties in that list join one `dsl_props_set` (`:2963`),
so they take one group together.
For this add,
a property cannot carry `mountpoint` because that delegation is forbidden to the account
(`add_zfs.rs:257` to `:270`,
`SPEC.md:6928` to `:6961`),
and the clone inherits `mountpoint=legacy` from its container.
The slot property and the mount intent are user properties,
which the delegation grants on the container's descendants
(`SPEC.md:7902` to `:7932`);
they can travel in `props`,
but they still cost a wait after the clone unless an existing wait covers them.

### Can the next request be sent while the one before waits?

Not in the add's current code:
each `OpenedDevice` call is one synchronous ioctl that blocks in `txg_wait_synced`
until its group commits,
and the step calls the next request only after the call returns.
Nothing in OpenZFS forbids two independent requests from being in flight at once:
each `dsl_sync_task` assigns its own transaction into the open group and waits for it,
so two requests started together can join the same group and share one finished round.
A change would have to send the independent request from another thread or process with its own device handle,
and then join it where the add needs the answer.
The requests that need the previous answer are:

- the clone needs the snapshot to exist;
- every property on the clone needs the clone dataset and its GUID,
  which the clone call's return carries;
- the capture needs the read-only snapshot mount and its receipt;
- the mount wait needs the root half's attach;
- the proof needs the capture and the mounted clone;
- the exchange needs the proven tree.

The requests that do not need the previous answer are:

- the one request carrying the slot property and the origin snapshot mount request needs only the clone's return,
  so it can run beside another request;
- the mount intent needs only the clone's return,
  so it can join that same group of independent property writes;
- the origin snapshot unmount request needs the fill's last snapshot read to be done,
  and after that it runs beside the restore writes,
  exchange,
  repair and conversions,
  as change 4 puts it on a thread of its own.

### Which requests does root's half do?

The account's process sends the snapshot,
clone,
all three property requests,
the reads and the destroys.
Root's half does the mounts and unmounts:
the clone attach through `attach_the_clone`
(`attach_the_clone.rs:73`,
called from `sweep_attach_step_calls.rs:153` to `:158`),
the origin snapshot mount through `attach_with_attributes`
(`origin_snapshot_mount_calls.rs:137`),
the unmounts through `umount2` or the descriptor unmount
(`origin_snapshot_mount_calls.rs:180`,
`attach_the_clone.rs:228`),
the receipts and readiness records it writes with `fsync`
(`clone_mount_receipts_folder.rs:131`),
the sweep,
the holder scans,
the shutdown unmount,
the parent adoption and `mount-path-descendant`
(`proto` modes in `handler_mode_words.rs:119` to `:141`).
A channel program that saves transaction groups would have to be sent by root's half,
because `ZFS_IOC_CHANNEL_PROGRAM` needs `sys_config` privilege.
The copy of the wrapper root runs is replaced only when its part changed,
with one touch of the owner's key
(`doc/decision/our-own-programs-are-installed-from-main-on-the-owners-computer.md:26` to `:27`).

## What must not be lost

### Registering requests and their kernel waits

Each waiting request is unchanged in what it checks before it hands the worktree over.
The add's own checks and evidence are in `package/git-policy/cli/SPEC.md`,
section "The add that registers a ZFS clone before it fills the slot" (`SPEC.md:6596` to `:7988`):

- the preflight proves the source clean or restorable,
  the checkout and clone-container dataset,
  the pool GUID,
  the account's effective delegation,
  the handler readiness for this boot,
  the ignored trash path,
  the slot parent identity,
  and refuses a slot parent or source the restore cannot prove (`SPEC.md:6722` to `:6775`,
  `:7902` to `:7932`).
- It writes the claim,
  the first binding record before any mutation beyond the claim,
  the slot,
  and the registration with Git's own `worktree add --no-checkout --lock --reason` (`SPEC.md:6777` to `:6831`).
- It takes or verifies the capture,
  snapshots the checkout,
  reads the snapshot's GUID and creation transaction group,
  publishes the origin inventory,
  and refuses an inventory of another snapshot (`SPEC.md:6895` to `:6927`).
- It clones with no properties,
  requires the container's `mountpoint=legacy`,
  reads the clone's GUID and group,
  publishes its inventory,
  and adopts a clone only when its origin is the recorded snapshot (`SPEC.md:6928` to `:6961`).
- It writes the clone's slot property and origin snapshot mount request in one `ZFS_IOC_SET_PROP` request,
  or writes the slot property in the clone step when it does not ask for the origin snapshot mount
  (`SPEC.md:6960` to `:6975`).
- The root half's read-only origin snapshot mount is proved by a receipt before the capture is read from it
  (`SPEC.md:6962` to `:7044`).
- The clone mount request is a local property and is proved by the mount table showing the clone at the slot
  (`SPEC.md:7045` to `:7051`).
- The frozen proof compares the copied index byte for byte and every tracked path's kind,
  size,
  times,
  execute bit and link target with the capture,
  with SHA-256 digests for every path the index stat data cannot vouch for or that is in the racy set
  (`SPEC.md:7052` to `:7115`).
- The leave-outs set aside copies of other worktrees,
  other adds' trash and the trash itself,
  and leave out what the package rule names (`SPEC.md:7270` to `:7301`).
- The fill writes `index.pending`,
  sets aside paths a writer changed since the capture,
  lists untracked and ignored paths,
  runs `git clean --force -d`,
  reads content the index cannot vouch for,
  and runs `git read-tree --reset -u` only when its conditions require it (`SPEC.md:7272` to `:7342`).
- The conversion fence reads the source's attributes and writes only the paths Git's rules reach,
  with the LFS leave-alone rules,
  and checks every path it wrote against the private index (`SPEC.md:7319` to `:7392`).
- It publishes the private index only after the tree is proven,
  exchanges the `.git` entry with the trash manifest,
  and checks the result against the record (`SPEC.md:7392` to `:7428`).
- It finishes with the package repair,
  writes the final binding at `filled`,
  and asks its watches (`SPEC.md:11957` to `:11997`).

### Evidence a killed add leaves

A killed or stopped add leaves the state its next run and the commit service settle (`SPEC.md:6777` to `:6894`,
`:7045` to `:7269`,
`:7988` to `:8048`):

- the claim file `<slot>.claim.<n>` and the binding record under `<common>/monochromatic-git-policy-cli/worktree-clones/v1/`,
  rewritten after each phase with its `phase=` word from `claimed`,
  `slot`,
  `registered`,
  `snapshotted`,
  `cloned`,
  `mounted`,
  `filled` or `settling`,
  and flushed with `sync_all` on every write
  (`record_publication.rs:343` to `:359`,
  `binding_words.rs:144` to `:151`);
- the registered Git worktree and its managed lock sentence,
  whose classification the resume reads (`SPEC.md:6832` to `:6894`);
- the origin and clone inventories,
  the frozen capture and its proof marker,
  the private index `index.pending`,
  the leave-out trash and its manifest,
  the exchange's pointer entry and manifest,
  and the root half's request receipts
  (`SPEC.md:6864` to `:6888`,
  `:6962` to `:7044`,
  `:7270` to `:7342`,
  `:7392` to `:7428`,
  `SPEC.md:10640` to `:10708`);
- on a proof refusal,
  the settle marker `<slot>.settle` with its nonce,
  next step,
  refused attempt and refusal words,
  and the binding at `settling` with `settleReason=proof`
  (`add_proof_retry.rs:178` to `:221`,
  `add_proof_settle.rs:173` to `:175`,
  `SPEC.md:7052` to `:7269`);
- a clone the settle sets aside has its records copied to the given-up folder,
  its slot property set to that folder's name,
  and a queue record `refs/worktree/cli-git-service/given-up-clone` for the service
  (`SPEC.md:7988` to `:8048`).
- the add timing record line
  (`monochromatic-git-policy-cli-worktree-add-timing.jsonl`) is written once at the end,
  not per phase (`add_timing_record.rs:26` to `:28`,
  `where_worktree_add_spent_its_time.rs:159` to `:160`).

## The changes ranked by rounds saved

The counts below are finished transaction groups the add stops for,
not wall-clock seconds.
Each change names what it changes,
the rounds it can save,
why it is safe for the checks above,
and the first change a writer can make in an hour.

### 1. Stop the pool sync after the clone (done)

Change 1 landed on branch `perf/git-policy-cli-the-written-space-of-a-new-clone-is-read-without-a-pool-sync`.
`record_what_the_new_clone_counts_as_written` now calls `ReadsWrittenSpace::written_after_the_clone_request`,
which reads the clone's written space directly without syncing the pool;
`written_after_a_sync` stays for the settle and comparison,
which read clones that were mounted.
The clone request has already waited for the clone's own transaction group
(`module/zfs/dsl_dataset.c:3413`),
and `dsl_dataset_create_sync` wrote the clone's zeroed log header in that same group
(`module/zfs/dsl_dataset.c:1377` to `:1382`,
`:1294` to `:1312`),
so the value right after the request equals the value after a sync.
The clocks beside the value are read after the clone group finished and before the mount request is filed,
so the order they need still holds.

It is safe because a later write that raises the clone's written space only makes the later settle
see a changed value and prove the clone instead of destroying it;
the clone is not mounted until the mount request after the capture,
so no person can write it before this baseline is read.
It gives up no check and no killed-add evidence.

Rounds saved:
3.
The counting test now expects no pool sync and five waiting rounds instead of nine,
and a guest control reads the value directly and after a pool sync for dirty and clean origins.

### 2. Send the independent property writes beside each other

The joined slot-and-origin-mount request (`add_route_origin_snapshot_mount.rs:137`)
and the mount intent (`add_route_steps.rs:106`) each wait for one transaction group,
and neither needs another request's result:
they need only the clone's return and its GUID.
The slot property and origin snapshot mount request already share one request.
If they run from other threads at once,
their groups can join the same open group and share one finished round,
so some separate waits disappear.
The origin snapshot unmount request can likewise run after the capture
beside the proof or the leave-outs instead of at the finish.
With change 1 done there is no pool sync to cover them.
Up to 3 rounds can be saved this way.

It is safe because each property is still written after the clone exists,
still flushed with `sync_all`,
and still checked by the root half's receipt and the proof.
The checks that need an order are kept:
the clone comes before every property,
the origin mount receipt comes before the capture,
and the capture comes before the unmount request.
The only change is that the add does not stop its own thread for the property's group while another request is already waiting.

First change in an hour:
factor the `set_prop` calls through one `OpenedDevice` opened on a second thread,
start the property writes after `clone_the_origin` returns,
send the joined slot-and-origin-mount request and the mount intent together,
join them before reading the mount receipt,
and run the add-suite test plus the new counting test in the guest to see their intervals share a group.
Rounds saved:
up to 3.

### 3. Run the snapshot and clone as one root-half channel program

A `ZFS_IOC_CHANNEL_PROGRAM` with `sync=TRUE` runs both `zfs.sync.snapshot` and `zfs.sync.clone`
in one `dsl_sync_task_sig` (`module/zfs/zcp.c:1161` to `:1162`)
and waits for one group instead of the snapshot's and clone's separate groups.
It can also set the slot property and the mount intent with `zfs.sync.set_prop`
(`module/zfs/zcp_synctask.c:506` to `:510`) in the same group,
though the origin mount request needs the clone's GUID,
which the clone call returns only after this program ends.
Up to 3 rounds can be saved,
or more if the property writes travel with it.

It is safe for the add's checks because it is the same OpenZFS check and sync functions
(`module/zfs/zcp_synctask.c:145` and `:328`) inside one syncing transaction,
so all or none of the changes land in that group.
It is not available to the account:
`zfs_secpolicy_config` requires `secpolicy_sys_config` (`module/zfs/zfs_ioctl.c:1160` to `:1168`),
so it needs a root-half request,
and changing the root half needs the owner's key touch when the installed root copy changes.

First change in an hour:
add a guest probe that sends `ZFS_IOC_CHANNEL_PROGRAM` as root with
`zfs.sync.snapshot("pool/checkout@probe"); zfs.sync.clone("pool/checkout@probe", "pool/container/clone")`,
reads `txgs` before and after,
and shows one finished group where the snapshot and clone requests took two.
Then add a root-half request mode for the add's snapshot-and-clone pair.
Rounds saved:
up to 3.

### 4. Let the origin unmount request run while the fill writes (done)

This change landed on branch `perf/git-policy-cli-the-origin-snapshot-is-unmounted-while-the-fill-writes`.
In its first version the unmount started right after the capture read,
and the fill dropped the snapshot from `inherited_from` once the unmount was asked to go;
review found that the writer set-aside still reads the snapshot's contents,
so the second version starts the unmount right after that last read.
`add_proof_attempts.rs` prepares the request and hands `step_fill` a callback;
inside the restore,
right after `set_aside_who_wrote` returns and before `restore_dirty_carrying` writes,
the callback starts `ask_the_unmount_on_its_own_thread` on a scoped thread.
The request is the same `ZFS_IOC_SET_PROP` through
`request_the_origin_snapshot_mount` (`add_route_origin_snapshot_mount.rs`),
so its transaction group can finish while the restore writes,
the conversions,
the exchange,
the repair and the finish run;
the finish waits only for that thread's answer after its repair,
and an error,
retry or fallback joins it before its own answer.
The request carries the same nonce and clone GUID,
and the fill's last snapshot read is complete before the thread starts.
The snapshot stays in `inherited_from` while its mount stands,
so a file the live checkout changed after the snapshot was taken is not set aside as a writer's.
A resumed mount records the origin snapshot proof at `<slot>.fill-tree` before the mounted phase,
closing the kill window between the root half's mount appearing at the slot and the first mount's finish.
The counting test shows the three property requests,
the unmount request among them,
start before the restore writes its first file,
from the order of the lines of one trace and never from a time;
the count of five waiting requests stays.
The new stop `origin-snapshot-unmount-request` after the property write is covered by
`a_kill_at_each_new_step_then_the_same_add_leaves_a_good_worktree_and_no_leftover`.
Rounds saved: 1.

### 5. Send the clone's properties in the clone request

`zfs_ioc_clone` accepts `props` (`module/zfs/zfs_ioctl.c:3854` to `:3855`)
and applies them with `zfs_set_prop_nvlist` (`:3869` to `:3874`) after `dsl_dataset_clone` (`:3864`).
The property still costs a second group,
so this alone saves no group unless a concurrent request covers it;
it saves a round trip and one ioctl.
The slot user property already travels with the origin snapshot mount request in one request,
and the mount intent can ride in `props`.
The clone still inherits `mountpoint=legacy`.
It is safe because the property list is validated and set by the same `zfs_set_prop_nvlist` the separate request uses,
and the add still reads the clone identity and inventory after the call.
It needs the delegation's `userprop` on the container's descendants,
which the preflight already checks (`SPEC.md:7902` to `:7932`).

First change in an hour:
build the slot property's `NvList` in `clone_the_origin` and pass it as the third argument
of `self.device.clone(target, origin, Some(&properties))` at `add_zfs.rs:271`,
then remove the `set_clone_slot` call for the clone's creation path.
Rounds saved:
0 alone;
1 to 2 together with change 2 or 3.

### What the ranking leaves out

- `fsync` is not a write round of the pool.
  The many `sync_all` calls in the records and index wait on the intent log,
  not on a transaction group,
  and the guest count shows whether any group commits inside an `fsync` interval.
- `syncfs` belongs only to the proof-retry and untouched-clone settle path,
  not to an ordinary add.
- A ZFS user hold is not sent by the add or the wrapper's binding;
  the wrapper reads `userrefs` and refuses a removal of a held origin snapshot
  (`origin_cleanup_attempt_counts.rs:57` to `:104`,
  `module/zfs/dsl_dataset.c:2855`).
- A deferred destroy is not sent by the add either.
  The wrapper reads `defer_destroy`
  (`origin_mark.rs:183`,
  `module/zfs/dsl_dataset.c:2856` to `:2857`)
  and refuses a removal whose origin is marked (`origin_refusal_causes.rs:141`).
  An OpenZFS deferred destroy of a snapshot with holds or clones only sets
  `DS_FLAG_DEFER_DESTROY` in the same transaction group
  (`module/zfs/dsl_destroy.c:321` to `:326`) and returns;
  the snapshot is reaped when its last clone goes
  (`module/zfs/dsl_destroy.c:971` to `:975`).

## Open

The guest runs OpenZFS `2.4.4-1` and the host runs `2.4.5-1`,
so the counts are the guest's transaction-group membership and not a wall-time comparison.
The seven finished groups of the host window are not attributed to individual requests on the host,
because the host `txgs` file has no request start and end times;
the guest test gives the per-request counts.
The kernel tracepoint probe for the `EAGAIN` retry and the lock-hold distinction was not run for this page.
The final `--output-separately` parser was compiled on a rented machine and run in the ZFS guest,
in workflow runs `53123096049`,
`53121681987` and `53122643044`.
