# What the allow list must become for a folder that becomes several folders

Status:
unapproved and non-final.
The section "What proves a line the reader writes" carries the mend of 2026-12-08,
which records a pair for every `missing-link` line and every `link` line beyond the first,
and the sections below it name what that mend leaves as it was.
Written by the round
`git-policy-cli-the-folder-rule-allow-list-rewrites-every-kind-of-line-a-split-folder-touches-with-a-proof`,
on top of
`fix/git-policy-cli-the-every-folder-mover-visits-every-folder-the-data-places-and-asks-a-nested-folder-for-its-own-target`.
Nothing here is a decision:
the round's own report,
in its scratch folder's `keep/report.md`,
carries the logs.

## Where the fourteen moves stand (added 2026-12-08T13:29:48-05:00)

A note of the coordinating session,
which carried this page and the reader to `main` by themselves.
`main` holds this page and the reader,
the folder mover whose Rust modules stand under `package/git-policy/cli.container-tests/src/source_move_*.rs`
with their controls under `package/git-policy/cli.container-tests/tests/source_move_*.rs`.
`main` does not hold the fourteen moves.
They stand on the round's own branch,
`fix/git-policy-cli-the-folder-rule-allow-list-rewrites-every-kind-of-line-a-split-folder-touches-with-a-proof`,
at `9cf0040c09`,
which is not merged:
no build stands behind the moved tree,
and the move of every folder is another round's,
made once on `main` as it then stands.
Every sentence of this page about the moved tree,
the final tree or the fourteen moves speaks of that branch,
and every count of the list after a move is a count on that branch.

## What this page covers

A source folder whose placement rows name several target folders is one folder of the crate today,
and two or more folders tomorrow.
`layout-allow-list/folder-rule.txt` holds a line for every finding the layout rules tolerate,
and every line names at least one folder,
so a split folder makes every one of its lines stale.
This page records what `package/git-policy/cli.container-tests/src/source_move_allow_plan.rs`
and its sibling `source_move_allow_*.rs` modules write for each kind of line,
which of the lines it adds carry a recorded proof and which do not,
and what the fourteen moves of this round measured.

## The list's kinds, and what the reader writes for each

The list held 956 entries at the round's base,
by kind:
`uses` 516,
`missing-link` 323,
`group-file` 62,
`names-group` 34,
`summary-missing` 17,
`link` 3 and `unused-link` 1.
`layout-allow-list/file-rule.txt` holds 14 `index-item` lines,
and no line of it names a folder.

The reader decides whether a line names the moved folder by comparing whole path segments of the line's words:
`link src/worktree_clone_removal_cancel/uses/testing` names `worktree_clone_removal_cancel`,
and is no line of the folder `worktree`.
Before that rule,
a moving `worktree` rewrote and deleted lines of `worktree_clone_removal_cancel`,
which is a different folder.

For a line whose words do name the folder:

- A `uses` line whose first end is the folder becomes one line per target folder the use reaches,
  and a line whose second end is the folder becomes one line per target folder that the first end's files reach.
- A `missing-link` line becomes one line per target folder
  whose files name the folder in the rewritten text
  and whose link the move has not written,
  and every line beyond the first carries the file pair that proves the use it records (see the next section).
  One whose link the move wrote is deleted,
  because its finding is gone.
- A `link` line under the moved folder becomes one line per target folder whose files use its entry,
  and every line beyond the first carries the file pair that proves the use it records too.
  A `link` line naming a folder the move does not touch stands as it is,
  and `unused-link` lines under the moved folder are deleted.
- A `group-file` line is deleted when its file leaves the group folder,
  and kept when the file stays.
- A `names-group` line becomes one line per target folder whose files name the group.
  A file names a group only when a path segment of it is the group's own module,
  or a file standing directly in it;
  a child folder's segment belongs to that folder,
  not to the group.
- A `summary-missing` line becomes one line per target folder whose files the summary reaches,
  and the line names the shelf or the entry the target folder's files land under (`entryOf`),
  not the folder alone.

## What proves a line the reader writes

The plan asks a file pair for every line a move adds:
the files that make the use,
and the same use in the tree before the move.

The `uses`,
`names-group` and `summary-missing` lines the reader adds each carry that pair:
a file of the folder or of a target folder that names the used folder,
and the file that stood at the old path.
The move's report prints the pair for each of them (`used by ... stood at ...`),
the refusal of an added line without both proofs covers them,
and the tests hold them to the fixture's own files.
The first line of a `uses` split takes the old line's place and is reported under `renamed`,
and the reader writes it only for a target folder whose files make the use.

A `missing-link` line and a `link` line beyond the first are the exception,
and they carry their pair since 2026-12-08,
which is the mend `proved_allow_lines` makes in `package/git-policy/cli.container-tests/src/source_move_allow_proof.rs`.
The code writes them under the same condition,
that a file of the target folder names the folder and that the move has not written the link.
The pair is the one `useProof` reads for a `uses` line:
the file of the other folder that made the use,
and the moved file it named.
For a `link` line of a folder other than the moved one,
the pair is the moved files whose text names the entry.
In the fourteen moves 488 old `missing-link` lines became 1203,
which is 715 beyond the first,
and none of the 715 carries a pair,
because those moves were made before the reader recorded one.
The plan's rule stands for every line the reader adds,
the refusal of an added line without a pair now covers these lines,
and a line no reading proves is reported with an empty pair and refused by name rather than written.

The proof is read from the source text of the moved files and of the crate:
`use` trees,
`crate::<modulePath>::<module>` paths and `super::<module>` paths,
plus the names the old index re-exported,
which is how a file names a folder without naming a module of it.

