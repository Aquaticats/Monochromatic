# Second pass of `monochromatic-mpm-shadow` 0.2.7-alpha.42, read on 2026-12-07T22:13:24-05:00

Status:
unapproved and non-final.
This is a second pass by a Claude model (Sonnet) on a release whose rounds were written by agents of the same vendor,
so it is not an independent review.
Only the owner declares completion.
Nothing was run:
no build,
no test,
no linter,
no `cargo`,
no release archive and no installed program.
Every sentence about what the program prints is read from source,
and every finding says whether a real run has met its state,
as far as the repository's records show.
The read changed no file of the repository and committed nothing.
Notes of the read are in `~/temp/agent/mpm-shadow-second-pass-read-of-0.2.7-alpha.42-2026-12-07/`,
which expires.

The severity scale is the brief's.
High means a person loses work or is misled into a wrong action.
Medium means a wrong or missing message,
or an unproven claim.
Low means wording,
or a gap no run has met.

## What was read

### The release

- The two release commits are `b8110af321` (0.2.7-alpha.41,
  2026-12-07T23:42:27Z) and `8f1d8dfd68` (0.2.7-alpha.42,
  2026-12-08T02:47:29Z),
  confirmed with `git log --format='%h %cI %s' --max-count=4 -- package/mpm-shadow/cli/Cargo.toml`.
- `git diff b8110af321 8f1d8dfd68 -- package/mpm-shadow` is 13 files,
  2471 lines added and 21 removed.
  Seven of them are source or test files:
  `src/shadow_identity/vetted_program.rs`,
  `src/toolchain/install_support/the_artifact_row_of_this_host.rs`,
  `src/toolchain/update_resolve_tests.rs`,
  `tests/printed_remedy.rs`,
  `tests/printed_remedy/a_refusal_for_a_platform_with_no_row_names_a_step_that_works.rs`,
  `tests/printed_remedy/every_sentence_names_the_scope_of_the_run_that_prints_it.rs`
  and `tests/the_package_carries_every_file_the_packaged_code_reads.rs`.
  The rest are `Cargo.toml`,
  `Cargo.lock`,
  the README,
  the earlier read page,
  the sections page and the record page.
- `git log 8f1d8dfd68..main -- package/mpm-shadow` at the end of the read shows one commit,
  `e9fa0810fb` (2026-12-07T22:03:35-05:00),
  which changes only the sections page (17 lines added and 4 removed,
  in the last paragraph of the alpha.42 section:
  see point 5);
  `git status --short package/mpm-shadow` prints nothing.
  So the source,
  tests,
  `Cargo.toml` and README read are the release's,
  and this page weighs the section as shipped at `8f1d8dfd68`.
- I checked the figures the section gives against `git diff --numstat` of each merge against its first parent:
  `2b0bded0a5` is 7 files,
  913 lines added and 18 removed;
  `9533394658` is 2 files and 724 lines added,
  6 of them outside the test;
  both times are the commits' own.
  `0a2e13b57d` is an ancestor of `89d994bc0f` (2026-12-07T19:48:01-05:00),
  which is in the release and not in alpha.41.
  The four copies of `vetted_program.rs` (`mpm-shadow`,
  `cargo-shadow`,
  `pnpm-shadow`,
  `search-shadow`) are byte for byte equal by `cmp`.

### Read whole, and read by range

- Read whole:
  `the_artifact_row_of_this_host.rs`,
  `update_github_assets.rs`,
  `vetted_program.rs`,
  `Cargo.toml`,
  both new test files,
  the record page `doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md`,
  the alpha.42 section (lines 5545 to 5634 of the sections page),
  and the earlier read page.
- Read by range:
  the README (the diff,
  and lines 436 to 500,
  1083 to 1092,
  1124 to 1132 and 3216 to 3234);
  `update_resolve_tests.rs` (the diff,
  lines 55 to 135,
  and the new control at line 1140);
  `tests/printed_remedy.rs` (lines 1 to 100 and the diff);
  `every_sentence_names_the_scope_of_the_run_that_prints_it.rs` (the diff and lines 520 to 586).
  A claim in a part not read is not weighed here.
- Read to weigh findings:
  `update_resolve.rs` (lines 160 to 330),
  `update_github.rs` (lines 120 to 200),
  `update_github/releases.rs` and `update_github/tag_names.rs` (the tag lookups),
  `update_registry.rs` (`resolve_crate`),
  `update_go_zig.rs`,
  `update_rust_node.rs`,
  `update_java_aws.rs` and `update_android_conda.rs` (their platform loops),
  `sync/the_sync_itself.rs` (lines 190 to 240 and 326 to 520),
  `observe.rs` and `observe/what_the_file_system_holds.rs` (the archive observation),
  `install.rs`,
  `install_archive.rs`,
  `install_cargo.rs`,
  `install_managers.rs`,
  `context.rs` (`find_bin_of`),
  `model_decode/a_declaration.rs` and `model_decode/the_artifacts_and_their_digests.rs`,
  `request.rs` (`is_exact`),
  `layout/platform_ids.rs`,
  `the_command_a_remedy_prints.rs`,
  `update_select/*`,
  `install_argument/the_routes_a_request_can_add.rs`,
  `install_argument/what_an_argument_names.rs` (lines 80 to 160),
  `install_argument/adding_them_to_the_plan.rs` (lines 1 to 40),
  `src/shadow_identity_tests.rs` (lines 2215 to 2330),
  `.github/workflows/cargo-publish.yml` (build jobs and release notes),
  `package/monorepo-task/core-exec/src/mpm-shadow.ts`,
  `mpm-shadow-lock-logic.ts` and `repo-tools-setup.ts` (lines 60 to 80),
  `.github/actions/repo-tools-setup/action.yml` (lines 1 to 41),
  `package/test-harness/core-matrix/src/runtime.ts` (lines 1 to 60),
  and `doc/handover/questions-for-the-owner.md` (lines 3930 to 3961).
