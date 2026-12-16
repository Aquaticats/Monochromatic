# Briefs for split round 11: the lift of the dependent-version-bump-check library

## What the coordinating session did with this report

Unapproved and non-final.
A read-only round wrote this report in the night of 2026-12-08;
the coordinating session copied it here at the clock reading 2026-12-08T02:35:15-05:00,
without its section on the state of the machine,
with home paths shortened.

- Its one brief is written under the plan's name for a lift,
  `git-policy-cli-split-lift-dependent-version-bump-check`,
  and waits for two merges:
  the round that moves the library's three fixture files to the program,
  and the round on the JSON readers of another library,
  which changes a tool file this lift also changes.
- The session took out the third wait this report names,
  on the round that takes the `native` level out of the tree:
  that merge is held for hours behind a fix to the split's command,
  and the brief's note says how the lift resolves the conflict of two renames if that round merges first.
- The session's note in the brief adds what a lifted package owes
  (`doc/planning/cli-git-source-layout-target-tree.md`,
  section "What the split's command reads once a library has left the crate"):
  the two layout rules with allow lists of its own,
  each file at the path its placement names,
  and a ledger line of an unbounded test wait following its file.
- This library is lifted beside the test-folders library and not after it,
  because none of its files names a test helper
  (the same page,
  section "The version-bump library is lifted beside the test-folders library").

Status:
unapproved and non-final.
The owner declares completion.
This round read `main` and wrote one brief.
It changed no file of the repository,
committed nothing,
built nothing,
ran no test,
started no guest and no rented machine.

Written in the worktree
`pi-survey-briefs-for-lift-the-four-libraries-of-the-owner-s-pick-into-their-own-packages-split-round-of-2026-12-08-after-midnight`
from its `main` at `635bdf0b00`,
with `origin/main` at `3c6fa71ddd` when the reading started and at `e843becc3f`
when the brief was finished (the clock read 2026-12-08T02:31:15-05:00 for that commit,
which landed at 2026-12-08T02:25:39-05:00).
`main` moved twice while this round read:
the watcher branch merged as `6e6aee414c`,
and `f14bdc8eae` added the session's section on the `native` level to the plan page,
which shifted that page's later line numbers by 50 and is why the brief's two last citations read `:7885` and `:8308`.
Every count in this report names the command or the script that took it,
and the scripts and their output are in `keep/measurements/`.

## The brief, in two lines

- `git-policy-cli-split-lift-dependent-version-bump-check` (`wrapper-rented`,
  `refactor`).
  Its one thing:
  the files the placement data gives `dependent-version-bump-check` leave
  `package/git-policy/cli` for `package/dependent-version-bump-check/core-rust` as
  `monochromatic-dependent-version-bump-check`,
  the program builds,
  lints and passes its tests against them there,
  and the split command's line for round 11 counts one library fewer.
  Sized `fix with a control`:
  a real run of the split command meets the state on every run (its round-11 line
  names every library holding no manifest),
  and while it stands the split cannot reach its last rounds,
  so the four lifts and the round that registers the four wait on it.
  It waits for three merges:
  the fixtures round
  (`refactor/git-policy-cli-the-version-bump-test-fixtures-move-to-the-program`),
  the mover's third round
  (`feat/git-policy-cli-the-folder-mover-places-each-file-under-its-group-its-library-and-the-crate-root`),
  and the lifted library's JSON readers
  (`refactor/git-policy-cli-a-lifted-library-trims-parses-and-writes-json-with-the-standard-library-and-serde-json`).
  The two waits the task note named are met or overtaken:
  the split command's reading of a library as lifted merged as `3c6fa71ddd` while this round read,
  so a wait on it would name a branch `git` no longer holds;
  and the owner's task note said the fixtures round was "QUEUED (order 625)",
  which is now running
  (`systemctl --user --no-ask-password list-units --type=service --state=running 'pi-*'` names it) and unmerged.
  The watcher round the task note did not name merged as `6e6aee414c`,
  and it wrote the same surface list this lift prunes,
  so a round that did not wait for it would have counted a list `main` has since changed.

## What stands on `main`, and the command behind every number

The library is not lifted:
`package/dependent-version-bump-check/core-rust` holds no manifest,
and the command's round-11 line names every library that holds none
(`package/git-policy/cli/bin/the-crate-split-rounds-left-library-and-folder-readings.ts`,
`roundEleven`,
read beside `the-crate-split-rounds-left-whether-a-library-has-left.ts`,
whose four facts are quoted in the brief).

