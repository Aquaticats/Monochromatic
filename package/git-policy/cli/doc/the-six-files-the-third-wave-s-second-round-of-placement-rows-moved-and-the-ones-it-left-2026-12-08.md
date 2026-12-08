# The six files the third wave's second round of placement rows moved, and the ones it left

Status:
unapproved and non-final.
Only the owner declares completion.
Every row here is the coordinating session's to answer for,
under the owner's "Make decisions yourself until after the split.",
recorded at `2026-12-07T19:20:04-05:00` in `doc/planning/cli-git-source-layout-target-tree.md:7070` to `:7071`,
and each is open to the owner's veto:
a veto of one move is that file's row put back.

A placement row says which target folder the tool that moves folders will later put a source file in.
This round wrote rows and this page:
no file moved,
no Rust file changed,
no file of `bin/` changed,
and every path below is written as it stands under `package/git-policy/cli/src/`.
The rows are in `doc/planning/cli-git-source-layout-groups.json`,
under `after_the_reformat.placements`,
in the shape its neighbours have:
the crate,
the folder and the file.

The round was sent six rows and wrote four.
Two files were left where they were,
and the entries below say which line of each file's doc,
or which check of the placement data,
decided it.

## The rule the rows serve

- The package's own rule `LYL`,
  at `AGENTS.md:1240` to `:1241`:
  "Two source folders never use each other,
  and the package's lint fails when a folder's `uses/` folder of links and its code disagree."
- The plan's decision at `2026-12-07T22:39:43-05:00`,
  at `doc/planning/cli-git-source-layout-target-tree.md:8434` to `:8435`:
  "A pair of folders whose files share no file loop is ended by a placement row,
  which costs a move of that file and no change of code."
- The plan's decision at `2026-12-08T02:05:26-05:00`,
  at `doc/planning/cli-git-source-layout-target-tree.md:8526`:
  "and a loop of three or more folders in which no two use each other breaks no rule of the package and stays."

## What the command reads before and after

`mise run //package/git-policy/cli:split:loops` read 96 pairs of target folders that use each other at the round's start,
on `main` at `af623f3e65`:
23 of them ended by a change of code and 73 by a placement row,
four loops between files holding 14 of the 2576 release files,
one loop between target folders holding 110 of the 126 folders the placement data gives the release files,
one loop between groups of 34 groups,
and it exited 1.
On this change it reads 94 pairs,
23 ended by code and 71 by a row,
with those four file loops and that folder loop,
and that group loop holding the same sets,
and it exits 1 for them.

The two pairs it reads as gone are:

- `cli/log_lines_of_the_commit_service` with `cli/the_commit_command`,
  which the three rows of the timing record end;
- `cli/log_lines_of_the_commit_service` with `cli/naming_the_service_of_one_worktree`,
  whose only use in that direction starts in `commit_timing.rs`:
  `commit_timing.rs` to `service_instance::instance_of`.

No pair is new,
read against the whole graph with the command's own uses and the pairs counted again.
`mise run //package/git-policy/cli:split:left` prints the same thirteen lines before and after,
round 7's among them:
2705 files read,
2642 of 2705 release files standing at another path than the whole path their placement names,
1796 sidecars,
1756 of them at another folder than the one their placement names,
73 of the 80 old index files in a folder the move has emptied,
129 target folders held by the group file,
and no release file under the level `native/`.

Five pairs stood in the round's own list,
and two of them are gone now:
the log lines with the commit command,
and the log lines with the name of one worktree's service.
`cli/after_commit_work_of_the_service` with `cli/log_lines_of_the_commit_service` was already gone at the round's start,
where the round that gave `landing/service_journal_restored_at_start.rs` the push folder ended it.
The other two stand,
and their entries are in the section on the files this round left.

## The rows it wrote

- `commit/commit_timing.rs`,
  under the key `commit_timing`,
  whose row named `cli/log_lines_of_the_commit_service` and names `cli/the_commit_command` now.
  The pair its move ends:
  `cli/log_lines_of_the_commit_service` with `cli/the_commit_command`,
  with the two rows below.
  Its What line:
  "The record of where one wrapped `git commit` spent its time,
  appended to a size-capped file in the common Git directory beside the discard audit:
  preparation,
  building,
  setting up the service,
  reaching it,
  waiting for its answer,
  the work after landing,
  the post-commit gate and the hand-over of the push."
  The receiving folder holds:
  "The `git commit` command:
  prepares the commit aside,
  asks the service to land it,
  and reports."
  Why it belongs there:
  the phases the record names are that sentence's three acts in order,
  the command preparing the commit aside and then asking the service to land it,
  and the record is the report the command makes of them;
  the folder it leaves holds the lines the service writes about the work it does,
  `service_timing`,
  `service_durable_syncs` and the service journal files,
  which are the service's account and not the command's.
- `commit/commit_timing_record_line.rs`,
  which had no row and has the key `commit_timing_record_line` now.
  The pair its move ends,
  its receiving folder and that folder's sentence are the entry above's.
  Its What line:
  "One timing record as the single line of JSON it is written as."
  Why it belongs there:
  it is the line the record is written as,
  and every figure it writes is a field of the record the entry above sends to the same folder.
- `commit/commit_timing_record_writing.rs`,
  which had no row and has the key `commit_timing_record_writing` now.
  The pair its move ends,
  its receiving folder and that folder's sentence are the entry above's.
  Its What line:
  "The one append that writes a timing record to its file,
  best effort."
  Why it belongs there:
  the append is the command's own act of reporting,
  and it takes the record,
  the record's line and the place the command chose,
  all three in that folder.