- I fetched the `cargo package` page of the cargo book for point 4.

### My own counts and searches

- `toolchain.lock.json` was read with `python3 -I` (standard library,
  read only) from `git show main:toolchain.lock.json` at `main` = `c6f34e4d0d`.
- A scan of the 105 declarations of test modules in the non-test files under `src` found every one under `#[cfg(test)]` or `#[cfg(all(test, unix))]`.
- A scan of non-test files under `src` found one compile-time include in release code (`what_a_rustup_name_names.rs` line 55),
  no `include!`,
  no non-test `#[path]` that leaves `src`,
  and no `build.rs`.
- The container search is in point 5,
  with its positive controls.

### What the release mended of the earlier read

- M2 of the earlier read (`cargo package` red for one `.txt`) is mended in the `include` list:
  `Cargo.toml` line 14 names `src/toolchain/manager_installs/rustup_target_tuple_parts.txt`,
  and a control reads `cargo package --list`.
  What that control does not see is L-5.
- M1 of the earlier read (the refusal named two steps neither of which could work) is mended in words:
  the refusal states the state and names a version step and a no-row step,
  and the README says the same.
  The chooser's rule is unchanged,
  by the session's recorded choice (see M-5).
  What is still wrong in the new steps is M-1,
  M-2,
  M-3 and M-4.

## High

None.
No state read here loses a person's work:
the refusal is an error before anything is installed for that tool,
and the findings are about what it tells a person to do next.

## Medium

### M-1: for this repository's own four shadow tools, both steps the refusal names cannot settle the state

Where:
`src/toolchain/install_support/the_artifact_row_of_this_host.rs` lines 177 to 199;
`.github/workflows/cargo-publish.yml` lines 1037,
1328,
1615 and 3093 (the build jobs of `search-shadow`,
`mpm-shadow`,
`pnpm-shadow` and `cargo-shadow`);
`src/toolchain/install_cargo.rs` lines 130 to 133;
`src/toolchain/layout/platform_ids.rs` lines 62 to 68;
the last paragraph of the alpha.42 section.
Read,
not run.

What the code does:
for a platform the lock records,
the refusal prints "- Name a version whose release carries a build this platform can take:
..."
and "... or a plan request that installs it from a package registry (`cargo:`,
`npm:`,
`pipx:`,
`go:`)".
The build matrix of each of the four jobs lists `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu` and nothing else,
so the releases the workflow builds today carry no `musl` build
(the section read the alpha.41 assets of `mpm-shadow` the same way,
and I did not list the older releases of the four),
and no version settles it unless an older release did.
A `cargo:` request for a crate of this repository is run with `--disable-strategies compile,quick-install` (`is_repository_published`),
so it never compiles and has no `musl` archive to take.
The section says it for `mpm-shadow` ("The way to give those platforms a row is a `musl` target in the release workflow's build of this tool");
the printed sentence does not.
The lock on `main` holds `linux-arm64` and `linux-x64` only for `mpm-shadow` (since `5ac025d1a5`,
2026-12-07T21:51:15-05:00),
for `cargo:monochromatic-cargo-shadow` (since `d6839cc373`)
and for `cargo:monochromatic-search-shadow` (since `a2e09e1d9d`).
`cargo:monochromatic-pnpm-shadow` still holds its two `musl` keys,
at the gnu archive,
until its next lock step.

What a person meets:
a person whose copy of `mpm-shadow` reports a `-musl` platform and who runs `install` in a checkout of this repository
is refused for each of the tools it names,
and is told two steps that cannot work for those programs.
The copy has to be one built for a musl target:
`current_platform_id` reads `cfg!(target_env = "musl")`,
and no release archive is musl,
so only a copy built from source reaches the state
(`Cargo.toml` says "any other target compiles from source").
The one step that works,
a build from a checkout,
is not named.

Whether a run has met it:
no record of a run.
The section says "no recorded run meets the refusal".

Smallest repair:
one clause in the refusal for a tool this repository publishes,
saying its releases carry no `musl` build and naming the build from source,
or a `musl` target in the four build matrices,
which is the section's own remedy.

### M-2: the second step does not end the refusal when it is carried out as worded

