# Second pass of `monochromatic-mpm-shadow` 0.2.7-alpha.43, read on 2026-12-08T03:37:49-05:00

Status:
unapproved and non-final.
This is a second pass by a Claude model (Sonnet) on a release whose rounds were written and merged by agents of the same vendor,
so it is not an independent review.
Only the owner declares completion.
Nothing was run:
no build,
no test,
no linter,
no `cargo`,
no release archive and no installed program.
Every sentence about what the program prints is read from source,
with file and line,
and says so.
The read changed no file of the repository and committed nothing.
Notes of the read are in `~/temp/agent/mpm-shadow-second-pass-read-of-0.2.7-alpha.43-2026-12-08/`,
which expires a day after its last change.

The severity scale is the brief's.
High means a person loses work or is misled into a wrong action.
Medium means a wrong or missing message,
or a claim nothing proves.
Low means wording,
or a gap no run has met.

## What was read

### The release

- The two release commits are `8f1d8dfd68` (0.2.7-alpha.42,
  2026-12-08T02:47:29Z) and `a8fada9fff` (0.2.7-alpha.43,
  2026-12-08T07:57:28Z),
  from `git log --format='%H %cI %s' --max-count=1 <tag>` on both tags.
- `git diff --numstat` of the two tags over `package/mpm-shadow/cli` is 24 files,
  5443 lines added and 159 removed.
  Seventeen are source or test files:
  `install_archive.rs`,
  `install_bin.rs`,
  `install_managers.rs` and `install_rust_android.rs` (one line each,
  the new call of `artifact_for_host`),
  `install_support.rs`,
  `install_support/the_artifact_row_of_this_host.rs`,
  `install_support/the_steps_the_refusal_prints_tests.rs` (new,
  2053 lines),
  `layout.rs`,
  `layout/platform_ids.rs`,
  `sync/the_sync_itself.rs`,
  `update_github_assets.rs`,
  `update_github_assets/the_kinds_of_names_the_chooser_drops_tests.rs` (new),
  `update_resolve_tests.rs`,
  `tests/printed_remedy/a_refusal_for_a_platform_with_no_row_names_a_step_that_works.rs`,
  `tests/printed_remedy/every_sentence_names_the_scope_of_the_run_that_prints_it.rs`,
  and the two new files under `tests/`.
  The other seven are `Cargo.toml`,
  `Cargo.lock`,
  the README,
  the page of the read before this one,
  the sections page,
  the record page `doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md`
  and a 491-line routed-findings page that I did not open.
- Commits in the range that carry the two rounds,
  from `git log <tag42>..<tag43> -- package/mpm-shadow/cli`:
  the merge `9fcaf690cb` (2026-12-08T01:27:23-05:00),
  the merge `9d9c8710a6` (2026-12-08T02:47:26-05:00),
  `08ee6dfd7d`,
  `88ae7c73fe`,
  `9f272fd9b3` (the record section),
  and the daily update `635bdf0b00`.
- The figures the record section gives for the two merges reproduce:
  `git diff --numstat 9fcaf690cb^1 9fcaf690cb` is 15 files,
  3081 added,
  99 removed;
  the same for `9d9c8710a6` over `package/mpm-shadow` is 7 files,
  698 added,
  41 removed,
  and the three sibling READMEs carry ten added lines each.
- `Cargo.lock` moved `getrandom`,
  `memchr`,
  `r-efi`,
  `serde_json` and the crate's own version;
  `Cargo.toml` moved the `serde_json` floor and the version.
  Both dependency moves are in `635bdf0b00`,
  which touches only those two files of this package.

### Read whole, and read by range

- Read whole:
  `the_artifact_row_of_this_host.rs`,
  both new files under `tests/`,
  `update_github_assets.rs` (lines 1 to 125 and 205 to 361,
  and its diff for the rest),
  `layout/platform_ids.rs`,
  `the_kinds_of_names_the_chooser_drops_tests.rs`,
  the record page,
  the record section (lines 5600 to 5777 of the sections page),
  and `Cargo.toml` lines 1 to 38.
- `the_steps_the_refusal_prints_tests.rs`:
  lines 1 to 350 whole;
  lines 493 to 1090,
  1136 to 1206,
  1208 to 1442,
  1549 to 1977 with the `//` comment lines filtered out by `rg --invert-match`,
  so the doc comments there are not weighed;
  lines 1975 to 2053 whole.
  Lines 350 to 492,
  1091 to 1135 and 1443 to 1548 (asset helpers and plan builders) were read only as far as the
  functions they hold were named by the controls that call them.
- The refusal control `a_refusal_for_a_platform_with_no_row_names_a_step_that_works.rs`:
  the diff against alpha.42,
  and lines 142 to 300 and 380 to 631.
  The control `every_sentence_names_the_scope_of_the_run_that_prints_it.rs`:
  the diff only.
- The README:
  lines 36 to 70,
  436 to 640 and 685 to 722.
  `git diff --unified=0` lists nine hunks,
  and all nine fall inside those ranges.
- The page of the read before this one:
  lines 1 to 785 and 958 to 1025.
  Its point answers 1 to 5 (lines 784 to 957) were not read.
