# The gate after the release of `0.6.1-alpha.61`, run once on a rented machine, 2026-12-04

Unapproved and non-final:
 a Pi run measured this page's subject and the owner declares completion.
It is one run of the whole gate and no more,
and nothing named here was mended by the run that measured it.

## What was gated

`7ef41e4e3194ff0ded28725b2d3acb0129ec3eba`,
whose committer time is `2026-12-04T06:16:05Z`,
and which is the commit the tag `monochromatic-git-policy-cli-v0.6.1-alpha.61` names
 (`git log --format='%H %cI' -1 7ef41e4e31`).
The run's worktree was reset to that commit with `git reset --hard 7ef41e4e31`
before the gate ran,
and no merge of `main` stood in it,
so the tree the gate measured is the released tree and only that.

Between the release before it,
`monochromatic-git-policy-cli-v0.6.1-alpha.60` at `02efd3fb62`,
and this commit stand 1,288 commits,
393 of them merges
 (measured:
`git log --oneline <from>..7ef41e4e31 | wc -l`,
 and again with `--merges`).
Each of those merges was checked by its own round;
the merged tree had been built by nobody before this run.

## The command as run, and its status

One call,
on a machine the call made itself,
whose name begins with the round's own prefix:

```sh
# package/git-policy/cli: the whole gate on a rented machine, one call
MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex \
  mise run //package/git-policy/cli:native:rented:gate \
  -- --backend ovh --prefix <the round's prefix> --flavor c3-16-flex <the round's machine>
```

The call made the machine from the provider's catalogue image `Ubuntu 26.04`,
whose kernel the machine answered as `7.0.0-28-generic`,
and the call printed both before anything was built
 (`bin/native-rented-gate-machine-image.ts`).

Status:
 **1**,
 the gate's own,
and the call exited 1 with it.
The two lines the call ended on read:

```text
gate status: 1
gate wall time: 802 s
```

The machine had none of that name before the call ran,
and `mise exec -- mvm --backend ovh list --prefix <the round's prefix>` answered:

```text
no VM begins this round's prefix
```

## Each stage's status

The machine wrote a stamped log,
and the call read the stages out of it and out of a once-a-second sample of the machine.
The stamped log's own lines are:

```text
stage pid-namespace controls: 271.7 s, status 0
stage base image: 27.04 s, status 0
stage compile: 267.83 s, status 0
stage suite: 416.35 s, status 100
stage clippy: 75.57 s, status 0
```

and the summary the call printed from the same two files is:

```text
stage image build: 27 s
stage compile: 256 s
stage suite: 416 s
stage clippy: 74 s
gate wall time: 802 s
gate status: 1
highest memory in use: 8221 MiB, from the machine's own /proc/meminfo
pid-namespace controls: 4 of 4 passed outside the containers on the machine, before the suite's container started
```

The two readings of the compile differ by 11.8 s,
and of Clippy by 1.6 s,
which is what the second file's samples and the log's own stamps each cost;
this page prints both rather than picking one.

The four controls that mount a procfs of a PID namespace of their own ran first,
on the machine itself and outside the containers,
and the log states:

```text
PID NAMESPACE CONTROLS RAN: 4 of 4
```

The compile is a layer of the test image rather than a step of its own,
which is why the call's summary prints it beside the four stages.

## The suite's counts

The suite's own summary line:

```text
Summary [ 415.505s] 10050/13770 tests run: 10045 passed (1 slow), 5 failed, 67 skipped
```

The suite did not run whole.
A signal ended it,
and nextest said so twice:

```text
Cancelling due to signal: 4 tests still running
warning: 3720/13770 tests were not run due to signal
error: test run failed
```

So the counts are:
13,770 tests the image holds,
10,050 run,
10,045 passed,
5 failed,
67 skipped,
and 3,720 never run at all.
A test name the log shows passing,
for the reader's own check,
is `landing::service_work::tests::upkeep_and_review_that_ran_leave_entries`.

## Each failure

### A drawn tree of another boot is not removed at once

- Name:
  `shadow::shadow_drawn::tests::a_tree_whose_command_stopped_goes_a_bound_after_its_last_renewal`
  (`src/native/shadow/shadow_drawn_tests.rs`).
- The assertion's own words:

  ```text
  a tree of a boot this machine is no longer in goes at once: ["/work/package/git-policy/cli/target/gate-fixtures/process-160163/native-unit-160163-0-shadow-drawn-reading-bound/drawn-folder/drawn-past-the-bound"]
  ```

  The list it prints holds the tree renewed past the bound,
  which is the arm before it,
  and not the tree whose reading names another boot,
  which is the arm that failed.
- Alone:
  it passes.
  `native:rented:test -- --backend ovh <the machine> '<the name>'`
  answered `Summary [ 0.026s] 1 test run: 1 passed, 12335 skipped` and exit 0.
