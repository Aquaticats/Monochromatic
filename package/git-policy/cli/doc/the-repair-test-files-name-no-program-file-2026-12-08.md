# The repair's test files name no program file, and the controls that need the program move to it

STACKED ON `refactor/git-policy-cli-split-test-folders-library` AT `e595100333`,
WHICH HAS NOT MERGED.

Status:
unapproved and non-final.
Written by the round of 2026-12-08;
the owner declares completion.

The tip this page describes is `2d98a96c9c`,
on branch
`refactor/git-policy-cli-the-repair-test-files-name-no-program-file`,
whose base is `main` at `3ebca85667` plus the
test-folders library's branch,
merged first as the coordinating session's note of 2026-12-08 ordered.

Three things come first because they decide how every number below reads.

1. **The base branch's tip did not parse,
   and this round mended part of that.**
   `e595100333` is called "the doubled
   brace the fixture import rewrite left in 482 files" and 31 of them still hold
   `use ...::disposable_test_folders::{{fixture, remove};` followed by a stray `};`;
   the crate's own test target then
   stops with `error: expected one of , or }, found ;` 31 times
   (`keep/rented-check-4-at-d13c8798f6.log`,
   exit 101).
   Two more shapes of the same damage followed,
   and the exact
   import that a fourth file lost was restored by hand.
   Nine files and 31 lines of another round's work stand in
   commits `0fd0f7e605` and `b439d5974e`.
   This round stopped after three passes,
   because the rest is the base round's
   own file-by-file repair;
   the base branch's report is where it belongs.
2. **`origin/main` was not merged into this branch**,
   and the merge was attempted and abandoned.
   `main` at
   `3d70c55d60` still holds the program's own `crate::testing::disposable_test_folders` module,
   where this branch holds
   the lifted package;
   the merge therefore conflicts in 35 files,
   all of them the base branch's lift against main's
   older layout (`layout-placement/decided/native__testing.json`,
   `source_guard/test_waits_not_yet_bounded/*.txt`,
   `merge/*_tests.rs`,
   `worktree/*_tests.rs` and the rest).
   Resolving them is the base round's work,
   so the merge was
   aborted with the guard's own hatch and the tree is exactly at `d13c8798f6`'s content plus this round's later
   commits.
   The coordinating session's note of 2026-12-08 provides for this:
   a stacked round is run once more when its
   base has merged,
   for the merge of `main` and the runs only.
3. **Because of (1) and (2),
   the whole-run controls could not all be made on one tree that builds.**
   The runs that
   prove this round's work are on `728e6aca1e`,
   whose tree built (`keep/rented-check-3-at-576d00f2e6-plus-uncommitted.log`,
   exit 0);
   the last runs are on `4366e62e99`,
   whose tree also built but which carries other rounds' files too.
   Each log below names its commit.

## Step 1: the count of the round, at the base

Read from
`package/git-policy/cli/doc/the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-every-path-the-split-command-counts-for-round-5.json`,
keeping the rows whose `user` is `fix-packages-after-copying-a-folder` and whose `test` is `true`:

```sh
python3 -c "import json;d=json.load(open('<the file>'));rows=[r for r in d['program'] if r['user']=='fix-packages-after-copying-a-folder' and r['test']];print(len(rows)); ..."
```

**59 rows in 9 files**,
which is the brief's own figure,
and the per-file counts match it line for line:
`package_repair_cargo_lock_tests.rs` 1,
`package_repair_cargo_tests.rs` 17,
`package_repair_command_tests.rs` 11,
`package_repair_pnpm_tests.rs` 3,
`package_repair_tests.rs` 13,
`package_repair_toolchain_tests.rs` 6,
`package_repair_touches_only_its_own_worktree_tests.rs` 1,
`package_repair_tree_clone_tests.rs` 1,
`native/worktree/shell_quote_tests.rs` 6.

