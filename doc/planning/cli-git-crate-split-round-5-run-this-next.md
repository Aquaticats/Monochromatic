# The crate split's fifth round: run this next

Unapproved and non-final:
the owner declares completion.
This record is what the round built and what it decided,
and it is read with
`doc/planning/cli-git-crate-split-round-4-the-five-changed-signatures.md`,
whose section 8 is the last reading of this change,
and with
`doc/planning/cli-git-source-layout-target-tree.md`,
whose "Run this next" bullet is the shape.

## What the round built

Recorded 2026-11-29.
The branch is
`refactor/git-policy-cli-crate-split-run-this-next-the-two-recursions-hand-the-next-command-to-the-top-level`,
made from `main`.
Both in-process recursions are gone,
and no file outside `src/native/invocation/` plans or runs an invocation.

The values.
`foundation::a_command_to_run_next::NextCommand` holds `arguments` and
`environment`:
what a step hands the top level.
`Finished` keeps round 4's `standard_output` and `standard_error`,
so section 8's `code`,
`stdout` and `stderr` are refused and there is one name
per value.

The push half.
`Reconciling` (`push/auto_push_reconcile_run.rs`) answers `ReconcileStep`:
one attempt runs as far as the merge push it needs,
and `answer` carries the run on from that push's status.
`integrate_and_push` and `reconcile_divergent_push_awaiting` are its two
drivers,
and the thread,
the channel and `BridgedReconcile` are deleted:
the push runs between two steps,
on the caller's own thread and outside the runtime.
`gated_merge_push` builds the marked command and plans and runs nothing.
`stacking_step` carries `StackingState` by value:
the person's push runs first (`push_stacking_the_command_itself.rs`),
and the merge push is handed up.

The merge half.
`resolve_after` answers `Resolution`:
nothing,
or the finish the operation is ended by
(`merge_second_pass_worktree_resolution.rs`).
`finishing_step` hands up the commit and then the continuation,
each with its own way back.
`coordinated_step` (`lock/index_writer_forward_step.rs`) carries the second
pass's watch,
the branch as a merge found it,
the tip watch and the rules mark,
and runs,
in this order,
the words of a finish that failed,
the sweep after a merge landed,
and the two after-run steps.
`run_coordinated_forward` is cut at the point its own status is known and
answers `BeforeTheSecondPass`.

The budget.
`FinishingDepth` is a depth the loop carries:
entered when a finish is entered,
left when it answers,
and `plan_finish` refuses a spent budget exactly as it did.
That is only equivalent to the two process-wide atomics because
`plan_finish` is called from `resolve_after`,
which is called from `run_coordinated_forward`,
which is called from the top level,
and a command a step hands up is run by that same loop.

The top level.
`entry.rs` holds the planner,
the step vocabulary (`Pending`,
`Answer`,
`HowItRuns`,
`Ending`),
the action each invocation performs,
the two ways a command is run
(as the person typed it,
or keeping the wrapper alive for a push whose status a step reads),
and the loop with the stack a handed-up command that stops and hands one up
needs.
`run_nested_process` is deleted.

## The controls, and what each became

The merge path's controls that assumed a status returned:

- eleven controls read `run_coordinated_forward`'s answer
  (`lock/index_writer_forward_tests.rs`).
  Each now reads `BeforeTheSecondPass`:
  a status asserted as `Ran(0)` is `Ran { status:
  0,
  .. }` when the command ran
  and `Ended(Ran(0))` when nothing followed it,
  a signal death is `Ended(Killed(..))`,
  and a non-writer is `Ended(NotCoordinated)`.
- the finish has no control of its own:
  its twenty-three controls run it through the built executable
  (`src/native/binary/binary_word_merge_finish_tests.rs`),
  and all twenty-three pass.
- the stacking has ten controls
  (`push/push_stacking_tests.rs`),
  and each now drives the step:
  `stack` builds the integration,
  runs every command the step hands up with plain Git,
  and asserts the status the step ends with.
  The old `Some`/`None` pair became one status.

The controls this round added:

- `merge::merge_second_pass_finish_nesting::tests::the_outermost_finish_sets_its_budget_from_its_own_remaining_steps`
  and `::a_depth_that_reached_its_budget_refuses_the_next_finish`,
  which hold what nothing held before:
  that the depth is a value one caller carries,
  that the outermost finish sets the budget and a nested one keeps it,
  and that the depth a finish leaves is the one it found.
  Two controls of the budget and of the todo list moved here from
  `merge_second_pass_finish_tests.rs`,
  beside the file that now holds them.
