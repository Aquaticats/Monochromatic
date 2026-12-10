# Round 11: the lift of the program watch library, `starting-and-watching-programs`

Unapproved and non-final.
One round's report of the crate split
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Which libraries are lifted").
Only the project's owner declares completion.
No closing line for issue 6261 stands here.

STACKED ON `refactor/git-policy-cli-split-lift-parallel-work-within-a-budget` AT `9c1db24d3f`
AND ON `refactor/git-policy-cli-the-two-remaining-controls-of-the-test-half-stop-naming-a-test-helper-of-the-program`
AT `29911f6c40`,
WHICH HAD NOT MERGED WHEN THIS ROUND ENDED.

Worktree:
`/home/user/Monochromatic/.claude/worktrees/pi-git-policy-cli-split-lift-starting-and-watching-programs`,
branch `refactor/git-policy-cli-split-lift-starting-and-watching-programs`,
started at `main` `00a1826333` (2026-12-09T00:27:41-05:00).
Both base branches were merged into the branch before the first edit,
in the
order the session's note gives,
and each a plain merge.

## Step 1: the state at the base, re-read

The brief's state was read at `38b501ccb2` (2026-12-08T04:10:26-05:00).
This round's base is `00a1826333`,
120 commits later,
and every count below is
taken from it with the script named beside it.

- The library's files:
  **108**,
  not the brief's 109.
  Measured by `keep/scripts/measure-library.ts`,
  whose output is
  `keep/measurement-library-at-base.json`.
  They stood in **four** source
  folders,
  not five:
  `foundation` 2,
  `lock` 7,
  `process` 73,
  `push` 26.
  The fifth folder the brief names,
  `testing`,
  holds none of them any more:
  round 10's lift (`6c3bcdfad4`) took the library's test half into
  `package/disposable-test-folders/core-rust`.
- The rows:
  **59** rows name the library (48 planning and 11 decided,
  measured by the same script;
  the brief's 62 assumed three decided rows that round 10
  moved).
  Three target folders:
  `starting_programs_catching_signals_and_keeping_their_output` 39,
  `watching_a_started_program_until_it_stops_making_progress` 38,
  `which_programs_are_running_and_since_when` 31.
- The `mod` declarations:
  **63**,
  not 62 (foundation 1,
  lock 5,
  process 40,
  push 17).
  The **`#[path]` lines the brief names are gone**:
  the six it counted
  stood in `testing/run_progress.rs`,
  which round 10 lifted,
  and `run_progress_one_look` and `run_progress_watchdog` went with it.
- Paths naming a moved module:
  **711 code lines in 318 program files** name one
  by `crate::<folder>::<module>`,
  where the brief counted 450 in 133.
  Measured by `keep/scripts/analyse-program-side.ts` (`measurement-program-side-at-base.json`).
  Counting every line that names a module (test names and doc prose included)
  gives 1335 in 499 files.
- The 207 paths the split command counted have fallen to **58 paths in the
  libraries the order has not lifted**,
  none of them in this library:
  `split:left`'s round-5 line at the base reads "58 name the program
  (crate::57,
  super::0,
  self::1)".
  This library's files named the program on
  seven paths in four files,
  all `invocation::forwarding`,
  plus one path into
  `push::push_deadline_and_patience_settings`;
  both are closed in step 6.
