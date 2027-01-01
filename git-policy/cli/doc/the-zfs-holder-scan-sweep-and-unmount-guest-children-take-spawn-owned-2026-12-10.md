# The ZFS holder-scan, sweep and unmount guest children take `spawn_owned`, measured on a rented OVH guest

Status:
unapproved and non-final.
Only the project owner declares completion.

What this records:
one round of issue 6474,
the nine child starts of the three ZFS guest test files that were still bare,
the shape each took,
the guard that counts such sites red and then green,
and the one rented OVH machine that ran the arms.

## What moved

`src/source_guard/test_children_not_yet_owned.txt` held 16 site lines when the round began,
and 7 when it ended (`grep --count --invert-match '^#\|^$'` of that file).
The nine lines the round deleted were lines 15 to 23:
three for `.../binary_zfs_holder_scan_guest_tests.rs`,
five for `.../binary_zfs_sweep_guest_tests.rs`,
and one for `.../binary_zfs_unmount_guest_tests.rs`.
Each of them read "the binary folder is not moved yet,
and the guest arm is skipped in a host run,
so only a run with a guest can prove its move".
What is left is the six lines of `binary_zfs_add_guest_tests.rs` and `binary_zfs_add_grants_guest_tests.rs`,
which another round owns,
and the permanent `transaction_git_tests.rs` line.

Each of the nine starts now goes through one function,
whose whole path is the library's:
`monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned`,
and the line numbers are the ones the committed file holds:

- `binary_zfs_holder_scan_guest_tests.rs:1213`,
  the live `sleep` tasks arm 11 starts for its large task count,
  which was the bare start at line 1210;
- `binary_zfs_holder_scan_guest_tests.rs:1652`,
  the `sh` loop `start_churn` starts,
  which forks `/bin/true` while the scan runs,
  which was line 1648;
- `binary_zfs_holder_scan_guest_tests.rs:1666`,
  the `sh` task `pin_the_namespace` starts to hold a mount namespace's handle,
  which was line 1660;
- `binary_zfs_sweep_guest_tests.rs:264`,
  the `zfs` and `zpool` helper every arm of that folder calls,
  which was line 253;
- `binary_zfs_sweep_guest_tests.rs:1936`,
  the `sh` holder the rollback arm stands inside a moved mount,
  which was line 1916;
- `binary_zfs_sweep_guest_tests.rs:2148`,
  the sweep the stale arm starts before it clears a mount's enforced flags,
  which was line 2126;
- `binary_zfs_sweep_guest_tests.rs:2211`,
  the sweep it starts before it replaces a clone's mount,
  which was line 2187;
- `binary_zfs_sweep_guest_tests.rs:2274`,
  the sweep it starts before it swaps a dataset under the mount,
  which was line 2249;
- `binary_zfs_unmount_guest_tests.rs:257`,
  the `sh` holder `hold_inside` starts,
  whose working directory keeps a clone's mount busy,
  which was line 253.

The holder scan's launcher is `start_task`,
line 645 of the same file.
It already took `spawn_owned` through the library's full path,
and it now takes the import the three new sites share,
so the file spells the call one way.

## Why no site needed `spawn_for_the_process_lifetime`

`doc/troubleshooting/pdeathsig-fires-when-the-parent-thread-ends.md` records this:
a child started from a worker thread is killed by `PR_SET_PDEATHSIG` the moment that thread returns,
which is why the fixture services took `spawn_for_the_process_lifetime` in round 840.
None of the nine sites has that shape:

- every one is called from the test body itself,
  which is `the_holder_scan_finds_each_holder_the_guest_can_make` for the holder scan's three,
  `the_built_sweep_attaches_the_designs_clone_and_refuses_each_mismatch` for the sweep's five,
  and `zfs_unmount_guest` for the unmount file's one;
- the `zfs` helper's child lives and ends inside `zfs` itself,
  because that helper waits for it before it answers,
  so no thread that started one of those children can have ended while the child runs;
- the other seven children outlive the call that starts them,
  and each is a local of a test body,
  which ends it before the test returns.

