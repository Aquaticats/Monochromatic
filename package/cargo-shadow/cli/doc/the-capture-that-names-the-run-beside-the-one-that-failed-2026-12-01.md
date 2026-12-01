# The capture that names the run beside the one that failed

Issue 6804's second round.
The failing run of 2026-12-01 that the round merged as `848139b739` left unexplained,
read from its own source line and from four runs of that control's standard error on `main`,
what was mended,
and what stays open.

This round's own run was ended twice by a provider's server error and resumed,
and nothing of the work was lost.

Status:
**unapproved and non-final**.
Written by one Pi run,
branch
`fix/cargo-shadow-cli-issue-6804-the-quiescence-controls-capture-that-names-another-iterations-injection-is-explained`,
from `main` at `cc19601bc4`.
The owner declares completion.
Recorded 2026-12-01T11:07:58-05:00.

## What the capture was

The kept run printed,
in the suite's line 969,
this control failed:

```text
thread 'quiescence_failure_tests::a_failure_after_the_start_to_stop_inspect_or_empty_the_scope_is_not_quiescent' (3956937) panicked at src/quiescence_failure_tests.rs:167:9:
ContainmentInspection: the control's writer still runs after the run returned
```

and just above the panic,
on the process's own standard error,
these two lines:

```text
cargo-shadow: warning: the scope /sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/cargo-shadow-71b85691a78fb25be63136e0842c8790.scope could not be shown empty (injected failure to stop the scope)
cargo-shadow: warning: the scope unit cargo-shadow-71b85691a78fb25be63136e0842c8790.scope of the run that just ended was left loaded: the kernel's `populated 1` line was read for its control group, so this step asked for no stop
```

The issue read the refusal as another iteration's injection,
`ContainmentStopError` beside an iteration that armed `ContainmentInspection`.
It is not:
the two lines and the panic are three statements about two different runs,
and the refusal is the one its own run was refused by.

### Which line of the loop the panic is

The tree the kept run was made on is the file `git show` answers,
`483083e2d6:package/cargo-shadow/cli/src/quiescence_failure_tests.rs`.
There the loop is
`for fault in [Point::ContainmentStopError, Point::ContainmentInspection, Point::ContainmentStopStuck]`
(`:146`),
and each iteration runs one program with nothing armed
(`:154`-`:178`),
then arms the fault and runs the same program again
(`:180`-`:238`).

`assert!` reports the line it starts on,
not the line of its message:
measured on this host on 2026-12-01 with `rustc`,
an `assert!` whose message sits three lines below its own line panics at that own line,
`where-an-assert-reports-itself.rs:3:5`.

In that file:

- the arm without a fault's assertion starts at `:167`
  (its message is at `:172`),
  and it asserts that the scope the run returned from is gone or lists no process;
- the fault arm's first `arm(fault)` is at `:183`,
  so nothing before `:183` in an iteration can be a fault arm's failure.

So the panic at `:167:9` is the arm without a fault's,
of the iteration that armed `ContainmentInspection`:
the second iteration.
The two stderr lines above it cannot be that iteration's,
because its arm without a fault passed
(`control.is_ok()` at `:161` printed nothing),
and they are the first iteration's fault arm,
which armed `ContainmentStopError` and is exactly what that arm prints.

### Why the arm without a fault failed

Its assertion was one read,
taken when the run returned:

```text

```

That is Rust source and not a program's output,
quoted from the kept tree;
the fence is `text` because a Rust fence in this page owes rustdoc that the quote does not.

That run returned `Ok`,
and its own stop wrote `cgroup.kill`
(`src/control_group_stop.rs:526`),
which reaches every task in the scope and in a group below it,
and then waited for the kernel's `populated 0`
(`src/control_group_stop.rs:552`
and `:563`).
So the writer was gone,
and a `cgroup.procs` that lists nothing is what the file says by then.
The failure was the read itself:
the manager removes a scope's control group once its last member left,
and the kernel takes a dying group's files away one at a time and its directory last
(`doc/troubleshooting/a-cgroup-gives-its-files-up-one-at-a-time-before-its-directory-goes.md`),
so a read in that window answers `ENODEV`,
or `ENOENT` with the directory still there,
and `is_ok_and` is false for both.
The assertion counted the kernel's own removal of the group as a writer that still runs.

That is the state the round merged as `848139b739` measured:
0 of 20 control groups had gone at 0 to 2 ms after a program's launcher was reaped,
1 at 4 to 6 ms,
6 at 8 ms,
and 19 at 10 ms,
and a run's own end steps inside that window.

## Whether it can still happen on `main`