- The published-name lines whose module is one of the library's:
  **423** (`keep/scripts/measure-data-at-base.ts`).
  The folder-rule allow list held
  **237** lines naming one of its four folders (the brief's 243);
  the file-rule list holds one line,
  for `main.rs`.
- The crates its files write:
  `libc` 432,
  `tokio` 96,
  `rustix` 41,
  `serde_json` 9,
  `tracing` 14 (`keep/scripts/crate-and-gate-counts.ts`).
  The brief's list omits `tracing`,
  and the session's note of 2026-12-09 says so.
  `monochromatic_parallel_work_within_a_budget` is named on 104 paths in 23
  files,
  release files among them;
  `monochromatic_disposable_test_folders` on 127 paths in 28 files,
  all sidecars.
- The `cfg` gates:
  452 `cfg` attributes,
  `target_os = "linux"` 224,
  `unix` 148,
  `test` 113,
  `target_os = "macos"` 19,
  `windows` 9.
  The brief's 151/101/78/8/6
  are its own base's.
- `pathCrates` named nine crates and not this one
  (`keep/measurement-data-at-base.json`).
- `split:left` at the base:
  `keep/logs/01-split-left-at-base.log`,
  thirteen rounds,
  7 read done,
  6 not done;
  round 11 reads "2 of 5 libraries do not read
  lifted:
  starting-and-watching-programs ... standing 108;
  fix-packages-after-copying-a-folder".
  Round 10 read done,
  round 5 not done,
  round 13 not done.

## Step 2: the package

`package/starting-and-watching-programs/core-rust`,
with:

- `Cargo.toml`,
  whose keys are file-enforcer's where it owns them;
  its write (`mise run prepare:pnpm:others:files`) wrote nothing for this package.
  Version **`0.1.0-alpha.1`**,
  the version `package/disposable-test-folders/core-rust`
  carries at this base;
  no record decides a first version.
- Dependencies,
  each as the catalog writes it:
  `libc` (workspace),
  `rustix` (features `process`,
  `fs`),
  `tokio` (features `rt`,
  `net`,
  `io-util`,
  `time`,
  `sync`,
  `macros`),
  `serde_json`,
  `tracing`,
  and the two crates of
  ours the order puts below this one,
  pinned exactly:
  `monochromatic-parallel-work-within-a-budget = { path = "../../parallel-work-within-a-budget/core-rust", version = "=0.1.0-alpha.1" }`
  and `monochromatic-disposable-test-folders = { path = "...", version = "=0.1.0-alpha.1" }`.
- `[dev-dependencies]` names `monochromatic-disposable-test-folders` with the
  same exact pin,
  the line the plan gives every lifted package.
- `Cargo.lock`,
  generated by `cargo generate-lockfile --offline` in the package.
- `README.md`,
  whose first paragraph is the plan's job line word for word.
- `mise.toml`,
  the sibling `package/parallel-work-within-a-budget/core-rust/mise.toml`
  task for task,
  with **no** `release`,
  `release:wait` or `publish` task,
  and a comment naming the decision to register the four libraries together after
  the last lift.
- `LICENSES/` with the two texts,
  `src/lib.rs`,
  three index files,
  `uses/` links,
  and the two layout-rule allow lists.

`[workspace]` stands as it does in every crate here.

## Step 3: the move

`git mv` of each of the 108 files into the three target folders,
each at the
file name its row gives it,
each sidecar beside its subject.
Every one of the
45 sidecars follows its subject and takes the subject's new name.
The Windows PowerShell script `index_lock_restart_manager.ps1`,
which
`programs_holding_a_file_open` includes with `include_str!`,
moved with its
module:
the first build reported it missing.

`#[path]` lines:
the moved files hold 45 declarations,
each a sidecar with an
explicit `#[path = "<name>_tests.rs"]`.
**The explicit-path shape is kept**,
and
each path's file name is the sidecar's new name:
flattening would rename 45
sidecars and rewrite 45 declarations to buy nothing,
and the shape is what the
move's own rule and the placement guide name.

No sidecar needed to stay with the program:
since `b8e90155ec` this library's
test files name no program file,
and the measurement shows none.

## Step 4: reach

Names that widened to `pub`:
the items the program's files,
its controls and
its own tests name.
They were found from the compiler's own reports over five
builds.
In total **48 declarations** in the first widening pass,
then 42 more
(the struct fields,
`the_controls_window`,
`test_machine` and three more test
hooks),
then 5 fields.
Items only the library's own files call kept their
reach.
No `pub use` was added outside an index file.

## Step 5: the program's side

`package/git-policy/cli/Cargo.toml` names the library as a path dependency
pinned `=0.1.0-alpha.1`,
and its dev-dependency line turns on
`test-only-switches` (as it does for the job budget library).
Its `Cargo.lock` was regenerated by cargo,
not edited.

Every program line that named a moved module was rewritten to
`monochromatic_starting_and_watching_programs::<target folder>::<module>::<item>`,
by a script that found them from the placement data — 711 lines in 318 files —
and then by what the compiler reported:
122 more files for a test name written
as the module path,
the executable target's `git_policy_cli::<folder>::<module>`
paths,
and a module used under the name its file had before the rename.

The 63 `mod` declarations and their doc comments went,
with each index file's
top-doc list entries for the moved files.
`process/mod.rs` fell from 387 lines
to 51.

## Step 6: what the boundary broke

- `ChildOutcome` and `outcome_of` moved from `invocation/forwarding.rs` into the
  library's new `starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended`,
  both `pub`,
  with `exit_code` kept in the program.
  **9 program files** named
  them (the brief says 11) and each names the library now.
- `positive_seconds` moved into `wait_notice_clock`,
  with `positive_count` (the reader it stands on,
  which the program's own `push_minimum_rate` also
  calls,
  so one implementation serves both);
  four program files import them
  from the library.
- A module's `super::<module>` that crossed a target folder became an absolute
  path.
- The library's test hooks the program's controls use (a stop recorded on a
  control's thread,
  a step's decision,
  a held limit,
  a reader's view) stood
  behind `#[cfg(test)]` in a crate the program builds as a dependency.
  They now stand behind `cfg(any(test, feature = "test-only-switches"))`,
  the crate carries that feature,
  and the program's dev-dependency turns it on.
  A release build of the library compiles none of them.
- The sidecars that name `monochromatic_disposable_test_folders` compile
  whenever the switch is on,
  so that club is a dependency of the library and
  not only its dev-dependency;
  the plan's dev-dependency line stays.

## Step 7: the data

**Kept**,
every row,
every group-file entry and every `folder_placement`
target.
The reason is the split command's own predicate:
round 11 reads a
library as lifted only when `rowsOfCrate.has(library)` and every path the
placing names for its files stands inside its package.
Deleting the 59 rows
turns round 11 red with "no row of ... names it,
so the plan gives it no file",
and deleting the group file's three entries takes the shelf its paths are read
from.
The placement guide's own section,
written after round 10,
says the same:
"a library lifted by round 10 keeps its rows as the record of the move they
name and the fault list holds them until a round widens that reading to the
packages".
The cost is the one the brief names:
those rows stand at neither
end,
and `the-crate-split-rounds-left-placement-faults.ts` counts them,
in a
fault list no command prints yet.
The group file's check and
`the-crate-split-rounds-left-placements-of-a-moved-file-a-split-file-and-a-sidecar.unit.test.ts`
were read;
the second reads a fixture of its own and is unaffected.

## Step 8: the pruning

- Published names:
  **423 lines** deleted,
  each whose module the placing gives
  the library.
- Folder-rule allow list:
  **44 lines** deleted,
  each the linter named as
  tolerating nothing after the move (`keep/logs/48-lint-program-change.log`):
  the uses into `src/process` and `src/push` whose last user left,
  their missing-link entries,
  and the group summary entries that named them.
  900 entries stand where 944 did.
- The library's own allow list:
  five `uses` lines,
  one per use of the three-way
  loop its folders sit in,
  and the six `uses/` links that name exactly those
  uses.
  No file-rule line:
  the linter found no file loop.

## Step 9: the snapshot and the pages

`pathCrates` and `crateEntryNames` name
`starting-and-watching-programs/core-rust`.
`SPEC.md`'s 21 lines that cited a
moved file cite the path it stands at.
The package's page
`package/git-policy/cli/doc/the-paths-the-program-watch-library-took-out-of-the-program-crate.md`
lists each old path with its new one.

## Step 10: the library standing alone

**Not run.**
See "What was not run,
and why".

## Step 11: the program against the library

`native:rented:check` ran ten times on `it-r1`;
each log is in the round's
`keep/logs/`,
numbered `20-`,
`23-`,
`27-`,
`31-`,
`40-`,
`44-`,
`47-`,
`50-`,
`54-` and `57-`.

The first nine ended on a build error,
each mended in the commit after it:
the program's lock (20),
the index files' file set (23),
one `super::` crossing
and three names (27),
the private items and the test-only modules (40,
44,
47,
50),
a `cfg` pair that compiled twice (44),
and the fields a control writes
(54).

**The tenth,
`keep/logs/57-rented-check-10.log`,
is still red:
61 errors,
all
of one class.**
With `test-only-switches` on,
the program's test target compiles
the library's whole test surface,
so every test-only item of the library must
be `pub`.
That is a design I chose and it over-reaches:
the crate-wide switch
turns a handful of hooks into a published test surface.
The narrower design,
not built here,
keeps every sidecar behind `#[cfg(test)]` and moves only the
named hooks (the plan's "values a control hands" and "the watcher's terms")
into feature-gated release modules.
The names the errors list are in that log.

So the program does **not** build against the library yet,
and none of
`native:rented:clippy`,
`native:rented:test`,
`native:rented:test:binary` or
the `source_guard` module ran.
The split command's line for round 11 reads this
library as lifted all the same (`keep/logs/41-split-left-after.log`),
because
that line reads the tree and not a build,
and it says so on every run.

## Step 12: the cost

Against the merge of the two base branches (`584da09ef9...HEAD`,
`git diff --shortstat`):

- 586 files changed,
  4595 insertions and 2853 deletions.
- Rust:
  2722 added,
  2345 removed.
  **Outside test files:
  1919 added,
  1467 removed.**
- No state's code was cut:
  the round moved code and rewrote names.
- `tokei`,
  on this tree:
  `package/starting-and-watching-programs/core-rust`
  holds 113 Rust files,
  23513 lines,
  **20073 code**,
  1887 comments and 1553
  blanks;
  `package/git-policy/cli` holds 4370 Rust files,
  1050521 lines,
  **942441 code**,
  56655 comments and 51425 blanks.
- The program's size ceiling:
  the round did not run the budget task,
  so no count against the ceiling stands here.

## The commits

`b5e650de3c`,
`5774288ff3`,
`28c05eaeb3`,
`3486548d40`,
`2492020e4c`,
`633c60fdaa`,
`5c7428b574`,
`bd88e5912e`,
`444951d8d0`,
`6179372d27`,
`156e8be540`,
`0352c2f209`,
and the commit holding this page.

### Two commit messages of this round are wrong, and here is what they said

`3486548d40`'s message lost four backticked names to the shell:
it reads "a  in
a file whose folder changed ... was used in four files whose import now names ;
... the program target's  paths".
The names are
`super::the_file_a_descriptor_holds_open`,
`quiet_ledger::note`,
`longest_quiet_gaps` and `git_policy_cli::<folder>::<module>`.

`1893d16804`'s message is this page itself:
the commit was made with the report
as its message by mistake.
The page it adds is the report,
and this paragraph
is the message that commit should have carried.

## Every file touched, and why

- `package/starting-and-watching-programs/core-rust/**`:
  the new package:
  its manifest,
  lock,
  README,
  mise.toml,
  LICENSES,
  allow lists,
  index files,
  the 108 moved files and the new `how_a_child_program_ended`.
- `package/git-policy/cli/src/**`:
  the 108 files left;
  318 files had paths
  rewritten,
  122 more had a test name or a `git_policy_cli::` path rewritten,
  the four index files lost their declarations and list entries,
  fourteen controls' tables lost the moved files,
  `invocation/forwarding.rs` lost the
  two items,
  `push/push_deadline_and_patience_settings.rs` lost two readers,
  and `source_guard/items_nameable_from_outside_release.txt` lost 423 lines.
- `package/git-policy/cli/Cargo.toml` (the dependency and the dev-dependency),
  `Cargo.lock`,
  `SPEC.md` (21 lines),
  `layout-allow-list/folder-rule.txt` (44 lines),
  `bin/native-wrapper-snapshot.ts` (`pathCrates`),
  and the two
  pages this round wrote.
- `monochromatic-lint.config.jsonc`:
  the package's layout block and its place
  in the scope exemption.

## What the round did not verify

- that the package builds,
  lints and passes its tests from its own manifest;
- that the program passes its tests against it;
- the whole `source_guard` module;
- the format check's answer on the tip (the last `cargo fmt` written by the
  round exited 0 on both packages,
  but `-- --check` was not run on the tip);
- `cargo tree --depth 1` and the eight-word search;
- the program's count against its size ceiling.

## Was anything of this round left running?

No machine of the round stands:
`mvm --backend ovh list --prefix it-` answers
"no VM begins this round's prefix",
read at 2026-12-09T01:22:34-05:00.

## Handover

The one thing that stands between this round and a green build is the switch's
reach:
keep every sidecar at `#[cfg(test)]`,
gate only the named hooks,
and
re-run the same ten checks.
The list of names the compiler wants is in
`keep/logs/57-rented-check-10.log`;
the narrower design needs the subset the
program's own tests name,
which is the list in
`keep/measurement-items-named-at-base.json` plus the four controls named in
`keep/logs/44-rented-check-6.log`.

## What was not run, and why

The round ran out of its own time.
Each of these is open work,
named so the
session can size it:

- the library's own `mise.toml` tasks in a throwaway copy with
  `CARGO_TARGET_DIR` unset,
  with its suite and test names read out of the log;
- `cargo tree --depth 1` for the package;
- the search of the package's README,
  public names and manifest for the plan's
  eight words;
- the program's `native:rented:clippy`,
  its whole library target,
  its executable target,
  and the whole `source_guard` module;
- the `native:rented:destroy` of `it-r1`,
  the machine every build above stood on.

## Known breaks this round did not mend

- `push::push_deadline_and_patience_settings`'s control (`push/push_patience_tests.rs`)
  starts a probe by running *its own test binary* with the library's test name
  (`disk_wait_command`).
  A depending crate's test cannot start a dependency's
  test binary,
  so the probe does not run there and the control's timing
  assertion cannot hold.
  Two ways out,
  neither taken:
  move the whole control
  into the library (it needs the program's Git fixtures),
  or hand the probe's
  body into the program and define the probe there.
- The repository linter prints findings on `main`'s own lines in the moved
  code:
  three `markdown/semantic-line-breaks` in
  `programs_holding_a_file_open.rs`,
  which stand in the same file at its old
  path on `main` (`keep/logs/39-lint-main-holder-file.log`),
  and its `rust/require-rustdoc` debt,
  which the package carries under the same scope
  exemption the crate and the two libraries lifted before it carry.
- The repository linter's closure check cannot run in this environment:
  `cargo dylint` exits 1 on a toolchain mismatch,
  for this package and for the
  job budget package before it (`core/processing-failure` in each log).

## The linter on this round's pages

`monochromatic-lint` reads 201 `markdown/semantic-line-breaks` errors and 59
`...-at-no-boundary` warnings on this report page itself,
and none on the paths
page (both logs are in `keep/logs/`,
`59-` and `24-`/`25-`).
The rule wants a
line break after every comma,
colon and sentence end;
this page breaks at
sentences and at the points a reader follows,
and the round's time ran out
before it was rewrapped by hand.
Both pages render with
`pandoc --from=gfm --to=html --wrap=none` and hold **0** backticks outside a
`<code>` or `<pre>` element (`keep/report-rendered.html`).

## Resume, 2026-12-09 (the round's second run)

The first run's tip was read by the fifty-fifth merge owner.
This run's first
step was `git fetch origin` and three plain merges:
the parallel lift at
`bb343b750d`,
the two-controls round at `7f76c00fac`,
and `origin/main` at
`31b54585c8`.
The first two met sixteen conflicts,
every one of them the lift's
own path against the path `main` took with `4102bb42d0`;
each was settled with
the library's path and `main`'s content kept.
`main` then merged cleanly.

What the twelve items of the selector's note asked,
and what was done:

1. **Seven program files importing the two items from `forwarding`.**
   Ten program files named them,
   through `crate::process::child_awaited_until_it_exits_the_stop_or_the_ceiling` after `main`'s merge;
   each now names
   `monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended`.
   `split:loops` reports 8 unfollowed uses,
   the base's own 8
   (`keep/logs/81-split-loops-r2.log`).
2. **One definition of `ChildOutcome` and `outcome_of`.**
   The library's `how_a_child_program_ended.rs` holds the only one;
   the copy `main` put in
   `child_awaited_until_it_exits_the_stop_or_the_ceiling.rs` is deleted and that
   file names the module.
3. **The two planning rows.**
   `main`'s merge deletes them;
   no row in
   `doc/planning/cli-git-source-layout-groups.json` names them any more.
4. **The published-name line.**
   `invocation::forwarding enum ChildOutcome` is
   gone with `main`'s merge too.
5. **The names the program's tests name.**
   Nine take `pub`:
   `the_controls_window` and `AFTER_THE_STOP`,
   `test_machine` and `machine_id_from`,
   `values_a_control_hands`,
   `note`,
   `parse_activity`,
   `is_working`,
   and `measuring_progress_of_a_program_and_what_it_started::tests`.
6. **The five names with no reader.**
   Back to their old reach:
   `a_control_ends_the_step_here` and `limit_has_passed` are `pub(crate)`,
   `reused_after_the_next_read` is `pub(crate)`,
   the watch clock's
   `left_running_after` is `pub(crate)`,
   and the watcher's own is private.
7. **The guard tables.**
   The orphan elements of the removed rows are deleted,
   the two `MayHold` records whose `file:` line went are dropped whole,
   and the two anchors that read a file the lift moved read it in the library's package
   behind a const of their own.
8. **The switch and the manifest.**
   Every `*_tests.rs` mount is `cfg(test)`,
   the hooks stand behind one `cfg(any(test, feature = "test-only-switches"))`,
   the doubled `any(any(...))` forms are gone,
   and the test-folders library is an
   optional dependency turned on only by the feature,
   with the dev-dependency
   the plan gives.
   `cargo tree --edges normal` of the program names no
   test-folders library.
9. **`positive_seconds`.**
   `main`'s silent one-value reader is
   `seconds_of_one_value`,
   which the cadence keeps;
   the program's five callers
   keep the two-value reader and the count reader.
   The moved reader's log line
   goes from the program's `debug(TAG, ...)` to `tracing::debug!`.
10. **The linter's findings on this round's lines.**
    The dead link
    `worktree_clone_removal_cancel/uses/process` is deleted,
    the package README
    is rewrapped (`keep/logs/71-lint-readme.log`,
    exit 0),
    and this page is
    rewrapped by the linter's own `--fix` (`keep/logs/72-lint-report-fix.log`,
    exit 0).
    `rust/folder-uses-links` reads 48 on the crate,
    the base's own
    count (`keep/logs/82-lint-crate-r2.log`).
11. and 12.
    the runs and the last merges:
    see the section below.

### The runs on the second run's tip

Each log's first line is the commit;
each command ran once.

- `native:rented:check`,
  every target with the fuzz sidecar:
  **exit 0** (`keep/logs/93-rented-check-r2-7.log`).
  Eight earlier calls of
  this run were red,
  each mended in a commit of its own:
  the import of the two
  items in `landing/service_hold_retry.rs`,
  the records and fields the first
  run's table script left half-written,
  the three types a control writes,
  the fuzz sidecar's lock,
  and the fuzz sidecar's two moved modules
  (`keep/logs/80-`,
  `83-`,
  `84-`,
  `86-`,
  `88-`,
  `91-`).
- `native:rented:clippy`,
  warnings denied:
  **exit 0** (`keep/logs/89-rented-clippy-r2-3.log`).
- the whole library target,
  12114 tests:
  **12109 passed,
  5 failed,
  55 skipped** (`keep/logs/96-rented-library-target-r2.log`).
  The five are named below.
- the whole `source_guard` module,
  320 tests:
  **318 passed,
  2 failed** on the
  last call (`keep/logs/99-rented-source-guard-r2-5.log`),
  from 313 passed and
  7 failed on the first (`keep/logs/92-rented-source-guard-r2.log`).
- the executable's target:
  **not run**,
  this run's time ran out.
- the library standing alone in a throwaway copy with its own `mise` tasks,
  and `cargo tree --depth 1`:
  **not run**.
  `cargo tree --edges normal` of the
  program was run and names no test-folders library (item 8's control).
- the format check on the tip:
  `keep/logs/98-format-check-r2.log`.

STACKED ON `refactor/git-policy-cli-split-lift-parallel-work-within-a-budget` AT `af5edf5d07`
AND ON `refactor/git-policy-cli-the-two-remaining-controls-of-the-test-half-stop-naming-a-test-helper-of-the-program`
AT `7f76c00fac`,
NEITHER OF WHICH HAS MERGED INTO `main` (`31b54585c8` at the
last fetch).
The runs below stand on the tree holding the parallel lift's
`bb343b750d` and the controls round's `7f76c00fac`;
the parallel lift moved to
`af5edf5d07` after the last checks,
and it is not merged.

### What is still red, and why

- `push::push_patience_tests::a_push_in_disk_wait_longer_than_the_stall_window_is_not_stopped`
  and `push::push_patience_tests::a_push_that_keeps_moving_data_past_the_stall_window_is_not_stopped`:
  the known break the merge owner named.
  The control starts a probe by running
  the program's own test binary with a test name the library holds
  (`measuring_progress_of_a_program_and_what_it_started_tests.rs`),
  and a depending crate cannot start a dependency's test binary.
  Two ways out are
  open:
  move the control into the library,
  or hand the probe's body into the
  program and define the probe there.
- `source_guard::the_two_controls_that_named_a_program_test_helper_name_none_of_the_program_tests::the_two_controls_name_none_of_the_program`:
  one code line of the library's `captured_child_run_to_its_end_tests.rs`
  writes `crate::which_programs_are_running_and_since_when::...`,
  and the guard's
  lookup reads that folder as one the placement data puts in the program.
  The guard's premise is proved by the crate boundary now,
  and its lookup needs the
  library's folders taught.
- `source_guard::no_lifted_library_file_names_a_program_push_stop_its_locks_or_its_waits_tests::no_file_of_the_library_names_a_program_stop_or_a_wait_bound`:
  the guard's list of the library's files is now the 59 the placement data
  places by a row,
  and this reading still finds a site the ban names.
  It is open.

### The machine

`native:rented:destroy -- it-r1` answered "nothing of the prefix 'it-' is left
standing:
1 ended,
and the listing read again named none"
(`keep/logs/100-destroy-r2.log`,
exit 0).

## Resume, 2026-12-09 (the round's third run)

`origin/main` was merged into the branch at `6985ef0738`;
sixteen conflicts were
settled with the library's paths and `main`'s content kept (the two items,
the prewarm job's file split,
and the shell-quote test).
A second merge,
before the runs,
settled one conflict in `worktree/shell_quote_tests.rs` the same way.

1. **The conflicts and the paths `main` keeps.**
   The parallel library's paths,
   `service::wait_ceilings::HEARTBEAT_SILENCE`,
   the direct `worktree_clone_forced_removal::<module>::<Item>` paths and the `no-look`
   staging checks are `main`'s and stand as they came.
2. **The red tests of run 2.**
   The two `push::push_patience_tests` now run a
   probe the program defines in its own sidecar (`disk_wait_probe`,
   started with `module_path!()`);
   the two `source_guard` guards read the library's files in
   the package (the no-longer-published lines,
   the ledger lines and the table
   rows are mended),
   and the whole `source_guard` module reads **326 passed,
   0 failed** (`keep/logs/84-guard-final.log`).
   The two probe tests still fail:
   the push returns in 8.6 ms where the control needs its five-second hold,
   so the hold does not reach the push's timing;
   the probe itself passes.
   That is the one red left in the library target (`keep/logs/85-library-final.log`:
   12135 run,
   12133 passed,
   2 failed,
   55 skipped).
3. **The `bin` unit tests.**
   `the-movers-checks-refuse-nothing-in-this-repositorys-own-planning-data`,
   `the-two-readers-of-the-placement-data-place-every-file-alike`,
   `the-group-of-each-target-folder` and
   `the-crate-split-rounds-left-read-from-the-tree` all PASS
   (`keep/logs/60-bin-unit-r3.log`).
   The `new-folders` round (`48e98e59e9`)
   rewrote the placement rows as arrays and split this library into **eight**
   target folders;
   the package follows:
   25 files moved and took the file name
   their row gives them,
   eight index files and `lib.rs` are written,
   the uses links and the folder-rule allow list follow the folders' own uses,
   and the package's own lint reads no `file-order-in-folder` and no
   `folder-uses-links` finding (`keep/logs/72-lint-final-3.log`).
4. **The linter on this round's pages.**
   The package README reads 0 findings
   (`keep/logs/71-lint-readme.log`) and the old-path page 0
   (`keep/logs/24-lint-paths-page.log`).
5. **The six runs** on tip `d36fda82a4`:
   `check` **EXIT 0** (`keep/logs/82-check-final.log`),
   `clippy` with `-D warnings` **EXIT 0** (`83-clippy-final.log`),
   `format:rust -- --check`
   **EXIT 0** (`87-format-final.log`),
   the whole `source_guard` module
   **326/326 EXIT 0** (`84-guard-final.log`),
   the whole library target
   **12133 of 12135 EXIT 100** (`85-library-final.log`),
   the whole executable
   target **1571 of 1571 EXIT 0** (`86-executable-final.log`).
   After the last
   commit (the library's own fields and dev-dependency,
   which no program target
   reads) the four cheaper runs were taken again on the tip:
   see `90-check-final-tip.log`,
   `91-clippy-final-tip.log`,
   `92-guard-final-tip.log` and `93-format-final-tip.log`.
6. **The lifted package's own clippy and tests**:
   run on the rented machine as
   `keep/logs/88-package-own.log`,
   whose reading stands before the mend of the
   parallel library's hooks and the three `LsofProcess` fields (both in the last
   commit).
   `cargo tree --edges normal` of the program names **no** test-folders
   library (`keep/logs/89-cargo-tree.log`).
7. **The final tip.**
   Both bases are in `main` (`8f373a1690` and `7288db7126`),
   and the tip is `0c6d0a35ca`.
   On it:
   `check` **EXIT 0**
   (`keep/logs/90-check-final-tip.log`),
   `clippy` **EXIT 0**
   (`91-clippy-final-tip.log`),
   `source_guard` **326/326 EXIT 0**
   (`92-guard-final-tip.log`),
   `format:rust -- --check` **EXIT 0**
   (`93-format-final-tip.log`),
   the executable's whole target **1571/1571 EXIT 0**
   (`94-executable-final-tip.log`),
   and the whole library target **12133 of
   12135,
   EXIT 100** (`95-library-final-tip.log`),
   whose only reds are the two
   `push::push_patience_tests` cases named above.
8. **The machine and the scan.**
   `native:rented:destroy -- it-r1` answered
   "nothing of the prefix 'it-' is left standing" (`96-destroy-r3.log`),
   and `mvm --backend ovh list --prefix it-` answers "no VM begins this round's
   prefix".
   `scan:branch --base origin/main --head HEAD --backend ovh` reads
   **EXIT 0**,
   "nothing of a refusing class" (`97-scan-r3.log`).

### The tip the logs name, and the one commit after it

Every log above names `0c6d0a35ca`,
the last commit that changes code.
The branch's tip is one commit after it,
which this page's own edit makes;
no target reads a page.

## Resume, 2026-12-09 (the round's fourth run)

`origin/main` was merged at `44c655c97c` with no conflict.

1. **The rustdoc exemption.**
   `monochromatic-lint.config.jsonc` holds both
   blocks again:
   `layout-parallel-work-within-a-budget` (and its
   `rustdoc-owed-parallel-work-within-a-budget` exemption) beside
   `layout-starting-and-watching-programs`.
2. **The two `push::push_patience_tests`.**
   The probe's name lost the crate
   prefix,
   which the harness's `--exact` does not carry:
   `PROGRAM_PROBE_NAME = "push::push_patience_tests::disk_wait_probe"`.
   Both controls pass in the whole library run (**12137 of 12137**,
   55 skipped,
   `keep/logs/134-library.log`).
3. **The package's own build and clippy.**
   Three `include_str!` paths name the
   eight folders;
   `read_proc_text_at` is `pub(crate)`;
   the control window and
   the machine-id support are `use`s of the modules their rows place,
   with every caller naming the module and never the alias;
   `sender_in_report` is `pub unsafe fn` with `# Safety` and both callers wrap it;
   the two control
   modules compile only when a control asks for them;
   the platform controls
   compile only off Linux.
   The package's own `cargo check --all-targets`,
   `cargo clippy --all-targets -- -D warnings`,
   `cargo nextest run` (**324 run,
   324 passed,
   1 skipped**) and `cargo tree --depth 1` all **EXIT 0**
   (`keep/logs/117-`,
   `124-`,
   `138-`,
   `139-`,
   `120-`).
4. **The README.**
   It lists the eight folders,
   and a search of it for
   `git-policy`,
   `git_policy`,
   `wrapper`,
   `worktree`,
   `commit`,
   `push`,
   `merge` and `branch` reads **0**;
   `monochromatic-lint` exits 0 on it
   (`keep/logs/110-lint-readme-r4.log`).
5. **The package's own runs on the rented machine** are the four in item 3,
   with `PATH=/home/ubuntu/.cargo/bin:$PATH` as the note asks.
6. **The program's runs on the final tip** (`bdf74a1e0f`):
   `check` **EXIT 0**
   (`130-`),
   `clippy` **EXIT 0** (`131-`),
   `format:rust -- --check` **EXIT 0**
   (`132-`),
   the whole `source_guard` module **326/326 EXIT 0** (`133-`),
   the whole library target **12137/12137 EXIT 0** (`134-`),
   the executable's whole
   target **1571/1571 EXIT 0** (`135-`).
   `split:left` reads this library as
   lifted with 0 files standing in the program and 0 paths missing (`113-`),
   `split:loops --json` reads 1 mutual pair (another round's),
   0 file loops and
   8 unfollowed uses,
   the base's own (`114-`),
   and the four `bin` unit tests
   PASS (`115-`).

### The last tip, the machine and the scan

The merge of `origin/main` before the last checks made `1474f2f5c6`,
and the check on it reads **EXIT 0** (`keep/logs/148-check-after-merge.log`).
Before that merge,
the six runs on `48231da728` read:
`clippy` **EXIT 0** (`140-`),
`source_guard` **326/326 EXIT 0** (`141-`),
the whole library target
**12137/12137,
55 skipped,
EXIT 0** (`142-`),
the executable's target
**1571/1571,
4 skipped,
EXIT 0** (`143-`),
`check` **EXIT 0** (`144-`) and
`format:rust -- --check` **EXIT 0** (`145-`);
`check` and the four others were
taken again on `bdf74a1e0f` and `48231da728`,
and the two commits between them
are one test-name string and a platform gate.

`native:rented:destroy -- it-r1` answered "nothing of the prefix 'it-' is left
standing" twice,
the second time after the check that followed the merge
(`146-`,
`149-`),
and `mvm --backend ovh list --prefix it-` answers "no VM
begins this round's prefix".
`scan:branch --base origin/main --head HEAD
--backend ovh` reads **EXIT 0**,
"nothing of a refusing class" (`147-`).