No site asks for `setsid`,
for `process_group`,
for `unshare`,
or for a signal to a group on the child's behalf,
so `spawn_owned`'s own group is no obstacle to any of them.
The one task that needs a session of its own is started by the holder scan's launcher,
and that launcher kept its `spawn_owned` call,
which leads a group rather than a session.

## The wait that names the group

A child `spawn_owned` starts leads a process group of its own,
whose number is its own process number,
and `support_observation_bound::wait_under_bound` takes that group,
so a child that reaches its bound ends with everything it started.
`None` there means a child that leads no group,
which is what a plain `spawn` leaves.

`binary_zfs_sweep_guest_tests.rs`'s `output_of_the_started_child` takes the group beside the child now,
read with the library's own `group_of`,
and passes `Some(group)` to the wait.
That covers the `zfs` helper and the three stale-arm sweeps.
The rollback arm's holder and the unmount arm's holder keep their own endings:
each is signalled by number and reaped by `wait_within`,
and `spawn_owned`'s group kill at the thread's end is the guard behind that.

## The guard, red and then green, on the guest

`checking_the_source_tree_against_the_rules::test_children_owned_tests` was run in the guest,
which holds the guest's own copy of this round's tree,
built with the pinned `nightly-2026-12-10`:

- green,
  7 tests run and 7 passed,
  which is the line `Summary [   4.306s] 7 tests run: 7 passed, 12171 skipped` (`keep/guest-raw/guard-green.log`);
- the three Rust files put back to their state before this round,
  with the ledger holding its 7 lines,
  which is the state a round reaches when it deletes the ledger lines first:
  red,
  one test failed,
  and its refusal names the three files and the count of the sites each holds,
  in `keep/guest-raw/guard-red-bare-starts.log`:

  ```text
  the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_holder_scan_guest_tests.rs:1210: a start that goes through neither `spawn_owned` nor `own_group`, and the ledger names 0 of 3 sites here
  the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_sweep_guest_tests.rs:253: a start that goes through neither `spawn_owned` nor `own_group`, and the ledger names 0 of 5 sites here
  the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_unmount_guest_tests.rs:253: a start that goes through neither `spawn_owned` nor `own_group`, and the ledger names 0 of 1 sites here
  ```

  Three,
  five and one are the nine sites this round moved,
  and the line numbers are the ones the ledger's own sites sat at;
- the committed files put back,
  with the guest's four files verified byte for byte against this worktree by `md5sum`:
  green again,
  7 tests run and 7 passed (`keep/guest-raw/guard-green-after-red.log`).

## The guest

One machine was rented through `mvm`'s OVHcloud backend:

- `za-zfs-1`,
  in BHS5,
  of the size `d2-8`:
  four vCPUs,
  8000 MiB of memory that OVHcloud lists as 8 GiB,
  and a 50 GB disk,
  at 0.06392 CAD per hour counting the instance,
  its public address and its local storage;
- Ubuntu 24.04,
  booting kernel `6.8.0-136-generic`;
- OpenZFS 2.4.4,
  which the arms' own compatibility line reports as the module release text `2.4.4-1`;
- the repository's pinned toolchain:
  `rustc 1.102.0-nightly (4d56d8a17 2026-12-09)`,
  `cargo 1.102.0-nightly (17f7fa48a 2026-12-05)`,
  `rustfmt 1.12.0-nightly (4d56d8a174 2026-12-09)`,
  `clippy 0.1.102 (4d56d8a174)`,
  and `cargo-nextest 0.9.152`.

Its creation took 85 s,
and its preparation took 919 s,
which builds the OpenZFS module and its userspace and installs a toolchain.
The pinned nightly was then installed beside the recipe's stable toolchain,
and made this guest's default,
so every compile this page records ran with the toolchain the repository's release gate uses.

## The two builds

The round pushed the driver's own snapshot,
which is `pushWorktreeSnapshot`,
the same function `e2e/mount-git-worktree-clone-datasets-guest.ts` calls,
and built it with `CARGO_BUILD_JOBS=1 cargo build --release --tests --locked --features test-only-switches`.
That compile took 75 minutes 57 seconds,
from 2026-12-11T04:55:20+00:00 to 2026-12-11T06:11:19+00:00,
and ended 0.

