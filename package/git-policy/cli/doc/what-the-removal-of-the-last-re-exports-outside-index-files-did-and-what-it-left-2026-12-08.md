# The removal of the last re-exports outside index files: what the round did, and what it left

UNAPPROVED AND NON-FINAL.
The owner declares completion.
This page says what the round is,
what each reading gave,
what the resume of 2026-12-08 changed,
and what stands unverified.
Nothing in it claims the work is finished.

## What the round is

Split round 6's rest,
on branch `refactor/git-policy-cli-no-file-outside-an-index-reexports-a-name-in-either-target-and-every-use-names-the-defining-module`:
after it,
no file of `package/git-policy/cli` outside an index file re-exports a name,
or every name of a module,
in the library target or in either of its two test targets,
and every use names the module that defines the name.

## Where the work rests

- The branch's base was `01cb13a82c`,
  and `origin/main` was merged before the first edit,
  bringing the tree to `4e43eff366`;
  every reading of the base below is against that tree.
- The round's own commits run from `ac707be87b` to the tip.
- `origin/main` was merged into the branch four times:
  `1cd11df216` as `4d9bae2094`,
  `375d0df16f` as `a10794a50b`,
  `540b765018` as `988014955f`,
  and `9741d0e94d` as `af433b891b`.
  `af433b891b` is the tree the six readings below ran on,
  and the commits after it write documents only.
- Two rented machines under the round's `im-` prefix,
  one at a time:
  a rented machine of the round for every reading and a rented machine of the round for the plant run at the tip.
  Both are destroyed before the run ends,
  `keep/rented-destroy-final.log` and `keep/rented-destroy-after-the-plant.log`,
  and the listing the `im-` prefix returns reads `no VM begins this round's prefix`.
- Nothing of `doc/handover/`,
  `doc/decision/` or `bin/the-crate-split-rounds-left-*` was touched.
- `main` took the level `native/` out of the crate's sources at `9741d0e94d`,
  merged here as `af433b891b`,
  and every file this page spells `src/native/<folder>/<file>` stands at `src/<folder>/<file>` since.
  The readings keep the path each met,
  and the commit beside each says which tree that was.

## The split command's line for round 6

Kept whole in `keep/base-split-left.log`,
`keep/tip-readings.log`,
`keep/split-left-at-988014955f697f77925ca32b23b17b873d3c95bf.log`
and,
after the move,
`keep/split-left-after-the-move-at-af433b891b….log`,
which reads the same eleven lines in the same four files.

- At the base (`4e43eff366`):
  `round 6 split-flat-re-exports: not done (read 4569 source files; 319 re-export lines in 138 files stand outside an index file)`.
- At the merged tip:
  `round 6 split-flat-re-exports: not done (read 4572 source files; 11 re-export lines in 4 files stand outside an index file)`.

The eleven lines are seven the command must never have read,
and four of this round's own check's fixture lines:

- two statements whose names come from a module written in the same file,
  `worktree/worktree_ladder.rs:116` and `conflict/discarded_store.rs:44`,
  each one a `pub use other::{...}`;
  the rule's own reader spares them,
  and the command does not;
- five lines of fixture text inside a string literal of a control,
  in `source_guard/surface_shapes_a_split_writes_tests.rs`,
  at lines 175 and 376 and the three between 179 and 181;
- four lines of the same,
  in this round's own check's controls,
  the ones at 505 and 509 and the ones at 538 and 539
  of `source_guard/no_file_outside_an_index_re_exports_a_name_tests.rs`.

So the two readers count differently:
the command counts a line of text and a statement of an inline module,
and the rule counts neither.
On every real statement of the crate they agree.
A round that teaches the command both is what makes round 6 read done,
and it needs no edit of the crate's sources.

## The check, and its red log

The check is a file of the crate's `src/source_guard/` folder,
`no_file_outside_an_index_re_exports_a_name_tests.rs`,
committed at `ac707be87b` before the first deletion.