The scripts the measurement page keeps,
run on this base
(`package/git-policy/cli/doc/the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-the-scripts-behind-every-count.txt`,
`scan.py` and `classify.py` extracted whole into the run's scratch folder),
answer

```text
files 4536 placed 0 uses 41596 unresolved kinds 398
```

so they count nothing this round can use,
and the reason is the placement page:
`scan.py` reads `doc/planning/cli-git-source-layout-target-tree-files.md` with
`^package/([a-z0-9-]+)/(?:core-rust|cli)/src/(.*?)/?$`,
and that page now writes each row as
`<file>.rs  <- src/native/<folder>/<file>.rs`,
so no line matches and `placed` is 0 for every file.
The 59 rows are a
fact of the 2026-12-07 tree;
the page has been rewritten since and the scripts were never updated with it.

So this round counted its own tree with the split command's own reader instead,
which is what
`mise run //package/git-policy/cli:split:left` counts round 5 with:
a probe in the run's scratch folder
(`probe/program-uses-of-one-library.ts`) calls `placementDataOf`,
`placementTreeOf`,
`placementsIn`,
`orderOf` and
`countedPathsOfACrateFile` exactly as `bin/the-crate-split-rounds-left-round-five.ts` does,
once per file,
and prints the paths whose use it names the program.
On the base that is:

- the whole library:
  **77 program uses in 49 placed files**,
  26 files naming one;
- the library's **test files:
  35 program uses in 9 files**.

The 59 and the 35 are two counts of two things:
the JSON's rows are `(file, module, path)` triples of a scanner of its
own,
and the 35 are the split command's own written paths.
Shell_quote's six rows are part of both counts.

## Step 2: each of the nine files, and what it names now

Each file,
with what it held at this base and what it holds now:

- `repair/package_repair_cargo_lock_tests.rs` held 1 row and 0 program uses at this base,
  and is unchanged,
  naming `fixture` and `remove` from the library.
- `repair/package_repair_cargo_tests.rs` held 9 program uses in 3 controls,
  and holds none now;
  it names `fixture` and `remove` from the library.
- `repair/package_repair_command_tests.rs` held 5 program uses of `StartDirectory::at` in 3 controls,
  and holds none now.
- `repair/package_repair_pnpm_tests.rs` held 1 program use of `StartDirectory::at` in its one `scene`,
  which every one of its 5 controls read,
  and the file is gone now,
  because all 5 controls moved.
- `repair/package_repair_tests.rs` held 14 program uses in one `Scene`,
  which every one of its 14 controls read,
  and the file is gone now:
  13 controls moved and 1 moved elsewhere.
- `repair/package_repair_toolchain_tests.rs` held 2 program uses,
  `StartDirectory::at` and `take_notices`,
  in a `scene` every one of its 20 controls read,
  and the file is gone now,
  because all 20 controls moved.
- `repair/package_repair_touches_only_its_own_worktree_tests.rs` held 1 row and 0 program uses at this base,
  and is unchanged.
- `repair/package_repair_tree_clone_tests.rs` held 1 row and 0 program uses at this base,
  and is unchanged.
- `worktree/shell_quote_tests.rs` held 4 program uses,
  3 of `git` and 1 of `hexadecimal_of_bytes`,
  and holds none now:
  two controls moved and five stay.

Four of the nine named zero program uses at this base before this round touched them,
because other rounds had already
paid their rows;
the round's own count is the 35 above,
and the number of files it had to change is six.

## Step 3: every control that moved

Each new file is a sidecar that stands beside the program file it needs and is declared by a `#[path]` line from that
file,
so the sidecar rule places it in the program folder the placement data gives its subject.
The placement of each
was read back with the same reader (`probe/placement-of.ts`):

- `foundation/a_program_is_found_where_the_start_directory_points_tests.rs` (3 controls) and
  `foundation/the_pnpm_repair_of_a_worktree_that_starts_there_tests.rs` (5) and
  `foundation/the_toolchain_repair_of_a_worktree_that_starts_there_tests.rs` (20) and
  `transaction/../the_repairs_a_new_worktree_gets_tests.rs` (13) are declared from
  `foundation/start_directory.rs`,
  and their placement is `cli/the_words_meant_for_this_wrapper`,
  the folder the
  placement data gives `foundation/start_directory.rs`.
- `transaction/the_repairs_a_new_worktree_gets_tests.rs` (13 controls) and
  `transaction/the_manifest_folders_a_repair_is_given_tests.rs` (2) are declared from
  `transaction/the_git_facts_a_package_repair_is_given.rs`,
  and their placement is
  `cli/repairs_the_service_runs_for_a_new_worktree`,
  the row that file's own decided row gives it.
- `repair/a_staged_workspace_waits_at_its_prewarm_name_tests.rs` (1 control) is declared from
  `repair/package_repair_prewarm_job.rs`,
  placement `cli/repairs_the_service_runs_for_a_new_worktree`.
- `worktree/a_repairs_steps_reach_the_adds_own_timing_record_tests.rs` (1 control) is declared from
  `worktree/add_timing.rs`,
  placement `cli/recording_where_worktree_add_spent_its_time`.
- `worktree/a_real_git_removes_the_worktree_the_mark_names_tests.rs` (1 control) is declared from
  `worktree/worktree_finish_commands.rs`,
  placement `cli/making_a_worktree_quickly`.
- `foundation/every_real_shell_reads_every_kind_of_word_to_the_same_bytes_tests.rs` (1 control) is declared from
  `foundation/hexadecimal_of_bytes.rs`,
  placement `text-time-and-log-line-formats/text_time_and_records_written_like_javascript`.

`worktree/shell_quote_tests.rs`'s Git-needing control found no home in `clearing_leftover_reference_locks/`:
that folder
holds the stale-ref-lock files of `lock/`,
and the sentence the control proves (`git worktree remove --force <operand>`)
is printed by `worktree/worktree_finish_commands.rs` (`format!("git worktree remove --force {operand}")` at line 78,
built from `shell_quote` and `operand_after_the_end_of_options`),
whose placement row is `making_a_worktree_quickly`.
A cheaper home therefore exists at this base and is the one used.

Every control kept its own fixture folder and its own bound as it moved:
each new file still calls `fixture(<its own
name>)` and `remove(&root)`,
and the two waits that moved needed no new bound,
because their ledger lines followed them
(`a_repository_at` left `repair.txt` for `transaction.txt`,
`dead_process_number` left `repair.txt` for
`foundation.txt`),
each written at its file's new path.

## Step 4: the count at 0 on the tip

`probe/program-uses-of-one-library.ts` on the tip reads:

- the library's test files:
  **0 program uses in 9 files**;
- the whole library:
  **42 program uses in 46 placed files**.

The 42 that remain are release files of the library,
which other rounds own
(`package_repair.rs` 4,
`package_repair_cargo_lock_keeping_the_bytes.rs` 3,
`package_repair_cargo_lock_never_replacing.rs` 3,
`package_repair_toolchain_copy_removal.rs` 3,
`package_repair_toolchain_object_identity.rs` 2,
and so on).

The control `bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts` holds this count and the move:
its real-tree cases are red at the base
(`keep/control-red-4-the-repair-librarys-test-files-name-no-program-file-at-c01511280d.log`,
two cases failing from
their own assertions;
the first line of the failure names `repair/package_repair_cargo_tests.rs: crate::testing::test_support::...`)
and green at `728e6aca1e`
(`keep/control-green-summary-the-repair-librarys-test-files-name-no-program-file.txt` holds the harness's own
`[PASS] reads the test files ..., finds no test file ..., places the toolchain repair's controls in the program, and
reads no test file of the library by that name, ... reads no library test file in a tree that holds none (948ms)`
line,
exit 0).
Its three planted fixture cases pass on both arms,
so the reader is proved able to report a use and to
read a tree that has none.

## Step 5: the runs on the rented machine

Every call is `mise run //package/git-policy/cli:<task> -- gl-r1` with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex`,
inside `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=14G CPUQuota=300% TasksMax=2048
IOWeight=100 RuntimeMaxSec=3380`,
and every log is under `keep/`.

- **`native:rented:check`**
  - `keep/rented-check-1-at-576d00f2e6.log`:
    exit 101,
    16 errors,
    each mended in `25ff974712`.
  - `keep/rented-check-2-at-576d00f2e6-plus-uncommitted.log`:
    exit 101,
    9 errors,
    each mended in the same commit.
  - `keep/rented-check-3-at-576d00f2e6-plus-uncommitted.log`:
    **exit 0**,
    `Finished dev profile ... in 50.81s`,
    the crate and the fuzz sidecar both checked.
  - `keep/rented-check-4-at-d13c8798f6.log`:
    exit 101,
    the base branch's 31 doubled braces.
  - `keep/rented-check-5/6/7-*.log`:
    exit 101 each,
    three more rounds of the base branch's damage.
- **`native:rented:clippy`**
  - `keep/rented-clippy-1-at-25ff974712.log`:
    exit 101,
    3 findings in files this round wrote (mended in `728e6aca1e`)
    and 6 in files it did not.
  - `keep/rented-clippy-2-at-25ff974712-plus-uncommitted.log`:
    **exit 101 with all 6 remaining findings in files this
    round did not change**:
    `src/testing/test_support.rs:37` (empty line after doc comment) and `:314`
    (`run_fixture_root` is never used),
    `src/candidate/candidate_consumer_tests.rs:66` (the same clippy lint),
    `src/binary/binary_tests.rs:58` (unused import `PlanAttempt`),
    `src/binary/binary_support_fixture_service.rs:96` (unused import `spawn_owned`) and
    `src/binary/binary_support_fixture_directories.rs:48` and `:241` (the same lint).
    Every one of those files differs
    from `origin/main` only by the base branch's work (`git diff --stat origin/main...HEAD` names all five),
    so they are
    the base round's to mend and not this round's.
- **`native:rented:test`,
  filtered by the top folder of every file this round changed**
  (`foundation::start_directory::`,
  `foundation::hexadecimal_of_bytes::`,
  `transaction::the_git_facts_a_package_repair_is_given::`,
  `repair::package_repair`,
  `worktree::add_timing::`,
  `worktree::shell_quote::`,
  `worktree::worktree_finish_commands::`):
  `keep/rented-test-1-at-728e6aca1e.log`,
  **exit 0**,
  its own summary line
  `Summary [ 14.367s] 231 tests run: 231 passed, 12380 skipped`.
- **`native:rented:test` with the whole `source_guard` module** added to those filters:
  `keep/rented-test-2-at-4366e62e99.log`,
  exit 100,
  `Summary [ 37.538s] 524 tests run: 523 passed, 1 failed, 12088
  skipped`.
  The one FAIL is `source_guard::lists_are_slices_tests::no_constant_list_of_text_carries_a_hand_counted_length`,
  panicking at `src/source_guard/lists_are_slices_tests.rs:310` with `testing/the_statements_of_the_run.rs:49` :
  the
  base branch's `pub(crate) const THE_FOUR_PID_NAMESPACE_CONTROLS: [&str; 4]`,
  a list of text carrying a hand-counted
  length.
  That file is the base branch's and this round did not touch it;
  the line came with `8f8657bf25`.
  `every_test_wait_is_bounded` PASSED in that run,
  by name,
  so the two ledger lines this round moved are right.
- **`native:rented:test:binary`** was not run:
  this round changed no file under `src/binary/`.

The PASS count of each moved module,
by search of the log:

```text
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

The count of 0 for a module is not reachable here:
the one filter that matched nothing,
`repair::a_staged_workspace_waits_at_its_prewarm_name_tests::`,
is a module path that does not exist,
and the file ran
under `repair::package_repair`,
where the PASS line above names it.

**`format:rust -- --check`**,
in this worktree:
`keep/format-check-2.log` exit 1 with 52 diffs (the base branch's
import rewrite left the group indented for a block that no longer stands),
then the task without `--check` in
`4366e62e99` (`keep/format-write-1.log`),
and `keep/format-check-3-after-write.log` **exit 0 with no diff**.

**The repository linter** on every file this round changed:
one finding on a line this round wrote,
an error of
`markdown/semantic-line-breaks` at `a_program_is_found_where_the_start_directory_points_tests.rs:4`,
mended in
`2d98a96c9c`.
What remains on those files is `markdown/semantic-line-breaks-at-no-boundary` at `severity: warn`,
on text moved verbatim from files that already held it.

## Step 6: the controls

- the count of step 1 for this library,
  at its base value and at 0 on the tip:
  red at `fcd753a5b0` (`keep/control-red-4-...log`),
  green at `728e6aca1e`
  (`keep/control-green-summary-...txt`),
  with the reader's own planted cases green on both arms.
- the library's own crate's dependencies do not change:
  `cargo tree --depth 1 --locked --offline` in
  `package/git-policy/cli` exits 0 (`keep/cargo-tree-depth-1-at-728e6aca1e.log`) and prints the same 25 entries and the
  one `[dev-dependencies]` entry,
  `monochromatic-disposable-test-folders`,
  that the base branch added;
  `git diff origin/refactor/git-policy-cli-split-test-folders-library HEAD -- package/git-policy/cli/Cargo.toml
  package/git-policy/cli/Cargo.lock` is **empty**,
  so the tree is unchanged between the two arms and the listing is the
  same on both.
  The base branch's own change to those two files is `git diff origin/main
  origin/refactor/git-policy-cli-split-test-folders-library`:
  `9 +` lines in each.
- every module this round moved passes in its new file,
  named above.

## Step 7: every file touched, and why

This round's own commits,
oldest first,
each pushed:

- `fcd753a5b0` **test(git-policy-cli)**:
  the control,
  `bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts`,
  committed red.
- `edd5663c52` + `576d00f2e6` **refactor(git-policy-cli)**:
  the nine new test files and the six library test files left
  with only what a library may name;
  `repair/package_repair_pnpm_tests.rs`,
  `repair/package_repair_tests.rs` and
  `repair/package_repair_toolchain_tests.rs` deleted with their `mod` lines;
  the two ledger lines moved.
  The second commit carries the nine files the first one's pathspec left out,
  and says so.
- `25ff974712` **fix(git-policy-cli)**:
  nine names the first check refused :
  `pub(crate) mod tests` in `worktree/shell_quote.rs` and `repair/package_repair_cargo.rs`,
  `pub(crate)` on `LOCK_FILE`/`LONGEST_RECORD` and on `names_and_bounds`,
  `pub(crate)` on
  `the_repairs_a_new_worktree_gets_tests` and on `Scene::destination`,
  and `OsStrExt` in the two moved shell controls.
- `728e6aca1e` **refactor(git-policy-cli)**:
  three imports nobody used.
- `d13c8798f6` **merge**:
  the base branch again,
  resolving its fixture-import rewrite against the two files this round
  emptied of program imports.
- `0fd0f7e605`,
  `b439d5974e` **fix(git-policy-cli)**:
  the base branch's doubled braces and its stray `};`,
  `{` and lost
  `use` line,
  as step 0 describes.
- `4366e62e99` **style(git-policy-cli)**:
  `format:rust` without `--check`,
  48 files.
- `2d98a96c9c` **style(git-policy-cli)**:
  the one linter error on a line this round wrote.

Against the base branch's tip (`git diff origin/refactor/git-policy-cli-split-test-folders-library HEAD`) the branch is
504 files,
2461 insertions and 1023 deletions;
most of that is the merge of that branch's own tip `e595100333` and the
48-file format commit.
**Outside test files this round adds 62 lines and removes 38**:
21 and 0 in
`foundation/start_directory.rs`,
14 and 0 in `transaction/the_git_facts_a_package_repair_is_given.rs`,
7 and 0 in
`worktree/add_timing.rs`,
6 and 0 in `worktree/worktree_finish_commands.rs`,
7 and 0 in
`foundation/hexadecimal_of_bytes.rs`,
6 and 0 in `repair/package_repair_prewarm_job.rs`,
2 and 2 in
`repair/package_repair_toolchain_names_and_bounds.rs`,
1 and 1 in `worktree/shell_quote.rs`,
1 and 1 in
`repair/package_repair_cargo.rs`,
1 and 0 in `repair/package_repair_toolchain.rs`,
0 and 5 in
`repair/package_repair.rs`,
0 and 5 in `repair/package_repair_pnpm.rs`,
and the rest is the base branch's
`testing/test_support.rs` and the format commit.

## What this brief left to me, and what each choice costs

1. **A new test file in a target folder that holds no subject gets no placement,
   and a test-only file that is not a
   `_tests.rs` sidecar is a linter error.**
   The brief asks for "a test file of its own named for what it controls,
   declared by a `#[path]` line from the program file it exercises",
   standing in the program folder the placement data
   gives.
   Two probes at this base decided the shape:
   a `_tests.rs` in a folder with no subject is placed by nothing
   (measured with `probe/placement-of.ts` on the base's `testing/the_words_a_printed_command_holds_tests.rs`,
   which reads `NO ROW`),
   and a file that is not a `_tests.rs` sidecar and holds a `#[test]` is
   `rust/tests-in-sidecars` from the repository's linter.
   So each moved control is a sidecar that stands **beside** the
   program file it needs and is declared from it:
   its placement is that file's placement,
   which is the program folder the
   data names,
   and it stands where 1747 other sidecars of this crate stand until round 7's mover carries it.
   *Way not taken:*
   a file standing in the target folder itself,
   with a decided row of its own.
   *Its cost:*
   a new
   top-level target folder with a `mod.rs`,
   a `uses/` folder of links and a `pub mod` line in a group index that does not
   stand yet,
   all of which is round 7's mover's work,
   and one reading of round 7 turns red for each sidecar whose
   subject is not in its folder.
2. **Whole test files moved rather than split.**
   `package_repair_pnpm_tests.rs`,
   `package_repair_tests.rs` and
   `package_repair_toolchain_tests.rs` each build one `Scene` that every one of their controls reads,
   and that `Scene`
   hands the repair a `RepairEnvironment`,
   whose `start_directory` is the program's own `StartDirectory` and has no
   default.
   Splitting them would have needed a shared helper file of the program and `pub(crate)` on a dozen items.
   *Way not taken:*
   the split.
   *Its cost:*
   a helper file in one program folder that the other program folders' controls
   name,
   and three files of the library shrinking instead of being deleted.
3. **One control moved to the file that prints the sentence it proves.**
   The brief names
   `clearing_leftover_reference_locks/` for shell_quote's Git-needing control.
   That folder's files are the stale-ref-lock
   files of `lock/`,
   and the sentence the control proves is printed by `worktree/worktree_finish_commands.rs`.
   *Way not taken:*
   a sidecar in `src/lock/`.
   *Its cost:*
   a placement folder (`clearing_leftover_reference_locks`) whose
   files have nothing to do with the control,
   and a `#[path]` line in `stale_ref_lock_killed_git.rs` naming a control of
   quoting.

## What was not run, and why

- `native:rented:test:binary`:
  this round changed no file under `src/binary/`.
- A whole run of the library target:
  the tree at the tip holds the base branch's lift,
  whose own controls other rounds
  prove;
  this round filtered by the top folder of every file it changed,
  as the brief asks.
- The merge of `origin/main`,
  as step 0 (2) says.
- A second mend pass over the base branch's remaining parse damage:
  three passes were spent,
  and the rest is the base
  round's file-by-file repair.

## Nothing of this round is left running

No process,
`systemd-run` unit,
container or guest of mine stands:
`mise run //package/git-policy/cli:native:rented:destroy
-- gl-r1` answered `'gl-r1' is destroyed and nothing of it is left` (`keep/rented-destroy-2.log`),
and
`mise exec -- mvm --backend ovh list --prefix gl-` printed no line holding the prefix (kept in a private file in the
scratch folder,
never in a committed one;
the count of machines of that prefix is 0).
No machine label,
address,
identifier,
project,
account or key is in any file this round committed.

## The resume of 2026-12-08, started beside the lift it stands on

STACKED ON origin/refactor/git-policy-cli-split-test-folders-library AT `98c7e002c5`,
WHICH HAS NOT MERGED.

The tip this section describes is `a21cc55274`.
The two tips merged:
the lift's branch at `98c7e002c5` (it holds
`201cd4ea68`,
which the session's note names),
and `origin/main` at `27c4c9058f`.

### 1. The two merges, and what each broke

**The lift at `98c7e002c5`** (`d9b4f139b4`) conflicted in ten files.
Kept the lift's side,
because it adds the bound a
control's child is now waited for under where this round's side was empty:
`commit/commit_preparation_tests.rs`,
`commit/commit_worktree_records_tests.rs`,
`landing/service_index_claim_tests.rs`,
`landing/service_index_reclaim_tests.rs`,
`reading_what_a_commit_would_save/putting_corrected_files_into_the_private_index/putting_corrections_into_the_private_index_tests.rs`,
`testing/the_copies_the_test_folders_library_keeps_tests.rs`,
`worktree/worktree_trash_remove_tests.rs`.
Kept this
round's side in `repair/package_repair_cargo_tests.rs` (two regions) and `repair/package_repair_command_tests.rs`,
because those are the two files whose program imports the controls moved to the program took away.
The ledger's
`transaction.txt` stays with the one line whose site this round moved into it,
and loses the entry the lift paid.

**`origin/main` at `27c4c9058f`** (`62764ec718`) merged without a conflict left in the tree.
Its compile errors,
each mended in `ed2e5772e6`:

- `scan` of the first check:
  8 errors (`keep/resume-check-1-at-62764ec718.log`).
  The four from `main`'s item moves
  (`0d2a126db6`,
  `e7563d1ada`,
  `13b567d2aa`,
  `9d312c7e01`):
  `repair/package_repair_toolchain.rs` now declares
  `object_identity` `pub(crate)` and its `read_at_most` and `read_text_at_most` are `pub(crate)`,
  because the moved
  toolchain control stood inside `repair/` when `super::` reached them and now stands in `foundation/`.
  The four from
  `main` folding `StartDirectory` into a plain `Result`:
  the controls of finding a program hand `find_program`
  `&Ok(PathBuf::from(...))` in place of `&StartDirectory::at(...)`,
  which is what
  `repair/package_repair_request.rs:284` now holds.
- second check:
  2 left (`keep/resume-check-2-...log`),
  the two functions' own visibility;
  mended in the same commit.
- third check:
  **exit 0** (`keep/resume-check-3-at-62764ec718-plus-uncommitted.log`).
- the staged-workspace control also stated the four fields `ToolLimits` gained (`connected_window`,
  `notice_after`,
  `start`,
  `notice_write_ceiling`) with `main`'s own values for a control that reaches none of them,
  and handed
  `repair_workspace_awaiting` its seventh argument,
  `crate::foundation::private_storage::write_exclusive_synced`,
  which is what `main`'s own `package_repair_cargo_tests.rs:443` hands it.

**The seven re-exports (point 2).**
`run_progress.rs` on the lift's branch holds no `pub use` line at all,
and no file
this round changed or wrote names `run_progress`.
Nothing to move:
the fifth run's take-them-out leaves this round
untouched.

### 2. The runs, each once, on `a21cc55274`

Each is `mise run //package/git-policy/cli:<task> -- gl-r1` with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex`,
in a `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=14G CPUQuota=300% TasksMax=2048 IOWeight=100
RuntimeMaxSec=3480`;
every log is in `keep/`.

- **check,
  every target**:
  exit 0,
  `Finished dev profile ... in 53.55s` (`keep/resume-check-3-...log`).
- **clippy,
  every target,
  warnings denied**:
  **exit 0**,
  no finding (`keep/resume-clippy-1-at-ed2e5772e6.log`).
- **format check**:
  exit 1 with three diffs in `foundation/a_program_is_found_where_the_start_directory_points_tests.rs`
  (`keep/resume-format-check-1-at-ed2e5772e6.log`),
  the task run without `--check`,
  and `keep/resume-format-check-2-after-write.log` **exit 0** (`a21cc55274` is the commit it wrote).
- **the whole `source_guard` module**:
  `source_guard::`,
  **exit 0**,
  `Summary [ 24.600s] 315 tests run: 315 passed, 12281 skipped`
  (`keep/resume-source-guard-at-a21cc55274.log`),
  with `every_test_wait_is_bounded` PASS by name.
- **the whole library target**:
  `Summary [ 268.077s] 12540 tests run: 12537 passed (1 slow), 3 failed, 56 skipped`,
  exit 100 (`keep/resume-whole-library-at-a21cc55274.log`).
  Every red by name:
  - `repair::package_repair_prewarm_job::tests::the_filling_publishes_a_clean_copy_and_leaves_the_source_alone` and
    `...::the_filling_puts_the_lock_back_as_checked_out`:
    `error: failed to select a version for the requirement
    serde = "^1"` / `version 1.0.229 is yanked` at `package_repair_prewarm_job_tests.rs:902`.
    `main`'s own,
    the registry withdrawal the note names;
    not mended.
  - `worktree::worktree_removal_leavings_a_command_queues_again::tests::eight_commands_at_once_with_one_attempt_left_queue_the_delete_once`:
    `the count of attempts is the one the budget allows: owner=1:ended / tries=2` at
    `worktree_removal_leavings_a_command_queues_again_tests.rs:507`.
    Not on the note's list,
    so named with its cause
    from its own log:
    the delete was attempted twice where the budget allows one,
    after the first attempt had ended.
    The control's file is not one this round changed,
    and the same assertion was red in another round's log at
    `e6afbce41c`.
- **the whole executable target**:
  **exit 0**,
  `Summary [ 329.515s] 1568 tests run: 1568 passed (5 slow), 4 skipped`
  (`keep/resume-whole-executable-at-a21cc55274.log`).
  No red,
  so the two `worktree_removal_held_commit` controls the
  note names passed on this tree.

### 3. The split's readings, on two `git archive` exports

- arm 1:
  the lift's branch at `98c7e002c5` merged with `origin/main` in a worktree of its own,
  `4b556da993`,
  exported and removed (`keep/arm1-merge-main.log`).
- arm 2:
  this tip,
  `a21cc55274`.
  `git merge-tree --write-tree origin/main origin/refactor/git-policy-cli-split-test-folders-library` does not print a
  tree today:
  it exits 1 with a conflict in
  `package/git-policy/cli/src/binary/binary_service_program_link_of_a_leftover_unit_tests.rs`,
  which is why the merge
  was made in a worktree and its tree exported.

**`split:left`,
line by line** (`keep/split-left-arm1-lift-and-main-4b556da993.log`,
`keep/split-left-arm2-my-tip-a21cc55274.log`):
`thirteen rounds: 6 read done, 7 not done` on both.
Round 5's own line:

- arm 1:
  `round 5 split-libraries-stand-alone: not done (read 286 library files; 1719 paths in library files ... 149
  name the program ... 0 name a library the order puts below their own ... and 4 cannot be placed ...)`.
- arm 2:
  `round 5 split-libraries-stand-alone: not done (read 283 library files; 1636 paths in library files ... 116
  name the program ... 0 name a library the order puts below their own ... and 4 cannot be placed ...)`.

So round 5's count of paths that name the program is **lower by 33**,
149 to 116,
and 83 paths fewer in all;
no line
that arm 1 reads done reads not done on arm 2 (rounds 1,
4,
6 and 8 are done on both,
rounds 5,
7,
11 and 12 are not
done on both).
The other differing lines are the count of source files read,
4525 to 4531,
which is the six test files
this round adds.

The 33 is the split's own count of written paths;
the session's note measured 42 rows of a read-only round's own list,
and the two count different things,
as the round's own report says of 59 and 35.

**`split:loops -- --json`** on both arms (`keep/loops-arm1.json`,
`keep/loops-arm2.json`):
pairs **48 on both**,
loops
between files 1 holding 4 files,
between target folders 1 holding 108 folders,
between groups 1,
on both arms.
The printed text differs in one line,
the count of source files read (4525 against 4531).
No pair is new and no loop is
larger.

### 4. Nothing of this resume is left running

The rented machine is destroyed (`keep/resume-destroy-1.log`:
`nothing of the prefix 'gl-' is left standing: 1 ended,
and the listing read again named none`),
and `mise exec -- mvm --backend ovh list --prefix gl-` printed no line holding
the prefix (kept in a private file,
never a committed one).
The merge worktree
`/home/user/Monochromatic/.claude/worktrees/tmp-arm1-lift-and-main` is removed,
and the worktree is clean.

## The run that brings the round up to the lift, 2026-12-08 late

The lift's tip merged:
`origin/refactor/git-policy-cli-split-test-folders-library` at **`33eca03047`**
(2026-12-08T22:35:41-05:00,
which holds `main` as of `3e4c77f79d`).
The merge is `a18a153be8`.
No `origin/main` of its
own was merged:
the lift's tip holds it,
as the session's note orders.

**The files that met:
one.**

- `package/git-policy/cli/src/transaction/the_repairs_a_new_worktree_gets_tests.rs`:
  the lift moved two items and the
  wrapper's own word-level pass took the lift's lines:
  `landing::service_work_acceptable_records_and_claims::work_directory`
  became `landing::work_item_record::work_directory`,
  and `landing::service_work_handlers_and_verdicts::Verdict` became
  `landing::work_item_kinds_and_their_names::Verdict`.
  Both sides' intent stays,
  because the control's own body is the same
  and only the names it reaches changed;
  the file compiles against both moves (`keep/lift-merge-33eca03047.log`).

The lift's five own mends came with it and needed nothing of mine:
`run_progress_tests.rs`'s compile,
its package's
formatting,
the three waits `main` had bounded,
the four container-only controls' skips,
and the one test-name string
that lost a `crate::`.

### The runs, each once, on the tip `a18a153be8`

Each is `mise run //package/git-policy/cli:<task> -- gl-r2` with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex` in a
`systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=14G CPUQuota=300% TasksMax=2048 IOWeight=100
RuntimeMaxSec=3480`;
every log is in `keep/`.

- **check,
  every target**:
  **exit 0**,
  `Finished dev profile ... in 50.30s` (`keep/lift-check-1-at-a18a153be8.log`).
- **clippy,
  every target,
  warnings denied**:
  **exit 0**,
  no finding (`keep/lift-clippy-1-at-a18a153be8.log`).
- **format check**:
  **exit 0**,
  no diff (`keep/lift-format-check-1-at-a18a153be8.log`).
- **the whole `source_guard` module**:
  **exit 0**,
  `Summary [ 24.386s] 315 tests run: 315 passed, 12286 skipped`
  (`keep/lift-source-guard-at-a18a153be8.log`),
  with `source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded` **PASS** at line 368.
- **the tests of every module whose file this round changed**,
  by module-path filters in the library target:
  **exit 0**,
  `Summary [ 14.143s] 243 tests run: 243 passed, 12358 skipped`
  (`keep/lift-modules-at-a18a153be8.log`).
  This round's own controls by name:

```text
foundation::start_directory::a_program_is_found_where_the_start_directory_points_tests::                 3 PASS
foundation::start_directory::the_pnpm_repair_of_a_worktree_that_starts_there_tests::                     5 PASS
foundation::start_directory::the_toolchain_repair_of_a_worktree_that_starts_there_tests::                21 PASS
foundation::hexadecimal_of_bytes::every_real_shell_reads_every_kind_of_word_to_the_same_bytes_tests::    1 PASS
transaction::the_git_facts_a_package_repair_is_given::the_repairs_a_new_worktree_gets_tests::            15 PASS
transaction::the_git_facts_a_package_repair_is_given::the_manifest_folders_a_repair_is_given_tests::     2 PASS
repair::package_repair_prewarm_job::a_staged_workspace_waits_at_its_prewarm_name_tests::                 1 PASS
worktree::worktree_finish_commands::a_real_git_removes_the_worktree_the_mark_names_tests::               1 PASS
worktree::add_timing::a_repairs_steps_reach_the_adds_own_timing_record_tests::                           1 PASS
+ the modules that stayed: foundation::start_directory::tests:: 3, worktree::shell_quote::tests:: 5,
  repair::package_repair_cargo::tests:: 15, repair::package_repair_command::tests:: 31
```

**Which ruling covers the two whole test targets.**
The paragraph
`A WHOLE RUN ON AN OLDER COMMIT OF THE ROUND'S OWN BRANCH IS READ, NOT MADE AGAIN, FOR A ROUND THAT CHANGED TEST FILES OF
ONE TEST TARGET ONLY` does **not** govern this round:
its release files changed,
so point (1) of that paragraph fails.
The paragraph `WHOLE RUNS MADE BEFORE A ROUND'S LAST MERGE OF main, FOR A ROUND THAT CHANGED RELEASE CODE` governs,
and its five points are shown here,
so the two whole runs made on `a21cc55274`
(`keep/resume-whole-library-at-a21cc55274.log`,
`12540 tests run: 12537 passed, 3 failed, 56 skipped`,
and `keep/resume-whole-executable-at-a21cc55274.log`,
`1568 tests run: 1568 passed, 4 skipped`,
exit 0) stand:

1. **This round's own files are unchanged since**,
   but what the lift's merge of `main` brought to two of them:
   `git diff a21cc55274 HEAD` over every file this round changed lists only this report's page and two import lines,
   both the lift's own moves (`work_directory` to `landing::work_item_record`,
   `Verdict` to `landing::work_item_kinds_and_their_names`),
   whose commit is the lift's,
   not this round's.
