# A table's two reads hold two facts a suite beside them can move

Recorded 2026-12-06T23:00:00-05:00 on the branch
`fix/git-policy-cli-the-stops-table-control-never-fails-because-other-tests-run-beside-it`.
Unapproved and non-final:
the owner declares completion.

## What met it

A control of the library's target was red once in a run of its module beside the module's own tests,
and passed alone,
in the checks of a round merged as `936d42cf95`:

`worktree_clone_forced_removal::the_stops_the_act_makes::tests::the_table_a_control_reads_names_a_child_it_ended_and_no_other`
(`src/native/worktree_clone_forced_removal/the_stops_the_act_makes_tests.rs`).

It reads the kernel's process table twice around one child it ends,
and asserts that the only process that changed between the two reads is that child.

## The cause

The table keeps three rows (`the_table_this_control_reads`,
that file):

- this process,
  and,
  as the first version wrote it,
  every process the kernel lists below it,
  by number and start time;
- this machine's first process;
- the runner that started this process.

`what_changed_between` reports every row of the first table that the second does
not hold as `process <number> of this control is gone`.

A module's tests are threads of one process when a round runs them the way this
package's guide prescribes (`cargo test --lib`),
so every child a test running beside this one starts stands below the same process,
and another test's child that ends between this control's two reads is reported
as a change this control did not make.
The rented tasks' nextest runs one process per test,
where the tree below a test process is the fixture's own,
which is why the red came from a module run and not from `native:rented:test`.

Measured on the rented machine,
in the shape the guide prescribes,
with the module's tests as threads of one process:

```text
test result: FAILED. 14 passed; 3 failed; 0 ignored; 0 measured; 12553 filtered out; finished in 31.07s
thread '...the_table_a_control_reads_names_a_child_it_ended_and_no_other' panicked at
  src/native/worktree_clone_forced_removal/the_stops_the_act_makes_tests.rs:1023:5:
the one process that changed is the child this control ended: ["process 495085 of this control is gone"]
```

The other control of the same file
(`a_task_the_stage_could_not_pin_stops_the_removal`) met the same line in the same run,
`["process 495078 of this control is gone"]`,
because it reads the same table.

### The second face, which no measurement here caught

The same rows keep the state letter `/proc/<pid>/stat` gives,
and `what_changed_between` compared those letters whole.
A letter answers two questions:
`Z` and `X` say the kernel holds the process as exited,
and every other letter says what the scheduler is doing with a live one.
So a letter that moved between the two reads would be reported as a change no signal made.

Sampled from inside the module's own run,
two thousand times a millisecond apart,
the runner was `S` in every sample and this machine's first process was `S` in every sample:
`parent={'S': 2000} parent_transitions=0 parent_unread=0 first={'S': 2000} first_transitions=0 first_unread=0`.
The same file's comparison,
run three hundred times in a folder run beside its 366 neighbours,
found nothing either:
`quiet=300 of 300`.
So this face is latent under a suite rather than the red's cause,
and the mend narrows it because a comparison of two letters is the wrong question for a row a signal is read through.

## The mend

Two narrowings,
in the reader both controls use.

- The first row is the pids the control states,
  not the tree below the process:
  `the_table_this_control_reads(&[the_ended.pid, the_spared.pid])`.
  The walk of `/proc` this row needed is gone from the file.
  A child another test started is that test's to end,
  and this control claims nothing for it.
- A letter is compared through `a_state_letter_has_exited`
  (`worktree_clone_forced_removal/process_session_record.rs`),
  which `ProcessRecord::has_exited` reads too,
  so a record and a control cannot drift apart on what an ended process is.
  The letter is still kept in the table,
  so the line a red control prints says what the kernel showed.
  Two samples are held:
  a letter the scheduler moved is no change,
  and a `Z` or an `X`,
  or a row the kernel no longer lists,
  is one.

The new control stages the first face on its own
(`a_child_a_test_beside_this_one_started_is_no_change_when_it_ends`):
a thread of this process starts a child,
the control reads the table,
the thread ends the child,
the control reads again,
and nothing changed.
It was red by name before the mend,
at `a child a test beside this one ended is no change: ["process 494342 of this control is gone"]`,
and it is green after.

The control `a_live_state_letter_is_no_change_and_an_ended_process_is` states
two tables that differ only in a letter and requires the first to be no change;
it was red by name before the second narrowing and is green after.

## What was measured

The machine is the rented `c3-16-flex` of prefix `eu-`.
Each run below is one kept log of the round,
and every run carried `--no-fail-fast`.

- The folder `worktree_clone_forced_removal::` under nextest before the letter narrowing,
  twice:
  `366 tests run: 365 passed, 1 failed`,
  the failure the letter control.
- The folder before the tree narrowing:
  `367 tests run: 366 passed, 1 failed`,
  the failure the neighbour control.
- The whole library before the letter narrowing,
  once:
  `12508 tests run: 12507 passed (1 slow), 1 failed, 61 skipped`,
  the same control.
- The module `worktree_clone_forced_removal::the_stops_the_act_makes::` as threads of one process,
  before the first narrowing:
  `test result: FAILED. 14 passed; 3 failed`,
  naming `the_table_a_control_reads_names_a_child_it_ended_and_no_other`,
  `a_task_the_stage_could_not_pin_stops_the_removal` and the new control,
  each on a `process <number> of this control is gone` line.
- The folder after both narrowings:
  `367 tests run: 367 passed`.
- The module as threads of one process after both narrowings:
  `test result: ok. 17 passed; 0 failed`.
- The whole library after the second narrowing:
  `12508 tests run: 12508 passed (1 slow), 61 skipped`.

## What a round reading this keeps

A table read either side of a signal holds what a signal changes:
the processes the control started and the two it did not,
by number and start time,
and an ended process read from the letter rather than the letter itself.
The tree below the test process is nobody's record:
in a threaded run it is every test's.
