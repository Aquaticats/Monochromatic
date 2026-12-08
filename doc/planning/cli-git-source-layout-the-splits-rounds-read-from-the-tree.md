# The crate split's rounds, read from the tree

Written on 2026-12-08 by the round that built the command,
unapproved and non-final like every record of this split.

The order of the Git wrapper's crate split is thirteen rounds
(`cli-git-source-layout-target-tree.md`,
section "Next"),
and the measure of progress is against those and nothing else.
What stands here is that measure taken from the tree:
the output of

```sh
# package/git-policy/cli, from the repository's top level
mise run //package/git-policy/cli:split:left
```

at **2026-12-07T21:36:40-05:00**,
on the branch
`feat/git-policy-cli-the-split-s-thirteen-rounds-are-read-from-the-tree-by-one-task-that-exits-zero-only-when-each-reads-done`
at `d7b0e90cac`,
which is its seventh commit with `main` at `d6839cc373` merged in.

This page replaces the hand-written status of `doc/planning/cli-git-source-layout-target-tree.md`,
section "Where each step stands today (2026-11-26)",
which stands unchanged as the history that section's other records cite by its name.
Where this page and that section disagree,
this page is the newer reading of the tree,
and the reason each line reads as it does is on the line itself.

## What the command answered

Three of the thirteen rounds read done.
The whole of its output,
as the task printed it,
with the run's own first and last lines:

```text
[//package/git-policy/cli:split:left] $ node bin/the-crate-split-rounds-left-read-from-the-tree.ts
round 1 split-single-item-moves: done (read 4552 source files; every one of the 5 named changes of step 2 is in the code)
round 2 split-oversized-files: not done (read 4552 source files; 15 files are over the code-line budget, and the linter exited 2 with 1 processing failure: src/native/commit/commit_index_named_worktree_entries.rs, src/native/health/doctor.rs, src/native/health/doctor_filesystem.rs, ...)
round 3 split-loop-breaks: done (read 1 file; package/git-policy/cli/layout-allow-list/file-rule.txt was read and holds 15 entries, none of them a file loop)
round 4 split-call-changes: done (read 4552 source files; 4 call shapes are declared; the after-stop action is a parameter shape this reading cannot name)
round 5 split-libraries-stand-alone: not done (read 260 library files; 320 paths in library files name the program, 0 name a library the order puts below their own, and 3 cannot be placed; 196 name a library the order puts above their own, which the plan lets a library use; first: native/dependent_version/dependent_version_fixture_cases.rs: crate::dependent_version::dependent_version_policy, native/dependent_version/dependent_version_fixture_cases.rs: crate::policy::policy_trigger::Trigger, native/dependent_version/dependent_version_fixture_json.rs: crate::foundation::hexadecimal_of_bytes::hexadecimal_of_bytes, ...)
round 6 split-flat-re-exports: not done (read 4552 source files; 846 re-export lines in 287 files stand outside an index file)
round 7 split-group-into-folders: not done (read 2698 files; 2698 of 2698 release files stand at another path than their placement: native/account_companion/companion_buffers.rs, native/account_companion/companion_calls.rs, native/account_companion/companion_child.rs, ...; 69 old index files and 1785 sidecars are left out, the plan replacing the first and the second following its subject)
round 8 split-byte-tests: not done (read 4552 source files; 104 declarations of a byte test stand in 81 files, package/git-policy/cli/src/native/candidate/blob_batch.rs, package/git-policy/cli/src/native/candidate/candidate_attribute.rs, package/git-policy/cli/src/native/candidate/candidate_batch.rs, ...)
round 9 split-folder-lists-and-links: not done (read 1 file; 945 findings are still tolerated in package/git-policy/cli/layout-allow-list/folder-rule.txt)
round 10 split-test-folders-library: not done (read 1 entry; no manifest stands at package/disposable-test-folders/core-rust/Cargo.toml)
round 11 split-lift-<library>: not done (read 5 entries; 5 of 5 libraries hold no manifest: disposable-test-folders, parallel-work-within-a-budget, dependent-version-bump-check, starting-and-watching-programs, fix-packages-after-copying-a-folder)
round 12 split-test-waits-<folder>: not done (read 4758 files; 771 waits are given no bound in package/git-policy/cli/src/native/source_guard/test_waits_not_yet_bounded.txt)
round 13 split-program-leftovers: not done (read 6 entries; only 0 of 5 libraries stand, so an empty dependency list proves nothing)
thirteen rounds: 3 read done, 10 not done
[//package/git-policy/cli:split:left] ERROR task failed
```

The task's exit status was 1,
which is what it answers while any round reads not done.

## What each line reads, and from where

The predicates live in `package/git-policy/cli/bin/`,
one file for each way a reading is taken
(`the-crate-split-rounds-left-predicates.ts` is the one that asks them all),
and the task is `split:left` of `package/git-policy/cli/mise.toml`.
Every one of them reads the tree,
and none of them reads a merge,
a branch name or a document's sentence.
The plan's placement data is read as a goal and never as a status:
`doc/planning/cli-git-source-layout-groups.json` names the crates,
the target folders and the source folders a finished split has,
and no row of it says whether a file has moved.