No,
for the two states the kept tree's assertion failed on,
read from the source on `main`:

- the arm without a fault is a bounded wait,
  `wait_up_to(STATE_WAIT, …)` with `STATE_WAIT` of twenty seconds,
  at `src/quiescence_failure_tests.rs:482-485`,
  so a group that empties or is removed within twenty seconds is no failure;
- the read it waits on,
  `scope_is_absent_or_empty`,
  at `src/quiescence_failure_tests.rs:199-216`,
  answers `ENOENT` and `ENODEV` as a group with no member,
  which is the two answers the removal gives.

The control reaches the first
(`quiescence_failure_tests::a_scope_directory_the_kernel_has_taken_the_group_s_own_file_out_of_lists_no_member_to_the_read_that_judges_it`),
with the kept tree's own assertion written beside it and shown false on one directory.
What remains able to fail on `main` is a scope that still holds a member twenty seconds after the run returned,
which is a state of the system and not of the manager's bookkeeping,
and the words of that failure are what the second mend below is about.

The two lines the issue read as one run's are not:
the words of each arm now say which run printed them,
so a kept log of this control can no longer be read as one run's refusal beside another run's look.

## How the three faults are armed, and what spends them

Each fault is one `Cell<bool>` in a thread-local
(`src/failpoints.rs:86`,
`:88`,
`:90`),
armed for one thread once
(`arm`,
`src/failpoints.rs:380`),
and spent by that thread's first `Cell::take`
(`fires`,
`src/failpoints.rs:517`).
Nothing is per process and nothing is in a file:
the run's `output_within` runs the wrapper on the test's own thread,
and the program under it is a child.
An armed switch the run never reaches stays armed for the next run on that thread,
and the loop has no check that nothing was armed before its control run.

The order one iteration asks them,
at `src/quiescence_failure_tests.rs:447`
(the loop) and `:506`
(where the fault is armed before its run):

1. `Point::ContainmentStopError` at the head of `stop_reading`
   (`src/control_group_stop.rs:489`),
   which answers an error before `cgroup.kill` is written;
2. `Point::ContainmentStopStuck` on the next line
   (`src/control_group_stop.rs:492`),
   which answers the report of a stop that killed nothing;
3. `Point::ContainmentInspection` in `ControlGroup::members`
   (`src/control_group.rs:505`),
   which the stop calls twice in its signal pass,
   at `src/control_group_stop.rs:373` and `:382`,
   and once in the listing after its bound,
   at `src/control_group_stop_listing.rs:180`.

The run's end asks the stop and then the last look
(`src/bounded_run_end.rs:198`
and `:224`,
in `stop_everything`):
a stop error is printed as the "could not be shown empty" line and returned as the refusal
(`src/bounded_run_containment.rs:507-517`),
and the look runs whatever that answer was,
so a member the look then reads is the member a stop that never wrote `cgroup.kill` left alive.

What an iteration leaves armed:

- a spent arm leaves the cell `false`;
- both fault arms end in a refusal and read their own switch back,
  at `src/quiescence_failure_tests.rs:514`,
  and `assert!(consumed, …)` is what would name an arm no step reached;
  an arm no step of an iteration reaches was therefore not this loop's,
  and the capture is not that either.

## The order of answers, run on `main`

Four runs of the control's standard error were made in this round,
one whole output of them kept,
and every one shows one shape:

```text
cargo-shadow: warning: the scope /sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/cargo-shadow-d4f80f263084627dde86e531d779ae39.scope could not be shown empty (injected failure to stop the scope)
cargo-shadow: warning: the scope unit cargo-shadow-d4f80f263084627dde86e531d779ae39.scope of the run that just ended was left loaded: the kernel's `populated 1` line was read for its control group, so this step asked for no stop
cargo-shadow: warning: the scope /sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/cargo-shadow-303a9c2c76567a517defaaebac98005f.scope could not be shown empty (injected failure to list the members)
cargo-shadow: warning: the scope unit cargo-shadow-303a9c2c76567a517defaaebac98005f.scope of the run that just ended was left loaded: the kernel's `populated 1` line was read for its control group, so this step asked for no stop
cargo-shadow: warning: the scope unit cargo-shadow-4f81133fa7fb14fc254a7bd53e2eea3f.scope of the run that just ended was left loaded: the kernel's `populated 1` line was read for its control group, so this step asked for no stop
```

(`keep/the-controls-own-standard-error-of-one-run-on-main-2026-12-01.log`,
one run of the test,
three starved stops,
the second one the iteration that armed `ContainmentInspection`.)

Each arm that arms a fault prints,
in this order:

