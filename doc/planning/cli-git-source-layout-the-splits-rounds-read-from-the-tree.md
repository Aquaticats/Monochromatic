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

at **2026-12-08T05:50:47-05:00**,
on the branch
`fix/git-policy-cli-the-split-s-command-reads-round-7-s-whole-path-from-the-group-file-and-hands-the-tree-to-the-placing`
at `8a6afcb3a6`,
which is the round that makes round 7's line read the whole path after the move from the project's own file
of each target folder's shelf,
with `main` at `92e94dcd93` merged in,
and the reading of a file another file declares with a `#[path]` line stands beside it.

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
round 1 split-single-item-moves: done (read 4572 source files; every one of the 5 named changes of step 2 is in the code)
round 2 split-oversized-files: not done (read 4572 source files; 19 files are over the code-line budget, and the linter exited 2 with 1 processing failure: src/native/health/doctor.rs, src/native/health/doctor_filesystem.rs, src/native/health/doctor_zfs_route/mod.rs, ...)
round 3 split-loop-breaks: done (read 1 file; package/git-policy/cli/layout-allow-list/file-rule.txt was read and holds 14 entries, none of them a file loop)
round 4 split-call-changes: done (read 4572 source files; 4 call shapes are declared; the after-stop action is a parameter shape this reading cannot name)
round 5 split-libraries-stand-alone: not done (read 280 library files; 1920 paths in library files (crate::1671, super::240, self::9, a crate name::0), of which 726 are entries of a brace list: 346 name the program (crate::341, super::4, self::1, a crate name::0), 6 name a library the order puts below their own (crate::5, super::1, self::0, a crate name::0), and 9 cannot be placed (crate::6, super::3, self::0, a crate name::0); 222 name a library the order puts above their own, which the plan lets a library use (crate::214, super::8, self::0, a crate name::0), and 1337 name the file's own crate, which is not counted (crate::1105, super::224, self::8, a crate name::0); the reading looked in package/git-policy/cli/src or in a lifted library's package under package/<job>/core-rust/src; first: native/dependent_version/dependent_version_fixture_cases.rs: crate::dependent_version::dependent_version_policy::Candidate, native/dependent_version/dependent_version_fixture_cases.rs: crate::dependent_version::dependent_version_policy::CandidateChange, native/dependent_version/dependent_version_fixture_cases.rs: crate::dependent_version::dependent_version_policy::DependentRequest, ...)
round 6 split-flat-re-exports: not done (read 4572 source files; 319 re-export lines in 138 files stand outside an index file)
round 7 split-group-into-folders: not done (read 2702 files; 2702 of 2702 release files stand at another path than the whole path their placement names: native/account_companion/companion_buffers.rs, native/account_companion/companion_calls.rs, native/account_companion/companion_child.rs, ...; 1791 sidecars were read: 0 name no subject a file of their folder names, 0 follow a subject whose own place the reading cannot follow, 1594 stand at another folder than the one their placement names, and 2 have no row that places them and stand where the program manifest names them; 79 of the 79 old index files stand in a folder the move has emptied: native/account_companion/mod.rs, native/candidate/mod.rs, native/checkout_boot_units/mod.rs, ...; every target folder a row names has its shelf in package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json, which holds 128 of them; 2702 of them stand under the level native/ the plan's data spells its paths with, and were compared with the path one level up)
round 8 split-byte-tests: not done (read 4572 source files; 104 declarations of a byte test stand in 81 files, package/git-policy/cli/src/native/candidate/blob_batch.rs, package/git-policy/cli/src/native/candidate/candidate_attribute.rs, package/git-policy/cli/src/native/candidate/candidate_batch.rs, ...)
round 9 split-folder-lists-and-links: not done (read 1 file; 960 findings are still tolerated in package/git-policy/cli/layout-allow-list/folder-rule.txt)
round 10 split-test-folders-library: not done (read 1 entry; disposable-test-folders does not read lifted: no manifest stands at package/disposable-test-folders/core-rust/Cargo.toml; its package at package/disposable-test-folders/core-rust holds no Rust source of its own; files the placing gives it that still stand in package/git-policy/cli/src: 37, first native/testing/a_child_that_reports_itself.rs, native/testing/a_printed_command_and_its_words.rs, native/testing/a_printed_command_and_its_words_tests.rs, ...; files the placing gives it: disposable-test-folders: places 32, standing 37)
round 11 split-lift-<library>: not done (read 5 entries; 5 of 5 libraries do not read lifted: disposable-test-folders (no manifest stands at package/disposable-test-folders/core-rust/Cargo.toml; its package at package/disposable-test-folders/core-rust holds no Rust source of its own; files the placing gives it that still stand in package/git-policy/cli/src: 37, first native/testing/a_child_that_reports_itself.rs, native/testing/a_printed_command_and_its_words.rs, native/testing/a_printed_command_and_its_words_tests.rs, ...); parallel-work-within-a-budget (no manifest stands at package/parallel-work-within-a-budget/core-rust/Cargo.toml; its package at package/parallel-work-within-a-budget/core-rust holds no Rust source of its own; files the placing gives it that still stand in package/git-policy/cli/src: 54, first native/foundation/a_panic_that_ends_one_item.rs, native/foundation/a_panic_that_ends_one_item_tests.rs, native/foundation/blocking_job.rs, ...); dependent-version-bump-check (no manifest stands at package/dependent-version-bump-check/core-rust/Cargo.toml; its package at package/dependent-version-bump-check/core-rust holds no Rust source of its own; files the placing gives it that still stand in package/git-policy/cli/src: 31, first native/dependent_version/dependent_version_bundled.rs, native/dependent_version/dependent_version_bundled_tests.rs, native/dependent_version/dependent_version_content.rs, ...); starting-and-watching-programs (no manifest stands at package/starting-and-watching-programs/core-rust/Cargo.toml; its package at package/starting-and-watching-programs/core-rust holds no Rust source of its own; files the placing gives it that still stand in package/git-policy/cli/src: 109, first native/foundation/shown_so_it_cannot_rewrite_the_line.rs, native/foundation/shown_so_it_cannot_rewrite_the_line_tests.rs, native/lock/holder_scan_evidence.rs, ...); fix-packages-after-copying-a-folder (no manifest stands at package/fix-packages-after-copying-a-folder/core-rust/Cargo.toml; its package at package/fix-packages-after-copying-a-folder/core-rust holds no Rust source of its own; files the placing gives it that still stand in package/git-policy/cli/src: 49, first native/foundation/standard_error_descriptor.rs, native/foundation/standard_error_descriptor_tests.rs, native/repair/package_repair.rs, ...); files the placing gives each library: disposable-test-folders: places 32, standing 37; parallel-work-within-a-budget: places 31, standing 54; dependent-version-bump-check: places 18, standing 31; starting-and-watching-programs: places 62, standing 109; fix-packages-after-copying-a-folder: places 22, standing 49)
round 12 split-test-waits-<folder>: not done (read 4779 files; 771 waits are given no bound in package/git-policy/cli/src/native/source_guard/test_waits_not_yet_bounded.txt)
round 13 split-program-leftovers: not done (read 6 entries; only 0 of 5 libraries stand, so an empty dependency list proves nothing)
thirteen rounds: 3 read done, 10 not done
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
  each of the five changes of step 2 that round re-points is DECLARED in the crate's code,
  read by the name the tree spells rather than by the file it sat in,
  because round 7 moves every file again.
  The declaration is read in the code with its comments and its literals blanked
  (`the-crate-split-rounds-left-declarations-in-a-text.ts`),
  so a name a comment,
  a fixture's text or a `use` line spells is no change of the tree,
  and the copy-file change is read by the signature the plan gives it:
  `std::io::Error`.
  The line says it reads a declaration and not where a moved item stands.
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
  which no step of the plan names:
  the page's sentence on the one old index that holds release code leaves its code out of these rounds,
  "whether its code leaves the index is a change of its own" (`doc/planning/cli-git-source-layout-target-tree.md`,
  line 7689),
  and the line says on every run that it does not read them.
- Round 4,
  `split-call-changes`:
  the five shapes step 4's call changes left in the code
  (`Finished`,
  `NextCommand`,
  the settings and attributes paths,
  the step record on the Git context,
  and the after-stop action),
  the fifth read as the trait `AfterTheStop` and the parameter `after_the_stop` the tree spells it by.
  What the line does not read is that the watcher's own signature lost its lock ledger,
  and it says so on every run.
- Round 5,
  `split-libraries-stand-alone`:
  a source file the plan places in a library that names a module the plan places in the program,
  read however its path begins,
  and a `crate::`,
  `super::` or `self::` path of a lifted file RESOLVED against its library's own crate:
  a module chain the package holds,
  an item its own files declare,
  the program's crate when the first name is a module of the program's root,
  or a path nothing can place,
  which keeps the line not done.
  The line says it does not read whether a lifted package builds without the program.
  The count is narrower than the 51 uses the round-6 record counted,
  because the plan's data places 156 of today's 4,549 sources in a library and places 469 path segments in no one crate:
  the line prints both numbers so a reader can see how much of the relation it measured.
- Round 6,
  `split-flat-re-exports`:
  no `pub use`,
  `pub(crate) use` or `pub(super) use` outside an index file.
  A re-export inside an index file is no finding of it,
  and the plan says two things about a lifted library's `lib.rs`:
  "no library `lib.rs` re-exports anything" (`doc/planning/cli-git-source-layout-target-tree.md`,
  line 6871) and the session's decision names the defect "a re-export outside an index file".
  The line says on every run that it does not read a `pub use` inside an index file.
- Round 7,
  `split-group-into-folders`:
  every release file stands at the whole path its placement names,
  which is the path the plan's step 7 writes
  (`doc/planning/cli-git-source-layout-target-tree.md`,
  "Move order"):
  the crate,
  the group above its folder,
  the folder,
  and the file name the move gives it.
  The whole path comes from the project's own file,
  `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`,
  which names the shelf of every target folder the four row sources give
  (`the-crate-split-rounds-left-where-each-target-folder-stands.ts`),
  and from nothing else:
  a folder of a group stands at `src/<the shelf's name>/<the folder's name>/`,
  an entry of one folder stands under its own name,
  a folder of a library the split lifts stands inside the folder its row spells,
  which is how a crate name with hyphens becomes a folder a Rust module tree can hold,
  and a folder of a folded crate name stands where its row sends it,
  with no folder named for the folded crate.
  The older group map `after_adopted_crates.program_groups` of the planning data is read by nothing of this command:
  it names a group for some program folders and none for a library's,
  and a tree the tool that moves folders writes by the newer file cannot be read as done by it.
  A target folder a row names that the file holds no row for keeps the line not done,
  and the line names the folder rather than inventing a shelf.
  The line also says how many release files stand under the level `native/` the plan's data spells its paths with,
  which is the level a moved tree no longer carries:
  each of those is compared with the path one level up,
  which is the path the move gives it.
  Two kinds are read apart:
  a sidecar reads in place when it stands in the folder and crate its placement names,
  and that placement is the row that places the sidecar itself when a row does,
  and its subject's placement when none does;
  its subject is the file that names it,
  which the plan gives in one sentence:
  "The `#[path = "..."]` line in the subject is the only place that names it."
  A sidecar whose subject no file of its folder names is counted apart and keeps the line not done.
  A test target root the program's manifest names is read where the manifest names it only when no row places it;
  a target root a row places is compared with that row,
  like any other file the move places,
  and the sidecars that follow it stand where that row sends it,
  so the sidecars of `native_binary` follow it wherever its row puts it.
  An old folder index file is left behind when the folder it indexes holds no file that stands in place,
  which is the plan's sentence
  "The old folder `mod.rs` files and the old `lib.rs` are replaced by the new index files."
  The line prints how many sidecars and how many old index files it read,
  and how many of each stand elsewhere.
- Round 8,
  `split-byte-tests`:
  every declaration of the eight names is the one shared file's,
  a published name's one line that calls it,
  or a declaration in a file the placing gives a lifted library,
  and the shared file declares the four bodies.
  The published names and the lifted file are read from where the plan or the tree records them:
  the list `source_guard/items_nameable_from_outside_release.txt`,
  and the plan's placement data,
  never from a list written in the command.
- Round 9,
  `split-folder-lists-and-links`:
  `layout-allow-list/folder-rule.txt` holds no entry,
  and each standing lifted package's list holds none.
  That list is the plan's own measure for the round,
  "round 9's measure stays an empty allow list" (same page,
  line 8429),
  and the line says on every run that it does not read the folders' file lists,
  the `uses/` links and the group summaries themselves,
  which the folder rule reports.
- Round 10,
  `split-test-folders-library`:
  `package/disposable-test-folders/core-rust/Cargo.toml` stands and declares a package,
  a `README.md` and a `mise.toml` stand beside it,
  the package holds source of its own that writes no crate of the program and owes a path dependency pinned to one
  version for each library crate its files write,
  no file the placing gives it stands in the program crate and every one stands at its placement path,
  and the list of lifted libraries names the libraries the plan lifts.
  The line says on every run that it does not read whether the package builds,
  lints and passes its tests from its own manifest.
- Round 11,
  `split-lift-<library>`:
  every library the list of lifted libraries names reads lifted by the same facts round 10 reads,
  so the line does not go stale as a library is added to the order,
  and its line ends with the words round 10's ends with.
  The list is `layout-placement/the-libraries-the-split-lifts.json`,
  read once by the three rounds that ask it,
  and a list that is missing,
  is not JSON,
  or names no lifted library makes all three read not done with that reason.
- Round 12,
  `split-test-waits-<folder>`:
  the ledger folder `test_waits_not_yet_bounded/` holds no entry,
  the guard that reads it stands,
  and no lifted package holds a ledger file of its own,
  which the plan's one ledger leaves no room for.
  The line says on every run that it does not read whether the guard's scan reaches the lifted packages' sources.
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
  its test target,
  the binstall metadata and its release profile,
  and says it does not read which `[[test]]` target the built program's tests run in nor what the sections hold,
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
- Round 7 is red with the refusal of the file that names each target folder's shelf when that file is missing,
  is not JSON,
  or lacks a key its reading needs,
  and its line says which of the three it met:
  a tree whose shelves no reading can name is a tree no whole path can be compared with.
  It is red too with the folder's own name when a row names a target folder that file holds no row for,
  and with the path when the same path stands both under the level the plan's data spells and one level up.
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
round 7's sentence about the file each whole path comes from,
its sentence about the level the plan's data spells its paths with,
and round 2's line when the linter itself failed.

The fixture is a temporary folder under `~/temp/agent`,
never this checkout,
and the linter reads it through a configuration the fixture supplies,
which enables `rust/max-lines` alone so a case moves one reading and not every rule.
The fixture's group map is `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`,
the file the project decides,
and its placement data carries no older group map at all:
a tree whose only group map is the older one is a tree round 7 reads not done,
which is what the line is for.

Round 7's own cases are in
`package/git-policy/cli/bin/the-crate-split-rounds-left-round-seven-reads-the-whole-path-from-the-group-file.unit.test.ts`,
one for each kind of place the line reads:
a program folder under the shelf its group file gives it,
under another shelf,
and directly under the crate's `src`;
a lifted library's file under the folder the group file spells,
and under a folder named for its target;
a folded library's folder under its shelf,
and under a folder named for the library;
a target folder the group file holds no row for;
a group file that is missing and one that is not valid JSON;
a test target's file a decided row places,
left at the path it stood at before the move;
and a fixture tree in which every file stands where its row and the group file say,
which reads done,
with one file moved back to its old place,
which reads not done.
All of them run on one fixture of that file's own,
and every one of them fails by its own name on the reading that stood before this round.

## What this reading does not prove, and what it is not

- It does not prove a round is finished in the sense a person means by finished.
  It proves what its thirteen predicates read,
  and a predicate is a shape of the tree and not a review of the work behind it.
- Round 3 reads done for files and not for the rule's whole subject:
  the plan's own record of 2026-12-07 reads it the same way,
  and the `index-item` entries its allow list still holds are a finding no step of the plan names,
  which the line says it does not read.
- Round 4 reads five call changes,
  and does not read that the watcher's signature lost its lock ledger,
  which the line says on every run.
- Rounds 10 and 11 read what step 10 asks a package to hold,
  and do not read whether the package builds,
  lints and passes its tests from its own manifest:
  no reading of files proves a build,
  and the line says so on every run.
- Round 12 reads the one ledger the plan keeps and not whether the guard's scan reaches the lifted packages' sources.
- Round 9 reads the plan's own measure,
  the allow lists,
  and not the folders' file lists,
  the `uses/` links and the group summaries themselves.
- Round 13 reads the sections step 11 keeps and not which test target is the built program's.
- Round 5 counts the uses the plan's placement data can place,
  which is a smaller relation than the record's own count.
  The line prints how many sources the data places and how many path segments it leaves in no one crate.
- Round 7 reads a sidecar's subject from the lines that name it,
  a `#[path]` line or an index file's `mod` line,
  and never from the name a sidecar carries:
  a sidecar whose subject the plan's data cannot place is counted apart,
  and the line says how many it counted,
  so a reader sees what the count does not cover.
  A test target root is read where the program's manifest names it only when no row places it:
  a root whose own row places it is compared with that row,
  and the manifest's path decides for a root no row places,
  so a target root the move has carried out of the manifest's path reads out of place until a row places it.
  The file that names each target folder's shelf is a decision of the coordinating session with the owner's veto open,
  so the whole path this line compares is as good as that file:
  a shelf a row disagrees with keeps the line not done,
  and no reading invents the shelf a row lacks.
- Round 12 counts the waits the crate's own ledger counts.
  A wait the ledger does not name fails that ledger's guard rather than this command,
  so the two are read together.
- No round of the order is closed by this page.
  Issue 6261 is the umbrella and names the whole tree,
  and only the owner declares the split finished.
