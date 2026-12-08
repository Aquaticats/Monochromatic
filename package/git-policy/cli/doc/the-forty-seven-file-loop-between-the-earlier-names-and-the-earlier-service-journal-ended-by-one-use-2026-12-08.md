# The forty-seven-file loop, and the one use that ended it

Unapproved and non-final.
A round on the branch
`refactor/git-policy-cli-the-forty-seven-file-loop-between-the-earlier-names-and-the-earlier-service-journal-is-gone`
ended the largest of the twelve loops between files that
`mise run //package/git-policy/cli:split:loops` printed on `main`,
and the owner declares completion.
The project's decision that such a loop is ended by a change of code,
one commit per loop edge,
stands in the plan's section whose title begins "Round 9's real size:":
that section is in `doc/planning/cli-git-source-layout-target-tree.md`.
The two rules it serves are `AGENTS.md` `LYF` and `LYL`.

Every path this page gives is written from the crate's `src` folder.
The `native/` level left that folder in `9741d0e94d` (2026-12-08T06:06:18-05:00),
so a path written `foundation/...` here stands at `src/foundation/...` now and stood at
`src/native/foundation/...` before that merge.

## The loop, and the use that ends it

The reading of `main` at `9fcaf690cb`,
which the round's brief carries,
prints 12 loops between files,
and the largest holds 47 files and 195 uses among them,
over 103 pairs of files.

The round's own before-reading is of its branch's tip `6e6aee414c`,
which is `main` at `c7f8671769` with that day's merge of `origin/main`:
4,569 source files read and 2,572 of them the build compiles,
and the same 12 loops,
the largest of 47 files and 195 uses over the same 103 pairs.

A script over that reading's own `uses` tried every single pair of files and every pair of pairs,
and two single uses end the loop on their own:

- `foundation/earlier_names_folded_into_current.rs` reads
  `landing/earlier_service_journal_adopted.rs`'s `earlier_journals_in_state`;
- `foundation/kept_names_in_the_git_directories.rs` reads the fold's `fold_kept_names_and_tell`.

The first is the one this round ends.
Taking that use out of the reading's graph leaves no loop among the 47 files.

Those counts are true of the two readings this page names,
and of no later tree:
after the removal of the re-exports outside index files (`c1d16c93bf`,
2026-12-08T07:24:25-05:00) `main` reads 11 loops between files holding 98 of them,
and this branch merged with that `main` reads 10 holding 51.

## What the two names are

`earlier_journals_in_state(state, instance)` is six lines of path joining:
it answers the two folders an earlier release kept its commit service's journals in,
`<state>/cli-git/service/<instance>` and `<state>/cli-git/service`.
It is defined at `landing/earlier_service_journal_adopted.rs:190`,
read in that file at `:186`,
and read outside the loop at `invocation/management_service_settle_earlier_batches.rs:456` and `:559`,
so it keeps its home.

The fold read it once,
at `foundation/earlier_names_folded_into_current.rs:241`,
to tell the look at the earlier program which journals belong to this worktree.

The fold now spells that folder shape a second time,
in `earlier_journals_folder` beside `FoldSurroundings`,
and one control in `landing/earlier_batches_settled_on_request_tests.rs`
holds its answer to `earlier_journals_in_state(state, instance).shared`,
so the two spellings cannot drift apart unread.

## The change

`FoldSurroundings` carries the folder an earlier release kept the journals in,
filled where the fold is asked for and the state folder is known,
and the fold names the two folders of its worktree below that folder,
from the instance it reads.
The two paths cannot stand in one surroundings value:
one value serves the fold of both Git directories of a worktree,
whose instances differ.

The direction the pair already has stays:
landing uses foundation's fold,
and the fold lands in no other file of that loop.

## How the change was proved

The command was run before and after the change,
and the two `--json` readings compared by a script that reads nothing else:

- the after-reading of the branch's tip `e1edad81e7` reads 4,572 source files,
  2,574 of them the build compiles,
  and prints 11 loops between files holding 56 of them,
  where the before-reading prints 12 holding 103;
- the 47-file loop of the before-reading is gone,
  no other loop's set of files changed,
  and no loop appeared that the before-reading did not print;
- no loop of the after-reading holds any of the 47 files,
  and the fold writes 27 uses,
  none of them to a file of that loop.

The script is `compare-the-loops-before-and-after-2026-12-08.ts`,
and the readings are `loops-before-the-change-on-the-merged-tree-2026-12-08.json` and
`loops-after-the-change-merged-tip-e1edad81e7-2026-12-08.json`,
kept in the round's scratch folder,
which expires a day after its last change.

`FoldSurroundings::state_dir` became `FoldSurroundings::earlier_journals_folder`,
so the list beside `source_guard/nothing_becomes_nameable_from_outside_tests` follows it:
it takes the new name and drops the old one.
The control was red on that line before the list moved,
and green after,
each run kept as a log in the round's scratch folder.

## What this round did not do

- The plan names a move this round does not make:
  `doc/planning/cli-git-source-layout-target-tree.md` gives
  `earlier_journals_in_state` and `EarlierJournals` to `wrapper_names_old_and_new`
  (its section "What the scan found,
  and the named changes it needs"),
  and the coordinating session ruled that the move stays unmade,
  because the control above makes the second spelling safe.
- No file is added,
  so the placement data takes no row,
  and no rule of it was changed.
- The crate publishes nothing it did not publish before:
  one published field changed its name,
  and the list beside the surface control follows it.
- Nothing here is test-gated:
  all 47 files are files the release build compiles,
  so the little the release reads of tests is unchanged.