That build is why the round did not run the driver's `run` step.
`e2e/adoption-guest-arms/adoption-fixture.ts` bounds that step's build at `crateBuildTimeoutMilliseconds = 2_400_000`,
which is forty minutes,
and this crate's release test build needs more than that on a four-processor guest.
The arms themselves ran through the driver's own arm modules,
which are `storeDataset`,
`sweepArms`,
`holderScanArms` and `unmountArms`,
so each arm's script,
its bounds and its marker judgement are the driver's.

A second build compiled one test target in 4 minutes 53 seconds,
for the guest-only measurement the section `The sweep arm's item 5` records.

## The arms, and what each proved

### The holder scan

`zfs_holder_scan_guest::the_holder_scan_finds_each_holder_the_guest_can_make` passed,
as one test in 227.86 s,
with all 14 `SCAN` markers,
its one `MEASUREMENT` line,
and no line beginning with `SKIP` (`keep/guest-raw/holder-scan-arm.log`):

```text
SCAN baseline own=1 holders=0 incomplete=0 guid=11237585396876661340
SCAN HOLDER other-namespace=1 namespace=mnt:[4026532366] mount=/root/holder-scan-checkout/.claude/worktrees/one
SCAN H1 intent=mount holders=2 at-the-slot=2 own=1 clear=false
SCAN H1 intent=unmount holders=2 at-the-slot=2 own=1 clear=false
SCAN nonces differ=true first=4f55df4ee60624f6d4f79b94da8fa477 second=22f58c77ddd5ecf0290d93ecf7797a58 named=fedcba9876543210fedcba9876543210
SCAN unreadable-link incomplete=236 holders=0 clear=false
SCAN thread-namespace found=true namespace=mnt:[4026532368] thread=/proc/159097/task/159098
SCAN leader-ended found=true namespace=mnt:[4026532367] leader-link=unreadable leader-state=Z
SCAN chrooted-lowest found=true namespace=mnt:[4026532368] lowest-pid=159317 lowest-omits-mount=true
SCAN confined-consumer=held holders=2 namespace=mnt:[4026532368]
SCAN churn scans=20 holder-kept=20 task-ended-named=0
MEASUREMENT holder-scan-ms=small=7 large=16 tasks-small=209 tasks-large=409
SCAN detached-mount invisible=true holders=0 destroy-refused=true refused-while-pinned=true
SCAN detached-mount after-release=destroyed
SCAN pinned-namespace invisible=true holders=0 incomplete=0 note=the-scan-cannot-see-a-namespace-no-task-holds
SCAN done
```

The churn's `holder-kept=20` of 20 scans,
the task count that rises from 209 to 409 while the timed scans run,
and the pinned namespace the scan cannot see are each the behaviour of a child this file starts and ends.
The three moved sites of this file are the churn's loop,
the counting tasks and the pinning task,
so all three ran.

### The unmount

`zfs_unmount_guest::*` passed as four tests in 10.1 s,
with all 12 `UNMOUNT` markers and no line beginning with `SKIP` (`keep/guest-raw/unmount-arm.log`):

```text
UNMOUNT attached clone=git-policy-cli-store/step8/monochromatic-git-worktree-clone-datasets/one
UNMOUNT plain=unmounted receipt=done destroy=ok
UNMOUNT busy=reattached holder=ended
UNMOUNT reattach-then-unmounted=true
UNMOUNT two-at-once=both-unmounted
UNMOUNT done
UNMOUNT handle-reopened=true
UNMOUNT kill=staged finished=unmounted
UNMOUNT kill=between-unmounts finished=unmounted
UNMOUNT kill=bind-over-slot finished=unmounted
UNMOUNT kill=none finished=unmounted
UNMOUNT kill-points=done
```

`UNMOUNT busy=reattached holder=ended` is the moved site's own line:
the holder `hold_inside` starts is what makes the unmount answer `EBUSY`,
and the same clone unmounts once that holder is gone.

### The sweep, in the committed arm

`zfs_sweep_guest::the_built_sweep_attaches_the_designs_clone_and_refuses_each_mismatch` did not pass,
on the committed file,
and the section `The sweep arm's item 5` records why.
Every arm before item 5 ran,
which includes the `zfs` helper this round moved (`keep/guest-raw/committed-sweep-arm.log`):