2. **The tip compiles,
   lints and keeps its guards**:
   check,
   clippy,
   the format check and the whole `source_guard`
   module,
   each exit 0 on `a18a153be8`,
   above.
3. **This round's own modules pass on the tip**:
   the filtered run above,
   243 of 243.
4. **Nothing the merges brought leans on what this round changed.**
   The items whose reach this round widened are
   `read_at_most`,
   `read_text_at_most`,
   `LONGEST_RECORD`,
   `LOCK_FILE`,
   `names_and_bounds` and `object_identity`,
   each
   `pub(super)` becoming `pub(crate)`,
   and the files this round added are five `#[cfg(test)] #[path]` sidecars and one
   ledger file.
   The 336 files the merge brought that this round did not change were searched for those six names:
   four hold one of the words,
   and none of them uses an item:
   `doc/planning/cli-git-source-layout-groups.json` and
   `package/git-policy/cli/SPEC.md` are data and prose,
   `repair/package_repair_prewarm_job_tests.rs` names them in
   comments,
   and `source_guard/items_nameable_from_outside_release.txt` is the published-names list,
   whose control
   (`source_guard`) is green in point 2.
   A widening of a reach and a `mod` line add no name another file can now break.
5. **This round changed no behaviour a test outside its modules asserts**:
   every line its release files changed is a
   `mod` declaration,
   a `#[cfg(test)] #[path]` line,
   or `pub(super)` becoming `pub(crate)`.
   No wait,
   bound,
   message,
   exit status or written file changed (a scan of the diff for `Duration::`,
   `from_secs`,
   `from_millis`,
   `ceiling`,
   `bound`,
   `exit`,
   `message`,
   `println`,
   `eprintln` finds only the `mod` line).

