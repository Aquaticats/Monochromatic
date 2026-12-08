# The nine files a round of placement rows gave another target folder, and the eight pairs of folders it ended

Status:
unapproved and non-final.
Only the owner declares completion.
Every row here is the coordinating session's to answer for,
under the owner's "Make decisions yourself until after the split.",
and each is open to the owner's veto:
a veto of one move is that file's row put back.

This page continues
`the-files-a-round-of-placement-rows-gave-another-target-folder-and-the-files-it-left-2026-12-08.md`,
the page beside it in this folder,
which gave fifty-five files another target folder and left fifty-five where they were,
and it rests on `37d6a33316`,
the one commit that writes the nine rows.
A placement row says which target folder the tool that moves folders will later put a source file in.
No file moved with this round:
this round writes rows and nothing else,
and no Rust file and no file of `bin/` changed.

A path below is written as it stands under `package/git-policy/cli/src/`.

## What the command reads before and after

`mise run //package/git-policy/cli:split:loops` on the branch's base read 105 pairs of target folders
that use each other,
28 of them ended by a change of code and 77 by a placement row,
four loops between files holding 17 of the 2,575 release files,
one loop between target folders holding 110 of the 126 folders the placement data gives the release files,
and one loop between groups of 34 groups,
and it exited 1.
On this change it reads 97 pairs,
28 ended by a change of code and 69 by a placement row,
with those four loops,
that folder loop and that group loop holding the same sets,
and it exits 1.

The eight pairs it reads as gone are:

- `cli/after_commit_work_of_the_service` with `cli/log_lines_of_the_commit_service`
- `cli/copying_ignored_files_into_a_stage` with `cli/making_a_worktree_quickly`
- `cli/finishing_what_an_earlier_commit_service_left_open` with `cli/the_service_program`
- `cli/log_lines_of_the_commit_service` with `cli/pushing_what_the_commit_service_saved`
- `cli/log_lines_of_the_commit_service` with `cli/syncing_files_off_the_waiting_path`
- `cli/making_a_worktree_quickly` with `cli/the_trash_a_worktree_removal_sets_aside`
- `cli/running_git_for_a_transaction` with `cli/starting_git_and_describing_a_run`
- `cli/running_git_push_until_it_ends_or_stalls` with `cli/the_service_program`

No pair is new,
each of them read against the whole graph with the command's own uses and the pairs counted again.

Three further readings stand where they stood.
`mise run //package/git-policy/cli:split:left` prints the same thirteen lines before and after,
round 7's among them,
which reads 2,703 files and 2,640 of 2,703 release files standing at another path than the whole path
their placement names,
and rounds 5,
10 and 11 read the numbers they read on the base.
`mise run //package/git-policy/cli:native:move:every-source-folder -- --dry-run` reads 58 folders,
refuses 2,
names 10 folders its order does not name,
and places 4,026 files with 92 refused,
exactly as it did before,
and the only lines of its output that differ are the nine files' targets,
the five sidecars that follow their subjects,
and the three index refusals whose own list of target folders gains one name.
The 22 unit test files of `bin/` that read the placement data or the group file pass,
with no case failing.

## The files whose row names another folder now

- `service/earlier_unix_sockets_that_listen.rs`:
  its row named `cli/the_service_program`,
  and names `cli/finishing_what_an_earlier_commit_service_left_open` now.
  The pair its move ends:
  `cli/finishing_what_an_earlier_commit_service_left_open` with `cli/the_service_program`.
  Why it belongs there:
  Its doc names whether a socket of an earlier release's unit listens,
  read from the table of unix sockets,
  which is the look at the machine the receiving folder's sentence names
  before it finishes an earlier program's commits;
  `earlier_service_process_look`,
  in that folder,
  is its user beside the address reader,
  and the folder it leaves is the service program itself,
  which it does not name.
- `service/service_server_land_group_the_batches_left_open.rs`:
  it had no row,
  and the split rule joined `service_server_land_group`'s row,
  which named `cli/the_service_program`;
  its own row names `cli/finishing_what_an_earlier_commit_service_left_open` now.
  The pair its move ends:
  `cli/finishing_what_an_earlier_commit_service_left_open` with `cli/the_service_program`.
  Why it belongs there:
  Its doc names the batches an earlier service left open and which of them this instance finishes,
  drops or holds,
  which is the receiving folder's finishing of what an earlier program accepted and did not save;
  `earlier_service_journal_adopted`,
  in that folder,
  reads its decision words,
  and it uses that folder's own recovery of an open batch.
- `service/service_journal_restored_at_start.rs`:
  its row named `cli/log_lines_of_the_commit_service`,
  and names `cli/pushing_what_the_commit_service_saved` now.
  The pair its move ends:
  `cli/log_lines_of_the_commit_service` with `cli/pushing_what_the_commit_service_saved`.
  Why it belongs there:
  Its doc names the plan of the pushes waiting for a new try,
  which is the receiving folder's retry of a push,
  and it uses `push_retry`'s `PushRetries`;
  the folder it leaves holds the lines that say where time went in a commit,
  which it is not.