- Read to weigh findings:
  `update_resolve.rs` 150 to 298,
  `request.rs` 225 to 271,
  `update_github/tag_names.rs` 160 to 200,
  `update_github.rs` 134 to 138,
  `install_cargo.rs` 95 to 175,
  `install_managers.rs` 170 to 215,
  `update_java_aws.rs` 165 to 215,
  `update_registry.rs` 215 to 245,
  `update_android_conda.rs` 150 to 175 and 255 to 280,
  `update_go_zig.rs` by `rg` (lines 62 to 70 and 222 to 245),
  `update/resolving_one_tool.rs` 60 to 125,
  `agree.rs` 178 to 240,
  `observe.rs` 92 to 135 and 296 to 316,
  `tool_env.rs` 355 to 385,
  `managed_losers.rs` 85 to 125,
  `old_copies.rs` 285 to 305,
  `sync/the_sync_itself.rs` 320 to 350,
  `sync/the_install_order.rs` 22 to 75,
  `manager_installs/what_the_known_locks_name.rs` 560 to 606,
  `doc/decision/container-base-distro.md` 90 to 150,
  and `.github/workflows/cargo-publish.yml` by `rg` for build jobs and runners,
  then by range for `ms-build-binary` (1328 to 1346) and `cgs-build-binary` (3093 to 3112);
  `ss-build-binary` and `ps-build-binary` only by the `rg` lines that give their targets and runners.
  The first runner listing was cut at eighty lines of output by `head`,
  so the workflow was not searched whole for runners.
- `toolchain.plan.jsonc` and `toolchain.lock.json` were read at the tag with `git show <tag>:<file>`
  piped into `python3 -I` (standard library,
  read only).

### My own counts and searches

- The record page's measuring command,
  run on the lock at `8587b3ab04`,
  `a2e09e1d9d`,
  `9fcaf690cb`,
  `e9bd07060b`
  and at the tag,
  answers `43 keys of 22 tools`,
  `41 keys of 21 tools`,
  `37 keys of 19 tools`,
  `2 keys of 1 tools`
  and `2 keys of 1 tools`,
  as the page says.
  The command filters requests that start with `github:`.
- The same test over every origin at the tag:
  69 tools,
  21 of them hold a `musl` key,
  and 12 keys of 6 tools name no `musl` in the file name:
  `mpm` (a `py3-none-any` wheel),
  `zig`,
  `conda:bubblewrap`,
  `llama.cpp` (the pin),
  `java` (the `alpine-linux` builds) and `android-sdk`,
  two keys each.
- The page's repeated-block count reproduces by route and `os` field:
  33 tools on `archive`,
  `bin-sourced` or `android-sdk` with no `os`,
  and 7 with `"os": ["linux"]`.
  This count uses the same three routes as `reads_an_artifact_row`,
  so it does not check that function.
  The other callers of `artifact_for_host` are `install_managers.rs` 196,
  reached only after `prerequisite(ctx, "uv")`,
  and `sync/the_sync_itself.rs` 204,
  which discards the error.
- `rg 'dropped from the candidates'` over `src`,
  `tests`,
  `README.md` and `doc` finds the phrase twice:
  one assertion and one pseudocode comment (see L-7).
  `rg 'family list|Leave this platform out|left out by'` over `src` and `tests` finds one control of the `os` step.
  `rg 'riscv|linux-riscv64'` over `src` and `tests` finds no fixture with a Linux platform id outside the four.
- `git log -S` searches,
  one per mended clause,
  are cited by commit in the sections that use them.

## High

None.
No state read here loses a person's work.
The refusal is an error before anything is installed for that tool,
and the findings are about what it tells a person to do next.
M-1 is the nearest to this scale's High clause,
and its section says why I did not place it there.

## Medium

### M-1: on a Linux host whose CPU the lock never records, the `os` step names `macos` and promises to keep the entry for the machines it is for

Where:
`src/toolchain/install_support/the_artifact_row_of_this_host.rs` lines 239 to 246 (`the_families_of`) and 566 to 582;
`src/toolchain/layout/platform_ids.rs` lines 38 to 68;
`doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md` lines 108 to 112;
`the_steps_the_refusal_prints_tests.rs` lines 1979 to 2051.
Read,
not run.

What the program prints,
from source.
For a platform id outside the four (`linux-riscv64` is what `platform_id("linux", "riscv64", false)` builds),
`the_families_of` falls to its last arm and answers `("linux", "macos")`.
The line printed is:

```text
- Leave this platform out of the entry, which keeps it for the machines it is for: set its `os` to a family list this
platform is not in (a linux host is left out by `"os": ["macos"]`), or delete the entry from <plan file>; the next
install writes the lock without it.
```

What the sentence tells that person that is false.
The `os` field is a list of families (`linux`,
`macos`,
`windows`),
so no list leaves out one Linux CPU:
a list without `linux` leaves out every Linux machine that reads the plan.
The lock records downloaded tools for the four Linux platforms only (lines 335 to 338 of the same file),
so a macOS host is refused for the same state.
After `"os": ["macos"]` the entry stays for hosts that can install it nowhere,
and "which keeps it for the machines it is for" is true of no host.
The record page says the first half of this since `88ae7c73fe`:
"the entry leaves every Linux machine that reads that plan and stays only for the hosts whose family that list names"
(lines 108 to 112).
The program's own line was not changed with it,
and no control reads it on a Linux host.

What a person loses.
Every machine that reads that plan and is x64 or arm64 Linux stops installing the entry:
`sync_tools` skips it (`sync/the_sync_itself.rs` lines 333 to 336),
`observe_all` skips it (`observe.rs` lines 307 to 310),
and `write_tool_env` drops its variables (`tool_env.rs` lines 371 to 374).
On this repository's lock at the tag a host of this kind is refused for 33 tools with no `os` field and 7 with `["linux"]`,
so a person who follows the line for each of them empties the repository's toolchain for every Linux machine that
reads `toolchain.plan.jsonc`.
Nothing already installed is removed by those three paths.
Whether a later `prune` removes an installed copy of an entry that no longer applies to the host was not traced
(`manager_installs/what_the_known_locks_name.rs` lines 588 to 598 skips such a row only for manager routes).

