# The removal of the last re-exports outside index files: the round, and its resume

UNAPPROVED AND NON-FINAL.
The owner declares completion.
This page says what the round did,
what each reading gave,
what the resume of 2026-12-08 changed,
and what is still unverified.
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

- The branch's base was `01cb13a82c`;
  `origin/main` was merged before the first edit,
  fast-forwarding to `4e43eff366`,
  and every reading of the base below is against that tree.
- The round's own commits run from `ac707be87b` to the tip.
  The tip at the time of writing is the commit that carries this page.
- `origin/main` was `1cd11df216` when the merge of `4d9bae2094` brought it in,
  and the resume merged `origin/main` again at `375d0df16f` and then at `a10794a50b`.
- One rented machine,
  `im-r2`,
  of the round's prefix `im-`.
  It is destroyed before the run ends,
  and the listing of the prefix names none.
- Nothing of `doc/handover/`,
  `doc/decision/` or `bin/the-crate-split-rounds-left-*` was touched.

## The split command's line for round 6

Kept whole in `keep/base-split-left.log` and `keep/tip-readings.log`.

- At the base (`4e43eff366`):
  `round 6 split-flat-re-exports: not done (read 4569 source files; 319 re-export lines in 138 files stand outside an index file)`.
- At the tip:
  `round 6 split-flat-re-exports: not done (read 4572 source files; 11 re-export lines in 4 files stand outside an index file)`.

The eleven the command still reads are the seven it must never have read,
and four of this round's own check's fixture lines:

- `conflict/discarded_store.rs:44` and `worktree/worktree_ladder.rs:116`,
  two statements of an inline `mod other` body of their own file,
  which are no re-export of another file's name;
- `source_guard/surface_shapes_a_split_writes_tests.rs` lines 175,
  179,
  180,
  181 and 376,
  five lines of fixture text inside a string literal;
- `source_guard/no_file_outside_an_index_re_exports_a_name_tests.rs` lines 506 to 509,
  four more fixture lines inside string literals.

Another round stops the command counting an inline module's re-export and a line inside a text.
With both merged,
the session measured that round 6 reads done.

## The check, and its red log

`package/git-policy/cli/src/native/source_guard/no_file_outside_an_index_re_exports_a_name_tests.rs`,
committed at `ac707be87b` before the first deletion.

What it reads:

- every target `Cargo.toml` names under `src/native`,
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
not by a list.
Its doc states the rule,
the scope,
what a file would have to look like to be missed,
and the anchor.

The red log,
`keep/rented-guard-red-at-base.log`,
from the guard's filter on `ac707be87b` with the base's source tree,
ends exit 100 with `8 tests run: 7 passed, 1 failed, 12633 skipped`,
and the failure is the assertion:

```text
    312 statements in 135 files of the crate's targets re-export a name of another file outside an index file; every use must name the module that defines the name and the statement must go. First: binary/binary_fault_run.rs:431, `pub(super) use crate::fault_run_a_stand_in_for_the_manager::*;`
```

A failed assertion,
not a build.
The first file is `binary/binary_fault_run.rs` because the reading walks the module tree sorted,
where `binary/` sorts before `health/`.

## The guard's planted failure

See the section "Resumed on 2026-12-08" for the log this run added.

## The tool

Path relative to the run's scratch folder:
`keep/tool/` (`rewrite.ts`,
`tree.ts`,
`rust_text.ts`,
`manifest.ts`,
`scan.ts`,
`publicity.ts`,
`verify.ts` and the data `glob-carried-at-base.json`).
The session's reader copied the tool as it stood into its own folder as well.

It is **not committed**,
for the first round's reason:
its source would be a fourth copy of the tree's rules beside the check,
the placement data and the split command.
The cost:
a next round that starts more than a day later rebuilds it from the kept copy.

It reads its roots from `Cargo.toml` now:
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
  This cost the branch's history:
  the commits between `acd2206ba1` and `30fe9b6e6a` carry those large blobs,
  they are pushed,
  and the session that merges may squash them away.