What it reads:

- every target `Cargo.toml` names under the folder the targets share,
  through `real_roots()`,
  which is the library,
  the executable's root and both test targets;
- `pub use`,
  `pub(crate) use` and `pub(super) use`,
  at any indentation,
  so a statement inside an inline `mod` body is read,
  and a restricted visibility hides a use exactly as `pub use` does;
- a statement ending `::*`;
- comments and literal characters blanked by the crate's own reader,
  so a `pub use` a fixture writes is no statement.

`EXCUSES` and `every_excuse_takes_one_statement` are gone:
a statement whose names come from a module written inside its own file is decided by the tree,
not by a list to keep in step.
Its doc states the rule,
the scope,
what a file would have to look like to be missed,
and the anchor.

The red log,
`keep/rented-guard-red-at-base.log`,
is the guard's own filter run at `ac707be87b` over the base's source tree.
It ends exit 100,
`8 tests run: 7 passed, 1 failed, 12633 skipped`,
and the failure is the assertion:

```text
    312 statements in 135 files of the crate's targets re-export a name of another file outside an index file; every use must name the module that defines the name and the statement must go. First: binary/binary_fault_run.rs:431, `pub(super) use crate::fault_run_a_stand_in_for_the_manager::*;`
```

A failed assertion,
not a build.
The first file is `binary/binary_fault_run.rs` because the reading walks the module tree sorted,
where `binary/` sorts before `health/`.

## The guard's planted failure, twice

A green guard proves nothing until a plant turns it red.
One line was planted in a file that is no index file and was never committed,
and removed again before the next run.
The plant is one line of `pub(crate) use` for `hexadecimal_of_bytes`,
and both runs are the check's own filter over the whole tree:

- before the move,
  `keep/planted-guard-at-4a726546103e02c48aba33cf70142ce0f5dead4e.log`:
  at line 544 of `src/native/command/rule_linked_worktree.rs`,
  and the assertion reads one statement in one file,
  `First: command/rule_linked_worktree.rs:544`.
- at the tip,
  `keep/planted-guard-at-c8fc7f15bc….log`:
  at line 543 of `src/command/rule_linked_worktree.rs`,
  and the assertion reads the same file and the new line,
  `First: command/rule_linked_worktree.rs:543`.

Both end `8 tests run: 7 passed, 1 failed` with exit 100,
the failure being `no_file_outside_an_index_re_exports_a_name_by_name` FAIL by name,
and the seven unit controls PASS by name.
The second run is what proves the check still reaches the crate's files after `main` took the level `native/` out of them,
since a green reading of a tree it no longer walked would name no file.

## The tool

Path relative to the run's scratch folder:
`keep/tool/` (`rewrite.ts`,
`tree.ts`,
`rust_text.ts`,
`manifest.ts`,
`scan.ts`,
`publicity.ts`,
`verify.ts`,
and the data `glob-carried-at-base.json`).

It is **not committed**,
for the first round's reason:
its source would be a fourth copy of the tree's rules beside the check,
the placement data and the split command.
The cost is that a next round starting more than a day later rebuilds it from the kept copy.

It reads its roots from `Cargo.toml`:
`manifest.ts` takes `[lib] path`,
each `[[bin]]` and each `[[test]]`,
computes the folder they share as the source root,
and declares each target's file name to the module lookup.
No script types a folder of the tree any more,
so a move of the tree is followed without editing them.

What it carries,
each proved by a compile or a control:

- every target is read,
  so a statement of the executable's test target is removed like a library one;
- `pub(crate) use` and `pub(super) use` are read as re-exports with their own reach;
- a glob's carried names are measured at the base tree,
  following a target's own globs;
- a `mod` declaration a consumer could not reach is widened to `pub(crate)`;
- a statement of an inline `mod` body is resolved to that body's module;
- a name from outside the crate keeps the path a consumer writes;
- the file that held a deleted statement keeps one import per name its own body writes;
- a `use` statement that names a module keeps naming that module.