Whether a run has met it.
No record of one.
Who can reach it:
a copy of the program built from source on a Linux CPU other than x86-64 and arm64,
since releases carry the two Linux archives only (`Cargo.toml` lines 33 to 34),
and that copy then edits a tracked plan.
The control `the_arm_no_lock_records_says_a_glob_cannot_give_the_platform_a_row_and_names_the_two_edits_that_end_it`
runs on `macos-arm64` alone (line 1995),
where `"os": ["linux"]` is right.

Severity I give it,
and why.
Medium,
with the High clause weighed:
the sentence misleads into an edit whose stated effect is false for every host.
I did not place it in High because no run has met the state,
the edit is made by hand to a file that `git diff` shows before anything is lost,
a revert is one line,
nothing installed is deleted on the paths I traced,
and the page that records the program now says what the edit does.
A run in which such a person pushes the edit,
or a `prune` that removes the installed copies,
moves it to High.

Smallest repair:
for a Linux host,
print that the plan has no field that leaves out one CPU,
and that the two ends of the state are deleting the entry or a build of the program for that CPU,
and assert it with a fixture whose platform id is `linux-riscv64`.

### M-2: the README says the `musl` rule leaves a release's `musl` keys out for today's downloaded tools, and that holds for `github:` requests only

Where:
`README.md` lines 694 to 703;
`doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md` lines 136 to 168;
`src/toolchain/update_go_zig.rs` lines 62 to 70 and 222 to 245;
`update_android_conda.rs` lines 150 to 175 and 255 to 280;
`update_java_aws.rs` lines 165 to 215;
`update_registry.rs` lines 215 to 245;
`update_github_assets.rs` lines 294 to 298.
Read,
not run.

The README sentences,
quoted:

```text
Requests for today's downloaded tools.
A run has checked some of them by a live `update` in a disposable home against the current lock;
the four Linux platforms resolve to the same files
except that a `musl` platform gets a row only where the release names a `musl` build,
so a release naming none leaves both `musl` keys out.
The `musl` rows today's lock still holds for an asset whose name says no `musl` were resolved before that rule,
and they go in one of two ways:
```

What the code does.
The rule is the chooser's guard in `score` (lines 294 to 298),
which only the `github:` resolver reaches.
The resolvers for Zig,
the Android SDK and conda write a row for each of the four platforms from a table or index keyed by CPU alone,
so a `musl` platform gets the file the glibc platform gets.
`update_go_zig.rs` line 66 says so for Go ("The musl platforms reuse the glibc archive"),
and `update_java_aws.rs` line 171 says it for the AWS CLI;
the plan at the tag declares neither `go` nor `aws`.
The lock at the tag holds `zig` at `zig-x86_64-linux-0.17.1.tar.xz` for both `linux-x64` and `linux-x64-musl`,
`android-sdk` at one zip for all four keys,
and `conda:bubblewrap` at `bubblewrap-0.13.1-haf0a511_0.conda` for both CPUs' two keys.
These rows are written by the resolvers as they are today:
"resolved before that rule" is false of them,
and no `update` takes them out.
Of the 12 keys that name no `musl` in the file name,
the two documents' account (a pin keeps its rows,
a floating request's rows go) covers the two keys of the pin.
The `java` rows are `alpine-linux` builds (`update_java_aws.rs` lines 62 to 80),
and the `mpm` rows are a `py3-none-any` wheel,
so neither is a glibc archive under a `musl` key.

The page's own command is scoped by `startswith("github:")` (page line 141),
so its counts are true as scoped:
I reproduced all four.
The page's closing paragraph (lines 164 to 168) is the unscoped sentence again.

What a person meets.
A person on a `musl` machine who reads the README expects a refusal for a tool whose release names no `musl` build,
and gets a placed archive for `zig`,
`android-sdk` and `conda:bubblewrap`.
Whether those archives start was not measured by anyone,
and I did not establish what the conda package links against;
the README's own stated reason (the loader a glibc build asks for) is the reason the rule exists.

Whether a run has met it.
No record of a run on a `musl` machine.
The state is in the lock the daily update wrote,
which is a real run of the lock step.

Smallest repair:
scope both sentences to `github:` requests,
and say that the other resolvers key a `musl` platform to the glibc platform's file.

### M-3: the refusal for a recorded `musl` platform of a repository tool prints a `cargo:` step that cannot work, and the build step it prints has no control that runs it

Where:
`the_artifact_row_of_this_host.rs` lines 439 to 473 (the checkout line),
501 to 502 and 544 to 548 (the registry line);
`src/toolchain/install_cargo.rs` lines 130 to 135;
`Cargo.toml` lines 34 to 37;
`the_steps_the_refusal_prints_tests.rs` lines 851 to 939,
1315 to 1381 and 1889 to 1928.
Read,
not run.

What the code does.
For a recorded `-musl` platform of a tool this repository publishes,
the checkout line says "a `cargo:` request for one of this repository's crates never compiles,
so the program comes from a build".
The registry line printed on the same arm still names `cargo:<crate>@<version>` with `cargo-binstall` as the first form,
because `forms` starts with it unconditionally (line 502).
A `cargo:` request for a crate of this repository is run with `--disable-strategies compile,quick-install`
(`install_cargo.rs` lines 130 to 135),
so it can only take the archive the crate's own `binstall` metadata names for the host target,
and the four shadow tools' build jobs list no `musl` target (`ms-build-binary` lines 1341 to 1344 and the three others).
For the other repository tools whose jobs do list `musl` targets (`monochromatic-lint`,
`ml-build-binary` lines 1926 and 1931) the form is a step only where a release carries that archive,
which the line does not say.