- Round 1,
  `split-single-item-moves`:
  the five changes of step 2 that round re-points are somewhere in the crate's code,
  each read by the name the tree spells rather than by the file it sat in,
  because round 7 moves every file again.
- Round 2,
  `split-oversized-files`:
  the repository linter's own `rust/max-lines` findings over the crate's sources,
  taken with the repository's own configuration,
  so the exemptions that keep test files out of the budget are the project's and not this page's.
- Round 3,
  `split-loop-breaks`:
  `layout-allow-list/file-rule.txt` holds no `file-uses` entry.
  Its `index-item` entries are a different finding of the same rule,
  which no step of the plan names.
- Round 4,
  `split-call-changes`:
  the four shapes step 4's call changes left in the code
  (`Finished`,
  `NextCommand`,
  the settings and attributes paths,
  and the step record on the Git context).
  The fifth change,
  the after-stop action a caller builds,
  is a parameter shape with no name of its own in the tree,
  and the line says so instead of letting a reader take it for a reading of all five.
- Round 5,
  `split-libraries-stand-alone`:
  a source file the plan places in a library that names a module the plan places in the program,
  through `crate::`,
  which is how this crate names its own modules at the root.
  The count is narrower than the 51 uses the round-6 record counted,
  because the plan's data places 156 of today's 4,549 sources in a library and places 469 path segments in no one crate:
  the line prints both numbers so a reader can see how much of the relation it measured.
- Round 6,
  `split-flat-re-exports`:
  no `pub use`,
  `pub(crate) use` or `pub(super) use` outside an index file.
- Round 7,
  `split-group-into-folders`:
  no source folder of the plan's own folder table still stands under `src/native`.
- Round 8,
  `split-byte-tests`:
  exactly one file declares a function of the eight names the four one-line byte tests are copied under,
  and it declares at least the four bodies.
- Round 9,
  `split-folder-lists-and-links`:
  `layout-allow-list/folder-rule.txt` holds no entry.
- Round 10,
  `split-test-folders-library`:
  `package/disposable-test-folders/core-rust/Cargo.toml` stands and declares a package.
- Round 11,
  `split-lift-<library>`:
  every library crate the plan's placement data names holds a manifest of its own under `package/<job>/core-rust`,
  so the line does not go stale as a library is added to the order.
- Round 12,
  `split-test-waits-<folder>`:
  the ledger `test_waits_not_yet_bounded.txt` holds no entry and the guard that reads it stands.
  Both are found by name and never by path,
  because round 7 moves every source folder.
- Round 13,
  `split-program-leftovers`:
  the program's manifest keeps its binary,
  its test target and its release profile,
  names none of the libraries as a dependency,
  and every one of those libraries stands,
  because a dependency list that is empty only because no library exists proves nothing.

## What makes a line red

- A predicate that read no file is red whatever it found,
  because a reading that reached nothing proves nothing about the tree it meant to read.
- A predicate whose own tool failed is red,
  and its line says so in words of its own rather than in a finding's,
  so a reader can tell a tool that could not answer from a tree that answered "not done".
  Round 2's line names the one case this matters for:
  the linter exits 2 on this repository because `rust/avoidable-closure` cannot link here,
  so the reading is judged by which rule a processing failure names and by the rule this round counts,
  and not by the exit status alone.
- The command ends nonzero while any line reads not done.

## How each predicate is shown able to fail

`package/git-policy/cli/bin/the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`
makes one fixture tree every round reads done from,
then reads thirteen copies of it with one fault planted in each:
a renamed change,
a file of 301 code lines,
a tolerated file loop,
a deleted command type,
a library file that reaches the program,
a re-export outside an index file,
a placed source folder still standing,
one more copy of a byte test,
a tolerated folder finding,
a library manifest that declares no package,
a wait given no bound again,
and a library the program still depends on.
Each case asserts the rounds that read not done,
by number,
and the unplanted case asserts that all thirteen read done,
so a predicate that could never be red fails its own control.

The fixture is a temporary folder under `~/temp/agent`,
never this checkout,
and the linter reads it through a configuration the fixture supplies,
which enables `rust/max-lines` alone so a case moves one reading and not every rule.

## What this reading does not prove, and what it is not

- It does not prove a round is finished in the sense a person means by finished.
  It proves what its thirteen predicates read,
  and a predicate is a shape of the tree and not a review of the work behind it.
- Round 3 reads done for files and not for the rule's whole subject:
  the plan's own record of 2026-12-07 reads it the same way,
  and the `index-item` entries its allow list still holds are a finding no step of the plan names.
- Round 4 reads four of step 4's five call changes.
  The fifth has no name in the tree,
  and the line says so on every run.
- Round 5 counts the uses the plan's placement data can place,
  which is a smaller relation than the record's own count.
  The line prints how many sources the data places and how many path segments it leaves in no one crate.
- Round 12 counts the waits the crate's own ledger counts.
  A wait the ledger does not name fails that ledger's guard rather than this command,
  so the two are read together.
- No round of the order is closed by this page.
  Issue 6261 is the umbrella and names the whole tree,
  and only the owner declares the split finished.