What it cannot do:

- it decides which crate a path is spelled for by the first tree that holds the file,
  and a file both targets include by `#[path]` stands in two crates at once;
- it rewrites a `use` statement and a qualified path,
  not a path written some other way;
- it cannot decide a platform-only statement's name for another platform.

Two defects the runs found are mended and worth knowing:

- **a statement's end was not cut at its own `;`.**
  The reader hunts the closing `;` of a `use` statement in the masked text,
  and once a rewrite had put a path in its way it overshot.
  A blanking span that overshoots swallows the rest of the file,
  and each pass after it doubled one line.
  Measured on `binary/binary_wrapper_store_tests.rs`:
  63,841 bytes at the base,
  64,090 after one pass,
  then 588,374,
  1,112,662,
  2,161,238,
  4,258,390,
  8,452,694 and 16,841,302 after the next six.
  That cost the branch's history:
  the commits between `acd2206ba1` and `30fe9b6e6a` carry those large blobs,
  they are pushed,
  and whoever merges may squash them away.
- **an inline `mod` body at the crate root was chained `::the_body`**,
  so a binding keyed `the_destruction_plans_writer` was never found.

## The slices

The round's first commits each ran the tool and committed what it wrote.
Statement counts are from `keep/deleted-statements.txt`,
grouped by the file's top folder;
a folder holding no statement is absent.

- `ac707be87b`:
  the widened check,
  before any deletion.
- `acd2206ba1`:
  `binary/`,
  48 statements.
- `db877aab5d`:
  `command/`, 4.
- `05afb66c2f`:
  `commit/`, 4.
- `250156f774`:
  `conflict/`, 1.
- `5467e0b0d8`:
  `foundation/`, 13.
- `a882bf8eeb`:
  `health/`, 9.
- `2f9d9a835d`:
  `index/`, 5.
- `a62cd69d18`:
  `invocation/`, 1.
- `dde0c35031`:
  `landing/`, 46.
- `8dc3c34a0c`:
  `lfs/`, 1.
- `d6ef08093f`:
  `lock/`, 2.
- `38d700e79c`:
  `merge/`, 8.
- `c4d6ba3d39`:
  `process/`, 1.
- `8d2626aa0e`:
  `push/`, 17.
- `5ff02f6e69`:
  `repair/`, 18.
- `fcc5925fbb`:
  `repo_read/`, 4.
- `75f067ccec`:
  `service/`, 17.
- `c728bb1b9b`:
  `shadow/`, 3.
- `45788d36d3`:
  `source_guard/`, 2.
- `cb856f07b8`:
  `subvolume/`, 14.
- `227c762677`:
  `testing/`, 27.
- `ac6c09ebad`:
  `transaction/`, 5.
- `30fe9b6e6a`:
  `worktree/`, 29.
- `4bdb8457d5`:
  the whole tree in one pass,
  312 statements.
- `7c4a740f2e`:
  this page and the allow lists,
  with the tree unfinished.
- `d0a179ac4e`:
  the page as the report,
  with every reading behind it.

## Resumed on 2026-12-08

The round as first written did not build.
The resume's job was the one thing it is,
then the readings that prove it.
Its commits,
in order:

- `668e2ee936`:
  the tree builds again,
  49 files changed,
  133 lines added and 120 removed.
  What it mends is every use that named a name it used to reach through a re-export:
  the first compile at that commit is `keep/check-1-at-668e2ee936.log`,
  exit 101 with four errors under three codes (`E0425` twice,
  `E0432`,
  `E0433`) in the executable's test target,
  the next `keep/check-2.log` exit 101 with one `E0432` in the library's test target,
  and the third `keep/check-3.log` exit 0 over both.
  Two fixes carry it:
  the manifest-driven tool rewrote every use to name its defining module,
  and `src/lib.rs` line 26 gained `extern crate self as git_policy_cli;`
  so the one file both the library and the executable's test target compile
  (`testing/the_destruction_plan_a_control_plants.rs`) spells its library paths once.
  It is an alias,
  not a re-export:
  nothing is published and no use joins an index file.