### `split:left` on two exports, each alone in a capped scope

- the lift's tip `33eca03047`:
  `keep/lift-split-left-lift.log`;
- this tip `a18a153be8`:
  `keep/lift-split-left-tip.log`.

`thirteen rounds: 6 read done, 7 not done` on both.
The lines that differ,
and nothing else does:

- **round 5** `split-libraries-stand-alone`:
  the lift reads `286 library files`,
  `1727 paths in library files`,
  of which
  **`149 name the program`**;
  this tip reads `283 library files`,
  `1644 paths`,
  **`116 name the program`**.
  So round 5's
  count is lower by **33 paths that name the program** and 83 in all,
  and no other part of the line changes.
- **rounds 1,
  4,
  6 and 8**:
  `read 4530 source files` becomes `read 4536`,
  the six test files this round adds.
  No other part of those lines changes.
- **round 12** `split-test-waits-<folder>`:
  `read 4744 files` becomes `read 4751`;
  12 waits are given no bound on both.
- **round 2** differs only in the arm's own absolute path inside the linter's message.

No line that the lift's arm reads done reads not done on this tip.

### What this run did not verify

- The whole library and whole executable targets were not made again on `a18a153be8`;
  their `a21cc55274` runs stand
  under the five points above.
  What no run covers is this round's tests under a whole run's load on the lift's newer
  `main`.
