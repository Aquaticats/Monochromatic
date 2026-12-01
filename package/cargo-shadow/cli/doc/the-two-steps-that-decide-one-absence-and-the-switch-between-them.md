# The two steps that decide one absence, and the switch between them

What a whole-suite run of this package met twice on 2026-12-01 (issue 6804),
what the source and one measurement of this host say the cause is,
what the package now does about it,
and what it still does not cover.

Status:
**unapproved and non-final**.
Written by one Pi run,
branch
`fix/cargo-shadow-cli-issue-6804-two-controls-that-read-a-real-scope-hold-while-another-run-of-the-suite-runs-beside-them`,
from `main` at `0ecb435a34`.
The owner declares completion.

## What failed, and what nobody had measured

Two controls of `package/cargo-shadow/cli` failed once each,
in a whole-suite run made while other rounds ran the same crate's suite on this machine:

- `bounded_run_end::retire_tests::a_run_whose_retire_is_refused_prints_the_warning_on_its_own_standard_error`,
  in its `gone-at-the-peak` scenario,
  which read a warning about a scope that could not be shown empty
  (`cargo-shadow: warning: the scope ... could not be shown empty (injected: the absence of the scope cannot be verified)`)
  where it expected the warning of the run's last look;
- `quiescence_failure_tests::a_failure_after_the_start_to_stop_inspect_or_empty_the_scope_is_not_quiescent`,
  with `ContainmentStopStuck: the control's writer still runs after the run returned`.

Each passed alone,
in its module,
and in the next whole-suite run,
and nothing said what the two runs had shared.

## What the source says the cause is

The first control,
read from `src/bounded_run_retire_tests.rs` and the steps it starts,
is this:

1. it arms four switches
   (`src/failpoints.rs`,
   `src/failpoints_retire_reads.rs`):
   the look's `populated` read answers the kernel's empty line,
   its `pids.peak` read loses the group,
   its check of the group's directory says the group is gone,
   and `Point::AbsenceUnverifiable` makes the check of this process's view of the slice fail;
2. it starts a fresh process that makes a real run and prints the warning that run's end wrote
   (`bounded_run_end::retire_tests::retire_warning_fixture`),
   because the warning goes to that process's own standard error;
3. it reads that standard error for exactly one warning about the unit.

The run in that process ends in `stop_everything` (`src/bounded_run_end.rs`),
which calls `stop_containment` and **then** the last look's `retire`.
Both steps decide the same absence,
and both asked `ControlGroup::absence_is_verified` (`src/control_group_stop.rs`),
which was the one place `Point::AbsenceUnverifiable` was read.
The run's stop reads that check when its `cgroup.kill` write answers `ENOENT`,
which is what a scope whose control group the manager has already removed answers.

So the switch the control armed for the look was available to the stop that ran before it.
When the stop met a group that was already gone,
it spent the switch and refused the run,
and the look then asked the real check,
read the gone group as the manager's collection,
and wrote no warning at all.
The control read one state,
the run had met the other,
and which one it met was the machine's own schedule.

## The state that schedule decides, measured

`keep/measure-run-end-window.sh` of this round starts a scope the way `ControlGroup::launcher` starts one
(`systemd-run --user --scope --quiet --collect --property=Delegate=yes --property=RuntimeMaxSec=1810s --unit=... --slice=app.slice --`),
runs `/usr/bin/true` in it,
and then asks whether the scope's directory is still there when a run's own stop would write its `cgroup.kill`.
Twenty starts per delay,
on this host on 2026-12-01 between 09:04 and 09:06,
in `app.slice` under the account's own user manager,
with scope names outside the sweep's pattern so that no run of this tool touched them:

- 0 µs after the program's launcher was reaped,
  0 of 20 groups had gone;
- at 2 000 µs,
  0 of 20;
- at 4 000 µs,
  1 of 20;
- at 6 000 µs,
  1 of 20;
- at 8 000 µs,
  6 of 20;
- at 10 000 µs,
  19 of 20.

