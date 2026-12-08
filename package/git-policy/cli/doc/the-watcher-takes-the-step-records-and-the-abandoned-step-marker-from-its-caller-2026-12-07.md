# The watcher takes the step records and the abandoned-step marker from its caller

Unapproved and non-final:
the owner declares completion.
A round of 2026-12-07 on the crate split's plan,
its change 1's rest:
`doc/planning/cli-git-source-layout-target-tree.md`,
section "Changes so that a library stands alone".
It closes what round 6 left open there:
`doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`,
the section that says what is left and what closing each use needs.

## What the tree held before

Ten code lines of `starting-and-watching-programs` named a program file.
Seven named the records of the step the commit's ceiling watches,
and one named the marker word a step is abandoned with.
The look at the step was read by two files:
`process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs`,
and `process/wait_after_the_stop_saying_the_kernel_holds_it.rs`.
The one decision two enforcers of the ceiling make together was read by four:
those two files,
`process/signal_relay_child_published_to_the_handler.rs`,
and `process/waiting_for_a_step_the_kernel_holds.rs`.
The words of a step the kernel holds were read by the second of those,
and by `process/waiting_for_a_step_the_kernel_holds.rs`.
The marker word `ABANDONED_CHILD` was read by `push/child_watch_one_shot_run.rs`.
Seven of those lines stood in the four files round 6's page counted;
three stood in `process/waiting_for_a_step_the_kernel_holds.rs`,
which that page counted as one use of its own.

## The shape taken

The library owns the vocabulary and the program owns the values,
which is the shape of the plan's after-stop action.
The vocabulary stands in `push/child_watch_step_bounds_and_errors.rs`:
`WhatTheLookSays`,
`TheProgramTheKernelHolds`,
`WhyTheStepWasWaitedFor`,
`TheStallItWaitsThrough`,
`TheStall`,
and three traits,
`ALookAtTheStep`,
`TheOneDecisionTwoEnforcersMake`,
and `TheLinesAboutAStep`.
The value types came out of `commit/scratch_step_look_below.rs`,
and out of `commit/scratch_step_stall_decided_once.rs`.

The commit hands its wait one `WhatTheCeilingIsTold`:
the look,
which is `THE_LOOK_AT_THE_STEPS_KERNEL`;
the decision,
which is `notice.the_stall_decided_once()`,
and its `TheStallDecidedOnce` implements the library's trait;
the queue of its lines;
and the words,
which are `THE_LINES_ABOUT_THE_COMMIT_STEP`.
`CeilingDuty` carries `ceiling: Option<TheCeilingOfAWatchedStep<'_>>`,
the two bounds with everything the wait is told,
so a step under no ceiling carries nothing a ceiling would need.
`output_watched_within_for_a_stop` takes `Option<TheChildACallerWatches<'_>>`,
the cell a caller publishes its child's number into,
and the word that cell holds once the run was abandoned.
`transaction/transaction_git.rs` builds it with `ABANDONED_CHILD`.

`WhatTheCeilingIsTold::alone()` is gone.
A ceiling is always told a decision now,
and this wait never makes one.
A control that wants a ceiling with no notice thread hands a fresh `TheStallDecidedOnce`.

What a look costs is unchanged:
one indirect call through the look the caller handed over,
on top of the one `/proc` read of one small file per process it already made.
That read costs 19.6 microseconds for the kernel's thread lists,
and 17.6 ms for a pass over `/proc` where the kernel has none,
as `process/process_tree.rs` measured on 2026-11-09.
The one allocation of a look is the name of a held process,
and a look makes it only where it finds one,
as it did before.

## What the tree holds after

No release file of the library names a program file for these records,
and none names one for the marker word.
`source_guard/no_library_file_names_a_program_step_record_tests.rs` holds that over the library's whole file list.
Its list is a copy of the plan's file table,
with the two files the table has no row for beside it,
and it names one file and line per finding.
It printed ten lines on the tree before this round,
and it prints none.

The library still names six program files,
and none of them is one of the four above:

- `invocation/forwarding.rs` for `ChildOutcome` and `outcome_of`,
  by four files,
  which the lift closes
  (`doc/where-each-step-of-the-crate-split-and-source-layout-stands-measured-2026-12-07.md:174`);
- `lock/stopped_git_locks.rs` for `LockLedger`,
  and `push/bounded_push.rs` for `stop_push`,
  both by `process/child_awaited_until_it_exits_or_the_service_is_stopped.rs`,
  and by `process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs`,
  and no decided shape exists for either,
  so the session sizes them;
- `push/push_deadline_and_patience_settings.rs` for `positive_seconds`,
  and `push/push_limit_held_for_an_ordering.rs`,
  both by `push/push_progress.rs` and `push/wait_progress.rs`,
  where the first waits for the mover's sweep of `push/`;
- `service/wait_ceilings.rs` for `stall_ceiling_of`,
  by `process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs`,
  and by `push/push_progress.rs`,
  whose question `doc/the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07.md` holds.

## What the round's logs say

The check,
the clippy and the tests ran on a rented machine,
by the commands of `doc/how-to-write-this-packages-code-and-tests.md`,
section "One round's check,
clippy and tests run on a rented machine".
The check exits 0,
and so does the clippy.
The library's modules this round changed ran 908 tests,
and 908 passed.
The whole `source_guard` module ran 273 tests,
and 273 passed.
The package's `format:rust` task with `-- --check` exits 0.