- The lift's branch moved while this run went;
  if its tip is no longer `33eca03047`,
  this branch does not hold the
  newer commit,
  and nothing was chased.

### Nothing of this run is left running

The machine `gl-r2` is destroyed (`keep/lift-destroy-1.log`:
`nothing of the prefix 'gl-' is left standing: 1 ended, and
the listing read again named none`) and a fresh listing of the prefix names none,
kept in a private file in the scratch
folder and never in a committed one.
The worktree is clean.

## The run that makes the count 0, 2026-12-09

The lift merged into `main` as `6c3bcdfad4`,
and this branch holds its branch's tip.
The two tips merged in this run:
the lift's branch at `33eca03047` (the tip it already held),
`origin/main` at `e9bcc74c9f` (`ca73c3fe60`,
which met no
file),
and `origin/main` again before the runs (`2c4a42685f`,
the commit the runs stand on after the re-home commit
`fc9b871963` and the format commit `c1120db9e7`).

### 1. The control's red first, then its green

- **Red,
  on the tip as it stood**,
  `c24e99409a`:
  `keep/control-red-on-tip-c24e99409a-full.log`,
  its first line the
  commit and its last `EXIT=1`;
  the FAIL line names `finds no test file of the repair library that names a program
  module`.
  The ten paths,
  read from the tree at those lines:
  - `repair/package_repair_cargo_lock_tests.rs:18`,
    `repair/package_repair_touches_only_its_own_worktree_tests.rs:8`,
    `repair/package_repair_tree_clone_tests.rs:12` and `repair/package_repair_command_tests.rs:26`:
    `use crate::testing::test_support::fixture;`
  - `repair/package_repair_command_tests.rs:1852, 1861, 1862, 1863, 1887`:
    `crate::service::wait_ceilings::{CONNECTED_PUSH_QUIET_WINDOW, REPAIR_TOOL_NOTICE_AFTER,
    REPAIR_TOOL_START_CEILING, REPAIR_NOTICE_WRITE_CEILING}`
  - `repair/package_repair_cargo_tests.rs:443`:
    `crate::foundation::private_storage::write_exclusive_synced`