- `5a89f2ab75`:
  the three warnings the build left are gone.
- `1b0e2314aa`:
  the twenty-four unused imports clippy names are gone.
  Each came from a use the rewrite left behind;
  the removal helper `keep/scripts/remove-unused-imports.ts` read clippy's own `file:line`
  and deleted the statement with its attributes,
  24 statements across 14 files.
  One of them,
  `THE_RECORDS_ROOT` in `the_detached_child.rs`,
  is read only by a `#[cfg(test)]` function,
  so the file grew it back behind `#[cfg(test)]` rather than going without.
- `4a72654610`:
  two controls this round's own lines turned red.
  `source_guard::every_test_wait_is_bounded` read two waits in
  `worktree_clone_removal_proof_and_plan/removal_completion_forced_arm_tests.rs` as unbounded,
  because the rewrite's longer path pushed `finished_within(move || return hidden.wait())`
  across three lines and the scan joins one line with the next;
  the module now names the helper in a `use` of its own,
  so the wait sits on the helper's line.
  `source_guard::lists_are_slices_tests::no_constant_list_of_text_carries_a_hand_counted_length`
  named the guard's own `RE_EXPORT_OPENINGS: [&str; 3]`,
  and a list of text is a slice,
  so it is `&[&str]` and no count stands beside it.
- `988014955f`:
  the third merge of `origin/main`,
  bringing `540b765018`.
  It changes no file the crate's Rust is built from:
  of the 21 files it brings,
  the three outside Markdown are two `mpm-shadow` files and one planning data file.
- `805e02e140`:
  four `use` statements the rewrite had given the same attribute twice,
  `#[cfg(test)]` in three files and `#[cfg(target_os = "linux")]` in
  `worktree_copying/worktree_copy_lifecycle_tests.rs`,
  where the file also carried one of its own from `main`.
  Two identical `cfg` attributes on one item mean what one means,
  so each pair is one line now.
  This commit carries this page too.

## The readings at the tip

Each log's first line is the commit it ran on,
and the last is its exit status.
The tip is `af433b891b31e21129223c1c6f48088bd67ccc39`,
the merge of `main`'s `9741d0e94d` that took the level `native/` out of the crate's sources.
All six ran on that one tree:

- `check-at-af433b891b….log`,
  `native:rented:check`,
  exit 0.
- `format-check-at-af433b891b….log`,
  `format:rust -- --check`,
  exit 0.
- `clippy-at-af433b891b….log`,
  `native:rented:clippy`,
  exit 0.
- `library-tests-at-af433b891b….log`,
  the whole library target,
  `--no-fail-fast`,
  exit 0,
  `12,587 tests run: 12,587 passed (1 slow), 61 skipped`.
- `source-guard-at-af433b891b….log`,
  the `source_guard::` module,
  `--no-fail-fast`,
  exit 0,
  `292 tests run: 292 passed, 12,356 skipped`,
  with all eight tests of the check's own file PASS by name
  and `the_list_of_published_names_holds_every_published_name_and_no_other` PASS by name.
- `binary-tests-at-af433b891b….log`,
  the executable's target,
  `--no-fail-fast`.

The runs of the tree before the move show the same verdicts and are kept:

- `check-at-805e02e140….log`,
  `clippy-at-805e02e140….log` and their `format-check`,
  each exit 0;
- `library-tests-at-805e02e140….log`,
  exit 0,
  `12,587 tests run: 12,587 passed, 61 skipped`;
- `source-guard-at-805e02e140….log`,
  exit 0,
  `292 tests run: 292 passed`;
- `binary-tests-at-805e02e140….log`,
  `1,557 tests run: 1,553 passed, 4 failed, 4 skipped`,
  four members of the `fault_trace` module that is none of this round's.

The earlier runs,
kept for what they show:

- `check-1-at-668e2ee936.log`,
  `check-2.log` and `check-3.log`:
  the compile runs,
  each before the next fix.
- `clippy-at-5a89f2ab75.log`:
  exit 101,
  24 unused imports in 14 files.
- `clippy-2.log`:
  the one `E0425` the removals revealed,
  and `clippy-3.log`,
  exit 0.
- `library-tests-at-1b0e2314aa….log`:
  12,587 tests run,
  12,585 passed,
  2 failed,
  both of them the controls `4a72654610` then mended.
- `binary-tests-at-1b0e2314aa….log`:
  1,557 run,
  1,552 passed,
  5 failed,
  and `binary-tests-at-4a72654610….log`,
  1,557 run,
  1,550 passed,
  7 failed.

## Lines and the size budget

`tokei` over `package/git-policy/cli --types Rust --exclude '*_tests.rs' --exclude '*_test.rs'`:

- at the base (`4e43eff366`,
  read from a `git archive` of the crate):
  2,778 files,
  405,863 lines,
  **349,957 code lines**;
- at the merged tip (`keep/churn-and-tokei-after-the-move-at-af433b891b….log`):
  2,781 files,
  405,082 lines,
  **349,204 code lines**.

Both stand under the owner's 500,000-line ceiling.
The removal's own lines are the 312 statements and their doc blocks,
and the growth is the import every consumer needs in place of the hidden use.
No state of the program was cut:
the round removed no code path.

The churn is three numbers,
each with what it covers,
because the branch merged `main` five times and because `main` moved the tree:

