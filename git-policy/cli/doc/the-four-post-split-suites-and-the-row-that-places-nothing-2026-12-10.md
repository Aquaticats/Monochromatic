# The four post-split suites and the row that places nothing

Unapproved and non-final.
The owner declares completion.
Round of 2026-12-10.
Branch `fix/git-policy-cli-post-split-mover-and-pass-one-unit-tests`,
made from `main` at `bcefc787a0`
(`2026-12-10T18:44:27-05:00`).

This round compiles no Rust,
rents no machine,
and compiles no container.
It changes two TypeScript source files,
four TypeScript unit test files
and one row of the planning data.
Every command below ran once,
from `package/git-policy/cli`,
in its own capped systemd user scope
(`CPUQuota` at or below 250%,
`MemoryMax` 4G to 6G,
`TasksMax=2048`,
`IOWeight=1`),
and the unit test files were run as `node bin/<file>`.

## The four suites on the base commit

The page `bin/the-gate-after-the-split-2026-12-10.md`
names eleven unit test files its rented gate's `test:unit` check failed on,
eight of them failing on this workstation too.
Four of those eight are this round's:

- `bin/native-move-every-source-folder.unit.test.ts`,
  test `places every file of the two folders a real sweep refused, so the sweep passes them`,
  failing with
  `PlacementDataError: the source folder 'testing' is not in this crate: '<the crate>/src/testing' holds nothing`.
- `bin/native-pass-one.unit.test.ts`,
  whose top-level body threw before any test was named:
  `RustModuleFileError: no file the crate's declarations read declares a module named "repo_read_query"`.
- `bin/native-source-file-move.unit.test.ts`,
  suite `moveSourceFiles`,
  test `moves one file into a folder the tree did not hold, and writes its index, its link and the crate root's declaration`,
  failing with `AssertionError: expected false to equal true` over `src/native/third_folder/uses/testing`.
- `bin/the-movers-checks-refuse-nothing-in-this-repositorys-own-planning-data.unit.test.ts`,
  all three tests,
  each refused by
  `SourceFolderMoveRefusal: 'deciding_what_one_git_command_does::run_process' names 'run_process' in the module 'deciding_what_one_git_command_does', and 'src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_one_git_command_does.rs' declares no such item: the row places nothing`,
  whose message also carried
  `'real_git::search_path_for_real_git' names 'search_path_for_real_git' in the module 'real_git', and 'src/asking_the_commit_service_to_save_a_commit/choosing_which_git_each_start_runs/real_git.rs' declares no such item: the row places nothing`.

Each was run on `bcefc787a0` before any edit
and answered exit 1;
the four logs stand in this run's scratch `keep/before/`.

## What each one met, and the mend

### A row the data marks removed places nothing

`doc/planning/cli-git-source-layout-groups.json` holds an `items` map,
keyed `<module>::<item>`,
and `doc/planning/cli-git-source-layout.md` records what one of its values means:
`(removed)` marks a reference a named code change takes away.
Five of the map's thirty rows carry that value.

`refuseRowsThatPlaceNothing`
(`bin/native-source-folder-move.ts`) looked every single-item row up in the module its key names,
the removal-marked rows among them.
Four of those five rows passed only because their items still stand;
the fifth,
`deciding_what_one_git_command_does::run_process`,
names an item the round that rewrote one command's decision took away,
so the row refused the whole every-folder run,
and every sweep of this repository's own data stopped there.

The mend is the mover reading the marker as the data writes it:
a row whose target is `(removed)` places nothing by its own record,
so there is no declaration to look for.
The reader's TSDoc and the `PlacementData` field's doc say so,
and a new control
(`reads a single-item row the data marks as removed as placing nothing, so the folder still moves`)
runs a dry run over a data holding one such row and one row naming an item its module declares.

### The Git-search row names the file that declares it