The controls.
The `cargo:` form is carried out on a fixture tool `github:example/tool` with `fd-find` and a fake `cargo binstall`
(lines 851 to 939 on `linux-x64-musl`,
lines 1889 to 1928 on `macos-arm64`).
The repository-tool control (lines 1315 to 1381) asserts only the words of the checkout line,
and the workflow control (lines 1275 to 1306) reads the four matrices.
No control runs `cargo build --release --target <target>` (it would compile the crate),
or a `cargo:` form for a crate of this repository.
The record's sentence "A step is printed only where a control carries it out" is therefore not true of these two steps.
The refusal also says "the crate's own folder of a checkout" without naming it
(`package/<tool>/cli` for the seven of eight crates whose `Cargo.toml` I read to hold their own `[workspace]`,
which is why `target/<target>/release/<bin>` is written in that folder;
I did not find `monochromatic-lint`'s manifest at a path I tried).

What a person meets.
On the arm the checkout line exists for,
a printed form that ends in the `no_archive_failure` message of `install_cargo.rs`
after an edit of the shared plan,
and a build step the sentence cannot show to work.

Whether a run has met it.
No record of one.
It is the state the read before this one raised as its M-1.

What is lost.
One failed install and a second refusal.
Nothing is deleted.

Smallest repair:
do not print the `cargo:` form for a tool of this repository on a `-musl` platform,
or print it with the clause "only if a crates.io release carries a build for this target".

## Low

### L-1: the version step says a version may be written "with a leading `v`", which is wrong for the eight repository entries

Where:
`the_artifact_row_of_this_host.rs` lines 431 to 437;
`update_github/tag_names.rs` lines 160 to 176;
`update_github.rs` lines 134 to 138;
`toolchain.plan.jsonc` (every `tagPrefix` of an entry of this repository ends in `v`).
Read,
not run.

The step says to write the version "as its tag is written or with a leading `v`".
For an entry with a `tagPrefix`,
`release_of_prefixed_range` asks for the prefix and the range as written,
and only when the prefix does not end in `v` for the prefix,
`v` and the range (lines 169 to 176).
For `monochromatic-lint-v`,
`monochromatic-pnpm-shadow-v` and their six siblings,
a range `v0.1.6` asks for `...-vv0.1.6`,
and the whole tag written as the range asks for the prefix twice.
The controls for the step use `github:example/tool`,
which has no prefix (lines 566 to 728).
No run has met it;
a person loses one failed `update` that names the tag it asked for.

### L-2: "a request that names a range is read again by that command" does not say that every exact `github:` range is kept

Where:
`the_artifact_row_of_this_host.rs` lines 431 to 437;
`update_resolve.rs` lines 258 to 263;
`request.rs` lines 258 to 270.
Read,
not run.

The code's own field is `request.range`,
and `is_exact` is true for every `github:` range except `latest`,
so a request `github:owner/repo@1.2.3` that the lock already holds is kept by `update` with no lookup.
The printed word "range" fits a person's pin as well as a floating request.
The control `the_named_update_it_prints_with_no_plan_edit_gives_the_platform_its_row` uses `@latest` (line 753).
A person with a pin runs a no-op `update` and then reads "Otherwise name a version".
No run has met it;
one no-op command is lost.

### L-3: the `go:` step on a `musl` platform has no control, and the control it has sets a field the sentence does not name

Where:
`the_artifact_row_of_this_host.rs` lines 505 to 519 and 209 to 224;
`the_steps_the_refusal_prints_tests.rs` lines 110 to 116 and 1850 to 1887.
Read,
not run.

The `go:` form is printed where the plan's `go` row holds an artifact for the platform's id (line 220).
Its control runs on `linux-arm64` (the constant `GLOB_PLATFORM`,
line 116);
`npm:` and `pipx:` have a control on a `musl` id (lines 1739 and 1816),
`go:` has none.
The record states this itself.
The plan of this repository declares no `go` row at the tag (its keys `pnpm`,
`node`,
`uv` and `zig` appear at plan lines 45,
93,
119 and 487),
so no run of this repository's own plan prints the form.
The control edits the entry with `"packageId": "example.com/fd"` (line 1877) that the sentence never names;
`declared_package_name` falls back to the request's origin (`observe.rs` lines 108 to 116),
so the field is optional by code,
not by a run.

### L-4: the manager-form controls never install the manager through its row, and the documents word the condition narrower than the code

Where:
`the_steps_the_refusal_prints_tests.rs` lines 1549 to 1602 and 1627 to 1640;
`the_artifact_row_of_this_host.rs` lines 163 to 168 and 209 to 224;
`README.md` lines 531 to 537;
`doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md` lines 96 to 106.
Read,
not run.

Each manager control writes the manager's executable by hand (`the_manager_is_installed`),
and its lock row points at `https://example.invalid/...`,
so "the plan's manager row can install on this platform" is judged by the presence of a lock key (line 220) and never carried out.
`sync_order` does install `uv`,
`go`,
`node` and `pnpm` before other entries (`the_install_order.rs` lines 22 to 40),
so the printed "then run install" does not fail on order.
The code prints a registry form when the manager row's route reads no artifact row at all (line 217),
so "only the `cargo:` form is printed on a platform no lock records" (record section) and the README's three conjuncts
("the plan declares that row,
the lock holds a row of it for the platform,
and its route reads that row") are true for plans whose manager rows read artifact rows,
which this repository's `pnpm` and `uv` rows do.
No control has a manager row of another route.
The line "needs `cargo` and `cargo-binstall` on `PATH`" (line 559) is held by words only:
the fake runner answers `cargo binstall` whatever the `PATH` (line 868).

### L-5: "the next install writes the lock without it" is true of deleting the entry, not of the `os` edit, and the host label falls back to `linux`

Where:
`the_artifact_row_of_this_host.rs` lines 239 to 246 and 578 to 582;
`agree.rs` lines 184 to 205;
`the_steps_the_refusal_prints_tests.rs` lines 2042 to 2050.
Read,
not run.

`os` is a resolution-affecting field,
so the install after the edit re-resolves the entry and writes the lock with it and its new `os`.
The control after the edit asserts only that the install does not refuse.
`the_families_of` answers `("linux", "macos")` for every id that is not `macos-*` or `windows-*`,
so a `freebsd-x64` host (which this crate can build on,
it is Unix) is told "a linux host is left out by ...".
No run has met either;
the first is wording and the second is the same line as M-1.

### L-6: the glibc control cannot see one runner move, skips what is absent, and its docs justify the skips by a packaged-crate run that cannot exist

Where:
`tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs` lines 19 to 24,
214 to 217,
235,
246 to 250 and 267;
`tests/the_readme_and_the_record_page_state_which_musl_keys_stay.rs` lines 15 to 18;
`Cargo.toml` lines 7 to 20.
Read,
not run.

- `block.contains("ubuntu-24.04")` is met by `ubuntu-24.04-arm` alone (workflow lines 1341 to 1344 for `ms-build-binary`),
  so an x64 runner moved to `ubuntu-latest` (the label the workflow's own comment says moves in November 2026)
  passes while the arm runner keeps its label.
  The comment lines inside each block say "Ubuntu 24.04" with a capital letter and a space,
  so they do not match.
- A sibling README that is absent is skipped (lines 214 to 217),
  so a renamed or moved `package/pnpm-shadow/cli` leaves three of four READMEs checked and the run green.
- The docs say the packaged crate carries one README and none of the other files,
  and the first file says it reads "both documents the crate ships".
  `Cargo.toml` `include` lists `src/**/*.rs`,
  one `.txt`,
  `Cargo.toml`,
  `Cargo.lock`,
  `README.md` and `LICENSES/*.txt`:
  no `tests/` and no `doc/`,
  so neither test is packaged and the record page is not shipped.
- `THE_FLOOR` is a substring of `THE_CLAUSES[0]` ("starts on a host with glibc 2.39 or newer"),
  so its assertion cannot fail alone.
  `matrix_block` ends at the first `    runs-on:`,
  so a `container:` key after it is unseen.
  `THE_MEASUREMENT` carries the package string `2.39-0ubuntu8.9`,
  so a re-measure of the same floor goes red.

No run has met any of these;
a stale floor sentence is what is lost.

### L-7: three assertions cannot fail for the regression they name

Where:
`tests/printed_remedy/a_refusal_for_a_platform_with_no_row_names_a_step_that_works.rs` lines 408 to 413 and 424 to 441;
`the_kinds_of_names_the_chooser_drops_tests.rs` (the second test).
Read,
not run.

- Line 411 asserts `!repo.contains("is dropped from the candidates")` for the arm no lock records.
  The program never prints that phrase (the only other hit is a pseudocode comment at `the_artifact_row_of_this_host.rs` line 357;
  the printed line is "A name is also dropped when it is ..."),
  so the assertion passes if that arm prints the whole kinds line.
  No control holds the kinds line absent there,
  and none holds it present on `linux-x64` or `linux-arm64`.
- The loop at lines 433 to 441 checks the install command of each line that holds the scope word,
  and passes when no line holds it.
  A refusal that lost its `install -g <request>` scope word entirely passes.
- `the_gpu_and_foreign_tables_are_still_what_the_sentence_calls_them` asserts that two tables are not empty,
  which is not what its name says.

No run has met the states;
the cost is a reworded or lost clause that no control sees.

### L-8: the documents and their control name the pin `b9829`, and nothing ties it to the lock

Where:
`tests/the_readme_and_the_record_page_state_which_musl_keys_stay.rs` lines 42 to 68 and 171 to 173;
`README.md` lines 700 to 703.
Read,
not run.

The test reads two documents (`include_str!`) and no lock.
When the plan's pin moves,
the keys go on the next resolution and the sentences turn false while the control stays green;
it goes red on the correction.
The clauses are single-line substrings,
so a re-wrap of a sentence is a false red.
This is the merge owner's note confirmed:
neither new file reads the lock or `src/toolchain`.
No run has met it;
a document that names a pin the lock no longer holds is what is lost.

### L-9: the record section understates what the release answers and words two bullets without their condition

Where:
the record section,
lines 5666 to 5669,
5692 to 5701 and 5724 to 5725 of the sections page.
Read,
not run.

Point 7 below quotes each sentence.
The section says the release carries "no round on the other seven Low findings",
while the new control file's own header cites L-1 and L-2 as answered (`the_steps_the_refusal_prints_tests.rs` lines 7 to 13).
It lists L-6 as answered,
and half of L-6 stands.
Its two bullets on which forms are printed omit the condition of L-4.
Nothing is lost beyond a next reader re-raising what is closed or trusting what is half closed.

### L-10: two README clauses read against their own meaning

Where:
`README.md` lines 695 to 703;
`tests/the_readme_and_the_record_page_state_which_musl_keys_stay.rs` lines 86 to 98 and 210 to 212.
Read,
not run.

- "they go in one of two ways:
  an exact request the lock already holds keeps every row it holds" names a way the rows stay.
- "A run has checked some of them by a live `update`" names none of them,
  while the control's doc says "a reader has to be told which ones".

## What the named points answer

### Point 1: every step the refusal prints

Lines are in `the_artifact_row_of_this_host.rs` ("F").
The arms are A (a recorded `-musl` platform),
B (a recorded platform not `-musl`) and C (a platform no lock records).
"T" is `the_steps_the_refusal_prints_tests.rs`,
"R" is `tests/printed_remedy/a_refusal_for_a_platform_with_no_row_names_a_step_that_works.rs`.

- State line,
  F 311 to 314,
  all arms.
  Held by `assert_the_shared_parts` (R 142 to 250),
  called for A (R 296),
  B (R 583) and C (R 388),
  and by the built program (R 477).
- Rule line,
  F 334 to 349.
  A:
  the whole line,
  R 310 to 318.
  B:
  the whole line,
  R 598 to 603.
  C:
  a clause,
  R 397 to 399.
- Kinds line,
  F 359 to 363,
  A and B.
  A:
  R 319 to 326.
  B:
  no control.
  C:
  not printed,
  and no control holds that (L-7).
- Host line,
  F 365 to 368,
  all arms:
  `assert_the_shared_parts`.
- Glob line,
  F 387 to 399.
  A and B:
  R shared parts and T 1105 and 1163 (both on `linux-arm64`).
  C:
  R shared parts and T 1979.
- `update` alone and the version step,
  F 431 to 437,
  A and B.
  Carried out on A only:
  T 752 (update alone),
  T 590 (version step,
  `v1.1.0`,
  install,
  observed version),
  T 682 (no `v`).
  B:
  words only (R 627 to 630).
  The `-g` scope words:
  R 361 to 380 and the scope control,
  by words.
- Build from a checkout,
  F 439 to 473,
  A for a tool of this repository.
  Words:
  T 1314 to 1381;
  matrices read:
  T 1275.
  Carried out:
  none (M-3).
- Registry request line,
  F 544 to 548.
  `cargo:`:
  T 850 (A,
  fixture tool),
  T 1889 (C,
  `macos-arm64`);
  none on B,
  none for a crate of this repository (M-3).
  `npm:`:
  T 1678 (B),
  T 1739 (A);
  not printed on C,
  T 1930.
  `pipx:`:
  T 1773 (B),
  T 1816 (A).
  `go:`:
  T 1850 (B only);
  none on A (L-3).
- Requirement line,
  F 558 to 562:
  words only (L-4).
- "Not a step here",
  F 563 to 565:
  T 1678 (the `go` text on B),
  T 1930 (C).
- `os` edit,
  F 566 to 582,
  C:
  T 1979 on `macos-arm64` only;
  none for a Linux host (M-1).
- Deleting the entry,
  F 583 to 587,
  A and B:
  T 815 (A).
  C's clause "or delete the entry" (F 580 to 581):
  no control.
- The two edits that end nothing,
  F 597 to 603,
  all arms:
  T 943 (placed program),
  T 997 (new entry),
  T 1055 (`pipx:` not addable),
  all on A.

Is a step printed that no control carries out?
Yes:
the build (M-3),
the `cargo:` form for a repository crate (M-3),
`go:` on A (L-3),
`os` for a Linux host (M-1),
delete on C,
and the `PATH` requirement (L-4).
The record's "printed only where a control carries it out" holds per step on A and B for the version step,
update alone,
delete and the placement lines,
and not per arm.

Is a step a person cannot carry out as worded?
The `cargo:` form of a repository crate on A (M-3),
and "or with a leading `v`" for the eight repository entries (L-1).
The `os` step carries out as worded and does not do what its sentence says (M-1).

### Point 2: the `os` step

Answered in M-1:
the code builds the example in `the_families_of` (F 239 to 246) and prints it at F 578 to 582;
for a Linux host with an unrecorded CPU the example is `"os": ["macos"]`,
the sentence "which keeps it for the machines it is for" is false for every host,
and the person loses the entry on every Linux machine that reads the plan.
Severity:
Medium,
with the reasons given there.

### Point 3: `go:` on a recorded `musl` platform

It is printed at F 505 to 519 (the `Ready` arm),
in the registry line (F 544 to 548) and the requirement line (F 558 to 562),
only where the plan's `go` row holds an artifact for the platform's id (F 220).
Its control runs on `linux-arm64` (T 116 and 1850 to 1887),
so the `musl` ids reach the same code only through string equality at F 220
and the message at F 525 to 530,
and the fake runner is not platform aware.
The plan at the tag declares no `go` row,
so this repository's own plan never prints it (L-3).

### Point 4: the documents against the code on the `musl` keys

- README line 696 to 698,
  "the four Linux platforms resolve to the same files except that a `musl` platform gets a row only where
  the release names a `musl` build":
  true for `github:` requests (`update_github_assets.rs` 294 to 298,
  `update_github.rs` 153),
  false for the Zig,
  Android SDK and conda resolvers (M-2).
- README line 699 to 700,
  "the `musl` rows today's lock still holds for an asset whose name says no `musl` were resolved before that rule":
  true of the pin,
  false of `zig`,
  `android-sdk` and `conda:bubblewrap` (M-2).
- README lines 701 to 702,
  "an exact request the lock already holds keeps every row it holds":
  true (`update_resolve.rs` lines 258 to 263;
  `request.rs` line 267 makes every `github:` range but `latest` exact;
  line 260 compares the request text,
  which is the clause "while its request text is unchanged").
- README line 703,
  "a floating request's keys go on the next `update` that resolves that request":
  true for `github:` (`resolve_one`,
  `update/resolving_one_tool.rs` lines 77 to 90,
  writes the new rows;
  `the_update_itself.rs` line 236).
- Record page lines 150 to 168:
  the four counts reproduce as scoped to `github:`;
  the paragraph that follows is the same unscoped sentence (M-2).
- The page's lines 108 to 112 (the `os` example) are true of the code and not of the printed line (M-1).

### Point 5: the glibc sentence of the README

It claims (README lines 44 to 54) that the Linux archive is built on the Ubuntu 24.04 runner of its release job,
is linked against glibc 2.39,
starts on a host with glibc 2.39 or newer,
and that no archive of it runs on a `musl` machine because no build job names a `musl` target.
Where the number comes from:
`doc/decision/container-base-distro.md` lines 92 to 111 record that release workflows on GitHub runners keep their Ubuntu 24.04 runners
and that `ldd --version` in the `docker.io/library/ubuntu:24.04` image printed 2.39;
that is an image,
not the runner.
The workflow sets `ubuntu-24.04` and `ubuntu-24.04-arm` for the four jobs (`ms-build-binary` lines 1341 to 1344).
The README cites the decision and not the workflow.
The "no archive runs on `musl`" half rests on the missing target (true of the four matrices read)
and on a glibc build asking for a glibc loader:
measured for `cmake` only (page lines 170 to 189),
and for the four archives by the reader's check of `GLIBC_2.39`,
which I could not reproduce.
Can it go stale with no control failing?
Yes,
by an x64 runner moved while the arm label stays,
and by a re-measure that the control cannot see (L-6).
A floor that falls is harmless to the sentence,
since it says "or newer".

### Point 6: the two new test files

`the_readme_and_the_record_page_state_which_musl_keys_stay.rs`,
one test:
- `THE_EXCEPTION` and `THE_PIN` in both documents (lines 197 to 201):
  the regression is a text that drops the pin's exception;
  it fails for that and for a re-wrap,
  and does not fail when the pin or the code moves (L-8).
- `THE_FLOATING_RULE` in both documents:
  fails when the rule for floating requests is lost.
- `THE_DROPPED_PROMISE` absent (lines 202 to 208):
  fails only if either of those two sentences returns word for word.
- The README's live-`update` clause present and the old claim absent (lines 218 to 225):
  fails for those strings only (L-10).

`the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs`,
one test:
- Each README that exists holds the floor,
  two clauses and the record path (lines 214 to 225):
  `THE_FLOOR` cannot fail alone (L-6).
- The four job blocks hold `ubuntu-24.04` and no `-musl` (lines 238 to 257):
  the first is met by the arm runner alone,
  the second fails when a `musl` target is added.
- The decision page holds the measurement line (lines 266 to 276):
  fails when it is removed or re-measured.

The merge owner's three statements,
confirmed with lines:
neither file reads the lock or `src/toolchain` (the first reads two `include_str!` at 171 to 173;
the second reads READMEs 141 to 150,
the workflow 233 to 258 and the decision 266 to 276);
one skips a sibling README that is absent (lines 214 to 217,
and the workflow and decision at 235 and 267);
the `ubuntu-24.04` check is met by `ubuntu-24.04-arm` alone (line 246 against workflow line 1344).

### Point 7: the record section against the tree at the tag

True,
each checked:
the merge figures and times of both rounds;
the five Medium and nine Low of the read before;
that `88da1eb2e2` corrected the fifth Medium
(page lines 204 to 208 and the test doc in `update_resolve_tests.rs`);
that the lookup loop of `artifact_for_host` is the one alpha.42 ships (F 87 to 91 against the alpha.42 loop);
that a tag is carried in both spellings (T 682);
the `go:` sentence and its `linux-arm64` control;
that `kind_of_a_dropped_name` panics for an unknown entry (`update_github_assets.rs` `other => panic!`)
and that a control walks both tables (the kinds control,
first test);
the three comments of `update_github_assets.rs` (lines 7 to 9,
251 to 252,
284 to 285) and the README's account of the rule;
that the sections page's alpha.42 section says a `musl` person meets the bootstrap's refusal first (lines 5628 to 5634);
the two new controls "read neither the lock nor `src/toolchain`";
that `88ae7c73fe` is one line of the record page;
that `635bdf0b00` touches `Cargo.toml` and `Cargo.lock` only.
The page's count of 33,
7 and 40 reproduces by route (see "My own counts").

Not true,
quoted:
- "The release carries no round on the other seven Low findings."
  Round 1 mended L-1,
  L-2 and L-3 (see point 8),
  and the README half of L-9.
- "It answers M-4,
  L-6 and L-8 of the read."
  L-6 is half answered (point 8).
- "On a platform the lock records,
  the `cargo:`,
  `npm:` and `pipx:` forms are printed and a control carries each out."
  `npm:` and `pipx:` are printed where the manager row can install,
  and no control carries `cargo:` out for a crate of this repository.
- "On a platform no lock records,
  only the `cargo:` form is printed."
  True for plans whose manager rows read artifact rows (L-4).
- "A step is printed only where a control carries it out,
  and a step no control can carry out is not printed."
  Not true of the build step,
  the `cargo:` form of a repository crate,
  or the `os` step for a Linux host (point 1).

Not checkable by reading:
"1551 passed and 8 skipped",
"1553 tests passed and 8 skipped",
"each was red by name before the documents changed",
and the eight archives' `GLIBC_2.39`.

### Point 8: the nine Low findings of the read before this one

The read's Medium findings,
for completeness:
M-1 is mended in part:
`4d105e7856` (2026-12-07T23:47:36-05:00) added the checkout line (F 439 to 473)
and stopped the registry and version steps claiming they settle a `musl` platform;
the `cargo:` form stands (M-3 here).
M-2 is mended:
the placement and new-entry edits are named as no steps (F 597 to 603;
T 943,
997, 1055) and the plan edit names its fields (F 544 to 548).
M-3 is mended:
the glob clause (F 387 to 399;
R 142 to 200;
T 1105,
1163,
1979).
M-4 is mended in the documents by `642bf04613` (2026-12-08T02:07:04-05:00),
with M-2 here standing.
M-5 is mended by `88da1eb2e2` (2026-12-07T22:22:46-05:00),
and the READMEs' floor sentence now exists in all four.

The nine Low findings:
- L-1 (rule lines incomplete):
  mended.
  F 345 to 348 says "Linux and this CPU",
  F 359 to 363 lists the dropped kinds,
  F 431 to 437 names `update` alone;
  commit `4d105e7856`,
  and the whole-line control at R 598 to 603.
- L-2 (the version step leaves things unsaid):
  mended in part.
  The plan file (F 408,
  435),
  the `install` with the run's scope (F 429 to 436;
  `every_sentence_names_the_scope...` lines 569 to 585)
  and "pins every platform" (F 435 to 436) came with `4d105e7856` and `2701256a51` (2026-12-08T01:08:04-05:00).
  Standing:
  the step does not say that a named `update` refuses when another entry is new or edited
  (`update_select/the_rows_a_named_update_left_out.rs`,
  unchanged between the tags),
  and not how to find a tag with a `musl` asset;
  the tag spelling is L-1 here.
- L-3 (the `-musl` line pinned by one clause):
  mended.
  R 310 to 318 asserts the whole line;
  commit `9b55a36f94` (2026-12-07T23:36:11-05:00).
- L-4 (the stand-in control proves the resolver half):
  mended in substance,
  in process.
  T 590 to 681 edits the plan,
  runs the named update,
  writes the lock and installs on a fake network.
  Standing:
  no entry with a `tagPrefix`,
  and no run of the built program for the step.
- L-5 (the package control misses wrapped includes):
  standing.
  `tests/the_package_carries_every_file_the_packaged_code_reads.rs` is not among the 24 changed files.
- L-6 (documents stating what the code does not):
  mended in part.
  The first half by `642bf04613`:
  `update_github_assets.rs` lines 7 to 9,
  251 to 252 and 284 to 285,
  the record page lines 170 to 202,
  and the doc of `update_resolve_tests.rs` (diff lines 738 to 746).
  Standing:
  `Cargo.toml` says a packaged test is not compiled (lines 8 to 12),
  `shadow_identity_tests.rs` is unchanged,
  and `manager_installs_tests.rs` line 4152 still includes `manager_installs/dates_lean_retires.txt`,
  which `include` (lines 7 to 20) does not carry.
- L-7 (the built-program control assumes the host is one of the four):
  standing.
  R 488 to 491 still picks the first of `LINUX_PLATFORMS` that is not the host's id,
  so on a host outside the four the refusal is arm C and the `update -g` assertion at R 529 goes red.
- L-8 (the section's sentence on a `musl` person's first refusal):
  mended in part.
  `642bf04613` changed the sections page (lines 5628 to 5634).
  Standing:
  the bootstrap's own sentence is unchanged (`mpm-shadow-lock-logic.ts` has no diff between the tags
  and no text on a build from a checkout).
- L-9 (repeated block;
  README names Windows):
  the README half is mended by `f4b4dfbd19` (README line "A third,
  Windows,
  is no host at all").
  The repetition is documented (record page lines 114 to 122,
  `642bf04613`) and unchanged in code.

## What was not verified

- Nothing was built or run.
  No claim is about the shipped bytes,
  the archive of either release,
  or a program's output.
- No `musl` machine,
  no `update`,
  no `install` on a host outside the four and no `cargo package` was run.
  Every state in M-1 to M-3 and L-1 to L-10 is read from source.
- The test counts,
  the "red by name" statements,
  the run counts of the format check and clippy,
  and the reader's check of `GLIBC_2.39` in eight archives rest on the record and were not reproduced.
- Whether a `prune` removes an installed copy of an archive-route entry that `os` no longer applies to was not traced.
- Whether the Zig,
  Android SDK and conda archives start on a `musl` machine was not measured by anyone,
  and I measured nothing.
- `package/lint/cli`'s `Cargo.toml` was not found at the path I tried,
  so its own `[workspace]` is unchecked for M-3.
- `the_steps_the_refusal_prints_tests.rs` was read with comment lines filtered out and with the gaps named in "What was read".
- The page of the read before this one was not read at its point answers 1 to 5 (lines 784 to 957).
- The routed-findings page (491 lines) and the diffs of `install_bin.rs`,
  `install_managers.rs` and `install_rust_android.rs`
  (one line each,
  by `--numstat`) were not opened.
- The workflow was searched for runners with output cut at eighty lines,
  and the matrices of `ss-build-binary` and `ps-build-binary` were read through their `rg` lines only.
- The count of 33 and 7 uses the same three routes as the function under review.
