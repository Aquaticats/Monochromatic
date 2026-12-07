# The crate split's sixth round: the libraries stand alone

Unapproved and non-final:
the owner declares completion.
This record is what the round measured,
what it built,
which of the plan's named moves no longer fitted today's tree,
and what the next round can stand on.
It is read with
`doc/planning/cli-git-source-layout-target-tree.md`
("Changes so that a library stands alone",
"Move order",
"Where each step stands today",
and item 5 of "Next").

## The branch and the commits that stand

The branch is
`refactor/git-policy-cli-split-libraries-stand-alone`,
made from `main`.
Two commits stand on it:

- `bc792ef3b5` (2026-11-29T06:52:56-05:00),
  whose subject is `refactor(git-policy-cli): the watcher takes plain terms and the items it needs move down`.
- `42255886fd` (2026-11-29T06:59:40-05:00),
  whose subject is `refactor(git-policy-cli): the count of expected panics lives in the library that catches them`,
  which closes an unnamed use of `invocation/panic_notice.rs` by
  `parallel-work-within-a-budget` and the repair's Cargo repair.

The first of them is the plan's first two changes,
built as one commit.
They are one commit because both rewrote the same file:
`WatchTerms` lives in `push/child_watch_clock_marks_and_stopping.rs`,
which is also where the plan puts `STOP_GRACE`,
so a commit holding only the first change would have had to name a `STOP_GRACE` that
no file held yet,
and a commit holding only the second would have had to keep the `ChildClass` the first
change removes.

## What the round measured before it changed anything

The plan's lists were measured on 2026-11-07 (`f44d921e24`) and 2026-11-26 (`aba76005c3`),
and three rounds have moved items since.
So the round measured today's tree first,
with three scripts of its own,
which are named here because the numbers below rest on them:

- `place.py` reads `doc/planning/cli-git-source-layout-target-tree-files.md`
  (the plan's file-by-file tree,
  one row per file the 2026-11-26 rescan placed)
  and answers where each of today's 4,216 source files goes.
  A file the tree does not list joins the target of the placed file of its own source folder
  whose name is its longest prefix on an underscore boundary,
  and a file with no such sibling takes the one crate the rest of its folder's placed files
  share.
  It places 2,259 files,
  of which 154 by the tree's own rows,
  188 by the prefix rule and 1,917 by their folder's one crate;
  242 files are left unplaced,
  of which the program's test support
  (`binary/`,
  `testing/`,
  `source_guard/`) and folders opened after 2026-11-26 are all.