- `landing/service_claim_watch.rs`,
  under the key `service_claim_watch`,
  whose row named `cli/after_commit_work_of_the_service` and names `cli/work_left_for_the_service_to_finish_later` now.
  No pair ends on this move alone.
  It is what lets a later change of code end `cli/after_commit_work_of_the_service` with `cli/pushing_what_the_commit_service_saved`,
  and that change moves the three items of the work item's own words into the folder this row takes.
  Its What line:
  "The Git directories whose after-commit work this service instance has been woken for,
  kept on disk in the instance's own journal,
  so that a service that starts again looks at them by itself,
  and a running service finds a record nothing announced."
  The receiving folder holds:
  "Keeps small files that say "this landed commit still needs a push" so a crash loses nothing."
  Why it belongs there:
  the note this file keeps is one of those small files,
  written before the service answers the commit and read again on every look,
  which is the shelf's own kind of note that a restart cannot lose;
  the folder it leaves holds the work the service does after a landing,
  which is what the note is about rather than what the note is.

The mover's own dry run,
`mise run //package/git-policy/cli:native:move:every-source-folder -- --dry-run`,
reads the same tree twice,
once with the data of `af623f3e65` and once with this round's:
58 folders read,
2 refused,
4032 files placed and 313 refused in both,
and the paths that differ between the two readings are eleven,
the four files above and the seven that follow them:
`commit_timing_json_words`,
`commit_timing_place`,
`commit_timing_submit` and `commit_timing_tests` by the split and sidecar rules,
`service_claim_watch_reading_the_store` by the split rule,
and `service_claim_watch_cost_measurement_tests` with `service_claim_watch_tests` as sidecars.
The one line of that reading besides the paths is the index refusal of `commit/mod.rs`,
which says the folder's data places into 5 target folders now where it said 6,
`cli/log_lines_of_the_commit_service` having left the list.

## The files it left where they were

- `repo_read/the_output_a_captured_query_gives.rs`.
  The pair its move would have ended:
  `cli/answering_questions_without_starting_git` with `cli/running_git_for_a_transaction`,
  whose only use in that direction is `repo_read_hook.rs` to `MetadataOutput`.
  Its What line:
  "What one captured Git query produced:
  its exit status and the exact bytes it wrote to each stream."
  The row this round would have written had no row to change:
  the file's placement comes from a row under `decided/`,
  `layout-placement/decided/native__repo_read.json:62` to `:66`,
  whose folder is `cli/running_git_for_a_transaction` and whose own why says
  "It is the status and the two streams one captured Git query hands back,
  which the runner that starts Git for a transaction answers with."
  The file the decided row's why names,
  `repo_read/git_metadata.rs`,
  stands in that folder and names `MetadataOutput` on twelve of its lines.
  The check that decided it:
  `package/git-policy/cli/bin/the-two-readers-of-the-placement-data-place-every-file-alike.unit.test.ts`,
  in both of its cases,
  refused the planning row with one line:
  "`repo_read/the_output_a_captured_query_gives.rs`:
  the README's order says `cli/starting_git_and_describing_a_run`,
  and the decided-first order says `cli/running_git_for_a_transaction`",
  because the crate's Rust guard reads a row under `decided/` before any other source of the README's order,
  so a planning row that disagrees with it leaves that decided row a decision nothing carries out.
  A later round that owns `layout-placement/` ends the pair by moving that decided row and this file together,
  or by dropping the decided row and keeping a planning row.
- `commit/commit_reach_trace.rs`.
  The pair its move would have ended:
  `cli/asking_the_commit_service_to_save_a_commit` with `cli/the_commit_command`.
  Its What line:
  "What reaching a commit service cost the client:
  the connection attempts,
  the waits for a start,
  the services of other releases asked to retire,
  and what a waiting notice said of a foreign index holder."
  The line of its doc that decided:
  `commit/commit_reach_trace.rs:12` to `:14`,
  "These live beside the record that writes them,
  in a file of their own,
  because the record's own file is at the length this package allows",
  and the record that writes them is `commit_timing_submit.rs`,
  whose `SubmitTrace` holds them as its `reach` field,
  and which follows `commit_timing`'s row into `cli/the_commit_command`.
  The folder it was sent to holds the lines the service writes of its own work,
  which reaches and retires no service;
  the folder it stands in holds the record that writes its figures.
  Taking the row would have ended no pair:
  with it and the three rows above in place the command reads the same 94 pairs,
  because `service_client_send_and_wait.rs` and `service_client_wait_for_the_answer.rs` keep two uses running
  from the asking folder to `commit_timing_submit.rs`.
  The asking folder's pair with the commit command is therefore still printed,
  its cut named as `commit/commit_reach_trace.rs` and `commit/commit_timing_submit.rs`,
  and no row of this round moves a file whose own doc puts it beside the record that writes it.

## What stands after this round

- `cli/answering_questions_without_starting_git` with `cli/running_git_for_a_transaction`:
  one file,
  `repo_read/the_output_a_captured_query_gives.rs`,
  would end it,
  and its decided row is where that file's placement comes from.
- `cli/asking_the_commit_service_to_save_a_commit` with `cli/the_commit_command`:
  two files would end it,
  `commit/commit_reach_trace.rs` and `commit/commit_timing_submit.rs`,
  and each of them is wanted beside the other.

The other 92 pairs the command prints are no part of this round,
and its own line for each names the files or the loop that would end it.
A loop of three or more folders in which no two use each other is none of them,
and the plan keeps such a loop standing at `doc/planning/cli-git-source-layout-target-tree.md:8526`.