- `landing/service_durable_syncs.rs`:
  its row named `cli/syncing_files_off_the_waiting_path`,
  and names `cli/log_lines_of_the_commit_service` now.
  The pair its move ends:
  `cli/log_lines_of_the_commit_service` with `cli/syncing_files_off_the_waiting_path`.
  Why it belongs there:
  Its doc names the syncs one landing of a commit made,
  as its answer states them,
  what each was for and how long it took,
  which is the receiving folder's lines that say where time went in a commit;
  `service_timing_answered_line` and `service_timing_records`,
  in that folder,
  read its figures and its words,
  and the folder it leaves decides where the flushes wait,
  which it does not decide.
- `worktree/worktree_trash_manifest.rs`:
  its row named `cli/making_a_worktree_quickly`,
  and names `cli/the_trash_a_worktree_removal_sets_aside` now.
  The pair its move ends:
  `cli/making_a_worktree_quickly` with `cli/the_trash_a_worktree_removal_sets_aside`.
  Why it belongs there:
  Its doc names what a snapshot's leave-out made and moved,
  with the identity of the trash directory it created and of each directory it renamed into it,
  and the receiving folder's sentence names its manifest;
  `the_names_and_the_manifest_of_the_trash`,
  `worktree_trash_set_aside` and `worktree_trash_own_manifest`,
  in that folder,
  read the manifest type.
- `push/push_without_its_transport.rs`:
  its row named `cli/running_git_push_until_it_ends_or_stalls`,
  and names `cli/pushing_what_the_commit_service_saved` now.
  The pair its move ends:
  `cli/running_git_push_until_it_ends_or_stalls` with `cli/the_service_program`
  (both uses in that direction,
  of `service_push_programs_held_in_memory`,
  start in this file);
  `cli/pushing_what_the_commit_service_saved` still uses,
  and is used by,
  `cli/running_git_push_until_it_ends_or_stalls`.
  Why it belongs there:
  Its doc names the words a service push stops with
  when the transport settings of the command that asked for it are gone,
  which is the receiving folder's push of a landed commit,
  and it builds them from that folder's own push plan;
  the folder it leaves runs one push with its own deadline,
  which this file does not.
- `commit/git_step_failure.rs`:
  its row named `cli/starting_git_and_describing_a_run`,
  and names `cli/running_git_for_a_transaction` now.
  The pair its move ends:
  `cli/running_git_for_a_transaction` with `cli/starting_git_and_describing_a_run`.
  Why it belongs there:
  Its doc names the last Git step of this process that failed,
  with the status it exited with,
  kept until a commit's timing record takes it,
  which is the receiving folder's steps and the timing record it keeps;
  its twin in wording is `transaction_step_durations`,
  in that folder,
  and `transaction_git`,
  there too,
  notes the failure and clears it when another step starts.
  This is the round's closest call:
  the folder it leaves describes a run and its answer,
  and a failed step is a description of what a run did.
- `invocation/external_git_command.rs`:
  its row named `cli/starting_git_and_describing_a_run`,
  and names `cli/running_git_for_a_transaction` now.
  The pair its move ends:
  `cli/running_git_for_a_transaction` with `cli/starting_git_and_describing_a_run`.
  Why it belongs there:
  Its doc names the search Git makes for an executable named `git-<word>` before it looks for an alias,
  and the directory Git runs a word in,
  both answered by read-only Git queries,
  which is the shape the receiving folder's `running_a_read_only_git_query` and `checking_the_real_git_version` have;
  `the_git_command_a_forward_runs`,
  in that folder,
  is its one user.
- `invocation/external_git_command_the_git_dir_the_shell_reads.rs`:
  it had no row,
  and the split rule joined `external_git_command`'s row,
  which named `cli/starting_git_and_describing_a_run`;
  its own row names `cli/running_git_for_a_transaction` now.
  The pair its move ends:
  `cli/running_git_for_a_transaction` with `cli/starting_git_and_describing_a_run`.
  Why it belongs there:
  Its doc names the Git directory Git gives the Git inside a `!` alias's shell,
  and the readings that decide whether it gives one at all,
  which it reads through the file beside it,
  and its own why says it sits beside `alias_run_directory` in a file of its own.

## The files the round left where they were

None.
Each of the nine files passed the round's test:
its own What line names the receiving folder's subject,
and the folder it leaves has a sentence that does not describe what it does.
The two closest calls are written in their entries:
`commit/git_step_failure.rs`,
whose subject is a description of a step that failed,
and the two `external_git_command` files,
whose folder's own why had named one of them as its holding since the map of 2026-11-07.
A later round that reads either of them otherwise is a veto of that row and puts it back.