The library's file set,
from the placement data and the decided rows
(`keep/measurements/find-the-library-files-and-rows.py`,
output `find-the-library-files-and-rows.txt`):

- 14 release modules,
  each by a planning row in `doc/planning/cli-git-source-layout-groups.json`
  (`after_the_reformat.placements`),
  all in the target folder `planning_version_bumps_of_dependents`;
- 4 modules by a decided row in `package/git-policy/cli/layout-placement/decided/native__dependent_version.json`
  (`dependent_version_fixture_cases`,
  `dependent_version_fixture_json`,
  `dependent_version_fixture_output`,
  `dependent_version_test_support`);
- 13 sidecars that follow the 14 release modules.

That is 31,
the task note's number.
The folder holds 40 `.rs` files and one data folder:
the 31,
the 4 program modules the rows send to `checking_version_bumps_in_a_commit`,
their 3 sidecars,
`dependent_version_differential_tests.rs` and `mod.rs`.
The three fixture modules move to the program first,
in the round this brief waits for,
so the lift moves 28 files
if that round has merged and 31 if it has not;
the brief says both numbers and tells the round to count its own.

What the library's own files name (`keep/measurements/the-paths-that-name-a-library-module.py`,
`the-paths-that-name-a-library-module.txt`):

- `std`,
  `crate`,
  `super` and `monochromatic_jsonc_edit`,
  and nothing else:
  63 `crate::dependent_version::<module>` lines in 21 of the 31 files,
  44 in 18 of them without the three fixture files;
- 17 lines in 9 files outside the library name one of its modules;
- 128 lines of `source_guard/items_nameable_from_outside_release.txt` name a module of the folder,
  91 of which leave with the library and 37 stay;
- 5 uses in the fuzz sidecar,
  3 planted paths in `bin/planted-dependent-version.ts`;
- 14 `layout-allow-list/folder-rule.txt` lines name the folder,
  and `file-rule.txt` none;
  neither source ledger names a file of the folder;
- 157 lines in 18 files elsewhere cite one of the 31 paths
  (`keep/measurements/docs-citing-a-moved-path.txt`),
  of which 31 are one generated list of the linter package's own survey and 62 are two captured logs of 2026-11-29.

## Every piece of work that got no brief, and why

- `main` meets it:
  nothing of this lift.
- The other three libraries' lifts,
  and round 10's,
  are other rounds' tasks and stand in this brief's `waits_for`
  or beyond it.
  This round writes one brief,
  as its task says.
- The round that registers the four libraries for release is the plan page's own item after the last lift
  (`doc/planning/cli-git-source-layout-target-tree.md`,
  `:7404` to `:7411`),
  and it is not briefed here.
