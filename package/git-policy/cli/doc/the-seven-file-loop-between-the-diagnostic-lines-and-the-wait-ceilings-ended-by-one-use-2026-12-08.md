# The seven-file loop between the diagnostic lines and the wait ceilings, ended by one use

Unapproved and non-final.
The owner declares completion.
This page records what the round changed,
what the command printed either side of it,
and what each claim rests on.
The round's whole report,
its logs and its measurements live in the run's scratch folder,
which expires a day after its last change.

## What the command printed at the base

`mise run //package/git-policy/cli:split:loops` reads four loops between files on `main` at `59ee32d372`,
and the largest of them is this round's:

```text
loops between files: 4 of two or more, holding 17 of the 2575 release files
  file loop 1: 7 files and 16 uses; foundation/a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs, foundation/diagnostic_lines_off_the_calling_thread.rs, foundation/diagnostic_log.rs, ...
```

The line names three files and stops,
and the command's own `--json` data holds the seven files
and the sixteen uses among them.
The loop holds:

- `foundation/a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs`,
  which names `diagnostic_log.rs` (`debug`) and `scratch_entry_removal.rs` (`Removal`,
  `remove_within`);
- `foundation/diagnostic_lines_off_the_calling_thread.rs`,
  which names `service/wait_ceilings.rs` (`WARNING_WRITE_CEILING`);
- `foundation/diagnostic_log.rs`,
  which names `diagnostic_lines_off_the_calling_thread.rs` (`write_line`);
- `foundation/scratch_entry_removal.rs`,
  which names `diagnostic_log.rs` (`debug`);
- `foundation/scratch_location.rs`,
  which names `a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs`
  for `SCRATCH_STALE_AFTER` and `TAG` and `assert_private_directory` and `sweep_stale`,
  `diagnostic_log.rs` for `debug`,
  and `scratch_entry_removal.rs` for `Removal` and `SCRATCH_REMOVAL_CEILING` and `remove_within`;
- `service/service_protocol_messages_and_name_checks.rs`,
  which names `foundation/scratch_location.rs` (`REPOSITORY_SCRATCH_NAME`);
- `service/wait_ceilings.rs`,
  which names `service_protocol_messages_and_name_checks.rs` (`HEARTBEAT_SILENCE`).

One cycle holds all seven:
`diagnostic_lines_off_the_calling_thread` to `wait_ceilings` to `service_protocol_messages_and_name_checks`
to `scratch_location` to `a_private_scratch_folder_and_the_stale_entries_a_sweep_removes`
to `scratch_entry_removal` to `diagnostic_log` and back to `diagnostic_lines_off_the_calling_thread`.

The cut the exact search found is the second edge of that cycle,
which is the only use the diagnostic lines and the wait ceilings make of each other:
the diagnostic lines named `WARNING_WRITE_CEILING`,
and the wait ceilings defined it.

`WARNING_WRITE_CEILING` is the longest one written line may take to reach the stream it is written to,
250 ms,
measured on 2026-11-09 over 200 writes of one 1 KiB line to a pipe whose reader drains it.
At the base `src/service/wait_ceilings.rs:1252` defined it,
six release files read it,
and `src/source_guard/items_nameable_from_outside_release.txt` listed
`service::wait_ceilings const WARNING_WRITE_CEILING`.
Five of those six readers stand outside this loop:
the two hook warnings (`health/external_hooks.rs`,
`health/traditional_hook_warning.rs`),
a landing's preparation notice (`landing/preparation_notice.rs`),
the notice stream (`foundation/notice_stream_that_does_not_hold_its_writer.rs`)
and the service's shutdown line (`service/service_server_shutdown_after_a_stop.rs`).
The sixth is the diagnostic lines' own file,
where the name was read to define `WAIT_BEFORE_AN_EXIT`.

The placement data gives the seven files four target folders:
`safe-file-saving/saving_files_so_a_crash_leaves_no_half_file` for the three scratch files,
`text-time-and-log-line-formats/lines_printed_for_the_person` for the diagnostic lines and the log lines,
`cli/messages_between_the_wrapper_and_the_commit_service` for the service protocol messages,
and `cli/how_long_the_program_waits_for_git_steps` for the wait ceilings.

## The change made

The shape is the first the plan names:
**a name moves to the file that uses it.**
`WARNING_WRITE_CEILING` moved,
with its value and its measurement,
from `service/wait_ceilings.rs` to `src/foundation/diagnostic_lines_off_the_calling_thread.rs`
(it stands there at line 154,
and `WAIT_BEFORE_AN_EXIT` at line 177 is still that same constant),
and `service/wait_ceilings.rs` reaches it from there.
The pair therefore keeps one direction,
the wait ceilings name the diagnostic lines,
and the cycle above has no edge left.

The value is typed once.
`WAIT_BEFORE_AN_EXIT` is still `= WARNING_WRITE_CEILING`,
and `REPAIR_NOTICE_WRITE_CEILING` (`service/wait_ceilings.rs:859`) is still that same value,
so this round wrote no second 250 ms.

The five readers outside the loop import the name from its new home and do the same thing with it.
Two comments of the notice stream that named `wait_ceilings.rs` as the constant's home name the new one,
and the two sentences of `SPEC.md` that said where the ceiling stands say the same.

Nothing else changed.
No file is added,
so no placement row is written and no `decided/` row is touched.
Nothing is renamed and no signature or bound or wait or condition changes,
and no `pub use`,
`pub(crate) use` or `pub(super) use` is written anywhere:
the name is reached by its module path.

The commits,
each of which is pushed:

- `3450e035da`:
  the move.