- **Green,
  on the final tip**,
  `c1120db9e7`:
  `keep/control-green-on-tip.log`,
  first line the commit,
  last `EXIT=0`,
  and its own `[PASS] reads every test file the placement data places in the repair library, finds no test file of the
  repair library that names a program module, ...` line.

### 2. The ten, each with what was done

The four fixtures,
the five ceilings and the one writer are three shapes of one answer:
the test belongs on the
program's side.
What the wrapper does that the package's own function does not is
`crate::testing::the_statements_of_the_run::the_run_states_this()`,
the call that hands the run's statements to the
package once per process;
the package's `fixture` is `fixture_with_prefix("native-unit", name)` under
`fixture_root()`,
and that root is the one the statements name,
so a library test calling it directly would make its
fixture beside the build output and not where the run states.
No way keeps a library test's fixture where the run
states,
so the five files re-homed:

- `repair/package_repair_cargo_lock_tests.rs` becomes `testing/the_cargo_lock_a_clean_displaces_tests.rs`
  (9 controls),
  for its `fixture` use;
- `repair/package_repair_touches_only_its_own_worktree_tests.rs` becomes `testing/a_paths_own_inside_tests.rs` (2),
  the same;
- `repair/package_repair_tree_clone_tests.rs` becomes `testing/a_tree_clone_of_a_repair_tests.rs` (11),
  the same;
- `repair/package_repair_command_tests.rs` becomes `testing/the_tool_a_repair_runs_tests.rs` (29),
  the same,
  and with
  it the five `wait_ceilings` names,
  which are the program's own folder `how_long_the_program_waits_for_git_steps`;
- `repair/package_repair_cargo_tests.rs` becomes `testing/the_cargo_repair_of_a_worktree_tests.rs` (15),
  for `write_exclusive_synced`,
  which is placed in a crate the plan folds into the program.

Each keeps its fixture and its bound;
no control asserts less.
Where a changed test's fixture landed,
shown by one
control of each kind in the filtered run:
`testing::the_cargo_lock_a_clean_displaces_tests::*` and
`testing::the_tool_a_repair_runs_tests::*` both passed,
and each builds its root through the program's wrapper,
so its fixture stands under the root the run states and not under the build's target folder.

The wait ledger follows the two sites that moved:
two lines left `repair.txt` for `testing.txt`,
and
`source_guard::every_test_wait_is_bounded` and `every_excused_site_is_still_a_wait` both PASS by name in the run below;
no ledger line was added.

### 3. The six literals

The staged-workspace control wrote its six limits as numbers.
It names constants again:
`A_START_NO_CONTROL_REACHES`,
`NO_NOTICE_INSIDE_A_CONTROL` and `A_NOTICE_WRITE_NO_CONTROL_REACHES` from the file `main` states them in (now
`testing/the_cargo_repair_of_a_worktree_tests.rs`,
made `pub(crate)`),
and `crate::service::wait_ceilings::CONNECTED_PUSH_QUIET_WINDOW` for the connected window,
which is the program's own
150 s.
The test stands on the program's side,
so the program's constants are the ones it names.

### 4. The runs, each once, on `c1120db9e7`

Every log's first line is the commit and its last line the exit.

- **check,
  every target**:
  **exit 0** (`keep/final-check.log`).
- **clippy,
  every target,
  warnings denied**:
  **exit 0** (`keep/final-clippy.log`).
- **format check**:
  exit 1 with four diffs in the re-homed files,
  the task run without `--check`,
  and `keep/final-format-2.log` **exit 0** with no diff.
- **the whole `source_guard` module**:
  **exit 0**,
  `Summary [ 25.498s] 315 tests run: 315 passed, 12288 skipped`,
  with
  `source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded` **PASS** (`keep/final-source-guard.log`).
- **the round's own modules,
  by filter**:
  **exit 0**,
  `Summary [ 10.208s] 184 tests run: 184 passed, 12419 skipped`
  (`keep/final-modules.log`).
- **the whole library target**:
  **exit 0**,
  `Summary [ 264.745s] 12546 tests run: 12546 passed (1 slow), 57 skipped`
  (`keep/final-whole-library.log`).
  No FAIL.
- **the executable's target**:
  not owed.
  No file this run changed is mounted by a `#[path]` line of the executable's
  target:
  the only `#[path = "../testing/..."]` mount there is `binary_support_fixture_directories.rs:373`
  `#[path = "../testing/the_statements_of_the_run.rs"]`,
  a file this run did not change,
  and the five new files are
  declared from `testing/test_support.rs`,
  which the executable reaches as a library dependency and not by a mount.

### 5. `split:left` on two exports

`git archive` of `origin/main` (`keep/final-split-main.log`) and of the tip (`keep/final-split-tip.log`),
each alone in
a capped scope.
Round 5's two numbers:
`main` reads **66** paths that name the program in **285** library files,
of which **1630** paths in all;
the tip reads **23** in **277**,
of which **1480**.
Both arms read
`thirteen rounds: 6 read done, 7 not done`,
and no line `main` reads done reads not done on the tip.
The other differing
lines are the counts of source files read (4532 to 4537) and round 12's files read (4746 to 4752),
the six test files
this round adds and the five it re-homes.

### 6. The page

`package/git-policy/cli/doc/the-repair-test-files-name-no-program-file-2026-12-08.md` read 475 findings of the
repository linter on the lines this round added.
It now reads **0** (`keep/page-lint-12.log`,
empty):
the pipe table
became a heading and two bullets per file,
every fence names its language,
and every prose line breaks after a comma,
colon,
semicolon or full stop.
The linter was run on the page with every change,
and the page is rendered once below.

### 7. What the note corrected, corrected

The counts and the list are corrected in the page's own section "Corrections to the numbers above":
21 toolchain
controls,
15 controls of the repairs plus one to the add's timing record,
six new test files and three renamed,
and the seventeen items whose reach widened,
each with why it has to be that wide and no wider.

### 8. What this run did not verify

- The executable's whole target,
  for the reason given.
- The lift's branch moved while this run went;
  this branch does not chase a newer commit,
  and its tip at the end is the
  one the runs name.
- The five re-homed files are the library's whole test set for `repair/`;
  what remains in the library's `repair/` folder
  is `package_repair_cargo_concurrent_tests.rs` and `package_repair_report_tests.rs`,
  and that is the count the control
  now asserts.

### 9. Nothing of this run is left running

The machine `gl-r3` is destroyed (`keep/final-destroy.log`:
`nothing of the prefix 'gl-' is left standing: 1 ended, and
the listing read again named none`),
and a fresh listing of the prefix names none,
kept in a private file and never in a
committed one.
The worktree is clean at `c1120db9e7`.

## The fifth run, 2026-12-09: both rounds settled and the count is 0 on the tree that holds them