- The known red list:
  it does not name this control.
  The released tree holds no file that lists red tests;
  the record that names them is `doc/handover/cli-git-rust-implementation.md`,
  whose entries are where the words `Known red` stand,
  at lines 2039 and 2569,
  and the entry of 2026-12-02T22:26:11-05:00 that names three `source_guard` tests.
  The second of those two names `mvm`'s `lint:types`,
  and none of them names any of this page's five.
- The merge:
  `f2b6e6dad4`
  (`2026-12-03T22:53:38-05:00`,
  the round on issue 6445,
  `fix/git-policy-cli-a-drawn-shadow-tree-a-live-command-holds-survives-the-clock-stepping-forward`)
  is the first merge of the mainline's first-parent chain that holds `edf95ad1b2`,
  the commit the failing assertion is blamed on.
- What it compares,
  which the control's own doc states:
  a reading carries the boot ID and the machine ID,
  the files `/proc/sys/kernel/random/boot_id` and `/etc/machine-id`,
  and a different boot ID proves a restart only beside an equal machine ID,
  as `src/native/landing/claim_time.rs` states.
  The control passes on the machine and fails in the gate's container,
  so the reading the container gives is what differs;
  which of the two the container withholds was not measured here.

### A task the stage could not pin stops the removal

- Name:
  `worktree_clone_forced_removal::the_stops_the_act_makes::tests::a_task_the_stage_could_not_pin_stops_the_removal`
  (`src/native/worktree_clone_forced_removal/the_stops_the_act_makes_tests.rs`).
- The assertion's own words:

  ```text
  the refusal says 1:unproven: two forces were given, and this removal of the slot watchers-clone stopped the service unit watcher.service of this account's own user manager, whose tasks it then ended through its own signal stage, and these did not end: 1:survived.
  Nothing further was stopped after that point, and the removal of the slot watchers-clone ended no further holder.
  ```

  The control asks the stage to pin the first process of the machine
  and states a stop that refuses,
  so the task is expected to be `unproven`:
  a stage that cannot pin a task sends it nothing.
  Here the stage sent the signal and the task `survived`.
- Alone:
  it passes.
  `Summary [ 0.025s] 1 test run: 1 passed, 12335 skipped`,
  exit 0,
  because the account `ubuntu` that runs the action cannot signal the machine's first process.
- The known red list:
  it does not name this control.
- The merge:
  `906984403c`
  (`2026-12-02T20:38:47-05:00`,
  round E1 of the unmount plan,
  `feat/git-policy-cli-a-locked-holder-that-is-one-of-the-accounts-own-services-is-stopped-through-its-manager-and-the-removal-goes-on`)
  is the first merge of the mainline's first-parent chain that holds `c345754d4b`,
  the commit the failing assertion and this control are blamed on.
- What followed it in the same second:

  ```text
  SIGTERM [   0.015s] (10048/13770) monochromatic-git-policy-cli worktree_clone_forced_removal::the_stops_the_act_makes::tests::a_stop_that_is_refused_ends_the_units_tasks_and_says_which_happened
  SIGTERM [   0.015s] (10049/13770) monochromatic-git-policy-cli worktree_clone_forced_removal::the_stops_the_act_makes::tests::a_stopped_unit_files_one_entry_whose_fields_are_the_lines
  SIGTERM [   3.252s] (10050/13770) monochromatic-git-policy-cli worktree_clone_forced_removal::the_detached_child::tests::the_command_answers_at_the_bound_when_the_child_says_nothing
  ```

  The suite's container runs as root in a PID namespace of its own,
  and this build gives that container no init program,
  so its first process is the test runner the image starts
  (`bin/native-test-containerfile.ts`,
  `CMD`).
  A reading of the log alone cannot settle which process the control signalled;
  what the log shows is a stage that delivered a signal to a task it could not pin,
  a task that survived,
  and a test runner that received a signal in the same second.

### The three tests a signal ended

Each of these three aborted with `(test aborted with signal 15: SIGTERM)`
and printed no assertion of its own.
Each passes alone on the machine,
in the run named for it:

- `worktree_clone_forced_removal::the_stops_the_act_makes::tests::a_stop_that_is_refused_ends_the_units_tasks_and_says_which_happened`
  (`Summary [ 30.036s] 1 test run: 1 passed, 12335 skipped`,
  exit 0),
  blamed on `c345754d4b` and so brought by `906984403c`.
- `worktree_clone_forced_removal::the_stops_the_act_makes::tests::a_stopped_unit_files_one_entry_whose_fields_are_the_lines`
  (`Summary [ 1.091s] 1 test run: 1 passed, 12335 skipped`,
  exit 0),
  blamed on `c345754d4b` and so brought by `906984403c`.
- `worktree_clone_forced_removal::the_detached_child::tests::the_command_answers_at_the_bound_when_the_child_says_nothing`
  (`Summary [ 4.052s] 1 test run: 1 passed, 12335 skipped`,
  exit 0),
  blamed on `d983b62205` and brought by `d74f1af149`
  (`2026-12-01T10:58:13-05:00`,
  round B6 of the plan,
  `fix/git-policy-cli-the-commands-wait-for-the-detached-childs-first-line-has-a-bound`).