`real_git::search_path_for_real_git` records one item of the module `real_git`.
The split of `real_git` gave that function a file of its own,
`src/asking_the_commit_service_to_save_a_commit/choosing_which_git_each_start_runs/real_git_the_search_of_path.rs`,
which declares `search_path_for_real_git` at line 111,
and `real_git.rs` declares the three types the row's siblings name.
So the row now reads `real_git_the_search_of_path::search_path_for_real_git`,
and its value stays `real_git_candidate`:
twenty-five of the map's thirty values name a folder of the pre-split tree,
which is what an `items` row records,
and this round rewrites no name but the one that moved.

### A fixture keeps the folder its own data places

`bin/native-source-file-move.unit.test.ts` builds a crate of its own:
its data places the module `test_support` in the folder `testing`,
its tree holds `src/native/testing/test_support.rs`,
and `src/native/first_folder/uses/testing` is the link a move of that folder reads.

The sweep of 2026-12-10 that moved this crate's `testing` folder
(`dcea34460e`) rewrote that fixture's three `use crate::testing::test_support::fixture;` lines into this crate's
`crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture`.
The fixture's data names no such module,
so the moved file's rewritten text named no folder the fixture's links cover,
and `third_folder/uses/testing` was never written.

The mend has two halves.
The three fixture lines name the fixture's own folder again.
`native-source-file-move.unit.test.ts` joins `THIS_TOOLS_OWN_FILES`,
the list of this tool's own files a move reads and rewrites no path in,
which is what keeps a later sweep from writing a crate path of this crate into a made-up one.
The two kinds of mover fixture differ here,
and the difference is the reason only one file joins the list:
the folder-keyed and every-folder fixtures hold file paths alone,
which a level take carries with the crate's source root and leaves self-consistent,
while this fixture also holds `crate::` module paths,
which a move answers from this crate's module map and can only get wrong for a crate it never read.

### The campaign's module names follow the files

`bin/native-pass-one.unit.test.ts` holds the killer modules the 2026-11-02 campaigns measured
(`doc/planning/mutation-campaign-per-mutant-cost.md`),
under the module names the campaign wrote.
Seven of those modules were renamed by the split,
and the reader finds a module through the crate's own `mod` declarations,
so the table now names the file each one stands in,
with the commit and the similarity `git log --find-renames --name-status` reports:

- `repo_read_query` to `answers_to_the_wrappers_own_git_queries`,
  75% alike at `276bbf11ff`.
- `repo_read_hook` to `trying_in_process_answers_first`,
  90% alike at the same commit.
- `repo_read_config_typed` to `typed_configuration_values`,
  89% alike at the same commit.
- `object_abbreviation` to `short_object_names`,
  95% alike at the same commit.
- `repo_read_layout` to `repository_location_without_git`,
  91% alike at the same commit.
- `lfs_object_plan` to `exact_large_files_a_push_introduces`,
  95% alike at `b0740795c2`.
- `candidate_known_content` to `content_the_parent_commit_already_has`,
  93% alike at `8217343eee`.

A killer whose module kept its name is named as the campaign wrote it.

### The every-folder case reads the folders the split left

The case read the two source folders a real sweep of 2026-12-08 stopped at,
`testing` and `worktree_copying`.
`src/testing` stands nowhere under `src/` now
and `src/worktree_copying` holds its `uses/` folder alone,
so both readings stopped on the folder the data no longer holds.

The case now reads the two folders the split carried those files into,
and the group record
(`layout-placement/the-group-of-each-target-folder.json`) is where each sentence comes from:

- `the_real_git_and_the_stand_ins_a_control_starts`,
  which the record describes as the Git half of the old `testing/` folder:
  the fixture hub,
  the stand-in,
  the HTTP server and the repositories a control builds.
  Its reading places 30 files and refuses none.
- `extra_working_folders_for_one_project/copying_ignored_files_into_a_stage`,
  which the record describes as the `worktree_copy_stage` files and their claims and manifests.
  Its reading places 78 files and refuses none.