Where:
`the_artifact_row_of_this_host.rs` lines 194 to 199;
`src/toolchain/sync/the_sync_itself.rs` lines 333,
441 and the `Err` arm at 481;
`src/toolchain/observe/what_the_file_system_holds.rs` lines 244 to 280;
`src/toolchain/model_decode/a_declaration.rs` lines 64 to 160;
`src/toolchain/update_resolve.rs` lines 253 to 285 and `src/toolchain/update_registry.rs` lines 124 to 140;
`src/toolchain/install_managers.rs` lines 121,
193 and 269 and `src/toolchain/context.rs` lines 241 to 270;
`src/toolchain/install_argument/the_routes_a_request_can_add.rs` line 66 and `what_an_argument_names.rs` lines 98 to 110;
`README.md` lines 478 to 488;
the record page lines 49 to 52.
Read,
not run.

What the code does,
in three parts.

First,
the program's own installer and the system package manager.
`sync_tools` skips a tool only by its `os` filter (line 333,
a family:
`linux`,
`macos` or `windows`),
then asks `observe_tool`,
which for an archive route reads the tool's own version directory under the toolchain root and nothing on `PATH`.
A program placed elsewhere is not seen,
so `install_tool` runs again,
`artifact_for_host` refuses again,
the tool goes into `report.failed`,
and `install` ends non-zero on every later run.
No plan field names a C library,
so a shared plan has no entry that spares one platform:
the sentence names no way to stop the refusal.

Second,
a plan request from a package registry.
A plan entry holds `request` and `route` as two required fields,
and I found no check that pairs them (`decode_declaration_fields`;
`agree.rs` line 206 only notes a changed route).
`resolve_origin` reads the request's origin alone,
and a `cargo:` request resolves through `by_name` with no artifact rows (`resolve_crate`).
An entry whose request was edited and whose route stayed `archive` is locked with no rows,
`install_archive` calls `artifact_for_host`,
and the same refusal returns,
printing the CPU line ("needs an asset whose name says this CPU") for a state that has no rows at all.
The record page says that shape "is reachable only through a route that reads no artifact row,
and those routes never call this function";
the edit the second step names reaches it.
The form that sets route and bins together,
`mpm-shadow install <request>`,
is not named,
and it would not end the refusal either:
it appends a new entry whose id is the request's source text (`what_an_argument_names.rs` lines 98 to 110,
for example `cargo:fd-find`) and leaves the refused entry where it is,
so the refused entry still refuses on every run.
`ADDABLE_ROUTES` holds `cargo:`,
`npm:` and `go:` only,
so a `pipx:` request has no such form.

Third,
the manager a request needs.
`npm:`,
`pipx:` and `go:` run through `prerequisite(ctx, "pnpm")`,
`"uv"` and `"go"`,
and `find_bin_of` answers none when the plan declares no such row.
In this repository's lock `pnpm`,
`node` and `uv` are row-reading routes (`bin-sourced`,
`archive`),
so on a platform the lock never records,
where this is the only step printed,
those rows are as row-less as the tool and the same refusal comes back for them.
`cargo:` starts `cargo binstall` by name,
so it needs `cargo` and `cargo-binstall` already on the machine.

What a person meets:
a sentence that says the steps settle the state,
and a second run of `install` that refuses again,
or a refusal that repeats with the wrong rule line.

Whether a run has met it:
no record of a run.
The round read the second step from source and ran none of it,
as the section says.

Smallest repair:
name the plan edits that end the refusal (the same entry's `route` and `request` together,
or removing the entry,
and both reach every platform that reads the plan),
and say a program placed by hand,
or a new entry beside the refused one,
does not stop the old entry's refusal.

### M-3: the refusal and the README say an `options.asset` glob cannot help, and the code and the README's own bullet say it can

Where:
`the_artifact_row_of_this_host.rs` lines 164 to 166 (`options.asset` only narrows the names the chooser may pick from);
`README.md` lines 455 to 460 and 486 to 488;
`src/toolchain/update_github_assets.rs` lines 194 and 255 to 259;
the record page lines 39 to 45.
Read,
not run.

What the code does:
`score` lets a GPU build through when a glob is given (`if !hinted && contains_any(&lower, &GPU_FRAGMENTS)`,
line 194,
with `hinted = hint.is_some()`).
A release whose Linux assets are all GPU builds therefore leaves a platform with no row without a glob and gives it one with a glob.
README lines 459 and 460 say the glob "is the only way to ask for" such a build;
lines 486 to 488 say "An `options.asset` glob cannot help here".
The other state is the person's own glob:
it is applied to every platform (`glob_matches`,
line 255),
so a glob written for one CPU's name leaves the other CPU and both `musl` keys with no row.
The record page lists "an `options.asset` glob that matches none of the names it does carry" among the states that reach the sentence,
and then writes "so it is not the way out";
for that state,
loosening or removing the glob is the way out.
No printed line tells that person to look at the glob.

What a person meets:
a refusal that rules out the one edit that would settle their state,
and a README that contradicts itself on the same glob.

Whether a run has met it:
no record of a run.
This repository's plan has two globs (`harper-cli-*`,
`tombi-cli-*` in `toolchain.plan.jsonc`),
both CPU-neutral.

Smallest repair:
say the glob can settle a state its own pattern or a GPU-only release made,
and keep the sentence "cannot add a name" for the rest.

### M-4: the README and the record page say the next `update` removes every pre-rule `musl` key, and an exact request keeps its rows for ever

