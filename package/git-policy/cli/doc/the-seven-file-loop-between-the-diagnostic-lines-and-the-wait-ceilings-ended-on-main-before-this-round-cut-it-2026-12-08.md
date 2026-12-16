# The seven-file loop between the diagnostic lines and the wait ceilings ended on main before this round could cut it

Unapproved and non-final.
The owner declares completion.
This page records what the round was briefed to do,
what `main` had already done to the same loop,
the command's readings either side of it,
and what became of the round's own commits.
The round's whole report,
its logs and its measurements live in the run's scratch folder,
which expires a day after its last change.

## The loop the brief named

`mise run //package/git-policy/cli:split:loops` reads it on `main` at `59ee32d372`,
which is the base this round's arms were measured against:

```text
loops between files: 4 of two or more, holding 17 of the 2575 release files
  file loop 1: 7 files and 16 uses; foundation/a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs, foundation/diagnostic_lines_off_the_calling_thread.rs, foundation/diagnostic_log.rs, ...
```

The seven files are the scratch sweep,
the diagnostic lines,
the log lines,
the scratch entry removal,
the scratch location,
the service protocol messages
and the wait ceilings,
and one cycle holds all of them:
`diagnostic_lines_off_the_calling_thread` to `wait_ceilings` to `service_protocol_messages_and_name_checks`
to `scratch_location` to `a_private_scratch_folder_and_the_stale_entries_a_sweep_removes`
to `scratch_entry_removal` to `diagnostic_log` and back.

The only use the diagnostic lines and the wait ceilings made of each other was `WARNING_WRITE_CEILING`,
which `service/wait_ceilings.rs:1252` defined and the diagnostic lines' file read to define `WAIT_BEFORE_AN_EXIT`.
An exact search over the command's own graph found that removing that one use leaves no loop.

## What main had already done

`cc52c10c6f` (2026-12-08T07:04:22-05:00) reaches `main` through `f712845fca` and ends the same loop from the other side,
which is the second shape the plan names:
**a value is passed in by the caller.**
The diagnostic queue takes its ceiling as an argument,
the program states `DiagnosticWords` once at the start of `main`,
and `foundation/diagnostic_lines_off_the_calling_thread.rs` keeps no figure and spells no name.
On `main` at `f4c7555bcd` that file names `service/wait_ceilings.rs` not at all,
and `WARNING_WRITE_CEILING` still stands in `service/wait_ceilings.rs` at line 1252 for the other line writers.
`WAIT_BEFORE_AN_EXIT` is published from `service::service_log_lines_off_the_calling_thread` now,
in the published-name list,
instead of from the diagnostic lines' module.

The command,
on `main` at `f4c7555bcd`:

```text
loops between files: 4 of two or more, holding 14 of the 2576 release files
```

and the seven-file loop is not among the four.

## What this round did, and why it withdrew it

The round began before that commit reached `main`,
and it ended the loop by moving the constant instead:
`3450e035da` moved `WARNING_WRITE_CEILING` and its measurement into
`src/foundation/diagnostic_lines_off_the_calling_thread.rs`,
`2fd9983997` and `fefd3ea773` mended that file's doc,
and `ac6e9707a3` moved its published-name line.
On the round's own tip that tree printed `loops between files: 3 of two or more, holding 10 of the 2575 release files`,
and its whole library run started 12591 tests and passed 12591 of them,
with no red but the executable's own five,
so the cut held where it was made.

The merge `735ee707de` withdraws it,
because `main`'s design in that same file is now the opposite one:
the diagnostic lines hold no figure,
and the program states the ceiling once for the whole process.
Keeping the move would put a shared constant into a library file that has just been emptied of figures,
and would make the other line writers import a policy module for a value the program owns.
Every file the round changed takes `main`'s side in that merge,
the page that had recorded the cut is replaced by this one,
and the round's five commits stay in the branch's history with that merge as the record of why
their work is not in its tree.

## The command's readings, side by side

Both arms are the command's own `--json` data,
compared by a script:

- loops between files:
  4 holding 17 of the 2575 release files on the base,
  4 holding 14 of 2576 on `main` at `f4c7555bcd`;
- this loop is gone on both,
  by this round's cut on its own tip and by `main`'s change on its tip;
- a loop that is new on `main`,
  and not this round's:
  4 files,
  `foundation/a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs`,
  `foundation/scratch_location.rs`,
  `foundation/wrapper_names_old_and_new.rs` and `landing/service_scratch_abandonment.rs`.
  Its closing use,
  from `foundation/wrapper_names_old_and_new.rs` to `foundation/scratch_location.rs`,
  came with `de83efbf4d`,
  an earlier commit of the chain that ended this loop;
- pairs of target folders that use each other:
  105 on the base and 96 on `main`,
  with `cli/how_long_the_program_waits_for_git_steps` and
  `text-time-and-log-line-formats/lines_printed_for_the_person` leaving the set,
  and `cli/how_long_the_program_waits_for_git_steps` with
  `cli/messages_between_the_wrapper_and_the_commit_service` moving from `CODE` to `ROW`;
- uses in the command's data:
  23182 on the base and 23315 on `main`;
  the command's own line of uses followed reads 24469 on the base and 24602 on `main`.

## What stands open

The four-file loop `main` holds through the scratch files is another round's to end,
and this round's brief puts it out of reach.

The pairs that moved from `CODE` to `ROW` wait for the placement rounds to move the files the
command names for each of them.

The tree this branch ships is `main`'s tree at `c82ef9b872` with this page beside it,
and the six runs the round made on it are named in its report.