## The two mends a real run needed

The fourteen moves were run once,
and the list they wrote could not be read,
and the crate's module tree could not be completed.
Two mends followed,
each with its own control:

- A line is held once.
  Two old lines can empty into one new line,
  and a split can write a line the list already holds.
  The pre-mend list of 2726 entries held 311 lines that repeat another,
  and the allow list's own reader refuses a list that names one thing twice
  (`Line <n> repeats the entry <line> that an earlier line already holds.`).
  Log `57` is that refusal on the pre-mend list;
  log `58` is the same tree and the same command on the mended list,
  which parses and reaches the layout rules.
- A `#[path]` follows its file.
  An attribute names a sibling by its bare file name,
  which resolves inside the attribute's own folder.
  Two files of one folder can land in two target folders,
  and then the bare name points at nothing:
  `fix_packages_after_copying_a_folder/repairing_installed_packages/package_repair_cargo.rs` named
  `package_repair_cargo_hand_over.rs`,
  which landed in `the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/`,
  and `extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_trash.rs` named
  `worktree_trash_set_aside_entries.rs`,
  which landed in `extra_working_folders_for_one_project/the_trash_a_worktree_removal_sets_aside/`.
  The layout rules then could not complete the crate's module tree.
  Each moved file's `#[path]` values are now written relative to the folder the attribute's own file lands in.

## The moves this page's numbers come from

Fourteen source folders,
each in its own commit,
on top of the base round's mover:
`candidate`,
`foundation`,
`command`,
`config`,
`conflict`,
`landing`,
`lfs`,
`worktree`,
`process`,
`merge`,
`repair`,
`service`,
`shadow`,
`transaction`.

Every one of them was accepted,
and `git status --porcelain` held no path after each commit.
The list grew,
in that order,
from 956 to 965,
1336,
1376,
1384,
1389,
1650,
1654,
1929,
1977,
2037,
2050,
2275,
2285 and 2373,
and no entry of it repeats another after any move.
The moves renamed 1820 file paths and rewrote 1063 list lines in place,
wrote 800 new lines (764 `uses`,
32 `names-group` and 4 `summary-missing`,
each with its file pair),
and deleted 26 lines (13 `missing-link`,
12 `uses` and 1 `summary-missing`).
The 1063 lines rewritten in place include 488 `missing-link` lines that became 1203,
and the 715 beyond the first of each are in none of the counts of added lines above,
each without a pair,
because the reader that made those moves recorded none.
A move made after 2026-12-08 records the pair of every one of them,
and the fourteen moves above were not made again.

The list at the final tree holds 2373 entries:
`uses` 1232,
`missing-link` 1009,
`group-file` 62,
`names-group` 50,
`summary-missing` 16,
`link` 3 and `unused-link` 1.

## Which lines of the base list this round touched

Of the 501 base `uses` lines whose second end is a folder the placement data splits,
287 name one of this round's fourteen folders at an end;
of the 320 `missing-link` lines of that shape,
209 do.
Those 496 lines are the far-end rewrites the fourteen moves made,
and each move's own report names the lines it wrote.

## What the rules say about the moved tree, and what is open

The same command,
`monochromatic-lint package/git-policy/cli/src/lib.rs`,
on the two trees:

- Base tree (`6f2dfd8d49`,
  log `53`):
  54 `rust/folder-uses-links`,
  14 `rust/file-order-in-folder`,
  0 list entries reported as tolerating nothing,
  9 and 10 markdown breaks,
  1 processing failure,
  exit 2.
- Final tree (log `52`):
  1788 `rust/folder-uses-links`,
  196 `rust/file-order-in-folder`,
  1104 list entries reported as tolerating nothing,
  66 and 10 markdown breaks,
  1 processing failure,
  exit 2.

The 1104 dead entries are this round's open defect,
and the round does not claim them fixed.
What is measured about them:

- 1004 of them name a folder that holds no `uses/` folder on disk.
  A split sends the moved folder's own `uses/` folder to one target folder only,
  and the other target folders stand with no links,
  so the rules read their uses differently from the text the reader proved against.
- 173 of them are proved only by a file a `#[cfg(test)]` declaration includes (`shadow_links_tests.rs` and its kin),
  and the rules' module tree holds no such file.
- 931 are proved by a file outside such a declaration,
  and the rules still find no use for the pair;
  that remainder is not explained here.

The other direction stands too:
675 uses of the moved tree have no line at all (the base tree had 54),
which is a use the split created between two target folders of one former folder.

None of this is the line rewriting:
each `uses`,
`names-group` and `summary-missing` line the reader added names a file pair that made the use stand,
and the pair is printed,
and the `missing-link` and `link` lines beyond the first carry theirs since the mend of 2026-12-08.
It is the rules' attribution of a use to a folder that this round did not reconcile.

## What was not verified

- No `cargo build`,
  `cargo check` or `cargo nextest` run stands behind the moved tree:
  the moves rewrite paths and `#[path]`s,
  and only the layout rules' module tree read the result.
- The 47 broken `uses/` links the rules report are no defect this round fixed.
  One of them is `src/checkout_propagation/uses/starting_git_and_describing_a_run`,
  which points at `../../foundation`,
  a folder the `foundation` move took away.
- `mise run //package/git-policy/cli:lint:oxlint` fails on the whole package at its own baseline,
  counting 633 errors and 1207 warnings before this round touched anything,
  and one file this round did not edit (the placement module,
  now `package/git-policy/cli.container-tests/src/source_placement.rs`,
  moved 2026-12-22 in `7c83fe020df`)
  carried 96 errors and 194 warnings by itself.
