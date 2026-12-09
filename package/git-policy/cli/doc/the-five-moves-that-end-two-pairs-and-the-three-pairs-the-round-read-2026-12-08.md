# The five moves that end two pairs of the wrapper's folders, and the three pairs the round read

Unapproved and non-final:
this page is the record of one round's work,
and only the project's owner declares work complete.

STACKED ON `origin/refactor/git-policy-cli-the-work-item-s-own-words-leave-the-after-commit-folders-and-four-pairs-end` AT `18cdf674d8064049346a5255b95ebee4308e1bae`,
WHICH HAD NOT MERGED when this page was written.

The round is `git-policy-cli-five-items-move-to-the-files-of-the-folders-that-need-them-and-three-pairs-of-folders-stop-using-each-other`,
and its worktree is the one of that name under `.claude/worktrees/`.
Its full report,
with every log it names,
is in the run's scratch folder,
`~/temp/agent/git-policy-cli-five-items-move-to-the-files-of-the-folders-that-need-them-and-three-pairs-of-folders-stop-using-each-other-scratch/keep/report.md`.

## What the round found

`main` did not hold the tree the brief was written against.
Two rounds merged between the brief and the round:
`644f3ac218` moved sixteen items and deleted three files,
and `a04a59f34c` took the tracing layer.
Three of the brief's premises were already false at its own base:

- the held push record's `Verdict` was not in `landing/held_push_holder_and_verdict.rs`,
  a file `644f3ac218` deleted;
  it stands at `transaction/transaction_owner.rs:319`,
  and its `Holding` beside it at line 379,
  so the brief's second move had nothing left to do;
- the pair `cli/naming_the_service_of_one_worktree` with `cli/pushing_what_the_commit_service_saved` had already ended,
  by the round whose merge is `9c1d42ccfc`;
- the counts the brief quotes for `mise run //package/git-policy/cli:split:loops`
  (92 pairs,
  four loops between files,
  a folder loop of 110,
  a group loop of 34) are its older base's.
  The round's base read 69 pairs,
  two loops between files holding 7 files,
  one folder loop of 111 and one group loop of 35.

## The five moves, each by the rule that took it

- `is_held`,
  into `landing/service_scratch_abandonment.rs` (commit `bdbcf574e7`).
  Rule:
  an item one file reads goes to its reader.
  The record it reads,
  `HeldSends` and the `HELD` lock,
  moved with it so that it needs nothing from the folder it leaves.
  The control:
  `cli/landing_commits`' uses of `cli/the_service_program` fall from 9 to 8,
  no pair ends.
  Its own mend is `aed8a7871e`:
  the collection's call and a third reader's import still named the old path.
- the held push record's `Verdict`:
  no commit,
  because a merged round had already moved it.
- `WatchedRepositories` and `watched_repositories`,
  into `service/service_files_of_a_stopped_instance_journal_entries.rs` (commit `97b1c7ad00`).
  Rule:
  an item one file reads goes to its reader.
  They still need `WATCH_EXTENSION`,
  `decode` and `read_file` of the folder they leave,
  and `notes_of` of the file they leave,
  so the pair the brief expected them to end STOOD after this commit,
  as the log of that commit's control shows;
  the round's fourth move is what ends it.
- the instance-naming group,
  into the new file `service/the_name_a_worktrees_service_instance_answers_to.rs`
  (commit `244f5b40f3`).
  The folder is named `the_name_a_worktrees_service_instance_answers_to` and not the brief's
  `making_the_name_a_worktrees_service_instance_answers_to`,
  because it holds the name itself with the hash and the length and the error that make it,
  and the other target folders are named for what they hold.
  Rule:
  functions that do work and that several folders call move together into a folder of their own,
  when that folder uses neither folder of the pair.
  What moved:
  `instance_of`,
  `try_instance_of`,
  the private `instance_named_by`,
  `digest_of_bytes`,
  `INSTANCE_LENGTH`,
  `struct GitDirUnreachable` and the two FNV constants.
  The new file uses only `std`,
  so it needs nothing from the file it leaves and opens no pair.
  Its control:
  `cli/after_commit_work_of_the_service` with `cli/naming_the_service_of_one_worktree` and
  `cli/landing_commits` with `cli/naming_the_service_of_one_worktree` are gone,
  and 69 pairs fall to 67 with none new.
- the new folder's rows (commit `91a15702de`):
  one `placements` row in `doc/planning/cli-git-source-layout-groups.json`,
  one `target_folders` row under the shelf
  `the_background_commit_helper` in `layout-placement/the-group-of-each-target-folder.json`,
  its name among that shelf's `children`,
  and the sentence "Makes the name one worktree's commit service instance answers to,
  from that worktree's own Git directory,
  and the error a Git directory that cannot be reached gives."
  The group file's own check was red before the row,
  by the line `the target folder cli/the_name_a_worktrees_service_instance_answers_to has no row`,
  and is green after it,
  twelve cases and no failure.

## What the round's own tip reads

`mise run //package/git-policy/cli:split:loops` on the round's own tip,
after `main` at `a04a59f34c` was merged,
read 65 pairs,
two loops between files holding 7 files,
one folder loop of 109 of 126 folders and one group loop of 34 groups,
exit 1.
The round's moves took the pairs from 69 to 67 and opened none.

The whole library target on that tip passed 12573 of 12573;
the whole `source_guard` module 315 of 315,
with its published-name control shown red by name first,
on a ledger with the ten moved lines taken out;
the whole executable target 1567 of 1567.

After the last merge of `main` (at `9d312c7e01`,
the merge commit `ada9002bba`) the same six runs read:

- check,
  exit 0;
- clippy with warnings denied,
  exit 0;
- the whole library target,
  `12574 tests run: 12572 passed (1 slow), 2 failed, 61 skipped`,
  exit 100;
- the whole `source_guard` module,
  `315 tests run: 315 passed, 12320 skipped`,
  exit 0;
- the whole executable target,
  `1568 tests run: 1568 passed (5 slow), 4 skipped`,
  exit 0;
- the format check,
  exit 0.

The two library reds are `main`'s and not this round's:
`repair::package_repair_prewarm_job::tests::the_filling_puts_the_lock_back_as_checked_out`
(`src/repair/package_repair_prewarm_job_tests.rs:1006`) and
`repair::package_repair_prewarm_job::tests::the_filling_publishes_a_clean_copy_and_leaves_the_source_alone`
(same file,
line 902).
Both fail inside the fixture's own `cargo build --offline`,
with `failed to select a version for the requirement 'serde = "^1"'`,
`version 1.0.229 is yanked`,
and both PASSED on this round's own tip,
minutes earlier,
on the FIRST machine (`jh-r1`);
the red run is on the second one (`jh-r2`),
and its log shows the provider's yanked `serde` as the cause.
No file of `repair/` is in this round's diff.

## What is open

- Whether the held push record's `Verdict` belongs in `landing/work_item_holding_the_verdicts_and_the_promotion.rs`,
  the brief's home for it,
  is the data brief's and the session's question;
  this round did not move it again.
- The pair `cli/landing_commits` with `cli/the_service_program` stands on the round's own tip with two uses more than
  its base,
  because the held-request record moved to the landing file;
  the data brief that follows ends that pair.
- The one pair `main` opened at `9d312c7e01`,
  `cli/making_a_clone_of_a_worktree_with_zfs` with `cli/making_a_worktree_quickly`,
  is made of files of `worktree_clone_add_route/` and `worktree/`,
  and this round changed none of them.