The known red list names none of them.

### How these merges were found

The command this page's brief names,
`git log --merges --format='%h %cI %s' <from>..7ef41e4e31 -- <file>`,
prints nothing for any of these four files,
because Git does not show a merge whose result matches one of its parents
 (`--full-history` lists dozens).
So each failure is named by the commit `git blame` answers for the failing line or the control's own name,
and then by the first merge of the mainline's first-parent chain that holds that commit
 (measured:
`git rev-list --merges --first-parent --reverse 7ef41e4e31`,
 asked of each whether it is an ancestor).

## What the three TypeScript checks answered

The call starts the package's three TypeScript checks beside the gate:

```text
check lint:types: exit 0
check test:unit: exit 0
```

`lint:oxlint` was the third,
and it failed on this tree:

```text
Found 5 warnings and 1 error.
Finished in 42.8s on 437 files with 492 rules using 8 threads.
[//package/git-policy/cli:lint:oxlint] ERROR task failed
```

The error is `no-restricted-syntax(no-regex)` at `bin/native-gate-main-tip.unit.test.ts:858:27`,
and the five warnings are these,
`eslint(prefer-destructuring)` at `e2e/adoption-guest-arms/holder-scan-arm-script-fixture.unit.test.ts:276:33`,
`unicorn(prefer-set-has)` twice in `bin/native-rented-machine-command.unit.test.ts`,
at lines 547 and 563,
and `eslint(no-await-in-loop)` at `bin/native-gate-main-tip.unit.test.ts:851:24`,
beside `eslint(prefer-named-capture-group)` at line 858:41 of the same file.

This was not a machine's answer alone:
the same task ran on this workstation,
on the same commit,
in a capped scope of its own,
and printed the same `Found 5 warnings and 1 error.`
and the same six findings.
The line the error stands on is blamed on `9ab1d02597`,
brought by `f9b2614c77` (`2026-12-02T19:16:35-05:00`,
the round on issue 6385).

The known red list does not name this either,
the entry that named a `lint:oxlint` failure on `main`,
whose text is `Found 43 warnings and 14 errors`,
was mended on 2026-11-30 and is not this finding,
as `doc/the-two-typescript-checks-that-went-red-on-main-2026-11-30.md` records.

## What the gate does not run

- The four controls that mount a procfs of a PID namespace of their own never run in the suite's container,
  because the engine lays files over parts of its `/proc`,
  and the kernel refuses that procfs there.
  They run on the machine instead,
  as the gate's first step,
  and the image sets `CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE=1`,
  so each prints one line naming the place it ran and passes.
  In this run the step reported `PID NAMESPACE CONTROLS RAN: 4 of 4`,
  and the suite printed three such lines,
  not four,
  because the run ended before the fourth control's own line was written.
- Every control that needs a btrfs filesystem prints `BTRFS CONTROL NOT RUN` and passes,
  because the gate's fixture root is a tmpfs and never a btrfs filesystem.
  This run printed 186 such lines.
  `native:test:host:btrfs` is the task that runs them,
  and no rented call starts it.
- The one control that needs a real ZFS mount prints its own line here:

  ```text
  ZFS CONTROL NOT RUN: zfs_a_real_mount_answers_with_its_kind (fixture root /work/package/git-policy/cli/target/gate-fixtures/process-164337/native-unit-164337-0-fs-kind-zfs is on Other; the guest fixture of the ZFS plan's step 2 runs it)
  ```

- Twelve `CLONE CONTROL NOT RUN` lines stand for nine subjects,
  eight `clone-partial-*` controls and `a dirty source's routing`,
  which four controls print,
  and each names the fixture root that cannot reflink a file.
- One line states an absence that no run of this repository sets as an acknowledgement:

  ```text
  STRACE CONTROL NOT RUN: the rule's own control (no strace on PATH, and CLI_GIT_STRACE_ABSENT_ACKNOWLEDGED states that this run has none; the container gate image installs strace)
  ```

- The gate runs the base image,
  the test image with its compile,
  the suite and Clippy,
  and nothing else of this package:
  no mutation campaign,
  no `e2e` task,
  no `native:test:service-manager`,
  no `native:release:host-controls` arm
  (that arm reads this workstation's btrfs filesystem,
  which a rented machine does not have),
  and no fuzz campaign.
- A suite that a signal ends is what this run met,
  so every control after the 10,050th test in nextest's order never ran at all.
  A line that a control prints on passing,
  and a `NOT RUN` line among them,
  is therefore missing for all 3,720.

## What this page rests on

Every figure here is copied from the run's own log,
from a command whose exit status the run recorded,
or from `git` in the run's worktree,
and each is named beside the figure.
The cause of the first failure is stated as the reading the control compares,
not as a measurement of what the container withholds.
The cause of the second and of the truncation is stated as what the log shows:
a signal the stage delivered,
a task that survived it,
and a test runner that received a signal in the same second.
No run repeated the whole gate,
and no failing test was mended.