- `scan3.py` reads every `crate::`,
  `super::` and `self::` path in every source file
  (comments,
  strings and character literals blanked),
  resolves it to the deepest module it names (through the crate root's flat re-exports),
  and reports each use a file placed in a library makes of a file placed in the program.
- `names.py` is the plan's own check:
  every code line of a library file that names the program (`cli-git`),
  a `CLI_GIT_` variable,
  Git,
  LFS or a worktree.

The numbers of today's tree,
before the round's first edit
(`keep/rescan-before-round-2026-11-29.txt` and `keep/names-before-round-2026-11-29.txt`):

- 73 uses of a program file by a library file,
  in 35 files.
  The record of 2026-11-26 holds 72 in 36.
  The difference is not a disagreement about the rule:
  `repair/package_repair_cargo_one_workspace.rs` and
  `repair/package_repair_command_finding_the_program.rs`,
  both split out after that rescan,
  add uses the record does not name,
  and four files the record names make fewer uses than it counts
  (`child_watch`,
  `child_watch_task_loop_and_notice`,
  `package_repair_cargo_jobs`,
  `package_repair_toolchain_copy_removal`).
- 79 code lines in 36 library files that name the program,
  a `CLI_GIT_` variable,
  Git,
  LFS or a worktree.
  The plan's checklist of 2026-11-07 counts 45 lines in 18 files:
  the reformat,
  the ZFS route and the repair's splits have grown it.
- The repository linter over `package/git-policy/cli`,
  as the error set it reported before this round by rule,
  file and message:
  13 `rust/max-lines`,
  12 `rust/folder-uses-links`,
  2 `markdown/semantic-line-breaks`,
  and one `core/processing-failure`,
  which is `cargo dylint` failing to link
  `rust/avoidable-closure` in this host's shared build folder.
  The 12 folder uses are the ZFS route's wiring,
  which the owner's answer of
  2026-11-28 ("Merge red,
  untangle later") lets stand with no line recording them.

## What the round built

The used count is 56 uses in 28 files after the two commits
(`keep/rescan-after-change-2-2026-11-29.txt`,
`keep/rescan-final-2026-11-29.txt`),
so 17 uses are closed.
Three more are closed by the second commit,
which the plan's rescan of 2026-11-26 never counted because two of the three files that
use `panic_notice` were split out after it.

The watcher takes plain terms.
`WatchTerms::for_class(ChildClass)` and `grace_for(class, ..)` left
`push/child_watch_clock_marks_and_stopping.rs`;
`WatchTerms` now carries a quiet window,
a notice grace,
the quiet window of a connected transfer,
and the name of the variable that changes the window,
and `grace_for` takes the step's own grace,
a notice interval and a bound.
`transaction/transaction_git.rs` builds them from the step classes,
which is the file that already read a request's class (`terms_for_request`),
so the library names no step class,
no `CLI_GIT_` variable in a code line and no ceiling:
the notice prints the caller's variable name,
and `output_watched` and `output_watched_stopping` take the `StepBound` their caller passes
instead of naming `OBJECT_STEP_CEILING`.

The items move down,
each into the library file whose job it is:

- `STOP_GRACE` from `push/push_deadline_and_patience_settings.rs` to
  `push/child_watch_clock_marks_and_stopping.rs`,
  where the stop that waits it runs.
- `Patience` and `push_patience` from the same file to `push/push_progress.rs`,
  the clock that keeps the patience it is built from.
- `REPAIR_TOOL_CEILING` from `service/wait_ceilings.rs` to
  `repair/package_repair_request.rs`,
  the request that reads it.

The program keeps its own paths through re-exports it already had:
`bounded_push` re-exports `Patience`,
`push_patience` and `STOP_GRACE`,
and `forwarding` keeps `ChildOutcome` and `outcome_of`.

## The named moves that no longer fitted today's tree

- `ChildOutcome` and `outcome_of` to a new file `how_a_child_program_ended`
  in `starting-and-watching-programs`.
  Built and refused.
  The new file would sit in `process/`,
  and eleven program files of seven other folders name the type through `forwarding`,
  so each of those folders would gain a use of `process/`.
  `worktree_clone_add_route/uses` has no link to it and the two folders sit inside one loop
  the allow list tolerates,
  which is the finding no line may record,
  so the move gains findings this round may not gain.
  The items stay in `invocation/forwarding.rs`,
  and the six uses stay open.
  Closing them needs either the library lift (step 10),
  where a crate dependency replaces a
  folder use,
  or an owner's answer that such a wiring line may be recorded.
- `positive_seconds` into `wait_notice_clock` (`push/wait_progress.rs`).
  Built and refused.
  `rust/file-order-in-folder` holds a folder's files to the order its top doc lists,
  and the readers' users (`child_class.rs`,
  `push_minimum_rate.rs`,
  `push_retry_pauses.rs`) are listed before `wait_progress.rs`;
  moving the readers there reported a finding gained on `push_minimum_rate` and on
  `retry_pauses`.
  The readers stay in `push/push_deadline_and_patience_settings.rs`,
  and one use (`wait_progress.rs` reading `positive_seconds`) stays open.
  Closing it needs that folder's file list rewritten in dependency order,
  which step 7 does when the folders are grouped.
- `environment_value` into `private_scratch_places` (`foundation/scratch_location.rs`).
  Not built.
  The function parses the environment a child receives,
  which is the program's job (`invocation/child_environment.rs`),
  and moving it would make `safe-file-saving`'s scratch folder use `invocation/`.
  One use stays open.
  Closing it needs the scratch folder's fallback to read the environment it is given
  as a plain list,
  which is a signature change of `scratch_location` and of its six callers.
- The watcher's plain terms had to place their builder in
  `transaction/transaction_git.rs` and not in `push/child_class.rs`,
  which the plan's wording ("the program's `child_class` builds them") names:
  `child_class.rs` is listed before `child_watch_clock_marks_and_stopping.rs` and
  `wait_progress.rs` in `push/mod.rs`,
  so a builder there reported two `rust/file-order-in-folder` findings.
  `transaction_git.rs` builds the terms of every request already,
  and nothing in its folder's order changed.

## What is left, and what closing each use needs

56 uses in 28 files.
By the change that would close them:

- The repair's manifest folders (change 4),
  5 uses:
  `repair/package_repair_request.rs` and `repair/package_repair_cargo_workspaces.rs`
  reading `transaction_git` and `transaction_git_awaiting`.
  Closing them means `RepairRequest` carrying the folders that hold a `Cargo.toml`,
  the `git ls-files -z --full-name -- *Cargo.toml` listing moving into a program file,
  and the two callers (`worktree_clone_add_route/add_route_run_end.rs`,
  `worktree_copying/worktree_copy_after_lock.rs`) running it before they build the request.
  The listing's helpers (`directories_of_the_listing`,
  its blocking job and its ceiling)
  and their controls in `repair/package_repair_cargo_tests.rs` move with it.