- One stated sentence,
  owed and repeated so it is not lost (it is already owed by the round-10 record and by the
  round that wrote the four lifts' briefs of 2026-12-07):
  a lifted package's `clippy` reads the repository root `clippy.toml`,
  because no nearer file exists in the new folder,
  and that file holds the general bans but not the wrapper's two (`std::env::current_exe` and `std::env::args`),
  which describe a program.
  Nobody has met the state and nothing is lost.
  It belongs in the plan page's section "A split keeps each item's reach and its platform gate".
- The published surface of a lifted library:
  the guide's control reads the wrapper's `lib.rs` only
  (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  `:1198` to `:1202`),
  so a lifted library's `pub` names face no list of their own,
  and this lift deletes 91 lines from the wrapper's list and adds none anywhere.
  Nobody has met a failure from it and nothing is lost while the library is not on crates.io,
  so this is stated and gets no carried round;
  the brief tells the round to report the count and to add no list.
- The decision owed:
  none for this lift.
  The one the round-10 record left open,
  whether a lift registers its library,
  is decided in the plan page
  (`:7404` to `:7411`:
  one round after the last lift registers the four together),
  so no question goes to the owner here.
  The task note's "the round that wrote the fixtures brief was queued because the scanner passes over a brief with
  no waits" is a defect of the scanner,
  not of the work,
  and the brief it names is running.

## Seen on the way

- `package/git-policy/cli/bin/the-crate-split-rounds-left-whether-a-library-has-left.ts`,
  `programFilesNaming` reads a program file's text for `monochromatic_<job>::`,
  so the four facts of a lift are asked of the whole program crate including its tests;
  a program test that names a lifted library's crate therefore owes the manifest a dependency line,
  which for a dev-dependency is a different table (`[dev-dependencies]`),
  and the round reads only the free function `dependencyOn`'s lines.
  Nothing in this lift meets it:
  no program file names this library's crate today.
- `package/git-policy/cli/bin/the-crate-split-rounds-left-whether-a-library-has-left.ts`,
  the count it prints as "how many files the placing gives it in all",
  counts rows and not files (the round that made it says so in its own merge message).
  Nothing this lift does depends on the number.

## Every recorded decision quoted in the brief, with path and lines

All are held to their file and lines by two scripts,
each printing `0 failed`:
`keep/measurements/check-every-quote.py` (`39 quotes checked, 0 failed`) reads every quotation of the brief as a
fixed string against the collapsed text of `doc/`,
`package/git-policy/`,
`AGENTS.md` and `origin/main`'s copy of the two files this worktree's base predates,
and `keep/measurements/check-the-cited-lines-on-origin-main.py`
(`38 citations checked against origin/main, 0 failed`) holds each quotation to the lines the brief cites,
read from `origin/main`'s own copy of the plan page,
the guide,
the group file and the snapshot's unit test.
`keep/measurements/check-the-cited-lines.py` holds the same citations to this worktree's copies
(`30 citations checked, 0 failed`),
which is the tree the base has.

- `doc/planning/cli-git-source-layout-target-tree.md`:
  - `:7335` to `:7339` the owner's answer of 2026-11-07T11:05:21 (the four libraries);
  - `:7345` to `:7347` the owner's answers of 2026-11-15 (`package/<job>/core-rust`,
    the names kept);
  - `:7379` to `:7384` the order of the lifts;
  - `:7030` to `:7034` and `:7040`,
    what a lift makes and the index files' `pub mod` lines;
  - `:1785`,
    `:1787` to `:1791`,
    `:1796` to `:1797`,
    `:1792` to `:1795`:
    the job line,
    what leaves,
    what it depends on,
    and the rename;
  - `:1858` to `:1883` how standing alone is shown,
    and who is told;
  - `:7433` to `:7436`,
    a test that needs the program stays with it;
  - `:6602` to `:6605`,
    policy-bound version files stay out;
  - `:7736` to `:7740`,
    the lifts do not wait for the move;
  - `:7756` to `:7788`,
    `:7766` to `:7767`,
    `:7771` to `:7773`,
    `:7775` to `:7776`,
    `:7777` to `:7782`,
    `:7784` to `:7786`:
    the version-bump library is lifted beside the test-folders library;
  - `:7790` to `:7838`,
    `:7829` to `:7831`,
    `:7836` to `:7838`:
    the `native` level leaves with the mover's third round,
    and its merge is held;
  - `:7885` to `:7886`,
    a tree-wide rewrite is not held for the line budget;
  - `:8308` to `:8309`,
    the two flat homes the rescan of 2026-11-26 gives,
    which the newer rows overtake
    (stated under "Where a decision is older than the code it speaks of");
  - `:7404`,
    `:7408` to `:7410`,
    registration after the last lift and no publication;
  - `:1940`,
    the program depends on its libraries;
  - `:7008` to `:7012`,
    the plan's step 7 shape for a library's files while they stand inside the crate.