```text
SWEEP attached item=1 slot=one origin=checkout-snapshot
SWEEP first-attach outcome=attached slot=one
SWEEP twice-swept receipt=done nonce=00112233445566778899aabbccddeeff
SWEEP second-request answered=done mounts=1 nonce=ffeeddccbbaa99887766554433221100 mount=365
SWEEP no-configuration shape=no-file attached slot=one
SWEEP no-configuration shape=empty-object attached slot=one
SWEEP no-configuration shape=only-start-probe attached slot=one
SWEEP no-configuration shape=dataset-names attached slot=one
SWEEP no-configuration several=two-pools refused slot=one mounted=false
```

### The sweep's remaining four sites, on the same guest

Two of the file's five moved sites are the rollback arm's holder and the three sweeps the stale arm starts.
Those sit after item 5 in the same test,
so the round measured them with item 5 left out of the guest's copy of the file,
while the committed file holds item 5 unchanged.
It also ran that arm from the built test binary,
because the runner's own bound ended it first,
which the section "The runner's five minutes" records.

That run passed as one test in 563.22 s (`keep/guest-raw/sweep-arm.log`),
carrying 28 of the driver's 30 expected markers,
the two missing ones both item 5's,
and no line beginning with `SKIP`.
Its lines for the four sites:

```text
SWEEP rollback unmount=EBUSY mount=383 standing=true
SWEEP rollback unmount=ok mount=383 standing=false
MEASUREMENT child-bound-listing-ms=29821 children=4097 bound=4096
SWEEP bound stopped=true children=4097
SWEEP stale-diag order-ms=15361 row-after-change=[1475 392 0:1076 / /root/sweep-stale-checkout/.claude/worktrees/c307 rw,relatime - zfs git-policy-cli-store/step8-stale/monochromatic-git-worktree-clone-datasets/c307 rw,xattr,noacl,casesensitive]
SWEEP stale flags-changed=refused slot=c307
SWEEP stale replaced=refused slot=c307 reused=true attempt=1
SWEEP stale swapped=refused slot=c307 source=git-policy-cli-store/step8-stale/monochromatic-git-worktree-clone-datasets/c307-moved-away
SWEEP done pool=git-policy-cli-store layout=design slot=one
```

The three `stale` lines are the three moved sweeps:
each is started 400 ms before the arm changes the mount the sweep walks,
each is waited for inside its own ceiling,
and each refuses the clone the arm changed under it.
`SWEEP rollback unmount=EBUSY` through `unmount=ok` is the moved holder:
the arm kills it,
reaps it within its ceiling,
and the descriptor unmount then succeeds.

## The sweep arm's item 5, and the two refusals that decide it

This is a finding of this round,
and it is not this round's work to settle.
It is recorded here with the two measurements that decide it,
and the owner is asked which shape the arm should take.

The arm's item 5 clones an encrypted checkout dataset of its own,
writes a configuration naming that dataset,
unloads its key,
and expects the sweep to refuse that clone with `step=key-unavailable`.
On this guest the sweep refused before it read any clone,
and its whole answer was two lines (`keep/guest-raw/committed-sweep-arm.log`):

```text
monochromatic-git-policy-cli zfs-root: the start-time ZFS compatibility gate is compatible: target x86_64, module release text 2.4.4-1, kernel type information 6101041 bytes (header 24), module type information 579806 bytes (header 24), so the loaded module's declared layout and request numbers match this build and raw requests may be made
checkout propagation: source refused: the mount table's row takes its bytes from `git-policy-cli-store/step8/monochromatic-git-checkout` and the checkout dataset is `git-policy-cli-store/step8-encrypted/monochromatic-git-checkout`. mount 4294969465 (table 356) of /root/sweep-checkout; the mounts beneath it were never read, and this run changed nothing under the checkout
```

Two probes say the refusal is a property of the state the arm builds,
and not of anything this round changed.
Each ran the built program through a link named `history_event-mount_git-worktree_clone_datasets`,
which is how the arms start it,
with the arm's own configuration in place.
The first held the plain checkout's mount standing at `/root/sweep-checkout`,
and answered:

```text
checkout propagation: source refused: the mount table's row takes its bytes from `git-policy-cli-store/step8/monochromatic-git-checkout` and the checkout dataset is `git-policy-cli-store/step8-encrypted/monochromatic-git-checkout`. mount 4294969533 (table 356) of /root/sweep-checkout; the mounts beneath it were never read, and this run changed nothing under the checkout
```

The second took that mount down first,
and answered:

```text
checkout propagation: point refused: the descriptor's mount is at / and the checkout is /root/sweep-checkout. mount 4294967325 (table 28) of /root/sweep-checkout; the mounts beneath it were never read, and this run changed nothing under the checkout
```

So the propagation step,
which plan step 19 gave the default sweep at its head,
as `SPEC.md`'s part `The private-propagation step` records,
admits a run only where the configured checkout dataset is mounted at the configured path.
A dataset whose key is unloaded cannot be mounted,
so the key refusal item 5 asks for is no longer reachable through this mode:
the arm's fixture cannot be in a state where the propagation step passes,
and the clone's key is then the first thing refused.

The arm's own file answers the same way without this round's change.
The three Rust files were put back to their state before this round,
the test target was rebuilt in 4 minutes 53 seconds,
and the same arm ran from the built binary on a cleaned layout:
it ended 101 at the same assertion,
which the committed file holds at line 1329 and the older file at line 1312,
with the same `source refused` line (`keep/sweep-before-tree.log`).
So item 5's red is a property of the arm and the propagation step,
and not of the nine starts this round moved.

The round did not change that half of the arm,
because what should replace it is a decision about what the arm proves:

- the arm could assert the `point refused` line for a keyless checkout,
  which keeps a control on that state and loses the `key-unavailable` coverage;
- or its fixture could keep an encrypted checkout for the clone's lineage while the mounted checkout is the plain one,
  which needs an origin the clone's own lineage proof accepts;
- or the propagation step could admit a run whose configured checkout is not mounted,
  which is a change to shipped code and to what that step is for.

The measured `source` and `point` refusals are what any of the three shapes would answer today.

The owner answered on `2026-12-11`,
with the second shape of the decision recorded in
`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
in its section `ZFS sweep guest arm item 5`,
with the second shape:
keep the configured checkout mounted,
and put the unloaded-key encrypted dataset in the clone lineage,
so the arm keeps real `step=key-unavailable` coverage.
Round 866 measured that shape in a ZFS guest,
and ZFS refuses it:
a clone always takes its origin's encryption root,
`zfs clone -o encryption=on` is answered `'encryption' is readonly`,
`zfs change-key` on a clone is answered `Keys cannot be changed on clones.`,
and `zfs unload-key` on the clone names the clone's origin's root instead,
whose answer begins `Keys must be unloaded for encryption root`,
so the clone's key is available exactly while the mounted checkout's is loaded.
Round 866 records what item 5 proves instead,
and why the key step itself stays the crate's own control's,
in `zfs-sweep-item-5-encrypted-clone-lineage-2026-12-11.md`.

## The runner's five minutes

Update at `2026-12-11T15:36:36-05:00`.
Commit `6edc4da9ce` gave the full sweep its own bound and selected its integration test target for the guest build.
Codex reran the standard command and checked the log against every required marker.
See [the sweep record](zfs-sweep-item-5-encrypted-clone-lineage-2026-12-11.md)
for the result and the limits of that run.
The timeout described here occurred with the original profile.

`.config/nextest.toml` bounded every test at `slow-timeout = { period = "60s", terminate-after = 5 }`,
which is 300 s.
The sweep arm ran 563.22 s on this guest,
so the runner ended it at 300 s with `TIMEOUT` and no failing assertion,
which is `keep/guest-raw/committed-sweep-arm.log`.
`doc/the-step-22-drivers-log-reader-on-each-backend-2026-12-07.md` names this condition:
"the test runner's 300-second slow-timeout" for the same size of guest,
and it is not this round's to change.

The arm was therefore run from the test binary the guest had built,
under no runner,
with the environment the driver's own script exports:

```text
/opt/git-policy-cli-adoption/package/git-policy/cli/target/release/build/monochromatic-git-policy-cli/17c63374b15abcea/out/native_binary-17c63374b15abcea --exact zfs_sweep_guest::the_built_sweep_attaches_the_designs_clone_and_refuses_each_mismatch --nocapture
```

## The other checks, on the guest

Each of these ran in the guest,
on the tree the commit holds,
with its four files verified byte for byte against this worktree by `md5sum` (`keep/final-checks.log`):

- `cargo fmt --check` exits 0,
  with the repository's root `rustfmt.toml` in the guest's tree,
  and the pinned nightly's `rustfmt`;
- `cargo check --locked --offline --all-targets` exits 0,
  and the first run of that same line finished in 22 minutes 46 seconds;
- `cargo clippy --locked --offline --all-targets -- --deny warnings` exits 0;
- `checking_the_source_tree_against_the_rules::test_children_owned_tests`,
  7 tests run and 7 passed.

## Two checks this round did not leave green

`checking_the_source_tree_against_the_rules::every_test_wait_is_bounded_tests` fails on this tree,
with exactly one finding,
and the finding is in a file this round does not touch:

```text
converting_the_main_checkout/subvolume_no_data_is_lost_tests.rs:345: `.output(` in `btrfs_subvolume_show` is an unbounded wait the ledger does not name
```

`git diff --stat` between the commit this round started from and its own tip names only this round's four files,
and the same guard asked of the tree with those four files put back answers the same one finding,
which is `keep/guest-raw/every-test-wait-before-tree.log`.
So the line arrived with commit `618105865f`,
whose subject names the issue 6420 controls on a real btrfs subvolume and a rollback that refuses,
committed 2026-12-10T19:50:45-05:00,
and the wait guard's ledger `src/source_guard/test_waits_not_yet_bounded/` holds no entry for it.
Repairing it is another round's work:
it needs a bound inside `btrfs_subvolume_show`,
or a ledger line for that site.

The sweep arm's item 5 is the other check this round did not leave green,
and the section `The sweep arm's item 5` records it.