- `2fd9983997`:
  five line breaks of the moved doc joined,
  which the repository linter reports as `markdown/semantic-line-breaks-at-no-boundary`;
  they were findings of `wait_ceilings.rs` before the move,
  and they would be findings of the new file after it.
  The crate's findings go from 61 to 56.
- `fefd3ea773`:
  one sentence of the file's top doc says the other line writers wait by the ceiling,
  rather than that they read it there,
  since the repair's notice reaches it through `REPAIR_NOTICE_WRITE_CEILING`.
- `ac6e9707a3`:
  the published-name line moves with the name.

## The ways not taken, and what each costs

- **A value passed in by the caller:**
  this is what the round-6 page proposes for the two foundation files that read this name
  (`doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`).
  No name changes module and no ledger line moves,
  but the diagnostic lines' `WAIT_BEFORE_AN_EXIT` is a `const`,
  so the ceiling cannot arrive from a caller there,
  and every caller of the diagnostic queue would take a parameter the queue already knows.
  It also leaves the library naming a program's constant,
  which is the use that page counts.
- **A file that both may use:**
  a new file in the diagnostic lines' own target folder
  (`text-time-and-log-line-formats/lines_printed_for_the_person`) would keep the constant out of a policy
  module and give six readers a leaf file with no dependencies.
  It is one file,
  one `mod` line and one placement row larger than the move made,
  and this round adds no file.
- **Moving the constant into `foundation/work_awaited_within_a_ceiling.rs`:**
  checked against the command's graph before any code was written and refused:
  that file already reaches `wait_ceilings`,
  so the move would have created a loop where it ended one.
- **Deleting `WAIT_BEFORE_AN_EXIT`:**
  the published surface would shrink and `main.rs` would name the ceiling itself,
  which is a rename of a published name for a rule about files.

## The published-name ledger

Before the move the list held `service::wait_ceilings const WARNING_WRITE_CEILING`;
after it the constant is published from `foundation::diagnostic_lines_off_the_calling_thread`,
so its line moves to its sorted place under that module,
at line 2342,
and no other line changes.

The control `source_guard::nothing_becomes_nameable_from_outside_tests`
held both findings by name between the two commits,
and neither is a build failure:

```text
NAMEABLE BUT NOT LISTED: foundation::diagnostic_lines_off_the_calling_thread const WARNING_WRITE_CEILING in foundation/diagnostic_lines_off_the_calling_thread.rs takes `pub` where `pub(crate)` or `pub(super)` would do, or it belongs in the list with a reason
LISTED BUT NOT NAMEABLE: service::wait_ceilings const WARNING_WRITE_CEILING is no longer published from outside the crate: delete its line from the list
```

Its red run at `fefd3ea773`,
before the ledger line moved,
read `Summary [   1.832s] 1 test run: 0 passed, 1 failed, 12651 skipped`,
and its green run at `ac6e9707a3`,
after it,
read `Summary [   1.853s] 1 test run: 1 passed, 12651 skipped`.
Both runs are on a rented machine and both logs are kept.

## What the command printed after the change

Both arms were read on the same base,
`origin/main` at `59ee32d372`:
the arm of `main` alone,
and this branch after its merge of that same commit
(`251205f5d7`),
so the only difference between the two trees is this round's change.
Both wrote their whole reading as `--json`,
and a script compared the two:

- loops between files:
  4 holding 17 of the 2575 files before,
  3 holding 10 after;
- the loop that left is this one,
  of 7 files and 16 uses,
  and no loop joined;
- none of the seven files stands in any loop after the change;
- pairs of target folders that use each other:
  105 before,
  104 after;
  one pair left the set,
  `cli/how_long_the_program_waits_for_git_steps` and `text-time-and-log-line-formats/lines_printed_for_the_person`,
  because every use that ran from the line writers to the waits was this constant,
  and that direction emptied;
  the other direction stands,
  one `debug` line of `push/push_deadline_and_patience_settings.rs`.
- five pairs that this loop was the `CODE` ending of become `ROW`:
  `CODE` ends 28 before and 22 after,
  `ROW` ends 77 before and 82 after.
  Those five are the pairs this loop's four target folders made with
  `cli/messages_between_the_wrapper_and_the_commit_service`,
  `cli/landing_commits`,
  `cli/names_this_release_and_the_one_before`,
  `fix-packages-after-copying-a-folder/repairing_installed_packages`
  and `parallel-work-within-a-budget/running_independent_jobs_side_by_side`;
- the loop between target folders stands on both trees,
  over 110 of the 126 folders,
  and so does the loop between groups,
  over 34 groups;
- uses followed at the file that defines the item:
  24469 on both,
  and 4575 source files read on both.

## What stands open

The loop between target folders and the loop between groups are untouched by this round,
as they are by every loop round of the day:
each names a move of many folders or a decision about the group level,
not a cut of one use.

The five pairs that became `ROW` wait for the placement rounds to move the files the command names
for each of them.

`doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md` counts the foundation files
that read this name among the uses that keep the libraries from standing alone.
Two of those uses are gone with this move,
because the name they read is a library file's now;
that page's count is the session's to re-read,
and this round did not edit it.

The constant's target folder after the move is `text-time-and-log-line-formats/lines_printed_for_the_person`,
the diagnostic lines' own,
while the file it left has `cli/how_long_the_program_waits_for_git_steps` in the placement data.
So the move takes one value out of the program's folder of waits and into the line writers' folder,
which closes the use the round-6 page counts,
by moving the name into the library rather than by passing the value in,
and which the placement data now says of one constant
where it said it of the file.
