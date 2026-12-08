# The version-bump library left the wrapper's crate: every old path and its new one

Unapproved and non-final.
This page records what round 11 of the crate split did to `dependent-version-bump-check`,
measured on the branch that did it
(`refactor/git-policy-cli-split-lift-dependent-version-bump-check`,
2026-12-08).
The coordinating session read it;
the owner decides whether the lift stands.

A record that cites an old path keeps its text (`AGENTS.md` rule `WR6`).
This page is where that text is read forward:
find the old path below and the new one stands beside it.

## What was decided, and by whom

The owner's answer of 2026-11-07T11:05:21-05:00 lifts four libraries,
`dependent-version-bump-check` among them
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Which libraries are lifted").
The owner answered on 2026-11-15 that a lifted library stands under `package/<job>/core-rust` and keeps its name.
The order of the four is the session's,
in the same section:
the two that use no crate of ours first,
then `starting-and-watching-programs`,
then `fix-packages-after-copying-a-folder`.

The library's job,
word for word
(`doc/planning/cli-git-source-layout-target-tree.md`,
"Inside each crate"):
"Plans a version bump for every package that depends on a package whose version was raised."

## The package

- Name:
  `monochromatic-dependent-version-bump-check`.
- Version:
  `0.1.0`.
  No record decides a new crate's first version,
  and `doc/runbook/publish-crate-first-time.md` is the precedent.
- Manifest:
  `package/dependent-version-bump-check/core-rust/Cargo.toml`,
  with `[workspace]` as every crate here has it,
  so no ancestor manifest absorbs it.
- Its one dependency,
  pinned exactly:
  `monochromatic-jsonc-edit = { path = "../../jsonc-edit/core-rust", version = "=0.1.3" }`.
  Nothing else is named:
  after the fixtures round moved the three fixture modules out,
  the only crate name left in the library's files is `monochromatic_jsonc_edit`,
  in `dependent_version_manifest.rs`.
- No `[dev-dependencies]` table:
  no file of the library names a test helper of another crate.
- No `release`,
  `release:wait` or `publish` task in its `mise.toml`,
  and the `mise.toml` says why:
  one round after the last lift registers the four libraries together,
  and every release until then is an alpha that stays off crates.io.
- The two layout rules,
  with allow lists of its own,
  in `monochromatic-lint.config.jsonc` and `package/dependent-version-bump-check/core-rust/layout-allow-list/`.
  Both lists are empty:
  the lift leaves no folder loop,
  no file loop and no missing link to tolerate yet,
  because `src/planning_version_bumps_of_dependents/` is the crate's only source folder,
  so no folder uses another.
- The licenses `file-enforcer` writes:
  `LICENSES/GPL-3.0-or-later.txt` and `LICENSES/LGPL-3.0-or-later.txt`.

## Every old path and its new one

The library's 28 files.
Three further files the placement data once gave it
(`dependent_version_fixture_cases.rs`,
`dependent_version_fixture_json.rs`,
`dependent_version_fixture_output.rs`) left the folder in the fixtures round,
for the program's `src/running_every_check_in_order/checking_version_bumps_in_a_commit/`,
and this lift did not touch them.

- `package/git-policy/cli/src/dependent_version/dependent_version_bundled.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_bundled.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_bundled_tests.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_bundled_tests.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_content.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_content.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_content_tests.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_content_tests.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_graph.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_graph.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_graph_tests.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_graph_tests.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_imports.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_imports.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_imports_tests.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_imports_tests.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_manifest.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_manifest.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_manifest_tests.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_manifest_tests.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_paths.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_paths.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_paths_tests.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_paths_tests.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_plan.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_plan.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_plan_tests.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_plan_tests.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_publishable.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_publishable.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_publishable_tests.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_publishable_tests.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_release.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_release.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_release_tests.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_release_tests.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_states.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_states.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_states_tests.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_states_tests.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_test_support.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_test_support.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_text.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_text.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_text_tests.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_text_tests.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_yaml.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_yaml.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_yaml_lines.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_yaml_lines.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_yaml_lines_scalar.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_yaml_lines_scalar.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_yaml_lines_tests.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_yaml_lines_tests.rs`.
- `package/git-policy/cli/src/dependent_version/dependent_version_yaml_tests.rs` stands at
  `package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_yaml_tests.rs`.

The folder's index is new:
`package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/mod.rs`
declares the 15 modules,
and `package/dependent-version-bump-check/core-rust/src/lib.rs` declares that folder.

## What stayed in the program

The four modules whose rows send them to `checking_version_bumps_in_a_commit`,
and which stand in `package/git-policy/cli/src/dependent_version/` until the move of every folder sends them there:

- `dependent_version_lifecycle.rs`,
  with `dependent_version_lifecycle_tests.rs`;