- The repair's step times (change 5),
  3 uses:
  `repair/package_repair_cargo_jobs.rs`,
  `repair/package_repair_cargo_one_workspace.rs` and `repair/package_repair_cargo.rs`
  calling `add_timing::begin_work`/`end_work`.
  Closing them means the report carrying the durations
  (the report type is `repair/package_repair_report.rs`),
  the program recording them,
  and the two hand-over files
  (`package_repair_cargo_hand_over.rs`,
  `package_repair_prewarm_job*`) that also note work
  through the same three calls.
  Landed 2026-12-07T04:56:36-05:00 as `b715178d94`,
  on `refactor/git-policy-cli-the-repair-reports-its-step-times-and-the-program-records-them`,
  in five files that named the recorder:
  `package_repair.rs` with `package_repair_cargo_jobs.rs`,
  `package_repair_cargo_one_workspace.rs`,
  `package_repair_cargo_hand_over.rs`,
  and `package_repair_relink_hand_over.rs`.
  Each of the eight pairs became a clock reading,
  and a note in the one list `repair/package_repair_step_times.rs` holds,
  the report type answers `WhatTheRepairDid`,
  whose `steps` sit beside the findings,
  and the two add callers (`worktree_clone_add_route/add_route_run_end.rs`,
  `worktree_copying/worktree_copy_after_lock.rs`) write each one,
  with `add_timing::note_work`.
  No file of the repair names the recorder now,
  so this change's five uses in five files are gone,
  the count at the head of this section stands at 51 uses in 23 files,
  and an add's own timing record held the same step names either side of it,
  read from the 213 lines in this repository's common Git directory both ways.
- The program's names (change 3),
  the rest:
  `stop_cause_and_words.rs` and `push_progress.rs` reading `push_deadline_advice`,
  `push_minimum_rate`,
  `push_limit_held_for_an_ordering`,
  `wait_ceilings` and `push_deadline_and_patience_settings`;
  `foundation/diagnostic_lines_off_the_calling_thread.rs` and
  `foundation/notice_stream_that_does_not_hold_its_writer.rs` reading
  `wait_ceilings::WARNING_WRITE_CEILING`;
  `foundation/scratch_location.rs` reading `wrapper_names_old_and_new`;
  `foundation/runtime_probe.rs` reading `test_only_switches`.
  Each is a constant or a variable name that belongs to the program,
  so closing it means the value travels in from the caller:
  three public renames the plan also names are not done
  (`repair_worktree` to `repair_copied_folder`,
  `PolicyIncomplete` and `SERVICE_SCAN_BUDGET`).
  Renamed on 2026-12-06:
  `PolicyIncomplete` is now `WhatMakesAPolicyCheckIncomplete`,
  and `SERVICE_SCAN_BUDGET` is now `HOLDER_SCAN_TIME_BUDGET`.
- The watcher's own step names (inside change 1,
  not closed),
  6 uses:
  `process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs` and
  `process/wait_after_the_stop_saying_the_kernel_holds_it.rs` reading
  `scratch_step_look_below`,
  `scratch_step_stall_decided_once`,
  `scratch_step_held_by_the_kernel` and `waiting_for_a_step_the_kernel_holds`,
  and `push/child_watch_one_shot_run.rs` reading
  `transaction_git_request_and_reply_types::ABANDONED_CHILD`.
  These are the program's step records and its one marker word;
  closing them means the value the library watches for arrives as a term or as a value,
  which is the same shape as the after-stop action of round 4.
- The stop of an owned child's tree,
  2 uses:
  `process/child_awaited_until_it_exits_or_the_service_is_stopped.rs` reading
  `bounded_push::stop_push` and `stopped_git_locks::LockLedger`.
  Closing it means the library stopping a child and what it started from its own pieces
  (`child_watch_clock_marks_and_stopping::stop_process` is that shape),
  with the lock sweep handed in as the after-stop value round 4 built.
- The repair's program folder,
  9 uses:
  `repair/package_repair.rs`,
  `package_repair_cargo.rs`,
  `package_repair_cargo_one_workspace.rs`,
  `package_repair_toolchain_copy_removal.rs` reading `package_repair_prewarm*`,
  `package_repair_relink*` and `package_repair_cargo_hand_over`.
  The plan keeps `repairs_the_service_runs_for_a_new_worktree` a program folder
  and says the owner's reading D or E decides which crate owns it,
  so no change of this section closes these.