- **an inline `mod` body at the crate root was chained `::the_body`**,
  so a binding keyed `the_destruction_plans_writer` was never found.

## The slices

Each of the round's first commits ran the tool over the whole tree and committed what it wrote.
Statement counts are from `keep/deleted-statements.txt`,
grouped by the file's top folder.
The folders holding no statement are absent from the list.

- `ac707be87b`:
  the widened check.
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
  the page and the allow lists,
  with the tree unfinished.
- `668e2ee936`,
  `5a89f2ab75`,
  `1b0e2314aa`:
  the resume's three fixes,
  in the section below.

## Lines and the size budget

`tokei` over `package/git-policy/cli --types Rust --exclude '*_tests.rs' --exclude '*_test.rs'`:

- at the base (`4e43eff366`,
  read from a `git archive` of the crate):
  2,778 files,
  405,863 lines,
  **349,957 code lines**;
- at the tip:
  2,778 files,
  **349,190 code lines**.

Both stand under the owner's 500,000-line ceiling.

`git diff --numstat 4e43eff366 HEAD`,
before the resume's own edits:

- outside test files:
  334 files,
  **+1,069 and −2,843**;
- test files:
  1,134 files,
  +7,560 and −5,710;
- together:
  1,468 files,
  +8,629 and −8,553.

The removal's own lines are the 312 statements and their doc blocks,
and the growth is the imports every consumer needs in place of the hidden use.
No state of the program was cut:
the round removed no code path.

## What is unverified, and why

- **Another platform's build was never compiled.**
  Every compile of this round was Linux's.
  The statements the round rewrote under a gate Linux does not build:
  **zero,
  by platform**.
  The gates the round's added lines carry are `#[cfg(test)]` ninety-three times,
  `#[cfg(target_os = "linux")]` twice,
  `#[cfg(any(test, feature = "measurement-routes"))]` once,
  and `#[cfg(all(test, target_os = "linux"))]` once,
  and Linux compiles each of them.
  So what a platform gate hides is a path inside a `#[cfg(windows)]` or `not(unix)` branch of a changed file,
  and only that platform's build would check it.
  The two statements gated for another platform,
  the ones of an inline module of their own file,
  were not rewritten.
- **The published-names list never moved.**
  The session's static compare found 0 lines added and 0 removed in `items_nameable_from_outside_release.txt`,
  and the resume ran the control that holds it (see the resume section).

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
  `missing-link src/native/process -> src/native/commit` and its `uses` line.
  They were stale at the base,
  and deleting them would claim a use this round did not untangle.
- **`lib.rs` gained `extern crate self as git_policy_cli;`.**
  One line in an index file,
  so a file both crates compile spells a library path once.
  It is an alias,
  not a re-export:
  nothing is published and no `use` statement joins an index file.
  The way not taken is a second copy of that file per crate.

## Files the round writes beyond the rewrite

- `README.md`:
  the section "How a module is reached" states the rule,
  and the sentence about the folder allow list's `glob` lines says they left with the re-exports.
- `layout-allow-list/folder-rule.txt`:
  the two `glob` lines are removed.
- `doc/what-the-removal-of-the-last-re-exports-outside-index-files-did-and-what-it-left-2026-12-08.md`:
  this page.

## Kept logs

Under the run's scratch `keep/`:

- `base-split-left.log`,
  `split:left` at the base;
- `tip-readings.log`,
  the round's commits and `split:left` at the tip;
- `rented-guard-red-at-base.log`,
  the widened guard's red run at the base;
- `check-1-at-668e2ee936.log` to `check-3.log`,
  the resume's compile runs,
  each before the next fix;
- `clippy-2.log` and `clippy-3.log`,
  the resume's clippy runs;
- `deleted-statements.txt`,
  the 312 statements by file and line;
- `tool-whole-tree-pass.log`,
  the tool's whole-tree pass;
- `slices/`,
  one log,
  deleted-statement list and commit message per slice;
- `tool/`,
  the tool and `glob-carried-at-base.json`.
