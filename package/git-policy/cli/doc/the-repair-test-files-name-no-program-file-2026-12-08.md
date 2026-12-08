# The repair's test files name no program file, and the controls that need the program move to it

STACKED ON `refactor/git-policy-cli-split-test-folders-library` AT `e595100333`, WHICH HAS NOT MERGED.

Status: unapproved and non-final. Written by the round of 2026-12-08; the owner declares completion.

The tip this page describes is `2d98a96c9c`, on branch
`refactor/git-policy-cli-the-repair-test-files-name-no-program-file`, whose base is `main` at `3ebca85667` plus the
test-folders library's branch, merged first as the coordinating session's note of 2026-12-08 ordered.

Three things come first because they decide how every number below reads.

1. **The base branch's tip did not parse, and this round mended part of that.** `e595100333` is called "the doubled
   brace the fixture import rewrite left in 482 files" and 31 of them still hold
   `use ...::disposable_test_folders::{{fixture, remove};` followed by a stray `};`; the crate's own test target then
   stops with `error: expected one of , or }, found ;` 31 times
   (`keep/rented-check-4-at-d13c8798f6.log`, exit 101). Two more shapes of the same damage followed, and the exact
   import that a fourth file lost was restored by hand. Nine files and 31 lines of another round's work stand in
   commits `0fd0f7e605` and `b439d5974e`. This round stopped after three passes, because the rest is the base round's
   own file-by-file repair; the base branch's report is where it belongs.
2. **`origin/main` was not merged into this branch**, and the merge was attempted and abandoned. `main` at
   `3d70c55d60` still holds the program's own `crate::testing::disposable_test_folders` module, where this branch holds
   the lifted package; the merge therefore conflicts in 35 files, all of them the base branch's lift against main's
   older layout (`layout-placement/decided/native__testing.json`, `source_guard/test_waits_not_yet_bounded/*.txt`,
   `merge/*_tests.rs`, `worktree/*_tests.rs` and the rest). Resolving them is the base round's work, so the merge was
   aborted with the guard's own hatch and the tree is exactly at `d13c8798f6`'s content plus this round's later
   commits. The coordinating session's note of 2026-12-08 provides for this: a stacked round is run once more when its
   base has merged, for the merge of `main` and the runs only.
3. **Because of (1) and (2), the whole-run controls could not all be made on one tree that builds.** The runs that
   prove this round's work are on `728e6aca1e`, whose tree built (`keep/rented-check-3-at-576d00f2e6-plus-uncommitted.log`,
   exit 0); the last runs are on `4366e62e99`, whose tree also built but which carries other rounds' files too. Each
   log below names its commit.

## Step 1: the count of the round, at the base

Read from
`package/git-policy/cli/doc/the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-every-path-the-split-command-counts-for-round-5.json`,
keeping the rows whose `user` is `fix-packages-after-copying-a-folder` and whose `test` is `true`:

```
python3 -c "import json;d=json.load(open('<the file>'));rows=[r for r in d['program'] if r['user']=='fix-packages-after-copying-a-folder' and r['test']];print(len(rows)); ..."
```

**59 rows in 9 files**, which is the brief's own figure, and the per-file counts match it line for line:
`package_repair_cargo_lock_tests.rs` 1, `package_repair_cargo_tests.rs` 17, `package_repair_command_tests.rs` 11,
`package_repair_pnpm_tests.rs` 3, `package_repair_tests.rs` 13, `package_repair_toolchain_tests.rs` 6,
`package_repair_touches_only_its_own_worktree_tests.rs` 1, `package_repair_tree_clone_tests.rs` 1,
`native/worktree/shell_quote_tests.rs` 6.