1. the stop's line,
   naming the fault that iteration armed,
   `injected failure to stop the scope` for `ContainmentStopError`
   and `injected failure to list the members` for `ContainmentInspection`;
2. the look's line,
   always `populated 1`,
   which is the live writer the refused stop left,
   the fault answering before `cgroup.kill` is written
   (`src/control_group_stop.rs:489-493`);
3. the arm's own assertions,
   which is where a failure of that arm prints.

The arm without a fault prints nothing when it passes,
so the two lines of a fault arm and the next iteration's failure stand next to each other on one standard error:
that is the whole of the capture,
and no injection of one run answered another.

## Whether the shipped tool can leave a live member in a scope it reports as stopped

No,
read from the source:

- the run's own stop is the proof,
  and the one state it refuses on is a scope the kernel still reports populated after the kill
  (`src/control_group_stop.rs:552-577`);
- the run's last look reads the same line once more,
  at `src/control_group_retire.rs:310`,
  and answers `Emptiness::Member` for `populated 1`;
  that answer keeps the unit and prints this line:
  `was left loaded: the kernel's populated 1 line was read`,
  at `src/control_group_retire.rs:792-794`,
  and by design the look never turns it into "not quiescent",
  as `src/control_group_retire.rs:755` says,
  so a run can return with a live member behind it,
  and the same standard error names it.

So the tool can report a run whose stop proved the scope empty and whose look then found a member,
and it says so in the line naming the unit and the read.
No live member is reported as stopped without that line,
and a scope the kernel reports as removed holds no task by the kernel's own rule
(`kernel/cgroup/cgroup.c:6333` at v7.3.5).
The mend this round makes is in the control and in its words,
not in the shipped sweep,
stop or look.

## The mends, each red first

`src/quiescence_failure_tests.rs`:

- the words of every failure name the arm that printed them:
  `the run with nothing armed (this iteration arm Point::ContainmentInspection)`
  and `the run that armed Point::ContainmentInspection`,
  so a refusal of one run is never read as another run's own.
  The control,
  `quiescence_failure_tests::the_words_of_one_arm_name_which_run_of_the_iteration_printed_them`,
  was red before the mend:

  ```text
  thread '...' panicked at src/quiescence_failure_tests.rs:572:5:
  the words of the run with nothing armed name no such run, so a refusal printed by the fault arm beside it reads as this run's own injection: ContainmentInspection
  ```

  (`keep/the-red-run-of-the-arm-name-control-2026-11-30.log`);
- the words of a failure read the scope the way the shipped listing reads it:
  `the_processes_listed_in_a_scope`,
  at `src/quiescence_failure_tests.rs:238-288`,
  walks the scope's own group and every group below it
  and names each member with the group it stands in,
  because `populated` counts a group below the scope
  (`doc/troubleshooting/a-cgroup-does-not-count-a-member-that-has-exited.md`),
  and the old sentence named only the scope's own file.
  The control,
  `quiescence_failure_tests::the_read_of_a_scope_that_still_holds_a_member_names_it_and_the_group_below_the_scope`,
  arranges that state
  (a scope whose own `cgroup.procs` lists nothing,
  a group below it holding a writer,
  `populated 1`) and asks the read.
  It was red before the mend,
  and its red message is the old sentence in the capture's own state:

  ```text
  thread '...' panicked at src/quiescence_failure_tests.rs:554:5:
  the read does not name the member a group below the scope holds (1549712): the record this control's own start names /sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/cargo-shadow-a6b1e1efbf899950fa16133376a7c438.scope, whose cgroup.procs listed no process and whose cgroup.events read populated 1; frozen 0
  ```

  (`keep/the-red-run-of-the-new-control-of-the-read-2026-12-01.log`);
- the read that decides whether the run left anything reads the kernel's own count of the scope,
  `populated_at`,
  which counts every group below the scope,
  as the shipped stop's proof does,
  instead of the scope's own `cgroup.procs`,
  which lists nothing for a live writer in a group below.
  The control,
  `quiescence_failure_tests::the_read_that_judges_a_returned_run_answers_a_member_of_a_group_below_the_scope`,
  was red before the mend:

  ```text
  thread '...' panicked at src/quiescence_failure_tests.rs:771:5:
  the read that judges a returned run answered that no member is left in a scope whose group below it holds a live writer (2041553): the record this control's own start names /sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/cargo-shadow-b9eea2211b517036e76c378eef879011.scope, whose own group and the groups below it listed 2041553 in nested, and whose cgroup.events read populated 1; frozen 0
  ```

  (`keep/the-red-run-of-the-member-below-the-scope-control-2026-11-30.log`),
  and the message is the two halves of one moment against each other:
  the walk names the member in `nested` and the events line says `populated 1`,
  and the read answered that no member is left;