The manager removes the group of a scope whose program has ended within a few milliseconds of that end,
and a run's own stop begins inside that window.
The table is `the-empty-window-of-a-scope-a-run-has-released-measured-2026-12-01.tsv`.

This is a measurement of the state and not of the failing run:
no run of the suite beside another failed in this round's own two side-by-side runs of the whole suite
(1 331 tests each,
1 331 passed,
27 skipped,
both),
so what a red run met is read from the source above and from this window,
never observed directly.
The two runs shared no unit and no slice:
a scope's name is `cargo-shadow-<128 random bits>.scope` (`src/control_group.rs`),
and the journal of each run is a fresh journal under its own repository folder.

## What the package now does

`src/control_group_retire.rs`:

- `Emptiness::Drain` is a new answer,
  and the look reads the kernel's `ENODEV` as it.
  The kernel takes a group's own files away only on its way to removing a group that holds no task,
  and the sweep of the same tool already reads that error as a group that needs nothing
  (`src/control_group_sweep.rs`,
  the comment beside the sweep's own read of a group's `populated` line).
  Before this,
  the look warned that such a unit "may be left loaded" and named its directory and the reason it could not confirm it,
  which sends a person looking for a leftover of a unit the manager is freeing.
- The look answers the check of this process's view through a switch of its own
  (`failpoints::retire_reads::arm_absence_in_the_look_unverifiable`),
  so no step of a run can spend another step's plant,
  and a control of the look's warning is decided by the control alone.
- `arm_populated_read_sees_an_empty_group` stages the line the look reads in the state its warning is about:
  a group that was there and empty a moment before the peak read.
  The manager's own removal cannot be timed from outside (the table above),
  so without it the control judged which of two states the machine's schedule had left.

`src/quiescence_failure_tests.rs`:

- the control arm reads the scope's emptiness as a bounded wait for the group to be absent or to list no process,
  which is what the fault arm of the same control already did through `clean_up`.
  A single read taken at the instant the run returned was a reading of the manager's bookkeeping and not of the stop.
- every message of that control names the scope the run's journal recorded and what its `cgroup.procs` answered.

`src/bounded_run_retire_tests.rs`:

- every message of `a_run_whose_retire_is_refused_prints_the_warning_on_its_own_standard_error` names the unit the helper made,
  the plants the run's reads answered,
  the ones it never reached,
  and the whole standard error of the helper process.

## Red first

`control_group::retire::tests::a_group_the_kernel_is_removing_is_read_without_the_view_where_the_view_cannot_be_confirmed`,
with the view check put back ahead of the kernel's own answer:

```text
    thread '...' panicked at src/control_group_retire_tests.rs:1517:5:
    the look asked this process's view of the slice about a group the kernel had already taken apart, and a read that says the kernel is removing the group was taken for a collection the view had to confirm
     Summary [   0.073s] 1 test run: 0 passed, 1 failed, 1359 skipped
```

`bounded_run_end::retire_tests::a_run_whose_retire_is_refused_prints_the_warning_on_its_own_standard_error`,
with the look's own switch put back to the one the two steps shared:

```text
    thread '...' panicked at src/bounded_run_retire_tests.rs:1077:9:
    assertion `left == right` failed: gone-at-the-peak: the warning "cargo-shadow: warning: the scope unit cargo-shadow-9c3738e3bb415b3234a1899676678287.scope of the run that just ended" about cargo-shadow-9c3738e3bb415b3234a1899676678287.scope was not printed exactly once on standard error; the reads that answered were "planted=populated+peak+directory answered=populated+peak+directory unreached= absence-plant-still-armed=true" and the whole standard error was:
     Summary [   0.934s] 1 test run: 0 passed, 1 failed, 1359 skipped
```

Each of the two arms only what the control arms,
so the red is the control's own and not a run of the suite beside it.

`control_group::retire::tests::the_stop_of_a_run_and_the_look_after_it_answer_the_view_through_switches_of_their_own`
is the control of the split itself:
the stop refuses a scope it cannot show gone,
and the look after it still warns about the unit,
from one control's two plants.

## A third reading: the second control again, in another round's run

