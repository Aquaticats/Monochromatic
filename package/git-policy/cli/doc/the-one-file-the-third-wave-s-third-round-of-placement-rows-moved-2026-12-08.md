# The one file the third wave's third round of placement rows moved

Status:
unapproved and non-final.
Only the owner declares completion.
The row here is the coordinating session's to answer for,
under the owner's "Make decisions yourself until after the split.",
recorded at `2026-12-07T19:20:04-05:00`,
in `doc/planning/cli-git-source-layout-target-tree.md:7070` to `:7071`,
and it is open to the owner's veto:
a veto is that file's row put back.

A placement row says which target folder the tool that moves folders will later put a source file in.
This round wrote one row and this page:
no file moved,
no Rust file changed,
no file of `bin/` changed,
and every path below is written as it stands under `package/git-policy/cli/src/`.
The row is in `doc/planning/cli-git-source-layout-groups.json`,
under `after_the_reformat.placements`,
in the shape its neighbours have:
the crate,
the folder and the file.

## The rule the row serves

- The package's own rule `LYL`,
  at `AGENTS.md:1239` to `:1241`:
  "Two source folders never use each other,
  and the package's lint fails when a folder's `uses/` folder of links and its code disagree."
- The plan's decision at `2026-12-07T22:39:43-05:00`,
  at `doc/planning/cli-git-source-layout-target-tree.md:8434` to `:8435`:
  "A pair of folders whose files share no file loop is ended by a placement row,
  which costs a move of that file and no change of code."
- The order a placement is read in,
  at `package/git-policy/cli/layout-placement/README.md:15` to `:19`:
  "Under `after_the_reformat` it holds `placements`,
  one row for each module it knows:
  the crate,
  the target folder and the file name."
  A row is read before the split rule,
  so a file the split rule places today needs a row of its own to stand anywhere else.
  The top-level `target` map of the same file is the record of 2026-11-07,
  and the `_note` beside `placements` says its keys "are left as they were;
  placements is what today's modules resolve to",
  so a row written there would place no file.

## What the command reads before and after

`mise run //package/git-policy/cli:split:loops` read 85 pairs of target folders that use each other,
on `main` at `620d0bfc19`:
20 of them ended by a change of code and 65 by a placement row,
three loops between files holding 11 of the 2575 release files,
one loop between target folders holding 110 of the 126 folders the placement data gives the release files,
one loop between groups holding 34 groups,
78 release files no placement covers,
and 8 uses it could not follow,
and it exited 1.
With this row it reads 84 pairs,
20 ended by code and 64 by a row,
with those three file loops and those two other loops holding the same sets,
and the same 78 files and 8 uses,
and it exits 1 for the loops that stand.

On the tree this branch holds,
where `main`'s `1b61e2b2dd` has merged,
the same command reads 85 pairs without the row and 84 with it,
the same pair gone and none new,
three loops between files holding 11 of the 2577 release files,
one loop between target folders holding 111 of the 126 folders,
and one loop between groups holding 35 groups,
all four readings equal on the two arms.

The pair it reads as gone:
`cli/pushing_what_the_commit_service_saved` with `cli/the_service_program`.
No pair is new,
read against the whole graph with the command's own uses and the pairs counted again.

The mover's dry run placed the file before the row at this path,
by the split rule,
which joined the row of `service_server` because no row of the planning data placed it:
`the_background_commit_helper/the_service_program/service_server_start_by_the_wrapper.rs`.

## The row it wrote

