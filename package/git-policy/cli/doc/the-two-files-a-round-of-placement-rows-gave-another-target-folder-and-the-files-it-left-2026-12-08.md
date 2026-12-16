# The two files a round of placement rows gave another target folder, and the files it left where they were

Status:
unapproved and non-final.
Only the owner declares completion.
Every row here is the coordinating session's to answer for under the owner's
"Make decisions yourself until after the split.",
and each is open to the owner's veto:
a veto of one move is that file's row put back.

A placement row says which target folder the tool that moves folders will later put a source file in.
No file moved with this round.
The round is `git-policy-cli-two-rows-send-the-conversion-candidate-and-the-push-stop-home-and-two-pairs-end`,
on a branch of that name made from `main` at `ad5822378f`
(`2026-12-08T16:21:14-05:00`),
and it wrote two rows and this page:
no Rust file changed,
no file of `bin/` changed,
no row under `layout-placement/decided/` changed,
and every path below is written as it stands under `package/git-policy/cli/src/`.

The commits:

- `98cd191e42` at `2026-12-08T16:29:57-05:00`,
  `docs(planning): place the conversion candidate in converting_the_main_checkout`;
- `1cf99844e8` at `2026-12-08T16:42:17-05:00`,
  `docs(planning): place the push stop in running_git_push_until_it_ends_or_stalls`;
- `2376bb76d6` at `2026-12-08T16:49:34-05:00`,
  this page;
- `2d1d26353e` at `2026-12-08T16:54:23-05:00`,
  which states the twelve cases of the group record's suite,
  where this page first said ten cases of a planted fault.
  That file lists nine planted faults and adds two more fixture cases,
  so no measurement or row moved with that correction.

The two rows are in `doc/planning/cli-git-source-layout-groups.json`,
under `after_the_reformat.placements`,
in the shape its neighbours have:
the crate,
the folder and the file.

## The rules the rows serve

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

## What the command reads before and after

`mise run //package/git-policy/cli:split:loops` read,
on this branch's tree before the first row and on the tree after the second:

- pairs of target folders that use each other:
  73 before and 71 after;
- of those,
  pairs only a change of code can end:
  19 before and 19 after;
- pairs a placement row can end:
  54 before and 52 after;
- loops between files:
  2 before and 2 after,
  the same sets,
  holding 7 of the 2562 release files;
- the loop between target folders:
  1 before and 1 after,
  holding the same 111 of the 125 folders the placement data gives the release files;
- the loop between groups:
  1 before and 1 after,
  holding the same 35 groups,
  and 1 folder of the graph is in no group of that data;
- release files no placement covers:
  78 on both;
- uses the reading could not follow:
  8 on both;
- the exit status:
  1 on both,
  for the loops that stand.

The two pairs it reads as gone,
and no pair is new,
read against the whole graph with the command's own uses and the pairs counted again:

- `cli/converting_a_linked_worktree` with `cli/converting_the_main_checkout`,
  a row pair whose cut was one file,
  `worktree/worktree_convert_candidate.rs`,
  and whose two directions read 80 and 1 uses before the rows,
  and 85 and 0 once that file moves,
  the five uses the leaving folder's own conversion steps make of it joining the one direction;
- `cli/pushing_what_the_commit_service_saved` with `cli/running_git_push_until_it_ends_or_stalls`,
  a row pair whose cut was one file,
  `push/stop_of_a_push_and_sweep_of_its_locks.rs`,
  and whose two directions read 74 and 3 uses before the rows,
  and 74 and 0 once that file moves.

One standing pair counts two uses fewer than before,
and no standing pair counts more:
`cli/after_commit_work_of_the_service` with `cli/pushing_what_the_commit_service_saved`,
70 uses before and 68 after,
because the two uses `landing/service_work_run_round.rs` makes of the stop's
`reap_abandoned_children` leave that folder's side of the pair when the stop moves.
That landing file stands in `cli/after_commit_work_of_the_service`,
and its new partner `cli/running_git_push_until_it_ends_or_stalls` does not use it back,
so no pair stands between those two folders.

Each row alone was read first on an export of the tree,
with the other row absent,
and each alone reads 72 pairs,
ends its own pair and opens none,
with the same file loops,
folder loop and group loop.

## The files whose row names another folder now

- `worktree/worktree_convert_candidate.rs`:
  it had no row,
  and has the key `worktree_convert_candidate` now.
  Its folder was `cli/converting_a_linked_worktree` by the split rule,
  which joined it to `worktree_convert`'s row because no row of the planning data placed it,
  and is `cli/converting_the_main_checkout` by the row.
  The pair its move ends:
  `cli/converting_a_linked_worktree` with `cli/converting_the_main_checkout`.
  Why it belongs there:
  Its doc reads the worktree a conversion might change,
  from its `.git` file and from the registration that file names,
  and the one file of the other folder that reads it,
  `worktree_convert_inspection.rs`,
  is the first look that decides every reason the conversion must not start,
  which stands in the receiving folder beside the journal and the stage identity the swap records.