**This reading was replaced,
and it stays as its round wrote it.**
Issue 6804's next round read the same capture from its own source line,
and from four runs of the control's standard error.
The page that holds its answer is
[the-capture-that-names-the-run-beside-the-one-that-failed-2026-12-01.md](the-capture-that-names-the-run-beside-the-one-that-failed-2026-12-01.md),
merged as `d3ac9cf219`:
the panic line is the arm without a fault of the second iteration,
the two lines above it are the first iteration's fault arm,
and that arm's read met the manager taking the scope's control group apart;
a read in that window answers `ENODEV`,
or `ENOENT` with the directory still there,
rather than a live member;
that page's sections "Which line of the loop the panic is" and "Why the arm without a fault failed" say how,
and its section "Whether it can still happen on `main`" says what answers the two states on `main`.
So the words below that read the capture as a live member,
and that point at the control's own loop,
are the shape read before that round,
and the state this page's table measures is the one the capture met.

On 2026-12-01 another round's whole run of this suite met the second control again,
on a tree that holds this round's merge and that round's own merge of `main`:

```text
    cargo-shadow: warning: the scope /sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/cargo-shadow-71b85691a78fb25be63136e0842c8790.scope could not be shown empty (injected failure to stop the scope)
    cargo-shadow: warning: the scope unit cargo-shadow-71b85691a78fb25be63136e0842c8790.scope of the run that just ended was left loaded: the kernel's `populated 1` line was read for its control group, so this step asked for no stop

    thread 'quiescence_failure_tests::a_failure_after_the_start_to_stop_inspect_or_empty_the_scope_is_not_quiescent' (3956937) panicked at src/quiescence_failure_tests.rs:167:9:
    ContainmentInspection: the control's writer still runs after the run returned
```

in `1336 tests run: 1335 passed, 1 failed, 27 skipped`,
and it passed alone and in that round's next whole run.
The whole output is that round's
`keep/the-failed-whole-run-of-cargo-shadow-with-the-quiescence-control-red-copied-from-the-recovery-words-round-2026-12-01.log`,
copied into this round's `keep/` as `another-rounds-failed-whole-run-with-the-quiescence-control-red-2026-12-01.log`.

What the capture says,
and how it fits:

- the assertion is the same one as before:
  a read of the run's own scope's `cgroup.procs` after the run returned;
- the run's own standard error holds two lines for one run,
  the stop's refusal naming the injection `ContainmentStopError`,
  and the look's warning that it read the kernel's `populated 1` line.
  Both are lines the process that made the run prints,
  so they belong to that run and not to a child's captured output;
- so the state this capture shows is a live member,
  which is not the state of the gone group the table above measures:
  it does not fit the cause this page measures,
  and it points at that control's own loop instead,
  where three faults are armed in turn on one thread and a refusal naming one injection beside a look that read a member says the
  armed switches answered in a different order than the loop expected.
- what the capture cannot settle is which of the two states the read met,
  and that is what this round's mend answers:
  the assertion now names the record's path,
  the processes `cgroup.procs` listed,
  the kernel's `populated` line,
  and the answer the run itself gave,
  so the next red run says all of that from its output alone.

## What still limits it

- The window the table measures is this host's and not the package's:
  a machine whose manager is slower to remove a group moves the numbers and not the shape.
- A run whose scope is genuinely gone when its own stop begins is still refused,
  because that stop cannot show the scope empty and the absence it reads is a name that is not there.
  Its last look then says nothing,
  which is right,
  and the run's own line names the scope it could not show empty.
  Reading the manager's collection as a proof of emptiness before the stop is a change of the stop and is not made here.
- The second control's failure was not reproduced:
  two side-by-side whole-suite runs of 1 331 tests showed none,
  so its cause is read from its source (one read of `cgroup.procs` where its sibling waits),
  and it is not measured,
  and the table above is offered as the shape that read meets.
- The package's own `check`,
  `clippy`,
  `test` and the whole suite were run in this round's worktree on this machine.
  The package's guide asks for a rented machine only for the Git wrapper's crate.