- `a_scope_directory_the_kernel_has_taken_the_group_s_own_file_out_of_lists_no_member_to_the_read_that_judges_it`
  is the control of the merge's mend,
  not of this round's:
  it writes the kept tree's assertion beside the read `main` makes,
  on one directory whose `cgroup.procs` the kernel has taken away,
  and shows the first false and the second true.

Each message the round merged as `848139b739` added is kept and extended:
the unit,
the plants answered,
the processes listed and the run's own answer are still named,
and the processes are now the ones of the whole scope,
not of its own group only.

## What was run

- `mise run //package/cargo-shadow/cli:lint`,
  exit 0,
  three times:
  on the merged tree,
  on the merged tree after the read was mended,
  and on the tree of the last merge of `main`.
- `mise run //package/cargo-shadow/cli:lint:clippy`,
  exit 0 at the end,
  after three red runs that are kept:
  `clippy::shadow_unrelated` for one reused name
  (`keep/the-clippy-run-that-was-red-on-a-shadowed-name-2026-11-30.log`),
  a guard field nothing read and an implicit return in the fixture this round added
  (`keep/the-clippy-run-that-was-red-on-a-guard-field-2026-11-30.log`),
  and the second `dead-code` finding that one of those two names left
  (`keep/the-clippy-run-that-was-red-on-the-guard-field-again-2026-11-30.log`).
- `cargo nextest run -E 'test(quiescence_failure_tests)'`,
  9 of 9 passed after the last mend,
  with the module's own names read from its output:
  `a_failed_startup_completion_with_a_writer_running_is_not_quiescent_when_the_scope_cannot_be_emptied`,
  `a_manager_that_does_not_answer_ends_the_discovery_at_its_deadline`,
  `a_scope_directory_the_kernel_has_taken_the_group_s_own_file_out_of_lists_no_member_to_the_read_that_judges_it`,
  `arguments_that_systemd_run_reads_as_a_grammar_reach_the_program_unchanged`,
  `a_failure_after_the_start_to_stop_inspect_or_empty_the_scope_is_not_quiescent`,
  `the_words_of_one_arm_name_which_run_of_the_iteration_printed_them`,
  `the_read_of_a_scope_that_still_holds_a_member_names_it_and_the_group_below_the_scope`,
  `the_read_that_judges_a_returned_run_answers_a_member_of_a_group_below_the_scope`,
  `two_starts_and_an_unrelated_spawn_overlap_inside_startup_without_sharing_a_boundary`.
- The package's whole `test` task,
  `mise run //package/cargo-shadow/cli:test`,
  twice on a merged tree and once after the last merge of `main`:
  1365 of 1365 with 27 skipped,
  1369 of 1369 with 28 skipped on the tree of the first merge,
  1369 of 1369 with 28 skipped on the tree of the second,
  1369 of 1369 with 28 skipped on the tree of the third,
  and 1369 of 1369 with 28 skipped on the tree of the fourth,
  every one of the nine names of this module among the passes
  (`keep/the-whole-suite-of-the-final-merged-tree-1369-of-1369-2026-11-30.log`,
  `keep/the-whole-suite-after-the-last-merge-1369-of-1369-2026-11-30.log`
  `keep/the-whole-suite-after-the-third-merge-1369-of-1369-2026-11-30.log`
  and `keep/the-whole-suite-after-the-fourth-merge-1369-of-1369-2026-11-30.log`).

## What this does not cover

- The state is read and arranged,
  not observed:
  no run of this round met the kept run's failure,
  and no rule of this repository asks for a loop of runs to catch it.
  The two states the kept tree's assertion failed on are read from its source and reproduced on one directory.
- A read of a scope's `cgroup.procs` that fails for a reason other than the group's removal
  (`EACCES`,
  `EIO`) is not emptiness on `main` either,
  and such a run fails the twenty-second wait;
  the words now name that error,
  and no control reaches it.
- The `ENODEV` half of `scope_is_absent_or_empty`,
  at `src/quiescence_failure_tests.rs:214-216`,
  is not reached by a control:
  the removal's window cannot be timed from outside,
  and the `ENOENT` half is the half the control reaches,
  with the same two lines of code behind both.
- The member of a group below the scope is arranged by a program that makes that group itself,
  which a real run of this tool can also do;
  a run's own stop reaches such a member with `cgroup.kill`,
  so the arrangement is the state a refused stop leaves and not one a stopped run leaves.