- Uses no change of this section names,
  12:
  `repair/package_repair_cargo_concurrent.rs`,
  `foundation/blocking_job.rs` and `foundation/call_catching_panics_awaiting.rs` reading `panic_notice`;
  `repair/package_repair_cargo_jobs.rs`,
  `repair/package_repair_command_finding_the_program.rs` and
  `repair/package_repair_request.rs` reading `start_directory` (4 uses);
  `repair/package_repair_command.rs` and `package_repair_command_words.rs` reading
  `wait_ceilings` (3 uses);
  `repair/package_repair_tree_clone_placing.rs` reading `worktree_copy_stage`;
  `worktree/worktree_trash_remove.rs` reading `worktree_path_failure_message`.
  Each is the plan's to name or the owner's to decide;
  the shapes they would take are plain ones
  (`panic_notice` a message builder the caller passes,
  `start_directory` a value the request carries,
  the repair's own ceilings into the repair's library).

The plan's own check still finds 79 lines in 36 files
(`keep/names-before-round-2026-11-29.txt`,
`keep/names-after-round-2026-11-29.txt`):
change 1 removed two `CLI_GIT_` literals and the two changes together replaced none of the
message prefixes,
so the count holds.
Each line,
with the reason it stays,
by file and by what the line names
(`Git` is a message prefix,
a thread name,
a `GitContext` or the words of a sentence;
`a worktree` is the repair's own subject,
not the program):

- `foundation/blocking_job.rs`,
  `foundation/call_catching_panics.rs`,
  `foundation/scoped_start.rs`,
  `foundation/side_by_side_threads.rs`:
  one `Git` line each,
  which is the program's name inside a `reason` of a lint suppression,
  and the suppression names the document that explains it.
- `foundation/diagnostic_lines_off_the_calling_thread.rs`:
  one `Git` and one `the program`,
  a dropped-line message and a thread name.
- `foundation/notice_stream_that_does_not_hold_its_writer.rs`,
  `foundation/work_awaited_within_a_ceiling.rs`,
  `process/output_capture.rs`,
  `process/stuck_children_reaped_when_the_kernel_lets_go.rs`,
  `process/thread_quiet.rs`:
  one `the program` line each,
  a thread name (`cli-git-*`) or the `memfd` name a child's output is kept in.
- `foundation/runtime_probe.rs`,
  `lock/index_lock_holders.rs`,
  `subvolume/fs_btrfs_test_support.rs`:
  `CLI_GIT_TEST_ONLY_*` variable names,
  which the program's test-only switches are and which no caller can name for the library.
- `foundation/scratch_entry_removal.rs`,
  `foundation/scratch_location.rs`:
  the scratch folder's own directory name (`monochromatic-git-policy-cli`) and its messages.
- `process/signal_relay_child_published_to_the_handler.rs`:
  the subject text
  "a Git step of a commit",
  passed by the program.
- `push/child_watch_one_shot_clear_hold.rs`,
  `push/child_watch_one_shot_run.rs`,
  `push/child_watch_output_watched_on_the_runtime.rs`,
  `push/child_watch_step_bounds_and_errors.rs`,
  `push/wait_progress.rs`,
  `push/stop_cause_and_words.rs`:
  the message prefix of a notice and the one
  `CLI_GIT_WAIT_NOTICE_SECONDS` name.
- the repair's files:
  the message prefix,
  the `GitContext` field of a request (change 4's),
  the "worktree" of its own subject in a sentence,
  and the variable names it points at.

Closing them is change 3's remaining work:
each prefix,
thread name and variable name becomes a value its caller passes in,
and the caller is the program.

## What item 6 can stand on

Item 6 rewrites every `use crate::<file>` to name the current folder and then deletes the 53
flat re-exports in `src/native/lib.rs`.
Nothing this round did depends on those re-exports:
the round added no `use crate::<file>` line,
and the two files it moved items between name the folder they live in already
(`crate::child_watch_clock_marks_and_stopping`,
`crate::push_progress`).
What item 6 still needs is unchanged,
and the 56 uses above name modules through the same flat paths the re-exports give,
so the rewrite has to keep them resolvable.

## What the round did not run, and why

- No whole container gate:
  a round runs no whole gate (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  "A round runs no whole container gate").
- No guest arm:
  the round changed no ZFS code and opened no `/dev/zfs`.
- The repair's own modules ran,
  but not the whole `push::` or `process::` folders:
  a whole-folder threaded run of either is red on `main`'s own code for this host's reasons
  (the same guide's "Tests hold as threads of one process").
- No mutation campaign and no release:
  both are paused or are not a round's to run.