## The linter on this machine

`monochromatic-lint` was asked for the Rust files of this round before and after its changes,
and the two runs answered the same thing:
40 findings over the three files,
all of them `markdown/semantic-line-breaks-at-no-boundary` warnings on doc-comment lines this round did not write,
and one error,
`rust/file-order-in-folder` on `src/lib.rs`,
which is a file this round does not touch.
The two runs are `keep/lint-baseline.jsonl` and `keep/lint-touched-files-after.jsonl`.

## What this round did not do

- The sweep arm's item 5 was not repaired,
  for the reasons the section `The sweep arm's item 5` gives,
  and the committed file holds it as it stood
  (round 866 repaired it,
  as `zfs-sweep-item-5-encrypted-clone-lineage-2026-12-11.md` records).
- The six ledger lines of `binary_zfs_add_guest_tests.rs` and `binary_zfs_add_grants_guest_tests.rs` belong to another round,
  and are untouched.
- The runner's five-minute bound on a four-processor guest,
  and the wait guard's finding,
  are both recorded here and neither is changed.
- The guest's snapshot still carries no root `rustfmt.toml`,
  so the format check needs that file pushed into the guest before it is the repository's check.

## The machine, and that nothing of this round is left

One machine was rented and one was destroyed,
and both acts name the round's own prefix `za-`.
Each ran as `mise exec -- node e2e/mount-git-worktree-clone-datasets-guest.ts <step>`:

- `create --backend ovh --name za-zfs-1`,
  which made the machine,
  and whose log is `keep/guest-raw/create.log`;
- `destroy --backend ovh --name za-zfs-1`,
  which ended it,
  and whose step finished with a zero status in `keep/destroy.log`.

`mise exec -- mvm list --backend ovh` after the destroy names one machine,
which is `ad-zfs-1`,
another round's,
whose name does not begin this round's prefix (`keep/listing-after-destroy.txt`),
and `mise exec -- mvm list --backend ovh --prefix za-` answers `no VM begins this round's prefix`,
which is `keep/listing-of-the-round-prefix.txt`.

The round started no process and no `systemd-run` unit that outlives it:
every guest command ran inside a `systemd-run --user --scope` of its own,
and every one of those scopes has ended.