Where:
`README.md` lines 612 to 617;
the record page lines 104 to 108 (the paragraph that closes with "the next lock step leaves each of them out the same way");
`src/toolchain/update_resolve.rs` lines 258 to 263 (`keep(locked)`) and `src/toolchain/request.rs` lines 258 to 270 (`is_exact`).
Read,
not run.

What the code does:
for a `github:` request every range other than `latest` is exact,
and an exact request that the lock already holds is kept with no lookup.
`llama.cpp` (`github:ggml-org/llama.cpp@b9829`) holds `linux-arm64-musl` and `linux-x64-musl` at `llama-b9829-bin-ubuntu-arm64.tar.gz` and `llama-b9829-bin-ubuntu-x64.tar.gz`,
and no `update` removes them.
My count on `main`:
37 keys of 19 tools hold a `musl` key whose asset name says no `musl`;
2 of those keys,
of one tool,
are the pin.
The state is the one the rule exists to prevent:
an install on a `musl` platform places an archive whose name says Ubuntu,
with no refusal.
The README sentence "each checked by a live `update` in a disposable home against the current lock" (line 612) still stands over the musl rule,
and no `update` of the whole plan has run since the rule shipped:
the lock steps since then (`a2e09e1d9d`,
`d6839cc373`,
`5ac025d1a5`) each named one tool,
which is why 18 floating tools still hold pre-rule keys.

What a person meets:
a README that promises the keys go,
and one pin that keeps a glibc archive under a `musl` key.

Whether a run has met it:
no record of a run on a `musl` platform.
The earlier read raised the pin in M1,
and this release did not reach it.

Smallest repair:
write the exception for pins in the README sentence and the record page,
and leave the live-`update` claim to the tools a run did check.

### M-5: two documents say the owner chose the `musl` rule, and the record says the session took it with a veto open

Where:
`src/toolchain/update_resolve_tests.rs` lines 742 to 749 ("The rule the owner chose on 2026-12-07");
the record page lines 116 to 119 ("which is the owner's answer of 2026-12-07");
`doc/handover/questions-for-the-owner.md` lines 3930 to 3933 and 3957 to 3961.
Read,
not run.

What the record says:
the heading is "Four choices from the read-only rounds of 2026-12-07 on open tasks (taken 2026-12-07T11:20:03-05:00,
veto open)",
and its first lines say "the session took each first-ranked one".
The choice is "`mpm-shadow`'s toolchain plan refuses a `musl` platform when no asset names `musl`,
and the four shadow tools' READMEs state the glibc floor".
The two documents call it the owner's choice and the owner's answer.
The second half of the choice,
the glibc floor in the four READMEs,
is in no README I read:
`rg -i glibc` on the `mpm-shadow` README finds only the two lines this release added at 463 and 464,
and the other three READMEs hold none.

What a person meets:
a reader takes a session's open pick for the owner's decision,
and the floor sentence the pick promised is not there.

Whether a run has met it:
not a state a run meets.

Smallest repair:
say "the session's choice of 2026-12-07T11:20:03-05:00,
veto open" in both places,
and record that the READMEs' floor sentence is not written.

## Low

### L-1: the printed rule lines are incomplete, and `update` alone is not named for a floating request

Where:
`the_artifact_row_of_this_host.rs` lines 149 to 161;
`update_github_assets.rs` lines 182 to 224;
`README.md` lines 440 to 460.
Read,
not run.

What the code does:
for a recorded platform that does not end in `-musl`,
the line says the row "needs an asset whose name says this CPU".
`score` also needs the name to say Linux or Ubuntu,
and drops a name with an excluded fragment (`source`,
`docs`,
`profile`,
`.full.`,
`debug`,
`baseline`),
a GPU fragment without a glob,
or a foreign one (`windows`,
`darwin`,
`mips`,
`android`,
and others).
The `-musl` line likewise omits the CPU.
The state "a release gained an asset after the lock was written",
and "a lock written by an older chooser",
are settled by `mpm-shadow update <id>` alone for a floating request,
which re-resolves;
the sentence says only that no other machine gives the row,
and the version step asks for an edit that is heavier than needed.
For an exact request `update` keeps the rows (`keep(locked)`),
so the version step is the right one there,
and the sentence does not say why.

What a person meets:
a rule line that names one of several causes,
and no mention of the one step that needs no edit.

Whether a run has met it:
no record of a run.
The README says all of this at lines 440 to 460;
the printed line does not.

Smallest repair:
add Linux to the CPU line,
and one clause that a floating request is re-read by `update <id>` alone.

### L-2: the version step prints one command and leaves three things unsaid

Where:
`the_artifact_row_of_this_host.rs` lines 177 to 191;
`update_github/tag_names.rs` lines 183 to 195;
`update_select/the_rows_a_named_update_left_out.rs` lines 83 to 92.
Read,
not run.

What the code does:
the step prints `mpm-shadow update [-g] <id>` and then says "and install again",
with no install command and so no scope word for it.
It names no plan file,
and it does not say which version to write:
a request other than `latest` is looked up as a tag,
as written or with a `v` (`release_of_range`),
not as a range,
and nothing says how to find a tag whose release names a `musl` asset.
The edit is to the plan every machine that reads it shares,
so a person on one `musl` machine pins every platform to an older version;
nothing in the sentence says so.
A named `update` also refuses when another plan entry is new or edited (`left_out_refusal`),
which the sentence does not mention.