FIRST,
THE TWO WAITS THE THREE LEDGERS NAMED,
BOUNDED ON THE MERGED TREE:
`testing/the_tool_a_repair_runs_tests.rs:942`,
in `a_stopped_tool_is_reaped_through_the_budgeted_reaper_after_its_output_is_released`,
and
`testing/the_tool_a_repair_runs_tests.rs:1015`,
in `a_wait_that_fails_stops_the_tool_and_releases_its_output`,
each a
`reap_within_stop_grace(leader, captured).await` where a bare `leader.wait()` stood.
No wait is left unbounded,
so nothing stopped.

`STACKED ON origin/test/git-policy-cli-no-test-wait-in-the-testing-foundation-repair-lock-and-worktree-folders-is-given-no-bound
AT c9ac34d9ce, WHICH HAS NOT MERGED`,
and on
`origin/refactor/git-policy-cli-the-repair-s-own-work-moves-into-the-package-library-and-only-the-service-facing-parts-stay
AT 50ad781379, WHICH HAS NOT MERGED`.
Tip:
`4b95b940ad`.

### The merges and what each settled

- `origin/main` at `df5839013d` (`e36bbd0296`):
  no file met.
- the waits round at `c9ac34d9ce` (`2528d429c0`):
  four files met.
  `foundation.txt`,
  `repair.txt` and `testing.txt` stay
  deleted,
  as does the `transaction.txt` this round had moved a line into,
  because that round bounds every wait they
  listed;
  the ledger folder now holds `README.md` alone.
  `transaction/the_repairs_a_new_worktree_gets_tests.rs` keeps
  both sides:
  this round's `repair_copied_folder` and `Finding`,
  that round's `finished_within_at` and
  `FIXTURE_GIT_BOUND`,
  and `a_repository_at` keeps this round's `pub(crate)` reach with that round's bounded body.
- the repair round at `50ad781379` (`a4c35f4beb`):
  three files met.
  `repair/package_repair.rs` keeps this round's side
  without the `#[path = "package_repair_tests.rs"] mod tests;` that round re-adds,
  because that file's controls stand in
  `testing/the_repairs_a_new_worktree_gets_tests.rs`.
  `testing/the_cargo_repair_of_a_worktree_tests.rs` keeps this
  round's side where that round changes a control this side moved out.
  `transaction/the_repairs_a_new_worktree_gets_tests.rs`
  keeps both sides' imports and that round's `the_repair_of_with(..., &the_program())` seam,
  with `the_program` stated in
  that file (`affacc814d`),
  and `repair/package_repair_relink_hand_over_tests.rs` names the helper file where the tests
  stand.
  `foundation/the_toolchain_repair_of_a_worktree_that_starts_there_tests.rs` merged by itself.
- `main`'s re-export removal in `src/health/doctor_zfs_route/mod.rs` met nothing of this round;
  the check for every
  target is what shows it,
  and it is green.

### The measure: `split:left` on the merged tree

`five-split-left-merged.log`:
`round 12 split-test-waits-<folder>: done (read 4749 files; the ledger of unbounded waits
is empty and its guard stands ...)`,
and `thirteen rounds: 7 read done, 6 not done`.
Both ledger controls of the
`source_guard` module pass by name in the guard run below.

### The corrections, each done

1. `bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts:644` sorts with `toSorted()`;
   `lint:oxlint:paths` on the file reads `Found 0 warnings and 0 errors`,
   exit 0 (`five-oxlint-2.log`).
2. Every log of this run names in its first line the commit it ran on,
   and that commit is the tip it ran on;
   the
   check,
   clippy,
   format,
   guard,
   whole library and modules runs are each on `4b95b940ad` except where a log's own first
   line says otherwise.
3. The filtered run of the five re-homed modules uses their real paths
   (`testing::test_support::<stem>::`):
   `Summary [ 5.229s] 73 tests run: 73 passed` (`five-final-modules.log`).
4. The control is green on the merged tree with its per-case lines:
   `five-control-2.log`,
   `EXIT=0`,
   and the PASS line
   naming all seven cases.
5. The counts of the five files are 13,
   2,
   11,
   31 and 15 (72),
   not 9,
   2,
   11,
   29 and 15.
6. The page's list of widened items gains `reap_within` and `NO_NOTICE_INSIDE_A_CONTROL`,
   `A_START_NO_CONTROL_REACHES` and `A_NOTICE_WRITE_NO_CONTROL_REACHES`.
7. The page's eight broken bold labels are mended (a lone marker was joined to its label;
   where a marker's span still
   crossed a line,
   the marker was dropped),
   and the page renders with 0 literal `**` and 0 backticks outside its code
   spans.
8. The six doc comments that said `package_repair_command_tests.rs` name
   `testing/the_tool_a_repair_runs_tests.rs`.
9. Commit history,
   named and never amended:
   `fc9b871963` deletes the five old files and adds the mounts but does not
   hold the five new files;
   `af90aa9105` adds those five files whole.
   A bisect meets one commit that does not build;
   the tip is the unit.

### The count on the tree that holds both rounds

The control reads **0**:
its case `finds no test file of the repair library that names a program module` PASSES,
and its case for the library's test files names the six the placement data now places there,
the two the repair round
brought (`package_repair_prewarm_entry_tests`,
`package_repair_relink_words_tests`) being the ones the control had to
learn.
Neither of those names a program file.

### The runs, each once, on `4b95b940ad`

- **check,
  every target**:
  **exit 0** (`five-final-check.log`).
- **clippy,
  every target,
  warnings denied**:
  **exit 0** (`five-clippy-3.log`).
- **format check**:
  **exit 0**,
  no diff (`five-format.log`).
- **the whole `source_guard` module**:
  **exit 0**,
  `Summary [ 26.302s] 321 tests run: 321 passed, 12305 skipped`
  (`five-final-guard.log`),
  with `every_test_wait_is_bounded` and `every_excused_site_is_still_a_wait` PASS by name.
- **the whole library target**:
  **exit 0**,
  `Summary [ 266.308s] 12569 tests run: 12569 passed (1 slow), 57 skipped`
  (`five-final-library.log`).
  No FAIL.
- **the round's modules by real path**:
  **exit 0**,
  73 of 73 (`five-final-modules.log`).
- **the TypeScript control**:
  **exit 0** with its seven cases PASS (`five-control-2.log`),
  and **oxlint 0 and 0**,
  exit 0 (`five-oxlint-2.log`).
- the executable's whole target is not owed:
  none of this round's files is mounted by its four `#[path]` lines outside
  `src/binary/`.

### Not verified

- Nothing of the repair branch's own work beyond the three shared files was re-read;
  its merge owner takes that look.
- The two fixture controls the note rules not to change still make their fixture through the package's own function.

### Nothing of this run is left running

`gl-r5` is destroyed (`nothing of the prefix 'gl-' is left standing: 1 ended, and the listing read again named none`)
and a fresh listing of the prefix names none,
kept in a private file.
The worktree is clean at `4b95b940ad`.

## The sixth run, 2026-12-09: main merged, one file settled, every run green

Both rounds this round stood on have merged:
the waits round as `ff78c1aca4` and the repair's own work as
`c45ea5d3d7`.
Tip:
**`8ca2cf0be9`**,
the merge of `origin/main` at `c45ea5d3d7`.

### The one file that met, as settled

`src/transaction/the_repairs_a_new_worktree_gets_tests.rs`,
one hunk.
This round's side keeps:

```text
use crate::repair::package_repair::repair_copied_folder;
use crate::repair::package_repair_report::Finding;
```

and main's side of that hunk is empty,
because main's own copy of the controls stands in
`repair/package_repair_tests.rs`.
Everything else stays as the fifth run settled it:
the bounded `finished_within_at(FIXTURE_GIT_BOUND, move || return command.output())` for the fixture Git's `git init`,
`a_repository_at`'s `pub(crate)` reach,
and the `the_program()` seam that hands
`package_repair_relink_hand_over::the_repair_served_by_this_program()` to `the_repair_of_with`.

The repair round's fifth run (`268265f1e5`,
merged as `7e2165158b`) changed
`repair/package_repair_prewarm_job_names.rs` and `repair/package_repair_prewarm_job_tests.rs`,
neither of which this
round moved,
so no control this round re-homed carries a change of that run.

### The runs, each once, on `8ca2cf0be9`, commit first and exit last in each log

- **check,
  every target**:
  **exit 0** (`six-check.log`).
- **clippy,
  every target,
  warnings denied**:
  **exit 0** (`six-clippy.log`).
- **format check**:
  **exit 0**,
  no diff (`six-format.log`).