The Git-free half of `testing` is no folder of this crate:
it stands in `package/disposable-test-folders/core-rust`,
so no placement of this crate can be asked for it.

### The stand-in `git` finds the Node this run is

Both mover fixtures write a stand-in `git` whose first line is `#!/usr/bin/env node`,
and the PATH they handed it named `<the stand-in folder>:/usr/bin:/bin`.
A machine whose Node stands at `/usr/local/bin/node` answered `env: 'node': No such file or directory`
and status 127,
which is the diagnostic the gate's page records for the whole `moveSourceFolder` suite.
Both fixtures now name the stand-in's folder,
then the folder of the Node this run is (`dirname(process.execPath)`),
then `/usr/bin` and `/bin`.
`bin/fixture-git-environment-for-tests.ts` hands its own children the same way,
and says why.

## The control that proves the new list entry

A green case proves nothing until it is shown to fail.
The entry in `THIS_TOOLS_OWN_FILES` was removed,
the suite was run again,
and the new control
`leaves the file-keyed mover's unit test file as it stands, whose fixture strings spell folders a move carries`
failed at `native-source-folder-move.unit.test.ts:3640`
(`expected '/**\n One control of the file-keyed m…' to equal '/**\n One control of the file-keyed m…'`),
with the file read back byte for byte;
the entry was put back and the suite passed.
The entry is a one-line edit,
so the edit and its restoring were made with a script that asserts the line it replaces,
never with a command that rewrites the file whole.

## What this round checked

Each unit test file was run with `node`,
in its own capped scope:

- `bin/native-move-every-source-folder.unit.test.ts`,
  exit 0 in 6.1 s,
  one `[PASS]` line naming all 14 cases.
- `bin/native-pass-one.unit.test.ts`,
  exit 0 in 9.7 s,
  one `[PASS]` line naming all 6 cases,
  three of them one per module the campaign measured.
- `bin/native-source-file-move.unit.test.ts`,
  exit 0 in 2.3 s,
  one `[PASS]` line naming all 15 cases.
- `bin/the-movers-checks-refuse-nothing-in-this-repositorys-own-planning-data.unit.test.ts`,
  exit 0 in 2.0 s,
  one `[PASS]` line naming all 3 cases.
- `bin/native-source-folder-move.unit.test.ts`,
  the suite the two new controls stand in,
  exit 0 in 14.1 s.
- `bin/every-unit-test-file-of-bin-names-its-suite.unit.test.ts`,
  exit 0 in 0.5 s.

`mise run //package/git-policy/cli:lint:types` answers 0.

`mise run //package/git-policy/cli:lint:oxlint:paths` was run over the six files this round touched,
once on the base's text of those files and once on this round's,
and answers the same on both:
`Found 1765 warnings and 874 errors`,
exit 1,
which is the state the gate's page records for `lint:oxlint` on `main`.
A file-by-file and rule-by-rule comparison of the two runs finds no finding this round adds:
the first count of the round's own files was 1769 warnings,
four more than the base,
and all four stood in the one control this round wrote
(`no-unsafe-assignment`,
`dot-notation`,
`no-useless-concat`,
`no-unnecessary-template-expression`);
the control was rewritten to give the fixture its `items` rows from its own builder,
the same way its other rows are written,
and the four findings went with the rewrite.

## What this round leaves open

- Whether every fixture of a mover's own test files belongs in `THIS_TOOLS_OWN_FILES`,
  rather than the three files it names,
  is a design question for the owner:
  the every-folder fixture was kept in step with the crate's source root by the sweep of `0438c730a8`,
  and this round keeps that behavior as it found it.
- The `items` map's values still name folders of the pre-split tree,
  twenty-five of thirty of them.
  No reader uses a value,
  so no check refuses them,
  and this round rewrites only the name that stopped a sweep.
- `bin/native-planted-controls.unit.test.ts` and
  `bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts`,
  the other two of the eight the gate's page names,
  are untouched by this round and were not measured here.
