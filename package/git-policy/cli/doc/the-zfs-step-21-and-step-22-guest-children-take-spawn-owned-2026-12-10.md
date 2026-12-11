# The ZFS step 21 and step 22 guest children take `spawn_owned`, measured on two rented guests

Status:
unapproved and non-final.
Only the project owner declares completion.

What this records:
one round of issue 6474,
the five child starts of the two ZFS guest test files that were still bare,
the shape each took,
and the two rented OVH guests that proved them.

## What moved

The ledger `src/source_guard/test_children_not_yet_owned.txt`
held 28 site lines when the round began and 23 when it ended
(`grep --count --invert-match '^#\|^$'` of that file).
The five lines the round deleted were lines 25 to 29:
three for
`the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_step_22_measurement_guest_tests.rs`,
one for `.../binary_zfs_step_21_guest_fixture.rs`,
and one for `.../binary_zfs_step_21_queued_service.rs`.
The ledger lines 30 to 36 belong to another round that is active beside this one,
so they are untouched and now stand at lines 25 to 31.

Each of the five starts now goes through
`monochromatic_disposable_test_folders::...::test_process_owner::spawn_owned`:

- `binary_zfs_step_22_measurement_guest_tests.rs:681`,
  the wrapper's own `git worktree add` that the add arm watches while it mounts the clone;
- `binary_zfs_step_22_measurement_guest_tests.rs:1483`,
  the `/bin/sleep 600` holder that keeps a clone's mount busy;
- `binary_zfs_step_22_measurement_guest_tests.rs:1556`,
  the `/bin/sh` holder that traps `TERM` and becomes a `sleep`;
- `binary_zfs_step_21_guest_fixture.rs:348`,
  the wrapper's own add that the step 21 arms drive;
- `binary_zfs_step_21_queued_service.rs:121`,
  the commit service the queued arm starts and talks to.

## Why no site needed `spawn_for_the_process_lifetime`

`doc/troubleshooting/pdeathsig-fires-when-the-parent-thread-ends.md`
records that a service started from a worker thread is killed by
`PR_SET_PDEATHSIG`
the moment that thread returns,
which is why round 840 moved the fixture services onto
`spawn_for_the_process_lifetime`
(commit `29587836e6`).

None of the five sites has that shape.
Every one is called from the test body itself:
`Fixture::wrapper_add` and `unmount_arm` from `the_step_22_guest_measurements`,
`Fixture::add` from the step 21 arms,
and `TheService::start` from `the_queued_and_inline_arms`.
Each test runs on the thread nextest gives it for the whole of its run,
so the parent-death signal is the process's own and the thread's end is the test's end.
The two guests below measured that directly:
every arm that uses one of these children printed its markers and passed.

## The waits that name the group

A child `spawn_owned` starts leads a process group of its own,
whose number is its own process number,
and `support_observation_bound::wait_under_bound` takes that group so a child that reaches
its bound ends with everything it started.
`None` there means a child that leads no group,
so the three waits of these files now pass the group:

- `output_of_the_wait(child, group, bound)` takes the group beside the child,
  and `binary_zfs_step_21_guest_fixture.rs` passes the number it already reads for `exited_without_reaping`;
- `binary_zfs_step_22_measurement_guest_tests.rs`'s `output_of_the_started_child` takes the same number.

The two holders and the commit service keep their own endings:
the arm signals the holder by number and reaps it with `wait_within`,
and the arm kills the service and reaps it under `DRAIN_WAIT`.

## The guard, red and then green, on the guest

`checking_the_source_tree_against_the_rules::test_children_owned_tests`
was run in `zs-zfs-2`'s own tree,
first in the release profile the guest built and then again in the tree the pinned nightly builds:

- green,
  7 tests passed,
  and the two runs' logs are `keep/guard-green-zs-zfs-2.log`
  and `keep/guard-nightly-zs-zfs-2.log`;
- the four Rust files put back to their state before this round,
  which is what commit `bdb406695c` holds of them,
  with the ledger still holding its 23 lines:
  red,
  and its refusal names exactly the five sites:
  `binary_zfs_step_21_guest_fixture.rs:345`,
  `binary_zfs_step_21_queued_service.rs:116`,
  and `binary_zfs_step_22_measurement_guest_tests.rs:673`
  with "the ledger names 0 of 3 sites here"
  (`keep/guard-red-zs-zfs-2.log`);
- the committed files put back:
  green again,
  7 tests passed
  (`keep/guard-green-after-red-zs-zfs-2.log`).

## The guests

Both were rented on OVHcloud in BHS5,
each four vCPUs and eight GiB,
created and destroyed by this round:

- `zs-zfs-2`,
  plan step 21:
  `mise exec -- node e2e/zfs-step-21-guest.ts create|prepare|tools|build|run --backend ovh --name zs-zfs-2 --log-dir ...`.
  Its preparation took 807 s,
  its Node tooling 84 s,
  its release build of the test targets 62 min 30 s at one job,
  its pool 27 s,
  and the arms 22.6 s.
  All 20 expected `STEP21` markers are in the pulled log,
  no line begins with `SKIP`,
  and the suite line is
  `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1574 filtered out`
  (`keep/guest-step-21/step-21-arms.log`).
- `zs-zfs-1`,
  plan step 22:
  `mise exec -- node e2e/zfs-step-22-measurements-guest.ts create|prepare|run --backend ovh --name zs-zfs-1 --log-dir ...`.
  Its preparation took 1059 s and its release build 71 min 3 s at one job.

### The step 22 arm and the crate's five-minute bound

The driver's own `run` step ends 1:
`cargo nextest run` stops the measurement test at the crate's
`.config/nextest.toml` bound of sixty seconds repeated five times,
which is 300 s,
and the arm needs longer than that on a four-processor guest.
The condition is already recorded
(`doc/the-step-22-drivers-log-reader-on-each-backend-2026-12-07.md`,
"the test runner's 300-second slow-timeout"),
so it is not this round's.
The arm was then run from the test binary the guest had built,
whose path is the crate's build script's output
(`target/release/build/monochromatic-git-policy-cli/<hash>/out/native_binary-<hash>`)
and never `target/release/deps`,
under `timeout 3600` and the environment the driver sets:

```text
/root/native_binary_step22 --exact zfs_step_22_measurement::the_step_22_guest_measurements --nocapture
```

That run is green:
all 23 expected `STEP22` markers,
no line beginning with `SKIP`,
and
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1574 filtered out; finished in 484.87s`
(`keep/step22-arm-zs-zfs-1.log`).
The lines this round's three step 22 sites are read through are these:

```text
STEP22 add arm=clone round=0 ms=... attached-by=sweep phases-ms=...,filled=...
STEP22 unmount holder=present refused-ms=[11, 10, 10, 10, 10] mid=10
STEP22 forced-arm stubborn-alive-after-term=true kill-ms=10
STEP22 forced-arm t-wait-ms=[11, 10, 10, 10, 10] mid=10
```

## The other checks, on the guest

In `zs-zfs-2`'s tree,
under the pinned `nightly-2026-12-10`:

- `cargo fmt --check` clean once the repository's root `rustfmt.toml` was in the guest's tree
  and the pinned nightly ran it,
  which is `keep/fmt-check-zs-zfs-2.log`;
  see the next part for why the first pass refused;
- `cargo check --locked --offline --all-targets` status 0;
- `cargo clippy --locked --offline --all-targets -- --deny warnings` status 0,
  which is the crate's own `native:clippy` line;
- the guard above,
  7 of 7 tests passed.
Both statuses and the guard's summary are in `keep/checks-nightly-zs-zfs-2.log`.

The round's own files were also read by
`monochromatic-lint` on this machine,
before and after the round's changes:
both runs report 38 findings over the four files,
with the same codes and the same numbers per file,
and the one error of either run is `rust/file-order-in-folder` on `src/lib.rs`,
a file this round does not touch,
and the two runs' findings are `keep/lint-baseline.jsonl`
and `keep/lint-touched-files-after-format.jsonl`.

## What the guest needed that the snapshot omits

`cargo fmt --check` in a guest fails on files this round never touched,
because the snapshot the drivers push holds the crates and not the repository's root
`rustfmt.toml`,
so the guest's rustfmt lays those files out with its defaults.
The guest's stable toolchain's rustfmt lays them out differently again,
because the layout the owner set uses unstable options.
The check is only the repository's when both the file and the pinned nightly are there:

```text
mvm push --backend ovh <guest> rustfmt.toml /mnt/shared/rustfmt.toml
install --mode 0644 /mnt/shared/rustfmt.toml /opt/<crate>/rustfmt.toml
```

The snapshot is not this round's file and the omission is not fixed here:
a round that runs the format check in a guest can push the file as above,
and the driver's snapshot is where the repair belongs.

## What this round did not do

- Ledger lines 30 to 36,
  now 25 to 31,
  still name their sites and belong to another round.
- The step 22 driver's own arm step still ends 1 at the runner's bound on a four-processor guest;
  this round ran the arm from the built binary instead and changed nothing in the driver.
- The snapshot's missing root `rustfmt.toml` is recorded above and not repaired.