- `push/stop_of_a_push_and_sweep_of_its_locks.rs`:
  its row named `cli/pushing_what_the_commit_service_saved`,
  and names `cli/running_git_push_until_it_ends_or_stalls` now.
  The pair its move ends:
  `cli/pushing_what_the_commit_service_saved` with `cli/running_git_push_until_it_ends_or_stalls`.
  Why it belongs there:
  Its doc names the stop of a running push,
  its grace and its kill,
  and the sweep of the lock files a stopped push leaves,
  which is the second half of the receiving folder's sentence,
  "Runs `git push` with its own deadline,
  stops it when it shows no sign of work,
  and runs one push at a time.",
  and that folder's `bounded_push.rs` and `bounded_query_run_of_one_command.rs` are its users.

The mover's dry run places both files by the row now,
and both of their sidecars follow them by the sidecar rule:
the candidate and its tests stand in `converting_the_main_checkout`,
and the stop and its tests stand in `running_git_push_until_it_ends_or_stalls`.

## The files the round left where they were

No file of either cut is left behind:
the command names one file for each pair and both files are the ones these rows move,
so the second list of this round is the pairs it did not take.

Four pairs still name one of these four folders,
and each is another round's:

- `cli/running_git_push_until_it_ends_or_stalls` with `cli/what_happens_when_you_type_a_command`,
  a change of code,
  the loop between files `invocation/entry.rs`,
  `lock/index_writer_forward_after_the_run.rs`,
  and `lock/index_writer_forward_step.rs`;
  the two directions read 1 use each on both arms of this round.
- `cli/after_commit_work_of_the_service` with `cli/pushing_what_the_commit_service_saved`,
  the row that moves `landing/service_claim_renewal.rs`,
  and `landing/service_work_acceptable_records_and_claims.rs`;
  this round leaves the pair standing and counts it two uses fewer.
- `cli/pushing_what_the_commit_service_saved` with `cli/uploading_large_files`,
  the row that moves `lfs/lfs_pre_push.rs` and `lfs/lfs_pre_push_host_key_refusal.rs`;
  this round changes none of its uses,
  which read 5 and 19 on both arms.
- `cli/pushing_what_the_commit_service_saved` with `cli/work_left_for_the_service_to_finish_later`,
  the row that moves `landing/push_record_waiting_for_its_programs.rs` and `push/push_retry_pauses.rs`;
  the two directions read 36 and 4 uses on both arms.

`cli/converting_a_linked_worktree` and `cli/converting_the_main_checkout` name no pair,
after this round.

## What the mover's dry run reads

`mise run //package/git-policy/cli:native:move:every-source-folder -- --dry-run` reads the same tree
before the rows and after them,
and exactly two of its placement lines change on each arm,
the file and its sidecar.
The counts are equal on the two arms:
66 folders read,
3 refused,
0 already at their target,
4 not in this crate,
0 left,
1 unnamed,
4456 files placed,
and 46 files refused,
the same 46 with the same words on both arms.
No file the mover placed before is refused after.
The placed count does not grow,
because both files were placed before:
`worktree_convert_candidate` by the split rule that joined `worktree_convert`'s row,
and the stop by its own row.

## The placement data's own checks

The data loads strictly on both arms,
with a parser that refuses a key written twice and any constant that is not JSON:
1601 placement rows before and 1602 after,
8 top-level keys on both.

`mise run //package/git-policy/cli:test:unit` on the two files of `bin/` that read this data:

- `package/git-policy/cli/bin/the-two-readers-of-the-placement-data-place-every-file-alike.unit.test.ts`
  passed with both rows:
  "places every file in one folder by the README order and by the decided-first order,
  the tree handed over,
  places every file in one folder by the README order and by the decided-first order,
  no tree handed over,
  reads the sources and the decided rows,
  so a reading that reached neither says so".
- `package/git-policy/cli/bin/the-group-of-each-target-folder.unit.test.ts` passed with both rows,
  and its suite is named by the empty text,
  so its own line is printed at the debug level only:
  "holds every target folder of the placement data,
  and names no fault",
  its case that reads this checkout's data,
  its nine cases of a planted fault,
  its case that names the folder a group of one leaves out,
  and its case that reads an untouched fixture as whole,
  twelve cases in all.

`mise run //package/git-policy/cli:split:left` printed the same thirteen lines on both arms,
so round 7 reads no file this round placed as unplaced,
and the lines of rounds 5 and 10 and 11 are equal rather than one higher.