What a person meets:
a step that works for a `github:` entry whose tag the person can find,
with the rest to be worked out.

Whether a run has met it:
no record of a run.

Smallest repair:
print the `install` command of the run's own scope,
and name the plan file.

### L-3: the `-musl` line is pinned by one clause, and only a self-built copy can print it

Where:
`tests/printed_remedy/a_refusal_for_a_platform_with_no_row_names_a_step_that_works.rs` lines 179 to 217 (the clause at line 188);
`the_artifact_row_of_this_host.rs` lines 153 to 157.
Read,
not run.

What the code does:
the control asserts the text "a `-musl` platform gets a row only when an asset's name says `musl`",
not the line:
the clause before it ("The lock records ... only (...),
and") and the clause after it ("so the lock holds no row for linux-x64-musl.")
are held by no assertion.
The other arm's control pins its whole line and says why ("a control that read a fragment would pass on a sentence that lost the clause around it").
The built-program control runs on whichever host runs the tests and picks the other platform for the row,
so it prints the CPU line on a glibc host and never the `-musl` line.
As M-1 says,
a release archive cannot print the `-musl` line at all.

What a person meets:
nothing today.
A reworded `-musl` line outside the one clause passes every control.

Whether a run has met it:
no record of a run.

Smallest repair:
assert the whole line,
as the sibling control does.

### L-4: the stand-in control proves the resolver half of the version step and none of the rest

Where:
`src/toolchain/update_resolve_tests.rs` line 1140 (`a_pinned_version_whose_release_names_a_musl_build_gives_a_musl_platform_its_row`).
Read,
not run.

What the code does:
the control calls `resolve_tool` twice against a fake network and checks four rows for the pinned release.
It would go red if the resolver kept the lock's rows for a request that differs from the lock's (`pinned.version` would be `1.0.0`),
if it stopped looking up the pinned tag (the fake answers an unserved URL with an error),
or if the chooser stopped giving `musl` names their keys.
It also goes red if the owner or session drops the `musl` rule,
because its first assertion expects the newest release to have no `musl` rows.
It never runs the plan edit,
the named `update` and its selection,
the lock write or the `install` that follows;
it does not use a `tagPrefix` (the request shape this repository's own tools have);
and it does not hold what its doc says about an exact request the lock already holds being kept.
The section says it has no red of its own.

What a person meets:
nothing today.

Whether a run has met it:
no record of a run.

Smallest repair:
one built-program control that edits a plan,
runs the printed `update`,
and then `install`,
as the sibling control does for the refusal.

### L-5: the package control sees two include macros written on one line, and the crate already holds a form it cannot see

Where:
`tests/the_package_carries_every_file_the_packaged_code_reads.rs` lines 107 to 108,
253 to 283,
299 to 389 and 413 to 444;
`src/toolchain/runner/the_bounds_on_a_wait_tests.rs` lines 245 to 248.
Read,
not run.

What the code does:
it matches `include_str!("` and `include_bytes!("` with the quote straight after the parenthesis,
on one line of a listed `.rs` file whose name does not end `_tests.rs`.
It does not see `include!`,
`#[path]`,
a path built by `concat!` or `env!`,
a path written on the line after the call,
or a raw string.
The crate already holds the wrapped form,
in a test file the suffix rule skips (`runner/the_bounds_on_a_wait_tests.rs` lines 246 to 248),
which is the form rustfmt writes when a path is long;
the control's doc admits it is "not read at all".
The doc gives the reason for leaving `include!` out as "pastes Rust source and not a data file",
and a missing `include!` file stops the verification the same way.
`with_its_dots_resolved` drops a `..` that has nothing to remove,
so `src/a.rs` including `../../README.md` (a file outside the crate) resolves to `README.md`,
which the package carries,
and passes.
Today none of this bites:
release code holds one include,
and I found no `include!`,
`#[path]` out of `src`,
or `build.rs`.
The 105 test-module declarations are all under a test `cfg`,
so the `_tests.rs` rule holds.

What a person meets:
nothing today.

Whether a run has met it:
no record of a run.

Smallest repair:
write the wrapped form and `include!` into the doc as limits it has,
or read the call across lines.

### L-6: documents the release left stating what the code or the crate does not

Where:
`src/toolchain/update_github_assets.rs` lines 7,
174 and 206;
`doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md` lines 112 to 115;
`src/toolchain/update_resolve_tests.rs` line 741;
`src/shadow_identity_tests.rs` lines 2236 to 2260 and `Cargo.toml` lines 8 to 13.
Read,
not run.

What they say:
the README now calls "a glibc build cannot start on a musl machine" an assumption no release was measured for.
The chooser's header and comments still state it as fact:
line 7 says the chooser "prefers the platform's C library",
line 174 says "because a glibc build cannot start on that machine",
line 206 says "A glibc archive installed on a musl machine cannot start".
The record page's "What is not measured" paragraph says `cmake` "is built against glibc and does not" start on `musl`,
and the control's doc repeats it,
with no measurement named.
The part about `cargo test` of the unpacked crate is the half of the earlier read's M2 that this release left open,
and is not new:
the doc of `every_include_in_this_file_names_a_file_inside_the_src_folder_the_crate_ships` lists the include list as five kinds of path,
ending at `LICENSES/*.txt`,
and promises "`cargo test` of a published crate" compiles;
the list now holds a sixth path,
and `src/**/*.rs` ships every `_tests.rs` file,
so `cargo test` from the unpacked crate meets `include_str!("manager_installs/dates_lean_retires.txt")` (`manager_installs_tests.rs` line 4108) and the doc page include of `runner/the_bounds_on_a_wait_tests.rs`,
neither of which the package holds.
`Cargo.toml` says a packaged test is not compiled,
which is true of `cargo package` and not of `cargo test`.
That file is one of the four byte-equal copies,
so an edit must reach all four.

What a person meets:
the README and the code comments disagree on a claim nobody measured.

Whether a run has met it:
no record of a run.

Smallest repair:
word the code comments and the `cmake` sentence as the README words it.

### L-7: the built-program control assumes the host is one of the four recorded platforms

Where:
`tests/printed_remedy/a_refusal_for_a_platform_with_no_row_names_a_step_that_works.rs` lines 277 to 349;
`tests/printed_remedy.rs` lines 1 to 100.
Read,
not run.

What the code does:
the control picks the first of `LINUX_PLATFORMS` that is not the host's id as the platform that has a row,
then asserts the printed `update -g` line and "today it reads".
On a host whose id is none of the four (a Linux CPU other than x86-64 and arm64,
or a macOS host if the crate builds there;
I did not establish that) the refusal is the never-recorded shape,
which prints no version step and no `update`,
so the control goes red for a reason other than the fault.
The module has no `cfg` gate.

What a person meets:
a red control on a host outside the four ids.

Whether a run has met it:
no record of a run.
No Windows host reaches it:
`shadow_identity` is declared in `lib.rs` line 73 with no `cfg`,
and `vetted_program.rs` line 36 imports `std::os::unix::fs::FileExt`.

Smallest repair:
skip the version-step assertions when the host id is not in `LINUX_PLATFORMS`.

### L-8: the section says a `musl` person meets the sentence this release mends, and a person on `musl` first meets another

Where:
the last paragraph of the alpha.42 section;
`package/monorepo-task/core-exec/src/mpm-shadow-lock-logic.ts` lines 351 to 408;
`package/monorepo-task/core-exec/src/mpm-shadow.ts` lines 138 to 145;
`mise.toml` lines 672 to 682;
`.github/workflows/cargo-publish.yml` lines 163 and 1508 (the release note of the `mpm-shadow` job).
Read,
not run.

What the code does:
the section says "A person on a `musl` machine is then refused with the sentence this release mends".
The entry `mise run toolchain:install` runs `mpm-shadow.ts`,
which names the platform by a `ld-musl` loader probe and reads the `mpm-shadow` row for it.
With no `musl` row (the lock since `5ac025d1a5`) and no `mpm-shadow` on `PATH` that runs and is not older than the lock,
it throws "toolchain.lock.json has no mpm-shadow archive for linux-x64-musl,
so none can be fetched,
and the mpm-shadow on PATH does not run (...);
install mpm-shadow 0.2.7-alpha.42 or newer".
An alpha version "goes to GitHub releases only" (workflow line 1508),
so no registry install gives that version,
and no release archive of this tool runs on `musl`.
The sentence this release mends is printed only by an `mpm-shadow` the person already built for `musl`.

What a person meets:
a different sentence,
from a different program,
naming a version that has no way to install on that platform.

Whether a run has met it:
no record of a run.

Smallest repair:
correct the section's sentence,
and name the build from a checkout in the bootstrap's.

### L-9: on a platform the lock never records, each refused tool repeats the whole state paragraph, and the README names a host the program is not built for

Where:
`the_artifact_row_of_this_host.rs` lines 146 to 199;
`toolchain.lock.json` on `main`.
Read,
not run.

What the code does:
each refused tool gets the state line,
the four ids,
the sentence about the host and the glob,
and the install step.
By my count of the lock on `main`,
33 tools on a row-reading route have no `os` filter,
so `install` on a host the lock never records (macOS,
or a Linux CPU outside the four) prints that block 33 times.
The old text was one line each.

The README lines this release added (537 to 549) also name Windows as a host where `install` prints the refusal,
and this crate has no Windows build:
`shadow_identity` is declared in `lib.rs` line 73 with no `cfg`,
and `vetted_program.rs` line 36 imports `std::os::unix::fs::FileExt` (read,
not compiled).

What a person meets:
a long repeated block with the one fact that differs,
the tool's name,
in its first line,
and a README sentence about a host the program is not built for.

Whether a run has met it:
no record of a run.
The repository's own macOS and Windows jobs use `task-cli-setup`,
not `install`.

Smallest repair:
none needed beyond a decision whether the state paragraph belongs once per run.

## What the six named points answer

### Point 1: every step the refusal names

The version step,
for a recorded platform.
- Followed through the code,
  it works for a `github:` entry whose tag the person can find:
  `resolve_origin` re-resolves when the request text differs from the lock's (`keep(locked)` holds only for the same exact text),
  `release_of_range` looks the written version up as a tag,
  as written and then with a `v`,
  a named `update` selects the entry by its id (`*` is the only pattern character),
  and `install` reads the new row.
- It cannot work for this repository's own tools (M-1),
  is heavier than needed for a floating request (L-1),
  and leaves the plan file,
  the version to write,
  the `install` command and the effect on other platforms unsaid (L-2).
- Every other resolver (`node`,
  `go`,
  `zig`,
  `rust`,
  `java`,
  `aws`,
  `android-sdk`,
  conda,
  npm,
  crates,
  PyPI) writes all four platforms or fails the update,
  so for those tools only a hand-edited lock leaves a recorded platform without a row,
  and then the printed rule lines are wrong for them.

The step that reads no artifact row.
- The program's own installer and the system package manager place a program that `install` never sees,
  so the refusal returns on every run (M-2,
  first part).
- A `cargo:`,
  `npm:`,
  `pipx:` or `go:` request needs its `route` set with it on the same entry,
  which the sentence does not say;
  `install <request>` sets the route but appends a new entry and leaves the refused one,
  and has no `pipx:` (M-2,
  second part).
- `npm:`,
  `pipx:` and `go:` need the plan's `pnpm`,
  `node`,
  `uv` and `go` rows,
  which are row-reading tools and are refused on a platform the lock never records (M-2,
  third part).
- `cargo:` needs `cargo` and `cargo-binstall` on the machine,
  and never compiles a crate of this repository (M-1).
- I ran none of it,
  as the round did not.

### Point 2: whether the `-musl` line is pinned by its words

- By one clause,
  not by the line (L-3).
  `a_musl_platform_with_no_row_is_told_the_state_and_a_step_that_works` asserts the text "a `-musl` platform gets a row only when an asset's name says `musl`",
  and the sibling `a_recorded_platform_that_does_not_end_in_musl_is_told_its_row_needs_a_build_for_this_cpu` asserts that clause absent from the CPU arm.
- The shared assertions hold the four ids,
  the host sentence,
  the glob clause and the install step on every arm.
- The built-program control does not reach the `-musl` line on a glibc host,
  and no release archive can print it (M-1).

### Point 3: whether the stand-in control could fail

- It can.
  It goes red if a request that differs from the lock's is kept (`pinned.version`),
  if the pinned tag is not looked up (the fake answers an unserved URL with an error),
  and if the `musl` keys stop being filled from `musl` names.
- It goes red for a second reason too:
  its first assertion needs the newest release to have no `musl` rows,
  so dropping the rule reddens it.
- It does not run the plan edit,
  the named `update`,
  the lock write or the `install`,
  it does not use `tagPrefix`,
  and it does not assert that an exact request the lock holds is kept (L-4).

### Point 4: the package control

- It sees `include_str!("` and `include_bytes!("` with the quote straight after the parenthesis,
  on one line,
  in each `.rs` file `cargo package --list` holds whose name does not end `_tests.rs`,
  resolves the path against the file's folder,
  and compares it with cargo's own listing;
  it fails when the listing is empty,
  names no `src/lib.rs`,
  or the walk read no source.
- It misses `include!`,
  `#[path]`,
  a path built by a macro,
  a path on the next line,
  and a `..` that leaves the crate (L-5).
- It runs `cargo package --list --offline --locked --allow-dirty --manifest-path` with `Command::new("cargo")`,
  the first `cargo` on `PATH` and not `$CARGO`.
  By its flags it uses no network:
  the cargo book says `--offline` "Prevents Cargo from accessing the network for any reason" and restricts cargo "to crates that are downloaded locally".
  Whether `--list` reads the local registry index or the downloaded crates for a locked tree is not said on that page,
  and I did not read cargo's source or run it,
  so the most I can say is that it needs no network and may need a populated local registry cache,
  which any earlier build of the crate leaves.
  `--locked` needs the committed `Cargo.lock` to match the manifest.
- The one registry fact in the manifest is `monochromatic-jsonc-edit = { version = "=0.1.3", path = "../../jsonc-edit/core-rust" }` (`Cargo.toml` line 70,
  read in full).
  The cargo book says "Cargo will ignore the path key for dependencies in published packages",
  so the verify build of a real `cargo package` (not `--list`) resolves that dependency from the registry at that exact version.
  I did not check that the version is published,
  and the control runs `--list` only,
  so it does not meet it.

### Point 5: the section's last part

The lock row of `mpm-shadow` on `main`.
- At `8f1d8dfd68` the row held four keys (`linux-arm64`,
  `linux-arm64-musl`,
  `linux-x64`,
  `linux-x64-musl`).
- At `5ac025d1a5` (2026-12-07T21:51:15-05:00) and at `main` = `c6f34e4d0d` it holds `linux-arm64` and `linux-x64` only,
  at 0.2.7-alpha.42.
  The section's statement holds.

The search for a place that installs the toolchain on a `musl` platform.
- Container files:
  16 files use `CACHYOS_IMAGE`,
  the argument whose resolver picks Alpine on a host that is not x86-64
  (`doc/decision/container-base-distro.md`).
  `git grep` for `mpm-shadow`,
  `toolchain:install`,
  `mpm install`,
  `run_mpm_shadow` and `task-run` finds none in any of the 16.
  The same patterns find `package/vm-builder/cli/Containerfile` (a comment,
  on a Fedora base),
  so the patterns reach.
  The one Alpine Containerfile,
  `package/music-player/desktop-app/Containerfile.alpine`,
  builds with Alpine's own Rust and names no `mpm`.
- Workflows:
  no `container:` or `image:` key in `.github`;
  `runs-on` is `ubuntu-latest`,
  `ubuntu-24.04`,
  `macos-15`,
  `macos-latest`,
  `windows-latest` or a matrix runner.
  The `musl` job of `music-player-release.yml` (`build-desktop-musl`,
  line 843) has no toolchain call in lines 843 to 1043.
  The lines of that file that do call `toolchain:install` and `mpm-shadow` (1125 to 1192) belong to `build-android` (line 1044),
  a runner job
  (10 matches in lines 1044 to 1200,
  so the grep reaches).
  `.github/actions/repo-tools-setup` runs `package/monorepo-task/core-exec/src/repo-tools-setup.ts`,
  which maps the runner to `linux-x64` or `linux-arm64` with a `gnu` target and to no other platform (lines 65 to 75).
- Test harness:
  `package/test-harness/core-matrix/src/runtime.ts` reads the `node` row by `linux-<arch>`,
  never a `musl` id,
  and its README rejects Alpine for the node runtime.
- Task files:
  `mise run toolchain:install` (`mise.toml` line 672) installs on whatever machine runs it,
  through `mpm-shadow.ts`,
  which does name a `musl` platform (L-8).
  So the section's claim holds for what the repository runs,
  and a person on an Alpine shell can still reach the state through that task.
- The section as shipped at `8f1d8dfd68` cites a search "for `toolchain:install` and an `mpm` install in every container file and workflow".
  `e9fa0810fb` (2026-12-07T22:03:35-05:00,
  after the release) says that search skipped the hidden folder `.github`
  and re-did it,
  with the same result for the workflows.
  My search used `git grep`,
  which reads tracked files in hidden folders,
  and its control found `toolchain:install` in `.github/workflows/music-player-release.yml`,
  `.github/actions/repo-tools-setup/action.yml` and the other workflows that name it.

### Point 6: the eight Low findings of the earlier read

The sources of all eight are unchanged in this release (the diff touches none of them),
and the README hunks do not reach their passages.
- L1,
  the retirement proven against stand-ins and a comment on the link's spelling:
  stands.
  `what_an_earlier_release_wrote_at_a_name.rs` line 500 still says "`enable` writes the relative form".
- L2,
  "the three names go together" against a link that stays alone:
  stands.
  `README.md` lines 1085 to 1087 are unchanged.
- L3,
  the failed-removal message that does not say the unit is not enabled:
  stands in the message (`the_retirement_of_an_earlier_pair.rs` lines 348 to 356);
  the README says it at lines 1090 to 1092.
- L4,
  the loop refusal that ends 126 with no status sentence:
  stands.
  `starting_it.rs` lines 342,
  387 and 412 are three arms that return 126,
  and only two print the sentence.
- L5,
  four launcher controls that compare a line with its own builder,
  and two arms with no control:
  stands.
  `tests/launcher.rs` lines 332,
  428,
  617 and 776 still call `the_status_part`.
- L6,
  the bounds control that compares a constant with literals of its own file:
  stands.
  `THE_RECORDED_RUN_SAID` is at `shadow_identity_tests.rs` line 1979.
- L7,
  the circular README clause on names the order cannot place:
  stands.
  `README.md` lines 3220 and 3230 are unchanged.
- L8,
  `--no-enable` "asks no manager" while the retirement still removes the earlier pair:
  stands.
  `README.md` line 1128 is unchanged.

## What was not verified

- Nothing was built or run.
  No claim here is about the shipped bytes,
  the archive of either release,
  or a program's output.
- No `musl` machine,
  no manager,
  no `cargo package` and no `update` was run,
  so every state in M-1 to M-4 and L-1 to L-9 is read from source.
- The section's statement that the CPU-line control "was red by name from a planted word" rests on the log names in the message of `fc8b829cc7`;
  I did not open the logs.
- The red of the package control before the `include` line rests on the section.
- Whether `cargo package --list --offline --locked` touches the local registry for this crate is not settled by the cargo book page I fetched (point 4).
- Whether `monochromatic-jsonc-edit` 0.1.3 is on crates.io was not checked (point 4).
- Whether `cmake` and `caddy` start on `musl` was not measured by anyone,
  as the record says,
  and I measured nothing.
- `update_resolve_tests.rs` and the README were read by range (see What was read);
  a claim in a part not read is not weighed.
- The `go` row of the plan was not read,
  so M-2's third part names a plan row called `go` by the code's own lookup and not by the lock.
- `package/pnpm-shadow`,
  `package/cargo-shadow` and `package/search-shadow` were read only for the byte equality of `vetted_program.rs`,
  their `include` lists,
  and their build targets.