- `service/service_server_start_by_the_wrapper.rs`,
  which had no row and has the key `service_server_start_by_the_wrapper` now,
  whose folder was `cli/the_service_program` by the split rule,
  and is `cli/asking_the_commit_service_to_save_a_commit` by the row.
  The pair its move ends:
  `cli/pushing_what_the_commit_service_saved` with `cli/the_service_program`.
  The one use that runs from the push folder to the service program's folder is
  `push/auto_push_trigger.rs` to `service/service_server_start_by_the_wrapper.rs`,
  the item `start_the_server_of`,
  named on the file's `use` line at `push/auto_push_trigger.rs:69`,
  and called at `push/auto_push_trigger.rs:193`;
  the other 16 uses run from the service program's folder to the push folder,
  and they stay.
  Its What line,
  at `service/service_server_start_by_the_wrapper.rs:1` to `:4`:
  "What:
  Makes a worktree's commit service exist when nothing answers at its address:
  one command starts it,
  and every other command of the same worktree waits for the one that is starting it."
  The receiving folder holds,
  at `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json:379`:
  "Asks the background commit service to save a commit,
  starting the service first when nothing answers."
  Why it belongs there:
  the file's whole subject is the start a command makes when no service answers,
  which is that sentence's second half,
  and the file's own Why names one exclusive publication,
  so that two commands never start two services,
  which is the asking side's concern and not the service's own work;
  the folder it leaves holds the server itself,
  its connections,
  its work loop and its landings,
  and this file is the command that makes the server exist,
  not the server.
  The receiving folder already names the same item once,
  at `landing/held_push_release_wakes_the_service.rs:44` and `:182`,
  so the folder that asks for a start is where the step that starts it is read from.

## What the mover's dry run reads

The mover's dry run,
`mise run //package/git-policy/cli:native:move:every-source-folder -- --dry-run`,
reads the same tree twice,
once with the data of `main` at `1b61e2b2dd` and once with the row,
and exactly two of its 4487 placement lines differ,
the file and its sidecar `service_server_start_by_the_wrapper_tests.rs`,
which follows it by the sidecar rule.
The file was placed by the split rule,
which joins `service_server`'s row,
at `the_background_commit_helper/the_service_program/`;
it stands at `asking_the_commit_service_to_save_a_commit/` by this row.
Every other line is equal on the two arms:
66 folders read,
2 refused,
0 already at their target,
4 not in this crate,
0 left,
2 unnamed,
47 files refused,
and none of the four other modules whose name begins `service_server_start_` moves,
because the split rule still joins each of those names to `service_server`,
the longest placed module name that begins each of them.

The placement data's own check,
`package/git-policy/cli/bin/the-two-readers-of-the-placement-data-place-every-file-alike.unit.test.ts`,
passes in both of its cases with the row:
the two readings of the data place every file in one folder,
by the README's order and by the order that reads the decided rows first.

## What stands after this round

Six pairs of target folders still name `cli/asking_the_commit_service_to_save_a_commit`,
the group this round's row moves a file into.
One of them a change of code ends,
and five a placement row ends.
None of them is this round's,
because this round holds one decision and writes no Rust,
and the cut of each is named here,
so the round that takes it needs no second reading:

- with `cli/what_happens_when_you_type_a_command`:
  a change of code,
  the loop between files `invocation/action.rs`,
  `lock/index_writer_forward.rs`,
  `merge/merge_second_pass_worktree_watch.rs`,
  and `merge/pull_isolation.rs`.
- with `cli/checking_the_repository_link`:
  `landing/service_route.rs`.
- with `cli/the_hidden_second_git_folder`:
  `shadow/shadow_create.rs`.
- with `cli/the_commit_command`:
  `commit/commit_reach_trace.rs`,
  and `commit/commit_timing_submit.rs`,
  and the first of the two is the file an earlier round of rows read,
  declined and named for the session,
  because its own doc puts it beside the record that writes it,
  which now stands in the commit command's folder.
- with `cli/landing_commits`:
  `landing/service_land_settings.rs`,
  `landing/service_object_questions_left_to_git.rs`,
  and `landing/side_reference_written_here.rs`.
- with `cli/the_service_program`:
  `service/service_client_connect_within_a_bound.rs`,
  `service/service_client_listen_and_ask_to_retire.rs`,
  and `service/service_client_listen_and_ask_to_retire_write_within.rs`;
  this row leaves it standing,
  and the pair's two directions read 14 and 9 uses before the row,
  and 29 and 8 after.

The other 78 pairs the command prints are no part of this round,
and its own line for each names the files or the loop that would end it.