- `dependent_version_policy.rs`,
  with `dependent_version_policy_tests.rs`;
- `policy_dependent_version.rs`,
  with `policy_dependent_version_tests.rs`;
- `policy_dependent_version_commit.rs`.

Two more entries stay there and are not modules of the policy:

- `dependent_version_differential_tests.rs`,
  the native planner against the incumbent's recorded results.
  It needs the program's three fixture modules and the fixture data,
  so a lift cannot carry it,
  and it names the library through the same path a program module does.
- `dependent_version_fixtures/unit_cases.json`,
  which its `include_str!` reads.

## The placement data keeps its rows, and what that costs

The lift keeps every row the placing gave the library,
and the measurement of the split command's own line is what decided it.
Two runs of `mise run //package/git-policy/cli:split:left` on this branch,
nothing else different:

- with the 14 planning rows and the decided row deleted,
  round 11 said `5 of 5 libraries do not read lifted` and named this library as
  `no row of doc/planning/cli-git-source-layout-groups.json names it, so the plan gives it no file`;
- with them kept,
  round 11 says `4 of 5 libraries do not read lifted` and does not name this library at all.

`bin/the-crate-split-rounds-left-whether-a-library-has-left.ts` refuses a library that no row of the plan's data names,
and a planted control of its own holds that reading
(`bin/the-crate-split-rounds-left-whether-a-library-the-plan-gives-no-file-has-left.unit.test.ts`),
so a lift that deleted its rows could never read lifted.

What keeping the rows costs,
stated:
`bin/the-crate-split-rounds-left-placement-faults.ts` names the 15 rows as rows
whose file stands at neither end,
and no command prints that reading yet,
so nothing fails.
What it does not cost:
`bin/the-group-of-each-target-folder.unit.test.ts` and
`bin/the-crate-split-rounds-left-placements-of-a-moved-file-a-split-file-and-a-sidecar.unit.test.ts` are green over the
tree with the rows in place.

So these stay exactly as they stood on `main`:

- the 14 planning rows of `doc/planning/cli-git-source-layout-groups.json`
  (`after_the_reformat.placements`) whose crate is this library;
- its one decided row,
  the whole of `package/git-policy/cli/layout-placement/decided/native__dependent_version.json`;
- its target-folder entry in `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`,
  with `holds_target_folders: true` and its `what_it_holds` sentence,
  which is the sentence the package's own folder index opens with;
- its target in `after_the_reformat.folder_placement["native/dependent_version"]`,
  beside the two `cli/...` targets
  whose files stay in the program.

The keys of `after_the_reformat.target` are the record of 2026-11-07 and are left as they were,
as that file's own `_note` says.

## The names another crate reaches, and the lines that went with them

The program's published-surface list,
`src/source_guard/items_nameable_from_outside_release.txt`,
held 128 lines whose module was one of the folder's:
91 named a module that left and were deleted,
and 37 name the four program modules that stay and stand as they were.

`package/git-policy/cli/layout-allow-list/folder-rule.txt` holds all 14 of its lines naming the folder,
and its whole file is byte equal to `main`'s.
An earlier commit of this round deleted 2 of them
(`missing-link src/dependent_version -> src/reading_what_a_commit_would_save/putting_corrected_files_into_the_private_index`
and the matching `uses` line)
because a lint run read the crate while the folder's index had dropped `dependent_version_lifecycle` by mistake,
and that run said the two lines tolerated nothing any more.
The finding never left:
`dependent_version_lifecycle.rs` line 55 imports `InstallChange` from
`reading_what_a_commit_would_save/putting_corrected_files_into_the_private_index/direct_fix_install_records.rs`,
which still defines it,
so both lines stand again and the list is what it was.

The ledger of test waits given no bound,
`src/source_guard/test_waits_not_yet_bounded/`,
named no line of this folder at the round's base,
so no line followed a moved file.

## One name that is public because the program names it

`dependent_version_test_support` was `#[cfg(test)] pub(crate) mod` in the program's folder,
and the library declares it `pub mod`.
The program's three fixture modules and its two sidecars read `MemoryWorkspace` from it while they build the
program's own test targets,
and a `#[cfg(test)]` module of a dependency is not compiled then:
a test-only module of the library could not be named from beside the program at all.
Its 22 items that nothing outside the library names stay `pub(crate)`.

## What a reader of the program's own prose should know

`SPEC.md` named `dependent_version_publishable.rs`,
`dependent_version_yaml` and `dependent_version_yaml_lines` without a path,
and both places now say that those files stand in the library's package.
`README.md` names the folder `dependent_version/`,
which still stands with the program's four modules.
`bin/native-wrapper-snapshot.ts` lists `dependent-version-bump-check/core-rust` among the path crates the subject links,
so the image carries the package's manifest,
lock and sources.
