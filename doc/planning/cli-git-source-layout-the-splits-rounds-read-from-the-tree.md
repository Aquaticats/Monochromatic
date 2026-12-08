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

at **2026-12-07T23:14:49-05:00**,
on the branch
`fix/git-policy-cli-the-split-s-command-reads-a-sidecar-or-an-old-index-file-left-behind-and-a-list-with-no-lifted-library-as-not-done`
at `e744ae7170`,
which is the round that closes five places a line could read done while its round was not finished,
with `main` at `b3d06ae037` merged in.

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
round 1 split-single-item-moves: done (read 4564 source files; every one of the 5 named changes of step 2 is in the code)
round 2 split-oversized-files: not done (read 4564 source files; 15 files are over the code-line budget, and the linter exited 2 with 1 processing failure: src/native/commit/commit_index_named_worktree_entries.rs, src/native/health/doctor.rs, src/native/health/doctor_filesystem.rs, ...)
round 3 split-loop-breaks: done (read 1 file; package/git-policy/cli/layout-allow-list/file-rule.txt was read and holds 15 entries, none of them a file loop)
round 4 split-call-changes: done (read 4564 source files; 4 call shapes are declared; the after-stop action is a parameter shape this reading cannot name)
round 5 split-libraries-stand-alone: not done (read 267 library files; 320 paths in library files name the program, 0 name a library the order puts below their own, and 4 cannot be placed; 201 name a library the order puts above their own, which the plan lets a library use; first: native/dependent_version/dependent_version_fixture_cases.rs: crate::dependent_version::dependent_version_policy, native/dependent_version/dependent_version_fixture_json.rs: crate::foundation::hexadecimal_of_bytes::hexadecimal_of_bytes, native/dependent_version/dependent_version_fixture_output.rs: crate::dependent_version::dependent_version_policy::DependentFinding, ...)
round 6 split-flat-re-exports: not done (read 4564 source files; 846 re-export lines in 287 files stand outside an index file)
round 7 split-group-into-folders: not done (read 2698 files; 28 of 2698 release files have no placement: native/reading_what_a_commit_would_save/putting_corrected_files_into_the_private_index/putting_corrections_into_the_private_index.rs, native/running_every_check_in_order/running_policies_and_settling_their_corrections/content_offered_to_policies.rs, native/running_every_check_in_order/running_policies_and_settling_their_corrections/events_of_a_policy_pass.rs, ...; 2670 stand at another path than the one they do have; 1787 sidecars were read: 0 name no subject a file of their folder names, 26 follow a subject whose own place the reading cannot follow, 1564 stand at another folder than their subject's placement, and 2 stand where the program manifest names them; 79 of the 79 old index files stand in a folder the move has emptied: native/account_companion/mod.rs, native/candidate/mod.rs, native/checkout_boot_units/mod.rs, ...; the placement data gives a group to 77 target folders of the program and names none for 37, so a program file in one of those 37 was compared with its folder below its crate and with no group above it)
round 8 split-byte-tests: not done (read 4564 source files; 104 declarations of a byte test stand in 81 files, package/git-policy/cli/src/native/candidate/blob_batch.rs, package/git-policy/cli/src/native/candidate/candidate_attribute.rs, package/git-policy/cli/src/native/candidate/candidate_batch.rs, ...)
round 9 split-folder-lists-and-links: not done (read 1 file; 968 findings are still tolerated in package/git-policy/cli/layout-allow-list/folder-rule.txt)
round 10 split-test-folders-library: not done (read 1 entry; no manifest stands at package/disposable-test-folders/core-rust/Cargo.toml)
round 11 split-lift-<library>: not done (read 5 entries; 5 of 5 libraries hold no manifest: disposable-test-folders, parallel-work-within-a-budget, dependent-version-bump-check, starting-and-watching-programs, fix-packages-after-copying-a-folder)
round 12 split-test-waits-<folder>: not done (read 4771 files; 771 waits are given no bound in package/git-policy/cli/src/native/source_guard/test_waits_not_yet_bounded.txt)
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
  When the linter itself failed,
  the line says the count is unknown and never that no file is over the budget:
  the second is a claim the tool never made.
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
  every release file stands at the whole path its placement names,
  which is the path the plan's step 7 writes
  (`doc/planning/cli-git-source-layout-target-tree.md`,
  "Move order"):
  the crate,
  the group above its folder where the placement data gives the folder one,
  the folder,
  and the file name the move gives it.
  The groups come from the data's own map under `after_adopted_crates.program_groups`,
  and a folder the map does not name is compared with its folder below its crate,
  which the line says with the count of such folders and not by inventing a group.
  Two kinds are read apart:
  a sidecar reads in place only when it stands beside its subject,
  in the folder and crate its subject's placement names,
  and its subject is the file that names it,
  which the plan gives in one sentence:
  "The `#[path = "..."]` line in the subject is the only place that names it."
  A sidecar whose subject no file of its folder names is counted apart and keeps the line not done,
  and a test target root reads where the program's manifest names it,
  so the sidecars of `native_binary` follow it.
  An old folder index file is left behind when the folder it indexes holds no file that stands in place,
  which is the plan's sentence
  "The old folder `mod.rs` files and the old `lib.rs` are replaced by the new index files."
  The line prints how many sidecars and how many old index files it read,
  and how many of each stand elsewhere.
- Round 8,
  `split-byte-tests`:
  exactly one file declares a function of the eight names the four one-line byte tests are copied under,
  and it declares at least the four bodies.
- Round 9,
  `split-folder-lists-and-links`:
  `layout-allow-list/folder-rule.txt` holds no entry.
- Round 10,
  `split-test-folders-library`:
  `package/disposable-test-folders/core-rust/Cargo.toml` stands and declares a package,
  and the list of lifted libraries names the libraries the plan lifts.
- Round 11,
  `split-lift-<library>`:
  every library the list of lifted libraries names holds a manifest of its own under `package/<job>/core-rust`,
  so the line does not go stale as a library is added to the order.
  The list is `layout-placement/the-libraries-the-split-lifts.json`,
  read once by the three rounds that ask it,
  and a list that is missing,
  is not JSON,
  or names no lifted library makes all three read not done with that reason.
- Round 12,
  `split-test-waits-<folder>`:
  the ledger `test_waits_not_yet_bounded.txt` holds no entry and the guard that reads it stands.
  Both are found by name and never by path,
  because round 7 moves every source folder.

A note written on 2026-12-08:
  the ledger is a folder of files now,
  `source_guard/test_waits_not_yet_bounded/`,
  one `.txt` file for each source folder,
  and round 12 counts the entries of every file of it,
  so the file named above and in the command's output above stood where the folder stands
  (see `package/git-policy/cli/doc/the-ledger-of-unbounded-test-waits-is-one-file-for-each-source-folder-2026-12-08.md`).
- Round 13,
  `split-program-leftovers`:
  the program's manifest keeps its binary,
  its test target and its release profile,
  names none of the libraries as a dependency,
  and every one of those libraries stands,
  because a dependency list that is empty only because no library exists proves nothing.
  The libraries it asks about are the ones the list names,
  and a list it cannot read keeps it not done with the reason rather than ending the command.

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
- A round that reads the list of lifted libraries is red with the list's own refusal when the list is missing,
  is not JSON,
  or names no lifted library,
  and the command prints all thirteen lines and exits 1 instead of ending on an uncaught error.
- Round 7 counts its two kinds apart from the release files:
  a sidecar whose subject no file of its folder names,
  a sidecar whose subject the reading cannot follow to a place,
  and an old index file in a folder the move has emptied each keep the line not done,
  and the line names which of the three it found.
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

The five places a line could read done while its round was not finished have their own cases in the same file,
and each of them fails by name on the code before the round that closed it:
a sidecar nothing in its folder names,
a sidecar beside a test target that nothing names,
a program file under a folder of the right name in another group,
an old index file in a folder the move emptied,
the list of lifted libraries that names no library,
that is not JSON,
and that is missing,
round 7's count of sidecars and old index files,
its sentence about the folders the data does not group,
and round 2's line when the linter itself failed.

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
- Round 7 reads a sidecar's subject from the lines that name it,
  a `#[path]` line or an index file's `mod` line,
  and never from the name a sidecar carries:
  a sidecar whose subject the plan's data cannot place is counted apart,
  and the line says how many it counted,
  so a reader sees what the count does not cover.
  A test target root is read where the program's manifest names it,
  which is the tree's own statement of where that target stands rather than a goal the plan sets.
  A folder the placement data gives no group is compared with its folder below its crate,
  which the line says with the count of such folders.
- Round 12 counts the waits the crate's own ledger counts.
  A wait the ledger does not name fails that ledger's guard rather than this command,
  so the two are read together.
- No round of the order is closed by this page.
  Issue 6261 is the umbrella and names the whole tree,
  and only the owner declares the split finished.