- `doc/handover/cli-git-rust-implementation.md:51`:
  the split is the first priority.
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`:
  `:1151` to `:1157` (reach),
  `:1198` to `:1202` (the surface list),
  `:1660` (`source_guard` module),
  `:2965` and `:3003` to `:3005` (the size budget and the report's lines).
- `package/git-policy/cli/layout-placement/README.md:53`:
  a sidecar follows its subject.
- `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json:1172` to `:1178` (the library's
  target-folder entry,
  its `why` and `what_it_holds` at `:1177`).
- `package/git-policy/cli/bin/the-crate-split-rounds-left-placement-faults.ts:8` to `:10`,
  a row at neither end.
- `package/git-policy/cli/bin/the-crate-split-rounds-left-whether-a-library-has-left.ts:10` and `:13`,
  two of the four facts a lift must show.
- `package/git-policy/cli/bin/the-group-of-each-target-folder.ts:873` and `:940` to `:942`,
  the two checks that bind the group file.
- `package/git-policy/cli/bin/native-wrapper-snapshot.unit.test.ts:136` to `:141`,
  the control `pathCrates` owes.
- `AGENTS.md` rules `WR6` (a moved path keeps its old text with a note),
  `SGO` (only the owner completes),
  `WR2` (no dashes),
  the sizing rules `SZ1` to `SZ3`,
  and `MKY`.

## Where a decision is older than the code it speaks of

- The plan's "Depends on:
  nothing."
  for this library (`:1796` to `:1797`) is older than the code:
  three of its files read `monochromatic_jsonc_edit`,
  and the one that stays (`dependent_version_manifest.rs`) keeps that use.
  The brief records it and tells the round to write the path dependency with an exact pin;
  the plan page is not this round's to edit.
- The plan page's list of exact new homes (`:8308` to `:8309`) gives two of this library's files a flat home under
  `src/`,
  which is the rescan of 2026-11-26;
  the placement rows decided on 2026-12-07 and 2026-12-08 give the library one target folder,
  and the brief reads the rows.
- The plan's step 7 shape (`:7008` to `:7012`) speaks of files "while they still live inside it";
  a lift takes them out,
  so the package's folder is `src/planning_version_bumps_of_dependents/`.
- The plan's sentence that the eleven named modules "take no program type" (`:6602` to `:6605`) is the reading of
  the rescan,
  and three of those eleven are the fixture files the running round moves to the program.
- The task note of the coordinating session is older than `main` in two ways this round measured:
  its measured counts name `e9cce67efb` while the surface list grew by the watcher merge,
  and its statement that the split-command fix must be waited for is overtaken by that branch's merge as `3c6fa71ddd`.

## What I could not judge by reading

- Whether the three fixture rows name the program after the running round merges,
  and so whether the lift moves 28 files or 31.
  The round is running and its branch carries no commit yet
  (`git log --remotes --not origin/main --format='%h %D %s' -- <the folder>` names no commit of it).
  What settles it is its own row diff.
- How many items widen to `pub`,
  and whether any item of the moved files is called by the fuzz sidecar through a path the crate boundary breaks.
  That needs the compiler,
  and no build of this crate may run on this workstation.
- Whether `file-enforcer` owns any key of the new manifest (`cargo-base`,
  `package-licenses`,
  the catalog's `[workspace.dependencies]` table).
  I read `file-enforcer.config.jsonc` and `doc/planning/cargo-toml-file-enforcer.md`
  and did not run the tool;
  the brief tells the round to check and to edit the source where a key is owned.
- Whether a `path` dependency at `0.1.0`,
  its `Cargo.lock` and the fuzz sidecar's regenerated lock pass the crates' `--locked --offline` tasks.
  I read the sibling manifests and the catalog and ran no cargo.
- Whether the container image the gate builds copies the new package once `pathCrates` names it.
  The entries a crate gets are listed per crate in `crateEntryNames` and the image copies them by that list;
  I read that code and ran nothing.
- The exact number of published-surface lines the lift deletes,
  if the running rounds change that list first;
  91 is `origin/main`'s count at `e843becc3f` (`keep/measurements/the-paths-that-name-a-library-module.txt`).

## The machine

No process,
unit,
scope,
container or guest of this round is running:
this round started no `systemd-run`,
built nothing,
and ran no test,
so `systemctl --user --no-ask-password list-units --type=scope --state=running` names nothing of it.
Nothing was installed,
enabled,
masked,
loaded or removed;
no command used `sudo`;
no guest,
container or rented machine was started;
no OVHcloud or Hetzner call was made;
no file of the repository was changed and nothing was committed.

## What this round wrote

- `keep/briefs.json`:
  the one brief,
  in the shape the task asks for.
  The check the task names,
  run in `keep/`,
  prints `1 ['git-policy-cli-split-lift-dependent-version-bump-check']`.
- `keep/report.md`:
  this report.
- `keep/measurements/`:
  the scripts behind every count with their output,
  the three quotation checks with theirs,
  and the script that wrote `keep/briefs.json`.
  Every check reads its file from the tree with plain `git` and `rg`,
  so nothing a reader needs is a copy of a file `git show` recreates;
  the checks that name `origin/main` read it as it stands when they are run again.
