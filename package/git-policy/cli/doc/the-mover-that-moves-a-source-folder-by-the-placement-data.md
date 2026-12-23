# The mover that moves a source folder by the placement data

Unapproved and non-final:
the owner declares completion.
What this page reports was done and checked by one round;
what is open is named in its last sections.

Round 7 of the crate split moves every source file under `package/git-policy/cli/src/native/` into the target folder the
placement data names,
and the coordinating session decided on 2026-12-07T19:51:43-05:00 that a tool makes each move rather
than a person (`doc/planning/cli-git-source-layout-target-tree.md`,
section "How round 7 runs:
one placement table and one mover").
This round built that tool,
proved it against a fixture crate of its own,
and moved one real folder:
`src/native/checkout_underlay_entry/` became `src/native/the_dataset_the_checkout_sits_on/`.

Every log this page names is a file of the round's kept folder,
`~/temp/agent/git-policy-cli-the-placement-data-moves-a-source-folder-through-one-tool-that-refuses-an-unplaced-file-scratch/keep/`,
under the name given beside the claim.
The scratch folder expires a day after its last change,
so what must outlast the round is in this page and in the commits it names.

The round that taught the mover the whole path a file takes,
the shelf,
the crate's name and the crate root's level,
wrote its own page beside this one:
`the-mover-places-a-file-at-its-whole-path-groups-and-the-crate-root-2026-12-08.md`.

The round that taught the mover to split a folder's index into one index for each target folder,
and to remove the old index in the same commit,
wrote `the-mover-splits-an-index-into-one-index-for-each-target-folder-2026-12-08.md`.

## The commits

Each line is a commit of the branch,
its committer time from `git log --format=%cI`,
and what it did.

- `d49d2ed505` (2026-12-07T21:13:14-05:00):
  the tool,
  its two reading modules,
  its command and both unit tests.
- `8580cd918e` (2026-12-07T21:14:49-05:00):
  a declaring path is named under `src/`,
  and the tool's examples name no folder this branch moves.
- `6c1db2cc8b` (2026-12-07T21:14:54-05:00):
  the first merge of `origin/main`.
- `8ec0016095` (2026-12-07T21:15:57-05:00):
  the mover stages its paths one by one,
  because the wrapper refuses `git add --all`.
- `4b7285ba0e` (2026-12-07T21:16:06-05:00):
  the real move,
  made by the tool,
  41 paths.
- `1c42fc441d` (2026-12-07T21:17:53-05:00):
  an index's list is read from its top doc alone,
  so a correct list is kept.
- `7a64eb902b` (2026-12-07T21:17:54-05:00):
  the moved index keeps the hand-written list the move's message said it kept.
- `f8d4bac8a4` (2026-12-07T21:31:58-05:00):
  a renamed link points at the folder its new name gives.
- `488be83bb7` (2026-12-07T21:36:45-05:00):
  the moved folder's imports stand where rustfmt sorts them.
- `31c912b873` (2026-12-07T21:40:52-05:00):
  a source folder the crate does not hold is refused with a sentence naming it.
- `9b1dede6e8`:
  this page.
- `9cf7054016`:
  the last merge of `origin/main`,
  whose side was `2b0bded0a5`.

## Step 1: the state on main, as the tree answered it

Measured first on `55a7db5b2d` (2026-12-07T20:44:07-05:00,
the commit the worktree was made at),
and again at the tip in `step-1-numbers-at-the-tip.log`.
The command is beside each answer.

- `ls -a package/git-policy/cli/layout-placement/`:
  `README.md` alone.
  `decided/` did not exist then;
  it does at the tip,
  because rounds merged it on `main` between this round's start and its first merge.
- `git grep -l --fixed-strings 'layout-placement' -- package/`:
  printed nothing,
  and exited 1.
  At the tip it names the three files this round added,
  now the Rust mover in `package/git-policy/cli.container-tests/src/source_move_*.rs`,
  the placement module `package/git-policy/cli.container-tests/src/source_placement.rs`
  and their controls under `package/git-policy/cli.container-tests/tests/source_move_*.rs`
  and `source_placement_*.rs`
  (moved 2026-12-22 in `7c83fe020df`),
  which is the difference this round makes.
- `ls -a package/git-policy/cli/src/native/checkout_underlay_entry/`:
  `mod.rs`,
  `underlay_entry_read.rs`,
  `underlay_entry_verdict.rs`,
  three `_tests.rs` sidecars and a `uses/` folder holding one link,
  `testing`,
  which is the six files and the link the brief names.
- `ls -d package/git-policy/cli/src/native/the_dataset_the_checkout_sits_on`:
  failed with `No such file or directory`.
- `grep -n 'pub mod checkout_underlay_entry;' package/git-policy/cli/src/native/lib.rs`:
  `412`,
  as the brief says.
- `grep -n 'checkout_underlay_entry' package/git-policy/cli/layout-allow-list/folder-rule.txt`:
  one line,
  `:74`,
  `link src/native/checkout_underlay_entry/uses/testing not-a-source-folder`.
- `grep -c 'checkout_underlay_entry::' package/git-policy/cli/src/native/source_guard/items_nameable_from_outside_release.txt`:
  `22`,
  as the brief says.
- `wc -l package/git-policy/cli/layout-allow-list/folder-rule.txt`:
  `952`,
  as the brief says.
  Of those,
  945 are list lines
  and 7 are the header the rule reads,
  which is why the mover's own report says `945 -> 945`.
- `wc -l package/git-policy/cli/src/native/source_guard/items_nameable_from_outside_release.txt`:
  `13666`,
  as the brief says at the start.
  After this round's merge of `main` (`6c1db2cc8b`) the same command answered `13678`,
  so another round had added twelve lines between the brief's reading and this round's merge.

At the tip the same commands answer:
`lib.rs:412` is `pub mod the_dataset_the_checkout_sits_on;`,
line 74 of the allow list names the new folder,
the items list holds 22 `the_dataset_the_checkout_sits_on::` keys and 13,680 lines,
and
`git grep 'checkout_underlay_entry' -- package/` outside `package/git-policy/cli/doc/` names only a linter survey under
`package/linter/monochromatic-lint/doc/`,
which is another package's record of a measurement and not this round's to edit.

### The rows whose file is gone, reconciled

The brief asked the round to reconcile the 16 rows it measured against the data's 20
(`the-rows-whose-file-is-gone-reconciled.log`).
Both numbers are right,
and they count different things.

- Matching each of the data's 1,581 placement keys against the module names the `.rs` files under `src/native` hold gives
  16 rows whose file no longer exists:
  the nine `service_provision` rows,
  `later_step_checks`,
  `mode_awaiting_its_step`,
  `conflict_side_source`,
  `claim_time_machine_id_test_support`,
  `started_by_the_service_manager`,
  `service_busy_step_record_on_this_thread`,
  and the two `service_messages_of_...` rows.
- The data's own `rows_whose_file_is_gone` holds 20 names,
  and none of the 16 stands on it.
  Twelve of the 20 are not placement keys at all any more,
  so their rows were removed with their files,
  and eight name a module the tree holds somewhere else:
  `blob_batch` in `candidate`,
  `command_commit` and `command_options_types` in `command`,
  `current_step_record` in `foundation`,
  `single_owner_claim` and `stale_ref_lock_names` in `lock`,
  `standards_review_append` in `standards_review` and `worktree_command_facts` in `worktree`.

So this round read the 16:
a current row whose module name no file holds.
A row on the data's 20 is a row the data already knows it lost,
and no move can act on it.

## Step 2: the controls, red first and green after

The controls are the Rust tests under `package/git-policy/cli.container-tests/tests/`,
each replaying a committed fixture in a disposable folder under the crate's `target` directory:

- `package/git-policy/cli.container-tests/tests/source_placement_captured_cases.rs`:
  the placement order,
  the sidecar rules,
  and the refusals a placement can make.
- `package/git-policy/cli.container-tests/tests/source_move_composition_captured_cases.rs`
  and `source_move_apply_captured_cases.rs`:
  the dry run,
  the real run of a one-target folder,
  the file list an index keeps or is given,
  the several-target folder with its `super::` rewrite and its one added allow-list line,
  and the refusals a move makes.

The fixture is the committed case under `package/git-policy/cli.container-tests/fixtures/source-placement` or
`source-move-composition`,
staged into a disposable folder under the crate's `target` directory:
the placement fixture has its own `src/native/`,
`data.json`,
`group.json`,
`Cargo.toml` and `decided/` folder,
and the move fixture its own `src/native/`,
`layout-allow-list/folder-rule.txt`,
`data.json`,
`decided/` folder,
target tree's page,
`README.md`,
`bin/fixture_paths.ts` and `src/native/source_guard` list.
`git` in it is a stand-in the fixture writes:
it appends its words to `git.jsonl` and answers `rev-parse` with a made-up hash.
The stand-in says nothing about a real repository,
and no claim about Git's behaviour rests on it;
what it proves is the shape of the commit the mover makes,
whose pathspecs a control reads.
No test touches `package/git-policy/cli/src/`.

The brief asks the red log to be taken before the guarded code exists or with that code taken out for one run.
This round wrote the controls beside the tool,
so every red here is the second kind:
the guarded code taken out,
the whole test file run,
the log kept,
the code put back.
Each red names its control and the failed assertion.

- `unit-test-placement-red-with-the-path-reading-taken-out.log`:
  with the `#[path]` reading of a sidecar's subject taken out,
  `follows a sidecar whose name is not its subject's, by the subject's #[path] line` fails by name:
  `AssertionError: expected undefined to equal 'native/other_target/odd_guest_tests.rs'`.
- `unit-test-move-red-with-the-super-rewrite-and-the-collision-refusals-taken-out.log`:
  with the `super::` rewrite and the two collision refusals taken out,
  three controls fail by name:
  `rewrites a super:: path whose sibling ends in another target folder`
  (`expected '//! The alpha module, ...' to not include 'super::beta'`),
  `refuses a target that already holds a file, naming both paths` and
  `refuses two source files that would end at one target name` (both `expected undefined to be an instance of
  SourceFolderMoveRefusal`).
  The class this page names `SourceFolderMoveRefusal` is `SourceFolderMoveRefusalError` from 2026-12-11,
  renamed by round 852 so the repository's `unicorn(custom-error-definition)` reading accepts it;
  the log keeps the name it printed.
- `unit-test-move-red-with-the-index-list-reading-taken-out.log`:
  with the list reading broken as it was in the real move
  (it stopped at the marker's second line),
  `keeps a file list that already stands in the dependency order` fails by name:
  `expected true to equal false` on `report.index[0]?.wroteList`.
- `unit-test-move-red-with-the-link-target-rewrite-taken-out.log`:
  with a renamed link's target left pointing at the old folder,
  `moves the folder, rewrites its paths, its link, its keys and its index, and commits them` fails by name:
  `expected '../../source_folder' to equal '../../target_folder'`.

The green logs are the whole files,
each run of the whole file in its own capped scope:

- `unit-test-placement-green-whole-file.log`:
  `[PASS] places a module by its row before any rule reaches it, follows the
  split rule for a module that begins a placed module name, takes the one target of a folder for a module no row reaches,
  takes a decided row for a module in a folder the data gives no target, follows a sidecar's subject by its name, and
  keeps the subject's new name, follows a sidecar whose name is not its subject's, by the subject's #[path] line, refuses
  a module no row, no split and no folder target place, refuses a sidecar whose subject neither a name nor a #[path] line
  gives, refuses a source folder the crate does not hold, naming it`.
- `unit-test-move-green-whole-file.log` and,
  after the last mends,
  `unit-test-move-after-the-missing-folder-guard.log`:
  `[PASS] prints every file with the rule that placed it and changes
  nothing on disk, moves the folder, rewrites its paths, its link, its keys and its index, and commits them, keeps a file
  list that already stands in the dependency order, rewrites a super:: path whose sibling ends in another target folder,
  refuses a file no row and no rule places, naming it, refuses a target that already holds a file, naming both paths,
  refuses two source files that would end at one target name, stops before the commit when the check command fails, and
  names it, refuses a folder that holds an index and goes to several target folders`.

Both files end with exit status 0 and no `[FAIL]` line.

## Step 3: the tool

The tool's Rust port stands under `package/git-policy/cli.container-tests/src/`.

- `package/git-policy/cli.container-tests/src/source_placement.rs`,
  with its sibling `source_placement_*.rs` modules:
  reads `doc/planning/cli-git-source-layout-groups.json`,
  reads `layout-placement/decided/`,
  reads one source folder through `bin/source-tree-files.ts` (one visit per folder,
  never through a link),
  reads the crate's `#[path]` lines,
  and places every file by the order the placement README gives:
  a row of the data,
  then the split rule at its longest module name on an underscore boundary,
  then the one target of the source folder,
  then a decided row.
  A sidecar follows its subject,
  found from the `#[path]` line that declares it before its name,
  and a folder's index goes to the folder's one target.
- `package/git-policy/cli.container-tests/src/source_move_composition_folder.rs`,
  with its sibling `source_move_*.rs` modules:
  works out every write before anything on disk changes,
  moves the files,
  rewrites every `crate::` module path,
  every `super::` path whose sibling ends in another target folder,
  every source path and the bare folder name;
  renames and re-points the `uses/` links;
  rewrites the folder rule's allow list and the published-name list;
  writes an index's file list only where the moved list was wrong;
  runs the check command it is given;
  stages its paths;
  and makes the folder's one commit with every path it wrote as a pathspec.
- `package/git-policy/cli.container-tests/src/bin/apply_source_move_source_folder.rs`:
  the command,
  with `--source-folder`,
  `--dry-run`,
  `--message` or `--message-file`,
  `--check-command`,
  and the five paths a fixture names.
- The controls are the Rust tests under `package/git-policy/cli.container-tests/tests/source_*.rs`.

## Step 4: the placement, one line a file, and the refusals

The dry run over the real folder (`dry-run-over-the-real-folder.log` and,
after the first merge of `main`,
`dry-run-over-the-real-folder-after-the-first-merge-of-main.log`) printed six lines and `placements: 6 placed, 0 refused`:
`mod.rs` and the two release files by the folder's one target and their rows,
and the three sidecars by the rule that follows their subject.

The rule sentence of each line is the data's own,
and the two merges of the data before the move were read,
not the tool's own guesses.

The crate-wide sweep (`dry-run-over-every-folder-with-every-refusal.log`) ran the same dry run over each of the 60 source
folders the data's `folder_placement` names:

- 48 folders answered a placement,
  with 2,686 distinct source files placed and 64 refusal lines over 35 distinct files.
- 11 folders answered no placement because at least one of their files goes into a library crate this tool does not move
  (`dependent_version`,
  `foundation`,
  `lock`,
  `policy`,
  `process`,
  `push`,
  `repair`,
  `service`,
  `subvolume`,
  `transaction`,
  `worktree`),
  and the refusal names the crate and says the crate split has not lifted it.
- One folder answered no placement because it no longer exists:
  `native/checkout_underlay_entry`,
  the folder this round moved.

The 35 refused files are the table's remaining work,
not a defect of the tool:
32 stand under `native/health/`,
one in `candidate`,
one in `invocation` and one in `repo_read`,
and each refusal names the file and says no row,
no split and no one target reaches it,
and no decided row stands for it.

## Step 5: the four refusals, shown by hand

`refusals-by-hand-in-the-fixture-folder.log` holds the command and the exact message of each,
each exiting 1.
Each was run through the Rust command
`package/git-policy/cli.container-tests/src/bin/apply_source_move_source_folder.rs`,
with `--dry-run --source-folder native/split_folder --crate-root <fixture> --repository-root <fixture> --data <fixture>/data-<case>.json --decided <fixture>/decided --target-tree-files <fixture>/target-tree.md`,
on a fixture crate.
The `//package/git-policy/cli:native.move.source-folder` task runs that binary with the default paths.
The log holds the three exact lines:

- a file no row and no rule places:
  `native-move-source-folder: 'native/split_folder/beta.rs' has no placement: no row of the planning data, no module of
  its folder whose name it begins, no one target for its folder, and no row in layout-placement/decided/`.
- a target that already holds a file:
  `native-move-source-folder: 'native/target/alpha.rs' already holds a file: the target of
  'native/split_folder/alpha.rs' is not empty`.
- two source files that would end at one target name:
  `native-move-source-folder: 'native/split_folder/alpha.rs' and 'native/split_folder/beta.rs' would both end at
  'native/target/alpha.rs': the data places two source files at one target name`.
- a folder that holds an index and goes to several target folders,
  in the fixture control:
  `'native/split_folder/mod.rs' is the index of a folder the data places into 2 target folders (target_one, target_two)`.

The Rust controls replay these cases in
`package/git-policy/cli.container-tests/tests/source_placement_captured_cases.rs`,
`source_move_composition_captured_cases.rs` and `source_move_visibility_captured_cases.rs`,
and each control's red is named in the section above.

## Step 6: the four checks the decision names

- The check command:
  the mover runs the command it is given,
  from the crate's root,
  after writing and before committing,
  and stops with `SourceFolderMoveRefusal` (`SourceFolderMoveRefusalError` from 2026-12-11,
  round 852's rename) naming the command and its last lines when it exits nonzero.
  Its control fails by name on the code before that stop.
  The real move was given none,
  because the crate's check,
  its clippy and its tests
  belong on a rented machine (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`);
  the check ran there on that commit's tree,
  in the section below.
- The allow list's count:
  read before and after,
  with the data-line count and the count of each first word in the report,
  and the move's own report printed `945 -> 945`.
- The commit:
  `git commit --message <the message> -- <every path the move wrote>`,
  with no `git add` of anything else.
  The mover stages its paths with `git add -- <paths>` first,
  because Git does not take an untracked path from a pathspec alone and because the wrapper refuses `git add --all`.
- A dry run:
  prints every file with the rule that placed it,
  writes nothing,
  commits nothing and exits 0 when every file is placed.

One reading this round chose:
an allow-list line may be added for a use that stood before the move,
and only with the files that made it.
The decision at 2026-12-07T20:28:39-05:00 allows exactly that,
and a flat refusal on any growth would
make the several-target case impossible without refusing a use the tree already held.
The mover refuses a line it cannot prove,
and this round's own move added none.

## Step 7: the real move

`the-real-move-of-checkout_underlay_entry-second-run.log` is the tool's own output,
and `the-move-name-status.log` holds `git diff --name-status -M` of the move's commit `4b7285ba0e`.

The six files of the folder,
every one a rename:

- `R100 src/native/checkout_underlay_entry/mod.rs -> src/native/the_dataset_the_checkout_sits_on/mod.rs`.
- `R100 .../underlay_entry_read.rs`.
- `R099 .../underlay_entry_verdict.rs`:
  one line,
  its `crate::checkout_underlay_entry::underlay_entry_read` path.
- `R098 .../underlay_entry_read_tests.rs`:
  two lines,
  the same path and `crate::testing`.
- `R097 .../underlay_entry_verdict_tests.rs`:
  three lines,
  the same path and `crate::testing`.
- `R098 .../underlay_entry_immutable_guest_tests.rs`:
  three lines,
  the two paths it names and `crate::testing`.
- `R100 .../uses/testing`,
  the folder's own link,
  which stands at the same relative depth.

The index:
the tool read the target block at
`doc/planning/cli-git-source-layout-target-tree-files.md:2911` to `:2920` and reported
`block order underlay_entry_verdict.rs, underlay_entry_read.rs; written order underlay_entry_read.rs,
underlay_entry_verdict.rs; job sentence: The immutable covered entry of the checkout underlay, and the verdict a boot
takes before it attaches a clone.; uses row: none`.
The block's order is the reverse of the order the code asks for
(`underlay_entry_verdict.rs` uses `underlay_entry_read.rs`'s `CoveredEntryFacts`),
so the list the hand-written doc already carried is the one the top-doc rule reads;
the mover's first run wrote the block's cut sentences over it,
the mend in `1c42fc441d` made it keep a correct list,
and `7a64eb902b` put the hand-written entries back.
At the tip the module is a `R100` rename of the file it was,
whose top doc lists the two files in the order their uses ask for.
The block has no `uses/` row and the tool reports that as `none`,
which is how it tells a block with a `uses/` row from one without.

The sidecar whose name is not its subject's:
`underlay_entry_immutable_guest_tests.rs` is declared at
`underlay_entry_verdict.rs:251` by `#[path = "underlay_entry_immutable_guest_tests.rs"]`,
and no module name of its folder is a prefix of its own.
A name-only rule would have refused it;
the `#[path]` reading placed it.
370 of the crate's 1,770 `#[path]`-declared sidecars are declared by a file whose name is not their own prefix,
and `src/native/binary/binary_tests.rs` alone holds 273 `#[path]` lines.

## Step 8: every path that came with it

Named by the tool's own report,
and each verified in the diff:

- `src/native/lib.rs:412`:
  `pub mod checkout_underlay_entry;` became `pub mod the_dataset_the_checkout_sits_on;`.
  No other line of `lib.rs` names the folder:
  the module's own top doc describes it without writing its name.
- `health/doctor_zfs_route/boot_protection_checks.rs:36` and `:40`,
  `boot_protection_checks_tests.rs:24`,
  `route_test_facts_boot_and_sanoid.rs:50`.
- `machine_route_facts/one_fixtures_places_and_readers.rs:54`,
  `the_covered_entry_read.rs:14` and `:39` (the doc line names the module in backticks and came with the move),
  `the_covered_entry_read_tests.rs:63`,
  `the_machines_route_facts.rs:114`.
- `worktree_clone_mount_handler/sweep_covered_entry.rs:56` and `:60`,
  `sweep_covered_entry_tests.rs:29` and `:34`,
  `sweep_preconditions.rs:36`,
  `sweep_preconditions_tests.rs:35` and `:40`.
- The `uses/` links:
  four folders held one to the moved folder,
  not three.
  `health/uses/`,
  `health/doctor_zfs_route/uses/`,
  `machine_route_facts/uses/` and `worktree_clone_mount_handler/uses/` were renamed and re-pointed,
  and the moved folder's own `uses/testing` link moved into the target folder.
- `layout-allow-list/folder-rule.txt:74`,
  one line renamed in place.
- The 22 keys of `source_guard/items_nameable_from_outside_release.txt`,
  rewritten in place:
  the file stayed 13,678 lines
  and the move added 22 lines and removed 22.
- `source_guard/test_waits_not_yet_bounded.txt:469` and
  `source_guard/every_printed_command_ends_its_options_first_tests.rs:243`,
  both source paths.
- `e2e/step-19-guest-arms/fixture.ts:176`,
  the guest arm's test filter.
- `README.md:3749` and `SPEC.md:10745`,
  one line each.

Every other file of every other folder is byte-equal in the move's commit,
which `git diff --name-status -M` shows:
it lists no file this section does not name.

Each file this figure counts names an entry of the one ledger or a test file beside it.
The ledger is a folder of files since 2026-12-08,
`source_guard/test_waits_not_yet_bounded/`,
one `.txt` file for each source folder,
so a source path this move rewrites stands in one file of that folder now
(see `doc/the-ledger-of-unbounded-test-waits-is-one-file-for-each-source-folder-2026-12-08.md`).

## Step 9: the rented machine

The round's prefix is `gf-`,
and its machine was `gf-r1`,
made,
prepared and built by
`mise run //package/git-policy/cli:native:rented:check -- gf-r1` with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex`.

- `rented-check-gf-r1.log`:
  exit 0,
  `Checking monochromatic-git-policy-cli v0.6.1-alpha.67`,
  then `Finished `dev` profile ... in 50.95s`.
  The only `error:` lines in the log are rustup's own note while the machine was
  prepared (`$HOME differs from euid-obtained home directory`),
  which the preparation went on from.
- `rented-clippy-gf-r1.log`:
  exit 0,
  `Finished `dev` profile ... in 1m 40s`,
  no `warning:` and no `error` line of its own.
- `rented-test-the-changed-modules-and-source_guard.log`:
  the first run,
  exit 100,
  `Summary [3.791s] 966 tests run: 878 passed, 88 failed, 11637 skipped`.
  Every one of the 88 failures names the same cause,
  `cannot resolve the link .../uses/the_dataset_the_checkout_sits_on`,
  which is the mover leaving a renamed link pointing at the old folder.
  That defect is mended in `f8d4bac8a4` and has its own control,
  named above.
- `rented-test-the-changed-modules-and-source_guard-second-run.log`:
  after the mend,
  exit 0,
  `Summary [22.655s] 966 tests run: 966 passed, 11637 skipped`,
  with no `FAIL` line.
  The filters were `source_guard`,
  `the_dataset_the_checkout_sits_on`,
  `health::doctor_zfs_route`,
  `machine_route_facts` and `worktree_clone_mount_handler`,
  and `--no-fail-fast` stands in the task's own line.
  PASS lines by module:
  `source_guard` 272,
  `the_dataset_the_checkout_sits_on` 15,
  `health::doctor_zfs_route` 313,
  `machine_route_facts` 81,
  `worktree_clone_mount_handler` 285.
  The whole library target holds 12,603 tests,
  so the run was the changed modules and the whole `source_guard` module,
  not the whole target;
  `native:rented:test:binary` was not run because no file of the executable's test target changed.
- The layout lint:
  `mise exec -- monochromatic-lint package/git-policy/cli`,
  kept as `layout-lint-the-moved-package.log`
  (exit 2) and,
  on a throwaway worktree of `8ec0016095`,
  as `layout-lint-the-package-before-the-move.log` (exit 2).
  The findings are identical in both:
  45 `rust/folder-uses-links`,
  14 `rust/max-lines`,
  3 `rust/require-rustdoc`,
  one `rust/file-order-in-folder`,
  one `core/processing-failure` and 22,270 `markdown/semantic-line-breaks-at-no-boundary` warnings.
  Compared as sets of code,
  file and message,
  the only difference is the six moved files' own markdown warnings,
  which changed their path and not their text.
  No Rust finding names either the old folder or the new one,
  so the move added none and removed none.
  The Rust findings the lint reports are `main`'s:
  rounds merged uses into tolerated loops the list does not record,
  and no line of this round wrote them.

The allow list,
before the move at `8ec0016095` and at the tip (both `952` lines,
945 of them list lines):
3 `glob`,
62 `group-file`,
3 `link`,
335 `missing-link`,
34 `names-group`,
17 `summary-missing`,
1 `unused-link` and 490 `uses`,
before and after.
One line was renamed and none was deleted or added:
`link src/native/checkout_underlay_entry/uses/testing not-a-source-folder` became
`link src/native/the_dataset_the_checkout_sits_on/uses/testing not-a-source-folder`,
and it stands in the same place in the sorted list.

The published-name list stayed at 13,678 lines,
with 22 keys renamed and 22 lines rewritten in place.

## Step 10: the format check and the repository's linter

- `mise run //package/git-policy/cli:format:rust -- --check` first printed ten files it would rewrite
  (`format-rust-check.log`):
  the move rewrote module paths in place and `the_dataset_the_checkout_sits_on` sorts after `testing`,
  so `use` items stood out of order.
  `format:rust` without `--check` (`format-rust-write.log`) reordered them
  and changed nothing else,
  and the check after it (`format-rust-check-after-the-format-write.log`) printed nothing and exited 0.
- The repository's linter,
  one file at a time,
  on every path the branch changes
  (`linter-on-every-changed-path.log`):
  the three production TypeScript files and the two test files exit 0 with no finding;
  `layout-allow-list/folder-rule.txt`,
  both `source_guard` text lists and `e2e/step-19-guest-arms/fixture.ts` exit 0 with no finding;
  `README.md` exits 0 with its 509 markdown warnings,
  none on line 3749,
  and `SPEC.md` exits 0 with its 1,597,
  none on line 10745;
  the Rust files exit 1 or 2 with the package-wide findings the section above compares with `main`'s,
  and none of them names a line this round wrote.
- `mise run //package/git-policy/cli:lint:types` exits 0 on the tip
  (`lint-types-after-the-missing-folder-guard.log`),
  and its earlier runs are kept under their own names,
  the first of them
  (`lint-types-first-run.log`) being the red one that named every type error the first draft had.

## The ten kinds of the measured example

The ten kinds are the ones the hand move of `src/native/zfs_compatibility_gate/` into
`src/native/the_zfs_kernel_gate/` measured (`1a3fe5a33e` against `0ee04cbb5a`,
whose `git diff --name-status -M` is kept
as `zfs-gate-hand-move-name-status.log`).

- The moved files and their sidecars:
  rewritten,
  and each old path reported beside its new one.
- The folder's index:
  read and written.
  The tool keeps a list that stands in the dependency order and writes one that does not;
  the real move's list stood,
  so the file moved as a rename after the mend.
- `src/native/lib.rs`:
  rewritten,
  one line.
- Every `crate::<folder>::<module>` path:
  rewritten,
  in `use` trees,
  single-item lines and bodies,
  11 files plus the moved files themselves.
- `super::` paths between files that end in different folders:
  rewritten,
  and the real move exercised none,
  because all six files of the folder go to one target folder.
  The fixture's several-target folder shows it.
- The `uses/` links:
  renamed and re-pointed,
  four links of other folders and the folder's own link.
- The two lists under `layout-allow-list/`:
  `folder-rule.txt` rewritten,
  one key renamed,
  none deleted,
  none added;
  `file-rule.txt` read and reported,
  and not written,
  because no line of it names the folder.
- `source_guard/items_nameable_from_outside_release.txt`:
  22 keys rewritten in place.
- The planted-control tables,
  the test filters and the paths of `bin/`,
  `cli.fuzz/bin/`,
  `e2e/` and `mise.toml`:
  the
  move rewrote the guest arm's test filter in `e2e/step-19-guest-arms/fixture.ts` and the two `source_guard` ledgers,
  and reported that no file of `bin/`,
  `cli.fuzz/bin/` or `mise.toml` names the folder.
  A test filter the tool cannot place is refused rather than respelled,
  and no such filter came up.
- `SPEC.md` and `README.md`:
  one line each,
  joined onto the sentence that already stood there.

## The size budget

From `git diff --numstat` of the branch against its merge base (`size-budget-numstat.log`),
Rust outside test files:
34 lines added and 34 removed,
across `boot_protection_checks.rs` (2 and 2),
`route_test_facts_boot_and_sanoid.rs`
(1 and 1),
`lib.rs` (1 and 1),
`one_fixtures_places_and_readers.rs` (7 and 7),
`the_covered_entry_read.rs` (9 and 9),
`the_machines_route_facts.rs` (6 and 6),
`sweep_covered_entry.rs` (6 and 6),
`sweep_preconditions.rs` (1 and 1) and `underlay_entry_verdict.rs` (1 and 1).
`underlay_entry_read.rs` and `mod.rs` moved with no line changed.
Rust in test files:
22 added and 22 removed.
The two lists and the two documents:
`folder-rule.txt` 1 and 1,
the published-name list 22 and 22,
`test_waits_not_yet_bounded.txt` 1 and 1,
`every_printed_command_ends_its_options_first_tests.rs` 1 and 1,
`README.md` 1 and 1,
`SPEC.md` 1 and 1,
the guest fixture 1 and 1.

The tool's own code is new code of the package and counts:
3,516 lines of production TypeScript
(the placement module 960,
the mover 2,376,
the command 180) and 1,596 lines of unit test (the placement controls 491,
the mover controls 1,105),
none removed.
Those TypeScript files were ported to the Rust modules under
`package/git-policy/cli.container-tests/src/source_placement*.rs` and `source_move_*.rs`,
with their controls under `package/git-policy/cli.container-tests/tests/source_*.rs`,
moved 2026-12-22 in `7c83fe020df`.
Much of the production count is TSDoc,
which this package's linter requires on every declaration and which the rule's examples and refusals need;
the code without its comments is far smaller.
Nothing was cut from the crate,
because no state this round met made a cut safe.

## What this round chose that the brief did not decide

- The index's list.
  The mover reports the block's order and the order it wrote,
  keeps a hand-written list that stands in the dependency order,
  and writes one only where the list names a file the folder does not hold,
  leaves a file out,
  or lists a file before a file it uses.
  The block's order for this folder contradicts the code,
  so writing it would fail the top-doc rule;
  the block's job sentence is reported,
  and the index keeps the fuller hand-written statement of the same job.
  The way not taken,
  writing the block's order and its cut sentences verbatim,
  is what the first run did,
  and it cost two mends.
- An allow-list line may be added with a proof,
  as the decision at 2026-12-07T20:28:39-05:00 allows,
  rather than refusing every growth.
  The cost:
  a reader must check the printed proof,
  and the mover refuses a line it cannot prove.
- The commit's staging:
  a rename on disk then `git add -- <every path>`,
  because Git does not take an untracked path from a pathspec alone and this wrapper refuses `git add --all`.
  The way not taken,
  `git mv` per path,
  would stage renames itself but would leave a broken tree behind a refused second rename.
- A folder that holds an index and goes to several target folders is refused,
  because its `pub use` lines and its file list have to be split by a round that reads the re-exports.
  The cost:
  those folders stay for later rounds of the queue;
  the fixture shows the several-target case without an index.
- Only crate `cli` is moved.
  A file the data places into a library crate is refused with a sentence naming the crate,
  and the cost is that the 11 folders of the sweep wait for their own round after the libraries are lifted.
- The fixture commits through a stand-in `git`,
  not a real repository:
  a fixture that commits through this wrapper starts a service of the account's manager,
  and the stand-in proves the commit's shape without that.

## What could not be judged

- Nobody ran the crate's clippy or its tests on the *merged* tree after the last merge of `main`,
  only on the tree of the last machine run;
  if a later merge brings Rust into the crate,
  the logs below rest on the tree named beside them.
- The whole library target was not run:
  the filters cover the changed modules and the whole `source_guard` module,
  so a module this round did not touch is as `main` left it and no log here reads it.
- The guest arm's filter in `e2e/step-19-guest-arms/fixture.ts` is a string a guest run compares with a test name;
  no guest ran it,
  so what is checked is that it names the module path the test now has,
  not that a guest finds it.
- The data's 275 rows whose file name differs from their module name are placed by the tool's row reading,
  and no move of this round renamed a module,
  so the `#[path]` rewriting for a renamed sidecar is covered by the fixture and not by a real move.
- The linter's 45 `rust/folder-uses-links` findings stand on `main` and are nobody's here;
  whether a later round may record them is the coordinator's question,
  and this round added no line to that list.

## The last merge of main, and the checks after it

`9cf7054016` merged `origin/main` (`2b0bded0a5`) with no conflict.
What it brought into the places this round writes:
two lines another round added to `source_guard/items_nameable_from_outside_release.txt`,
which the merge put beside the 22 keys this round renamed (the list stands at 13,680 lines,
with no `checkout_underlay_entry::` key and 22 `the_dataset_the_checkout_sits_on::` keys),
new files under `src/native/commit/`,
and `layout-placement/the-libraries-the-split-lifts.json`.
It changed no line of the moved folder,
of the allow list,
or of any file the move rewrote,
and every link under `src/native` still resolves.

The checks after that merge:

- `rented-check-after-the-last-merge-of-main.log`:
  exit 0,
  `Checking monochromatic-git-policy-cli v0.6.1-alpha.67`,
  then
  `Finished `dev` profile ... in 45.20s` for the pushed build and `Finished `dev` profile ... in 15.06s` for the check.
- `rented-test-after-the-last-merge-of-main.log`:
  exit 0,
  `Summary [23.398s] 966 tests run: 966 passed, 11642 skipped`,
  no `FAIL` line,
  and the same PASS counts by module as the run before the merge:
  `source_guard` 272,
  `the_dataset_the_checkout_sits_on` 15,
  `health::doctor_zfs_route` 313,
  `machine_route_facts` 81,
  `worktree_clone_mount_handler` 285.
- `format-rust-check-after-the-last-merge-of-main.log`:
  exit 0,
  nothing printed,
  no `Diff in` line.

### The second merge of main, and the checks after it

`origin/main` moved again while this page was written,
and `da1c7c73e4` merged it (`5ac025d1a5`) with no conflict.
That merge brought 27 Rust files of other rounds,
under `binary`,
`foundation`,
`testing`,
`worktree_clone_forced_removal`,
`worktree_clone_mount_protocol`,
`worktree_clone_removal_cancel`,
`worktree_clone_removal_finish_pass` and `worktree_clone_removal_proof_and_plan`,
none in a module this round touched,
and 51 files under this package in all,
the round-reading task among them.

The checks on that merged tree,
on a second machine of the round's prefix (`gf-r2`):

- `rented-check-gf-r2-after-the-second-merge-of-main.log`:
  exit 0,
  `Checking monochromatic-git-policy-cli v0.6.1-alpha.67`,
  `Finished `dev` profile ... in 49.12s`.
- `rented-test-gf-r2-after-the-second-merge-of-main.log`:
  exit 0,
  `Summary [62.698s] 2452 tests run: 2452 passed, 10166 skipped`,
  no `FAIL` line.
  The filters were this round's five plus the modules that merge changed (`worktree_clone_removal_proof_and_plan`,
  `worktree_clone_forced_removal`,
  `worktree_clone_mount_protocol`,
  `worktree_clone_removal_cancel`,
  `worktree_clone_removal_finish_pass`,
  `foundation::`,
  `testing::` and `binary::`).
  PASS lines:
  `source_guard` 272,
  `the_dataset_the_checkout_sits_on` 15,
  `health::doctor_zfs_route` 313,
  `machine_route_facts` 81,
  `worktree_clone_mount_handler` 285,
  `worktree_clone_removal_proof_and_plan` 323,
  `worktree_clone_forced_removal` 377.
- `format-rust-check-after-the-second-merge-of-main.log`:
  exit 0,
  nothing printed.
- `lint-types-after-the-second-merge-of-main.log`:
  exit 0,
  and both unit test files pass on the merged tree
  (`unit-test-placement-after-the-second-merge-of-main.log`,
  `unit-test-move-after-the-second-merge-of-main.log`).

- `rented-clippy-gf-r3-after-the-second-merge-of-main.log`:
  exit 0 on a third machine of the prefix (`gf-r3`),
  `Checking monochromatic-git-policy-cli v0.6.1-alpha.67`,
  `Finished `dev` profile ... in 2m 05s`,
  no `warning:` line and no compile error.
  The three `error:` lines in the log are rustup's own note while the machine was prepared.
  The clippy of the first machine ran before the import reordering,
  which is why this one was run on the merged tree.

`gf-r2` and `gf-r3` were destroyed by
`mise run //package/git-policy/cli:native:rented:destroy -- gf-r2` and `... -- gf-r3`
(`rented-destroy-gf-r2.log`,
`rented-destroy-gf-r3.log`),
and the prefix's listing answers `no VM begins this round's prefix` again.

The commits after that merge change this page and nothing else,
so the Rust those logs compiled is the tip's Rust;
a Markdown page is no input of any of the checks above.

## Nothing of this round is left running

No process,
`systemd-run` scope or container of this round is left,
and every machine the round made was destroyed by
`mise run //package/git-policy/cli:native:rented:destroy -- <its name>`
(`gf-r1`,
`gf-r2` and `gf-r3`,
each of which answered `git-policy rented machine: '<its name>' is destroyed and nothing of it is left`,
in `rented-destroy-gf-r1.log`,
`rented-destroy-gf-r2.log` and `rented-destroy-gf-r3.log`).

The listing the round ends with,
`mise exec -- mvm --backend ovh list --prefix gf-`,
answers `no VM begins this round's prefix`:
zero machines of the prefix `gf-` stand.
The listing itself is in the round's private scratch file `machines-of-prefix-gf-at-the-end.txt` and not in this page,
and no label of a machine,
no address and no identifier is written here or in any commit of the branch.

## The round after this one

A second round on this tool made it move every folder the data places,
one whole move at a time,
and format what it rewrote:
its page is `package/git-policy/cli/doc/the-mover-moves-every-folder-one-whole-move-at-a-time-2026-12-08.md`,
which holds the two `mise` tasks,
the order,
what a stop leaves,
the nine reds,
and the real folder it proved the tool on.