- `push::auto_push_reconcile::tests::a_merge_push_starts_git_outside_the_runtime_that_runs_the_reconcile`
  replaces
  `::a_merge_push_that_starts_git_synchronously_runs_beside_the_loop_and_not_inside_it`:
  the same claim without a thread,
  that a synchronous start of Git runs where the runtime is not entered.
  `::a_merge_push_whose_thread_the_system_refuses_leaves_the_rejected_attempt_as_it_was`
  is deleted with the thread it held.

## Red, one at a time

Each was shown red with the behaviour taken out,
and the code restored.

- the budget's refusal:
  `FinishingDepth::allows` answering `true` failed
  `a_depth_that_reached_its_budget_refuses_the_next_finish`.
- the stacking step handing the merge push up:
  `continue_the_integration` answering `Done(ended)` failed four controls,
  among them `a_push_that_lost_a_race_publishes_the_merge_and_the_branch_follows`.
- the finish's second command:
  the continuation branch answering `Done(committed)` failed
  `word_merge_finish::a_cherry_pick_range_is_resolved_and_continued`.
- the words of a failed finish:
  the call to `the_words_of_a_failed_finish` taken out failed
  `word_merge_finish::a_rebase_that_stops_again_is_told_what_is_conflicted_now`.
- the merge push running outside the runtime:
  the push called inside `run_on_runtime` failed
  `a_merge_push_starts_git_outside_the_runtime_that_runs_the_reconcile`.

## Picks, with the way not taken

- The loop has no folder of its own.
  `src/native/invocation/what_the_top_level_does_next/` was built and refused:
  a child folder of a group is an entry of its own,
  so `entry.rs` using it is a loop between two entries,
  its files need a `uses/` folder of links,
  and its uses of foundation,
  push,
  merge and lock would each need a line the
  allow list may not gain.
  What it costs:
  `entry.rs` holds 634 code lines where it held 404,
  and one `rust/max-lines` finding says so.
  The ways not taken were a new top-level folder (the same allow-list lines)
  and a file loop with a `file-uses` line (new debt).
- `NextCommand` is in `foundation` beside `Finished`,
  not in the program folder the plan draws:
  a file directly in `src/native/invocation/` is a `group-file` finding the
  allow list may not gain either.
- `gated_merge_push` is infallible.
  The plan draws `Result<NextCommand,
  SingleFlightError>`;
  its only error was reading this process's own facts,
  which the top level reads for every command it runs.
  What it costs:
  a push whose planning cannot read those facts answers
  `ENGINE_FAILURE_EXIT_CODE` and the reconciler retries once,
  where it reported an error before;
  the facts were read at the process's own start,
  so no control can reach the path.
- The loop's two ways to run a handed-up command are named in the answer.
  One command a step hands up must keep the wrapper alive
  (the merge push,
  whose status the stacking reads),
  and a command a finish hands up is the command path a person's own command
  takes.
  What it costs:
  `Answer::RunThis` carries a `HowItRuns`,
  where the plan draws a plain `NextCommand`.
- The person's own ending is one function.
  `entry::become_the_persons_command` holds the recheck,
  the relay and the
  process replacement,
  and the coordinated run's fallback asks it.
  What it costs:
  a `pub(crate)` function in the program that a lock file names,
  which is a folder use the allow list already records.

## What the linter said

Before:
25 error findings,
of which 13 are `rust/max-lines` and 12
`rust/folder-uses-links`.
After:
25 error findings,
of which 13 are `rust/max-lines` and 12
`rust/folder-uses-links`,
compared as sets by rule,
file and message:
one line lost and one gained,
both `entry.rs`'s max-lines message,
404 code lines before and 634 after.
No folder-use line was added,
and none was removed.

## What this record does not settle

- `entry.rs` at 634 code lines is the round's cost,
  and splitting it needs either a new folder (an allow-list line) or a file
  loop (a `file-uses` line).
  That decision is the owner's.
- The reconcile run's own text order is unchanged,
  but its two drivers are now two functions rather than one loop on the
  runtime;
  no control times it.