- the crate's `src/` from the base to the merged tip,
  renames counted as renames,
  `keep/numstat-after-the-move-at-af433b891b….log`:
  5,035 paths touched,
  of which 3,497 are a rename with no line changed;
  1,538 files carry a changed line,
  10,548 added and 9,362 removed;
  outside test files,
  381 files with a changed line,
  1,548 added and 3,234 removed;
  in test files,
  1,157 files,
  9,000 added and 6,128 removed.
  This range holds the rounds `main` merged in too,
  among them `b5b7962327` (the process readers' trim) and `e6b413c44e` (the commit index split).
- the resume's own change,
  `keep/numstat-round-own-at-988014955f.log`,
  from `5a89f2ab75` to the tree before the move:
  39 files,
  5,082 added and 734 removed over the whole worktree,
  and 17 files with 7 added and 42 removed under the crate's `src/`.
- the removal itself:
  312 statements,
  each listed by file and line in `keep/deleted-statements.txt`.

## What is unverified, and why

- **Another platform's build was never compiled.**
  Every compile of this round was Linux's.
  The gates the round's added lines carry are `#[cfg(test)]` ninety-three times,
  `#[cfg(target_os = "linux")]` twice,
  `#[cfg(any(test, feature = "measurement-routes"))]` once,
  and `#[cfg(all(test, target_os = "linux"))]` once,
  and Linux compiles each of them.
  What a platform gate hides is therefore a path inside a `#[cfg(windows)]` or `not(unix)` branch of a changed file,
  and only that platform's build would check it.
  The two statements gated for another platform are of an inline module of their own file,
  and they are among the eleven the command still reads.
- **The published-names list never moved.**
  The session's static compare found no line added and none removed in the published-names list,
  and its control `the_list_of_published_names_holds_every_published_name_and_no_other`
  is PASS by name in the tip's `source_guard` log.

## Reds that are not this round's

The executable's target is red at the tip:
`1,557 tests run: 1,550 passed, 4 slow, 7 failed, 4 skipped`,
exit 100.
Three classes of control fail,
and which member of the first appears differs run to run.
No file of the three carries one changed line of logic from this round:
each diff is its import block,
and the round's resume note names all three classes as `main`'s before the round.

- four to five members of `fault_trace`,
  the ones at the tip being `a_disk_that_fills_during_a_commit`,
  `a_service_killed_at_each_pwrite64` and `a_service_killed_at_each_unlink`,
  where the run before the move failed `a_service_killed_at_each_mkdir`,
  `a_service_killed_at_each_pwrite64` and `a_service_killed_at_each_unlink`,
  and the run before that one failed the `rename` and `renameat2` members.
  Each is the same `count-objects` block,
  with `garbage` counting the `tmp_pack_*`,
  `tmp_idx_*` and `tmp_rev_*` files Git's own children leave,
  and the tip's run shows `garbage: 3` over `.tmp-2233894-pack-*.idx` and its neighbours.
- the three `service_pruned` controls,
  `content_removed_before_landing_fails_plainly_beside_a_replace_ref`,
  `content_removed_before_landing_fails_plainly_without_reading_the_worktree_again`
  and `content_removed_while_staged_fails_plainly_without_reading_the_worktree_again`,
  each stopping at `left: Some(0)` against `right: Some(1)`,
  the exit code of a step that expected a pruned object.
- `budget::a_warm_commit_stays_within_its_budget`,
  which passed in the run before the move and stops here at the assertion the first class stops at,
  `binary_commit_tests.rs:241`,
  over the same `tmp_*` entries.
  Its neighbour for a commit with `core.fsmonitor` failed in one run and passed in the two after it.

None of them names the round's own subject:
no control of the removal,
of the split command's round 6,
or of the published-names list is among them.

## Choices the briefs did not decide

- **The slices are commits over one whole-tree pass,
  not one tool run each.**
  The doubling defect above made each run worsen the tree,
  so the tree was rebuilt and rewritten by one pass over the whole tree,
  and the commits divide that one tree by top folder.
- **The tool is not committed.**
  The cost and the reason are above.
- **The large blobs of the doubling defect stay in the branch's history.**
  The way not taken is a force push,
  which this repository forbids.
- **Two stale allow-list lines of another round's use are left**,
  `missing-link src/process -> src/commit` and its `uses` line.
  They were stale at the base,
  and deleting them would claim a use this round did not untangle.
- **`lib.rs` gained `extern crate self as git_policy_cli;`**,
  for the reason the resume section gives.

## Files the round writes beyond the rewrite

- `README.md`:
  the section "How a module is reached" states the rule,
  and the sentence about the folder allow list's `glob` lines says they left with the re-exports.
  The layout linter reads it and this page at the tip with no finding on a line either wrote,
  `keep/layout-lint-after-the-move-at-108109698d….log`:
  this page 0 findings,
  and the README 0 errors,
  its 510 warnings being pairs of prose lines that stood there before this round.
- `layout-allow-list/folder-rule.txt`:
  the two `glob` lines are removed.
- `doc/what-the-removal-of-the-last-re-exports-outside-index-files-did-and-what-it-left-2026-12-08.md`:
  this page.

## Kept logs

Under the run's scratch `keep/`:

- `base-split-left.log`,
  `split:left` at the base;
- `tip-readings.log` and `split-left-at-988014955f….log`,
  the round's commits and `split:left` at the tip;
- `rented-guard-red-at-base.log`,
  the widened guard's red run at the base;
- `planted-guard-at-4a72654610….log`,
  the planted statement the guard reads;
- `check-1-at-668e2ee936.log` to `check-3.log`,
  the resume's compile runs;
- `clippy-at-5a89f2ab75.log`,
  `clippy-2.log` and `clippy-3.log`,
  the clippy rounds;
- `check-at-…`,
  `clippy-at-…`,
  `format-check-at-…`,
  `library-tests-at-…`,
  `source-guard-at-…` and `binary-tests-at-…`,
  the six readings at the tip;
- `deleted-statements.txt`,
  the 312 statements by file and line;
- `tool-whole-tree-pass.log`,
  the tool's whole-tree pass;
- `slices/`,
  one log,
  deleted-statement list and commit message per slice;
- `tool/`,
  the tool and `glob-carried-at-base.json`.