The scripts the measurement page keeps, run on this base
(`package/git-policy/cli/doc/the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-the-scripts-behind-every-count.txt`,
`scan.py` and `classify.py` extracted whole into the run's scratch folder), answer

```
files 4536 placed 0 uses 41596 unresolved kinds 398
```

so they count nothing this round can use, and the reason is the placement page: `scan.py` reads
`doc/planning/cli-git-source-layout-target-tree-files.md` with
`^package/([a-z0-9-]+)/(?:core-rust|cli)/src/(.*?)/?$`, and that page now writes each row as
`<file>.rs  <- src/native/<folder>/<file>.rs`, so no line matches and `placed` is 0 for every file. The 59 rows are a
fact of the 2026-12-07 tree; the page has been rewritten since and the scripts were never updated with it.

So this round counted its own tree with the split command's own reader instead, which is what
`mise run //package/git-policy/cli:split:left` counts round 5 with: a probe in the run's scratch folder
(`probe/program-uses-of-one-library.ts`) calls `placementDataOf`, `placementTreeOf`, `placementsIn`, `orderOf` and
`countedPathsOfACrateFile` exactly as `bin/the-crate-split-rounds-left-round-five.ts` does, once per file, and prints
the paths whose use it names the program. On the base that is:

- the whole library: **77 program uses in 49 placed files**, 26 files naming one;
- the library's **test files: 35 program uses in 9 files**.

The 59 and the 35 are two counts of two things: the JSON's rows are `(file, module, path)` triples of a scanner of its
own, and the 35 are the split command's own written paths. Shell_quote's six rows are part of both counts.

## Step 2: each of the nine files, and what it names now

| the file | before | after |
| --- | --- | --- |
| `repair/package_repair_cargo_lock_tests.rs` | 1 row, 0 program uses at this base | unchanged: names `fixture`, `remove` from the library |
| `repair/package_repair_cargo_tests.rs` | 9 program uses in 3 controls | 0: names `fixture`, `remove` from the library |
| `repair/package_repair_command_tests.rs` | 5 program uses (`StartDirectory::at`) in 3 controls | 0 |
| `repair/package_repair_pnpm_tests.rs` | 1 program use (`StartDirectory::at`) in its one `scene`, which every one of its 5 controls reads | deleted: all 5 controls moved |
| `repair/package_repair_tests.rs` | 14 program uses in one `Scene` every one of its 14 controls reads | deleted: 13 controls moved, 1 moved elsewhere |
| `repair/package_repair_toolchain_tests.rs` | 2 program uses (`StartDirectory::at`, `take_notices`) in a `scene` every one of its 20 controls reads | deleted: all 20 controls moved |
| `repair/package_repair_touches_only_its_own_worktree_tests.rs` | 1 row, 0 program uses at this base | unchanged |
| `repair/package_repair_tree_clone_tests.rs` | 1 row, 0 program uses at this base | unchanged |
| `worktree/shell_quote_tests.rs` | 4 program uses (3 `git`, 1 `hexadecimal_of_bytes`) | 0: two controls moved, five stay |

Four of the nine named zero program uses at this base before this round touched them, because other rounds had already
paid their rows; the round's own count is the 35 above, and the number of files it had to change is six.

## Step 3: every control that moved

Each new file is a sidecar that stands beside the program file it needs and is declared by a `#[path]` line from that
file, so the sidecar rule places it in the program folder the placement data gives its subject. The placement of each
was read back with the same reader (`probe/placement-of.ts`):

- `foundation/a_program_is_found_where_the_start_directory_points_tests.rs` (3 controls) and
  `foundation/the_pnpm_repair_of_a_worktree_that_starts_there_tests.rs` (5) and
  `foundation/the_toolchain_repair_of_a_worktree_that_starts_there_tests.rs` (20) and
  `transaction/../the_repairs_a_new_worktree_gets_tests.rs` (13) are declared from
  `foundation/start_directory.rs`, and their placement is `cli/the_words_meant_for_this_wrapper`, the folder the
  placement data gives `foundation/start_directory.rs`.
- `transaction/the_repairs_a_new_worktree_gets_tests.rs` (13 controls) and
  `transaction/the_manifest_folders_a_repair_is_given_tests.rs` (2) are declared from
  `transaction/the_git_facts_a_package_repair_is_given.rs`, and their placement is
  `cli/repairs_the_service_runs_for_a_new_worktree`, the row that file's own decided row gives it.
- `repair/a_staged_workspace_waits_at_its_prewarm_name_tests.rs` (1 control) is declared from
  `repair/package_repair_prewarm_job.rs`, placement `cli/repairs_the_service_runs_for_a_new_worktree`.
- `worktree/a_repairs_steps_reach_the_adds_own_timing_record_tests.rs` (1 control) is declared from
  `worktree/add_timing.rs`, placement `cli/recording_where_worktree_add_spent_its_time`.
- `worktree/a_real_git_removes_the_worktree_the_mark_names_tests.rs` (1 control) is declared from
  `worktree/worktree_finish_commands.rs`, placement `cli/making_a_worktree_quickly`.
- `foundation/every_real_shell_reads_every_kind_of_word_to_the_same_bytes_tests.rs` (1 control) is declared from
  `foundation/hexadecimal_of_bytes.rs`, placement `text-time-and-log-line-formats/text_time_and_records_written_like_javascript`.

`worktree/shell_quote_tests.rs`'s Git-needing control found no home in `clearing_leftover_reference_locks/`: that folder
holds the stale-ref-lock files of `lock/`, and the sentence the control proves (`git worktree remove --force <operand>`)
is printed by `worktree/worktree_finish_commands.rs` (`format!("git worktree remove --force {operand}")` at line 78,
built from `shell_quote` and `operand_after_the_end_of_options`), whose placement row is `making_a_worktree_quickly`.
A cheaper home therefore exists at this base and is the one used.

Every control kept its own fixture folder and its own bound as it moved: each new file still calls `fixture(<its own
name>)` and `remove(&root)`, and the two waits that moved needed no new bound, because their ledger lines followed them
(`a_repository_at` left `repair.txt` for `transaction.txt`, `dead_process_number` left `repair.txt` for
`foundation.txt`), each written at its file's new path.

## Step 4: the count at 0 on the tip

`probe/program-uses-of-one-library.ts` on the tip reads:

- the library's test files: **0 program uses in 9 files**;
- the whole library: **42 program uses in 46 placed files**.

The 42 that remain are release files of the library, which other rounds own
(`package_repair.rs` 4, `package_repair_cargo_lock_keeping_the_bytes.rs` 3, `package_repair_cargo_lock_never_replacing.rs` 3,
`package_repair_toolchain_copy_removal.rs` 3, `package_repair_toolchain_object_identity.rs` 2, and so on).

The control `bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts` holds this count and the move:
its real-tree cases are red at the base
(`keep/control-red-4-the-repair-librarys-test-files-name-no-program-file-at-c01511280d.log`, two cases failing from
their own assertions; the first line of the failure names `repair/package_repair_cargo_tests.rs: crate::testing::test_support::...`)
and green at `728e6aca1e`
(`keep/control-green-summary-the-repair-librarys-test-files-name-no-program-file.txt` holds the harness's own
`[PASS] reads the test files ..., finds no test file ..., places the toolchain repair's controls in the program, and
reads no test file of the library by that name, ... reads no library test file in a tree that holds none (948ms)`
line, exit 0). Its three planted fixture cases pass on both arms, so the reader is proved able to report a use and to
read a tree that has none.

## Step 5: the runs on the rented machine

Every call is `mise run //package/git-policy/cli:<task> -- gl-r1` with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex`,
inside `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=14G CPUQuota=300% TasksMax=2048
IOWeight=100 RuntimeMaxSec=3380`, and every log is under `keep/`.

- **`native:rented:check`**
  - `keep/rented-check-1-at-576d00f2e6.log`: exit 101, 16 errors, each mended in `25ff974712`.
  - `keep/rented-check-2-at-576d00f2e6-plus-uncommitted.log`: exit 101, 9 errors, each mended in the same commit.
  - `keep/rented-check-3-at-576d00f2e6-plus-uncommitted.log`: **exit 0**, `Finished dev profile ... in 50.81s`, the
    crate and the fuzz sidecar both checked.
  - `keep/rented-check-4-at-d13c8798f6.log`: exit 101, the base branch's 31 doubled braces.
  - `keep/rented-check-5/6/7-*.log`: exit 101 each, three more rounds of the base branch's damage.
- **`native:rented:clippy`**
  - `keep/rented-clippy-1-at-25ff974712.log`: exit 101, 3 findings in files this round wrote (mended in `728e6aca1e`)
    and 6 in files it did not.
  - `keep/rented-clippy-2-at-25ff974712-plus-uncommitted.log`: **exit 101 with all 6 remaining findings in files this
    round did not change**: `src/testing/test_support.rs:37` (empty line after doc comment) and `:314`
    (`run_fixture_root` is never used), `src/candidate/candidate_consumer_tests.rs:66` (the same clippy lint),
    `src/binary/binary_tests.rs:58` (unused import `PlanAttempt`),
    `src/binary/binary_support_fixture_service.rs:96` (unused import `spawn_owned`) and
    `src/binary/binary_support_fixture_directories.rs:48` and `:241` (the same lint). Every one of those files differs
    from `origin/main` only by the base branch's work (`git diff --stat origin/main...HEAD` names all five), so they are
    the base round's to mend and not this round's.
- **`native:rented:test`, filtered by the top folder of every file this round changed**
  (`foundation::start_directory::`, `foundation::hexadecimal_of_bytes::`,
  `transaction::the_git_facts_a_package_repair_is_given::`, `repair::package_repair`,
  `worktree::add_timing::`, `worktree::shell_quote::`, `worktree::worktree_finish_commands::`):
  `keep/rented-test-1-at-728e6aca1e.log`, **exit 0**, its own summary line
  `Summary [ 14.367s] 231 tests run: 231 passed, 12380 skipped`.
- **`native:rented:test` with the whole `source_guard` module** added to those filters:
  `keep/rented-test-2-at-4366e62e99.log`, exit 100, `Summary [ 37.538s] 524 tests run: 523 passed, 1 failed, 12088
  skipped`. The one FAIL is `source_guard::lists_are_slices_tests::no_constant_list_of_text_carries_a_hand_counted_length`,
  panicking at `src/source_guard/lists_are_slices_tests.rs:310` with `testing/the_statements_of_the_run.rs:49` : the
  base branch's `pub(crate) const THE_FOUR_PID_NAMESPACE_CONTROLS: [&str; 4]`, a list of text carrying a hand-counted
  length. That file is the base branch's and this round did not touch it; the line came with `8f8657bf25`.
  `every_test_wait_is_bounded` PASSED in that run, by name, so the two ledger lines this round moved are right.
- **`native:rented:test:binary`** was not run: this round changed no file under `src/binary/`.

The PASS count of each moved module, by search of the log:

```
foundation::start_directory::a_program_is_found_where_the_start_directory_points_tests::      3
foundation::start_directory::the_pnpm_repair_of_a_worktree_that_starts_there_tests::         5
foundation::start_directory::the_toolchain_repair_of_a_worktree_that_starts_there_tests::   20
foundation::hexadecimal_of_bytes::every_real_shell_reads_every_kind_of_word_to_the_same_bytes_tests:: 1
transaction::the_git_facts_a_package_repair_is_given::the_repairs_a_new_worktree_gets_tests:: 13
transaction::the_git_facts_a_package_repair_is_given::the_manifest_folders_a_repair_is_given_tests:: 2
repair::package_repair_prewarm_job::a_staged_workspace_waits_at_its_prewarm_name_tests::      1
worktree::worktree_finish_commands::a_real_git_removes_the_worktree_the_mark_names_tests::   1
worktree::add_timing::a_repairs_steps_reach_the_adds_own_timing_record_tests::               1
foundation::start_directory::                                                                31
foundation::hexadecimal_of_bytes::                                                            3
transaction::the_git_facts_a_package_repair_is_given::                                        15
repair::package_repair                                                                       159
worktree::add_timing::                                                                       14
worktree::shell_quote::                                                                      5
worktree::worktree_finish_commands::                                                         4
```

The count of 0 for a module is not reachable here: the one filter that matched nothing,
`repair::a_staged_workspace_waits_at_its_prewarm_name_tests::`, is a module path that does not exist, and the file ran
under `repair::package_repair`, where the PASS line above names it.

**`format:rust -- --check`**, in this worktree: `keep/format-check-2.log` exit 1 with 52 diffs (the base branch's
import rewrite left the group indented for a block that no longer stands), then the task without `--check` in
`4366e62e99` (`keep/format-write-1.log`), and `keep/format-check-3-after-write.log` **exit 0 with no diff**.

**The repository linter** on every file this round changed: one finding on a line this round wrote, an error of
`markdown/semantic-line-breaks` at `a_program_is_found_where_the_start_directory_points_tests.rs:4`, mended in
`2d98a96c9c`. What remains on those files is `markdown/semantic-line-breaks-at-no-boundary` at `severity: warn`, on
text moved verbatim from files that already held it.

## Step 6: the controls

- the count of step 1 for this library, at its base value and at 0 on the tip: red at
  `fcd753a5b0` (`keep/control-red-4-...log`), green at `728e6aca1e`
  (`keep/control-green-summary-...txt`), with the reader's own planted cases green on both arms.
- the library's own crate's dependencies do not change: `cargo tree --depth 1 --locked --offline` in
  `package/git-policy/cli` exits 0 (`keep/cargo-tree-depth-1-at-728e6aca1e.log`) and prints the same 25 entries and the
  one `[dev-dependencies]` entry, `monochromatic-disposable-test-folders`, that the base branch added;
  `git diff origin/refactor/git-policy-cli-split-test-folders-library HEAD -- package/git-policy/cli/Cargo.toml
  package/git-policy/cli/Cargo.lock` is **empty**, so the tree is unchanged between the two arms and the listing is the
  same on both. The base branch's own change to those two files is `git diff origin/main
  origin/refactor/git-policy-cli-split-test-folders-library`: `9 +` lines in each.
- every module this round moved passes in its new file, named above.

## Step 7: every file touched, and why

This round's own commits, oldest first, each pushed:

- `fcd753a5b0` **test(git-policy-cli)**: the control,
  `bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts`, committed red.
- `edd5663c52` + `576d00f2e6` **refactor(git-policy-cli)**: the nine new test files and the six library test files left
  with only what a library may name; `repair/package_repair_pnpm_tests.rs`, `repair/package_repair_tests.rs` and
  `repair/package_repair_toolchain_tests.rs` deleted with their `mod` lines; the two ledger lines moved. The second
  commit carries the nine files the first one's pathspec left out, and says so.
- `25ff974712` **fix(git-policy-cli)**: nine names the first check refused :
  `pub(crate) mod tests` in `worktree/shell_quote.rs` and `repair/package_repair_cargo.rs`, `pub(crate)` on
  `LOCK_FILE`/`LONGEST_RECORD` and on `names_and_bounds`, `pub(crate)` on
  `the_repairs_a_new_worktree_gets_tests` and on `Scene::destination`, and `OsStrExt` in the two moved shell controls.
- `728e6aca1e` **refactor(git-policy-cli)**: three imports nobody used.
- `d13c8798f6` **merge**: the base branch again, resolving its fixture-import rewrite against the two files this round
  emptied of program imports.
- `0fd0f7e605`, `b439d5974e` **fix(git-policy-cli)**: the base branch's doubled braces and its stray `};`, `{` and lost
  `use` line, as step 0 describes.
- `4366e62e99` **style(git-policy-cli)**: `format:rust` without `--check`, 48 files.
- `2d98a96c9c` **style(git-policy-cli)**: the one linter error on a line this round wrote.

Against the base branch's tip (`git diff origin/refactor/git-policy-cli-split-test-folders-library HEAD`) the branch is
504 files, 2461 insertions and 1023 deletions; most of that is the merge of that branch's own tip `e595100333` and the
48-file format commit. **Outside test files this round adds 62 lines and removes 38**: 21 and 0 in
`foundation/start_directory.rs`, 14 and 0 in `transaction/the_git_facts_a_package_repair_is_given.rs`, 7 and 0 in
`worktree/add_timing.rs`, 6 and 0 in `worktree/worktree_finish_commands.rs`, 7 and 0 in
`foundation/hexadecimal_of_bytes.rs`, 6 and 0 in `repair/package_repair_prewarm_job.rs`, 2 and 2 in
`repair/package_repair_toolchain_names_and_bounds.rs`, 1 and 1 in `worktree/shell_quote.rs`, 1 and 1 in
`repair/package_repair_cargo.rs`, 1 and 0 in `repair/package_repair_toolchain.rs`, 0 and 5 in
`repair/package_repair.rs`, 0 and 5 in `repair/package_repair_pnpm.rs`, and the rest is the base branch's
`testing/test_support.rs` and the format commit.

## What this brief left to me, and what each choice costs

1. **A new test file in a target folder that holds no subject gets no placement, and a test-only file that is not a
   `_tests.rs` sidecar is a linter error.** The brief asks for "a test file of its own named for what it controls,
   declared by a `#[path]` line from the program file it exercises", standing in the program folder the placement data
   gives. Two probes at this base decided the shape: a `_tests.rs` in a folder with no subject is placed by nothing
   (measured with `probe/placement-of.ts` on the base's `testing/the_words_a_printed_command_holds_tests.rs`, which
   reads `NO ROW`), and a file that is not a `_tests.rs` sidecar and holds a `#[test]` is
   `rust/tests-in-sidecars` from the repository's linter. So each moved control is a sidecar that stands **beside** the
   program file it needs and is declared from it: its placement is that file's placement, which is the program folder the
   data names, and it stands where 1747 other sidecars of this crate stand until round 7's mover carries it.
   *Way not taken:* a file standing in the target folder itself, with a decided row of its own. *Its cost:* a new
   top-level target folder with a `mod.rs`, a `uses/` folder of links and a `pub mod` line in a group index that does not
   stand yet, all of which is round 7's mover's work, and one reading of round 7 turns red for each sidecar whose
   subject is not in its folder.
2. **Whole test files moved rather than split.** `package_repair_pnpm_tests.rs`, `package_repair_tests.rs` and
   `package_repair_toolchain_tests.rs` each build one `Scene` that every one of their controls reads, and that `Scene`
   hands the repair a `RepairEnvironment`, whose `start_directory` is the program's own `StartDirectory` and has no
   default. Splitting them would have needed a shared helper file of the program and `pub(crate)` on a dozen items.
   *Way not taken:* the split. *Its cost:* a helper file in one program folder that the other program folders' controls
   name, and three files of the library shrinking instead of being deleted.
3. **One control moved to the file that prints the sentence it proves.** The brief names
   `clearing_leftover_reference_locks/` for shell_quote's Git-needing control. That folder's files are the stale-ref-lock
   files of `lock/`, and the sentence the control proves is printed by `worktree/worktree_finish_commands.rs`.
   *Way not taken:* a sidecar in `src/lock/`. *Its cost:* a placement folder (`clearing_leftover_reference_locks`) whose
   files have nothing to do with the control, and a `#[path]` line in `stale_ref_lock_killed_git.rs` naming a control of
   quoting.

## What was not run, and why

- `native:rented:test:binary`: this round changed no file under `src/binary/`.
- A whole run of the library target: the tree at the tip holds the base branch's lift, whose own controls other rounds
  prove; this round filtered by the top folder of every file it changed, as the brief asks.
- The merge of `origin/main`, as step 0 (2) says.
- A second mend pass over the base branch's remaining parse damage: three passes were spent, and the rest is the base
  round's file-by-file repair.

## Nothing of this round is left running

No process, `systemd-run` unit, container or guest of mine stands: `mise run //package/git-policy/cli:native:rented:destroy
-- gl-r1` answered `'gl-r1' is destroyed and nothing of it is left` (`keep/rented-destroy-2.log`), and
`mise exec -- mvm --backend ovh list --prefix gl-` printed no line holding the prefix (kept in a private file in the
scratch folder, never in a committed one; the count of machines of that prefix is 0). No machine label, address,
identifier, project, account or key is in any file this round committed.