- **the whole `source_guard` module**:
  **exit 0**,
  `Summary [ 25.868s] 321 tests run: 321 passed, 12305 skipped`
  (`six-guard.log`).
- **the whole library target**:
  **exit 0**,
  `Summary [ 265.307s] 12569 tests run: 12569 passed (1 slow), 57 skipped`
  (`six-library.log`).
  No FAIL.
- **this round's modules by their real paths**:
  **exit 0**,
  `Summary [ 5.223s] 73 tests run: 73 passed, 12553 skipped`
  (`six-modules.log`).
- **the TypeScript control**:
  **exit 0** with its cases PASS,
  the count still reading **0**
  (`six-control.log`;
  its own line `[PASS] reads every test file the placement data places in the repair library, finds
  no test file ...`).
- the executable's whole target is not owed:
  none of this round's files is mounted by its `#[path]` lines outside
  `src/binary/`.

### Not verified

- Nothing beyond the one settled file was re-read of main's merges;
  no other file met.
- The two fixture controls an earlier note ruled not to change are unchanged.

### Nothing of this run is left running

`gl-r6` is destroyed (`nothing of the prefix 'gl-' is left standing: 1 ended, and the listing read again named none`)
and a fresh listing of the prefix names none,
kept in a private file.
The worktree is clean at `8ca2cf0be9`.

## The seventh run, 2026-12-09: main's seven merges, the two lifted packages, and every run green

Tip:
**`5ad9ea32ef`**.
The merge of `origin/main` at `6985ef0738` is `e1c48b7205`;
the four moved test files name the
job-budget package in `3c423ac0ee`;
the count control names the start directory's new folder in `5ad9ea32ef`.

### 1. The files that met, and the stale paths

Three files were expected;
two met,
and one merged by itself.

- `testing/the_cargo_repair_of_a_worktree_tests.rs`:
  both hunks keep this round's side,
  because the two controls main
  re-adds there stand on this side in `repair/a_staged_workspace_waits_at_its_prewarm_name_tests.rs` and
  `transaction/the_manifest_folders_a_repair_is_given_tests.rs`.
- `transaction/the_repairs_a_new_worktree_gets_tests.rs`:
  its one hunk keeps this round's side,
  because `unique` and the
  add's timing record control stand on this side in
  `worktree/a_repairs_steps_reach_the_adds_own_timing_record_tests.rs`.
- `repair/package_repair_tree_clone_entries_and_places.rs`:
  merged by itself,
  and `main`'s
  `monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::...` paths stand in it.

Four of this round's files named the job-budget paths through the program and now name the package:
`repair/a_staged_workspace_waits_at_its_prewarm_name_tests.rs`,
`testing/the_tool_a_repair_runs_tests.rs`,
`transaction/the_manifest_folders_a_repair_is_given_tests.rs` and
`worktree/a_repairs_steps_reach_the_adds_own_timing_record_tests.rs`.
The crate reads **0** paths of
`crate::foundation::lazy_runtime`,
`crate::testing::parallel_test_support`,
`crate::testing::process_wide_state_child_test_support`,
`crate::foundation::blocking_jobs_within_the_budget` and
`crate::testing::disposable_test_folders`,
so no stale path of either lifted package stands.

`no-look`'s staging-file checks stand in `repair/package_repair_relink_notice.rs` and its sidecar,
neither of which this
round moved,
so nothing of them is lost and no re-homed control carries a change of them.

### 2. The runs, each once, on `5ad9ea32ef`, commit first and exit last

- **check,
  every target**:
  **exit 0** (`seven-check.log`).
- **clippy,
  every target,
  `-D warnings`**:
  **exit 0** (`seven-clippy.log`).
- **format check**:
  **exit 0** (`seven-format.log`).
- **the whole `source_guard` module**:
  **exit 0**,
  `Summary [ 26.804s] 326 tests run: 326 passed, 12186 skipped`,
  0 FAIL (`seven-guard.log`).
- **the whole library target**:
  **exit 0**,
  `Summary [ 263.337s] 12456 tests run: 12456 passed (1 slow), 56 skipped`,
  0 FAIL (`seven-library.log`).
- **the executable's whole target**:
  not owed.
  `git diff --name-only origin/main..HEAD` names no file under
  `package/git-policy/cli/src/binary/`,
  and no file this round changed is mounted by that target's `#[path]` lines.

### 3. The mover's data test, `split:left`, and the count

- `bin/the-movers-checks-refuse-nothing-in-this-repositorys-own-planning-data.unit.test.ts`:
  **PASS**,
  exit 0 (`seven-ts-2.log`).
- `bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts`:
  **PASS**,
  exit 0,
  the count still reading
  **0**;
  its constant for the start directory's folder was the one thing main's `new-folders` merge moved
  (`the_words_meant_for_this_wrapper` became `the_control_words_policy_names_and_process_start_directory`).
- `split:left`:
  `thirteen rounds: 7 read done, 6 not done`,
  and round 12 reads
  `done (read 4704 files; the ledger of unbounded waits is empty and its guard stands ...)`.
  Round 5 reads
  `289 library files`,
  `1456 paths`,
  of which **1** names the program.
  That one is not this round's and not a test file:
  `repair/package_repair_cargo.rs: self::hand_over::hand_the_filling_over`,
  a release file of the library that the repair
  round's `hand_over` split brought.
  This round's own count,
  over the library's test files,
  reads 0.

### Not verified

- Nothing of the seven merges beyond the two files that met was re-read.
- The two fixture controls an earlier note ruled not to change are unchanged.

### Nothing of this run is left running

`gl-r7` is destroyed (`nothing of the prefix 'gl-' is left standing: 1 ended, and the listing read again named none`)
and a fresh listing of the prefix names none,
kept in a private file.
The worktree is clean at `5ad9ea32ef`.

## The lift that took the library out of the crate, 2026-12-10

Unapproved and non-final:
this section is the report of the round that repaired this control after the lift,
on the branch `fix/git-policy-cli-post-split-planted-controls-and-repair-tests`.

### The red the lift left

The control's first case read none of the library's test files:

```text
[FAIL] AssertionError: expected [] to deeply equal [ …(6) ]
@the-repair-librarys-test-files-name-no-program-file.unit.test.ts:646
```

The lift stands the library as `package/fix-packages-after-copying-a-folder/core-rust`.
It took every file the placement data had placed in the library out of `package/git-policy/cli/src`.
The planning data dropped those rows with them,
so a reading of the program crate's sources places nothing in the library any more.

### The reading the control does now

`programPathsOfTheLibrarysTestFiles` reads both places round 5 reads,
as `bin/the-version-bump-library-names-no-program-file.unit.test.ts` already does for its own library.
The program crate's sources are counted by `countedPathsOfACrateFile`.
The library's own package is read by `readLiftedLibrarySources`,
by `liftedCratesOf`,
and by `countedPathsOfALiftedFile`.
Inside the lifted crate `crate::` names one of the library's own modules,
so a file there names the program only by `monochromatic_git_policy_cli::`.
A file is a test file by the same `isASidecar` rule in both places.

### The seven names

Five of the six names the case asserted before the lift stand as they were.
`shell_quote_tests` became `quoting_bytes_for_a_shell_command_tests`,
after the rename its subject took when it entered the library.
`package_repair_tree_clone_placing_tests` is the copy control the lift wrote into the library.
The list stands in `THE_LIBRARYS_TEST_FILES` and nowhere else.

### The new fixture case

A fixture tree whose library the lift has taken into its own package is read by a new case.
That tree holds a manifest,
one library module,
and one test file,
and the test file names the program by the crate's name.
The case requires the reading to report exactly that path,
so a reader that reported nothing fails here instead of passing as a tree with no use.
The two existing fixtures keep exercising the program-crate leg,
and their lifted-library list already names this library,
so their files are unchanged.

### The runs

- `test:unit` over this file before the edit:
  red,
  on the first case alone (`red-repair-library-before.log`).
- `test:unit` over this file after the edit:
  exit 0,
  with every case named in its `[PASS]` line (`green-family-after.log`).
- `lint:types` over the package:
  exit 0 (`lint-types-after.log`).
- `lint:oxlint:paths` over this file:
  exit 0,
  `Found 0 warnings and 0 errors.` (`lint-oxlint-after.log`).
