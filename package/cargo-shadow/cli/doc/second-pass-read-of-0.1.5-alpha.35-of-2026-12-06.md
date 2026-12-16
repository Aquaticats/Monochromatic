# Second pass of `monochromatic-cargo-shadow` 0.1.5-alpha.35, against 0.1.5-alpha.34

Status:
unapproved and non-final.
This is a second pass by a Claude model (Sonnet 5.5),
on a release whose rounds were written by agents of the same vendor.
It is not an independent review.
Only the owner declares completion.
Written by the release reader at 2026-12-06T12:16:33-05:00,
for the coordinating session to write into the repository.

Every `keep/` path in this page lies under
`~/temp/agent/cargo-shadow-second-pass-read-of-0.1.5-alpha.35-2026-12-06/keep/`.
Scratch under `~/temp` expires a day after its last change,
so the session copies what it wants to outlast that.

## What was read

### The tags and the release

- `monochromatic-cargo-shadow-v0.1.5-alpha.35` is `e8654f112b`,
  the bot's release commit,
  whose parent is `cb5b3f0f11`.
  `monochromatic-cargo-shadow-v0.1.5-alpha.34` is `15218cefac`.
- Run 47674567126 (`crate-release`) ran on `cb5b3f0f11`,
  and run 47674683188 (`cargo-publish`) on `e8654f112b`.
  Both are `workflow_dispatch` on `main`,
  and both concluded `success` (`gh run view`).
- The lock row moved in `79ecf84a47`,
  which comes after the release commit,
  with other commits between.

### Are the four named items all of what the release carries?

No.
`git log` of the crate between the tags is in `keep/diff/crate-commits-no-merges.txt`
and `keep/diff/crate-commits-between-the-two-release-commits.txt`.
`git merge-base --is-ancestor` puts every commit named in this section in alpha.35 and not in alpha.34
(`keep/diff/which-commits-are-in-which-release.txt`).

The four named items are there,
each with its own commits:

- `ec8d997896`,
  with `7ec4f797c7` (one added line,
  `src/control_group_sweep_tests.rs:760`) and `f6319a7d86` (README).
- `8335bf54fd`,
  with `eb2db4e021` (the control,
  red first),
  `e7740b32f2` (the fix) and `281dd45c6f` (test prose).
- `05ed851ad3`,
  with `f034613723` (the move) and `aeb17dd299` (docs).
- `cb5b3f0f11` (README).

The tag also carries these,
which the lock-move message and the release commit title do not name,
and the release notes name nothing at all (`keep/assets/release-body-alpha35.json` is fixed boilerplate):

- The issue 6440 round,
  merge `18e1123acf`,
  with `2a8f3faf90`,
  `503f652443`,
  `ff6bef4a95`,
  `2eeeb6b0ea`,
  `5e74f664ba`.
  It changes the trees pass of `lean run`,
  which is a removal path (finding M-1).
- Three daily lock updates that moved the crate's `Cargo.lock`:
  `1d9784d16b`,
  `7ebbcd4efe`,
  `61996acb45`.
- README and page commits:
  `7334b10c93` (two limits of the size cap,
  "extension"),
  `0dc099ac4c` (the lean service is on),
  `30b08a2a93` (the alpha.34 read is kept).
- Outside the crate folder,
  `.github/workflows/cargo-publish.yml` was rewritten between the tags
  (`keep/diff/commits-touching-the-publish-workflow.txt`),
  and `rust-catalog.toml` raised four floors (`keep/diff/rust-catalog-diff.patch`).
  `package/dependency-catalog` is identical between the tags.

### What main holds after the tag

`git log monochromatic-cargo-shadow-v0.1.5-alpha.35..HEAD -- package/cargo-shadow/cli` lists commits that are not in
the release:
`31e5fd7708` and `aa62efa847` (the sweep of abandoned start folders leaves a name that is a link alone),
`b0d01043bc`
(a README sentence on what that sweep removes),
the merges `686c3e7891` and `ddae803b9b`,
and `880ee5ff0f`,
`af6f2c6957`.
They touch `shadow_identity/start_name_directory.rs`,
`vetted_program.rs`,
`shadow_identity_tests.rs` and three README lines.
I read the release at its tag and not those.
On `main` at the head I read,
`0.1.5-alpha.35` appears under `doc/` and `package/cargo-shadow/` only in `Cargo.toml`
and `Cargo.lock`,
so no handover or planning page records what the release carries;
M-1 stands on that.
No commit after the tag mends L-1 or L-2.

### What I ran

- `gh release view`,
  `gh release download` of alpha.35 and of alpha.34 (the control),
  `sha256sum --check`,
  `gh attestation verify --repo`,
  and again with `--signer-workflow`,
  `--source-digest` and `--source-ref`.
- `git diff` of the tags for `package/cargo-shadow/cli` without `doc/`,
  read whole (the new test hunk of `lean_run_tests.rs` I read with its comment lines filtered out):
  `keep/diff/diff-between-tags-without-doc.patch` (1478 lines),
  and `git archive` exports of both tags in `keep/exports/`.
- The extracted x86_64 programs of both releases,
  by absolute path,
  under `env --ignore-environment`,
  in fixture folders of `keep/cases/`,
  each with its own `HOME`,
  `CARGO_HOME` and `XDG_*` folders.
  The scripts that built the fixtures are in `keep/scripts/`.
- Read-only looks at the `keep/` folder of the round that made `ec8d997896`,
  which is the folder
  `cargo-shadow-cli-a-control-that-cannot-run-on-a-host-with-no-user-manager-says-so-instead-of-failing-scratch`
  under `~/temp/agent/`,
  and at the owner's workstation (`systemctl --user is-enabled` and `show`,
  one `grep -c` of `cargo-build.conf`).

### One slip of mine, found and undone

The two fixtures that ran `check --offline` sit under the real home folder.
The real `cargo` they start therefore found `~/.cargo/config.toml` as a config of an ancestor folder,
and put its build directory in the real build base:
`~/.cargo/build/ca/7a59402760e659` and `~/.cargo/build/41/db83770227b265`,
about thirty kilobytes each,
holding only `debug`,
`.rustc_info.json` and `CACHEDIR.TAG`.
I listed both,
saw they were mine (the hash is of my fixture's path,
the files are of 11:55),
and removed exactly those two paths.
`keep/cases/residue-in-the-real-build-base-found-and-removed.txt` says the same.
The `lean run` fixtures set `CARGO_BUILD_BUILD_DIR` and a `build.build-dir` in their own `CARGO_HOME`,
so they built and removed inside `keep/cases/lean-trees-*/base/` only.
A scan of the keyed-ledger files under `~/.cargo/build/toolchain` for my fixture paths found none.
A scan of the whole base was started and stopped as too heavy,
so that part is not covered.
The script of those two cases,
`keep/scripts/run-one-ordinary-command-case.sh`,
now sets `CARGO_BUILD_BUILD_DIR` inside the case;
the runs reported here are of the version before that line.

A second slip:
one `which` of mine that failed (no emulator on `PATH`) printed this session's `PATH` value in its error text.
That is a search path and no credential,
and I printed no other environment value.

### The severity scale

The scale is the one the read of alpha.34 used.
High is a wrong removal at no fault or one fault in a state a real account can be in without doing anything unusual.
Medium is a wrong removal at one fault or none in a state that needs something unusual of the account,
or a sentence that would make a person act wrongly.
Low is a sentence that says more or less than the code does,
or a wrong removal at one fault in a state this account cannot be in.

## High

None shown.
I found no wrong removal at no fault or one fault,
and no shipped file that differs from its record.
The one change that touches removal only narrows it:
its only production consumer is the trees pass (`src/lean_run/mechanism_dispatch.rs:136`),
whose guards read only the ledgers of listed trees (`src/lean_idle_trees/workspace_guards.rs`,
`ledger_roots`),
and a directory left alone holds no ledger by definition,
so it adds no guard and cannot make a neighbour newly removable;
a recorded resume position is a key and a key that is gone still orders the list (`src/lean_progress.rs`,
`resume_index`).
I did not read `tree_qualification.rs` in full,
nor the units pass line by line.

## Medium

### M-1: the release record omits the change that decides what the trees pass removes

What is wrong.
The lock-move message (`79ecf84a47`),
the release commit title (`e8654f112b`) and the coordinating session's list name a control,
a launch record rule,
a clock move and a README quotation.
None of those four changes what `lean run` removes.
The tag also carries the issue 6440 round,
which changes which directories of the host build base the trees pass judges,
and so removes:
a directory under a shard that holds no profile directory,
no `.rustc_info.json`,
no `CACHEDIR.TAG` and no ledger is no longer listed as a build tree
(`src/lean_build_trees/what_a_build_tree_holds.rs:147`,
`src/lean_build_trees/list_trees.rs:204` and `:217`,
`src/lean_run_trees.rs:408`).
A reader who weighs the release by the named list concludes that no removal rule moved,
and that is not so.
The release also refreshes shipped dependencies no message names:
the x86_64 binary carries `rustls-0.23.48`,
`http-1.6.0`,
`anstream-1.0.1` and `anstyle-1.0.15`,
where alpha.34's carries `rustls-0.23.46`,
`http-1.5.0`,
`anstream-1.0.0` and `anstyle-1.0.14`.

Evidence.
`keep/diff/which-commits-are-in-which-release.txt` (the 6440 merge and its fix commits are in alpha.35 only),
`keep/diff/which-commits-touched-each-changed-file.txt`,
`keep/binaries/crate-versions-seen-in-the-binaries.txt`,
and the `Cargo.lock` hunks at the start of `keep/diff/diff-between-tags-without-doc.patch`.
The 6440 merge message itself says the round did not verify "a pass over a real build base,
a removal a person's directory survived on a real base":
this read covers that on throwaway bases (see "What holds",
check 3).

What a person loses when the state is met.
A person who approves or holds the release by the named list can pass a removal-path change unread,
and a person who looks for why a TLS library moved finds no message that says it.
The state is met by the record as it stands.
Whether the changed code has met a pass on the owner's real build base I cannot tell:
the user service `cargo-shadow-lean.service` is enabled and active there
(`ExecStart` is `~/Monochromatic/.cache/toolchain-bin/cargo-shadow lean run`,
which resolves through a launcher),
and I did not run that program to read its version.
I ranked it Medium by the scale's second clause,
a record that would make a person act wrongly,
and not because I found the code wrong;
a person who reads it as a Low can say so.

## Low

### L-1: the README says the whole `test` task prints a "not run" line that only a one-control run prints

What is wrong.
`README.md` lines 4806 to 4815 say that in "two runs of the whole `test` task",
the control "now says why in a line of its own",
and quote that line,
which begins
`cargo-shadow tests: not run [control_group::sweep::tests::a_run_sweeps_before_it_asks_for_its_own_scope]`.
The round's kept logs show that the whole-task run prints the control's name once,
in its list of left-out tests,
and one shared reason line:
`green-run-2-no-route-after-the-change.log` line 66 and line 3,
and no `cargo-shadow tests: not run [` line at all
(`rg --count` printed no match).
The quoted line is line 29 of `green-run-2b-one-control-no-route-says-it-cannot-run.log`,
a run of the one control alone,
whose own last line is `status=100`.
The numbers the README quotes do match the logs:
`Summary [  48.961s] 1289 tests run: 1288 passed, 1 failed, 199 skipped` at line 1474 of the red log,
`Summary [  51.085s] 1288 tests run: 1288 passed, 200 skipped`,
`Summary [  70.440s] 1459 tests run: 1459 passed, 29 skipped`,
and `PASS [   0.203s] ( 147/1459)`.
The sentence `cb5b3f0f11` mended also holds:
the red log's line 1492 carries `the run did not sweep the leftover before it asked for its own scope`,
which is the message at `src/control_group_sweep_tests.rs:784`,
and the other message is at `:779`.
The coordinating session's merge note named this point as not held;
it stands at the tag.

What a person loses.
A person who greps a whole-task run for the control's line finds none,
and may take the control for one that ran or was dropped silently.
I did not run the task (the bounds forbid it),
so a run on another host might print the line;
the kept logs of this host do not.
No real run is needed to show it:
the kept logs hold it.

### L-2: the README and the crate docs do not state the rule the release adds for a relative `real` field

What is wrong.
Nothing in `README.md` or `doc/` at the tag says that a `real` field written as a relative name is read in the folder
the record lies in,
or that alpha.34 and older read it against the working folder;
only the TSDoc of `src/shadow_identity/launcher_chain.rs` (lines 43,
52, 104) and the test say so,
and `README.md` never mentions issue 6768.
The README's sentences on records (lines 665 to 667,
and the fix list at line 910,
"write a `.launch` record beside the file") are not made false.
They say less than the code does.

What a person loses.
A person writing a record by hand cannot learn from the README that a relative name works only from alpha.35 on,
and that on alpha.34 it makes the launcher start by its own path
(`keep/cases/a-relative-record-from-another-folder-alpha34-control/`).
No real run has met this:
issue 6768 says the records the toolchain writes hold absolute paths.

### L-3: the "not a build tree" test asks only whether a file named `CACHEDIR.TAG` exists

What is wrong.
`not_a_build_tree` asks `tree.join(name).exists()` for each of the three names (`what_a_build_tree_holds.rs:187`)
and reads no content.
A person's directory in the base that holds any file called `CACHEDIR.TAG` is still judged as a tree and,
after the idle bar,
removed.
The name is a general convention for any program's cache,
and the README says "none of the files Cargo writes at a build directory's top" (`README.md` lines 2396 to 2399),
which reads as a test of Cargo's own file.
Shown:
in `keep/cases/lean-trees-dry-run-a-persons-directory-holding-a-cachedir-tag-alpha35/`
the person's directory `0000000000000a`,
holding a foreign tag,
is "would remove" and "3 of 3 trees judged".
It is unchanged from alpha.34,
which judged every directory,
so this is a limit of the new rule and not a regression.

What a person loses.
A directory of a person's,
in a folder that is the program's own base,
after the idle bar and with no copy.
No real run is known to have met it.

## What holds

### Check 1: the assets

- `gh release download` of alpha.35 gave the two archives and the checksum file.
  `sha256sum --check` printed `OK` for both,
  exit 0 (`keep/assets/sha256sum-check-alpha35.txt`);
  the alpha.34 control pair is `OK` too (`keep/assets/sha256sum-check-alpha34-control.txt`).
  The digests GitHub shows agree (`keep/assets/release-view-alpha35.json`).
- `gh attestation verify` of both archives against `Aquaticats/Monochromatic` exits 0,
  and so does the run with `--signer-workflow Aquaticats/Monochromatic/.github/workflows/cargo-publish.yml`,
  `--source-digest e8654f112b31305e29bd2f0a34895b2828c0a532` and `--source-ref refs/heads/main`.
  The JSON names run 47674683188,
  the predicate `https://slsa.dev/provenance/v1` and the issuer
  `https://token.actions.githubusercontent.com` (`keep/assets/attestation/`,
  strict runs in `strict-verify-*.json` with `*.exit-status.txt`).
  The alpha.34 pair verifies from `15218cefac` (`control-verify-*.json`).
- The lock row `cargo:monochromatic-cargo-shadow` at `79ecf84a47` and at the current head names `0.1.5-alpha.35`.
  Its four artifact entries (`linux-arm64`,
  `linux-arm64-musl`,
  `linux-x64`,
  `linux-x64-musl`) carry the URLs and sha256 of these two archives,
  checked against my own `sha256sum`
  (`keep/lock/lock-row-against-release-assets.txt`).
  The two musl entries point at the gnu archives,
  as alpha.34's row did.
- The archives hold `README.md`,
  `LICENSES/` and `cargo-shadow` only,
  as alpha.34's do
  (`keep/assets/lists/tar-list-*.txt`).
  The archive's `README.md` is byte-identical to the crate's `README.md` at the tag (sha256 `e7418044980a...`).
- The x86_64 binary embeds `cargo-shadow 0.1.5-alpha.35` and the dependency versions of the tag's `Cargo.lock`,
  so it was built from the tag's lock (`keep/binaries/crate-versions-seen-in-the-binaries.txt`).
  Its dynamic needs are `libgcc_s.so.1` and `libc.so.6` at `GLIBC_2.39`,
  the same as alpha.34's.
- crates.io's sparse index lists up to `0.1.4` and no `0.1.5-alpha.*` (`keep/crates-io/`),
  as the release notes say.

### Check 2: the diff of the tags without `doc/`

- Every changed file maps to named commits (`keep/diff/which-commits-touched-each-changed-file.txt`).
  The diff holds what the commits say,
  plus the 6440 round and the lock updates that M-1 names.
- `Cargo.toml` changes only the version.
  `Cargo.lock` changes the crate's version,
  the third-party entries `anstream`,
  `anstyle`,
  `anstyle-parse`,
  `anstyle-query`,
  `anstyle-wincon`,
  `cc`,
  `colorchoice`,
  `find-msvc-tools`,
  `http` and `rustls`,
  and adds `windows-link` and `windows-sys` at 0.101.0,
  which only Windows targets compile.
- The clock split reads as a move.
  The moved block,
  both functions with their TSDoc,
  is 61 lines in the old file and 61 in `src/control_group_sweep_the_clock.rs`,
  and `diff` shows two differing lines:
  one TSDoc sentence ("the control of this module" became "the control beside the sweep
  (`control_group_sweep_tests.rs`)"),
  and `fn boottime_from_uptime_text` became `pub(crate) fn` (`keep/diff/clock-move/block-diff.txt`).
  What stays in `control_group_sweep.rs` is two `pub(crate) use` re-exports,
  the first (the boot-time reading) under `#[cfg(test)]`,
  and `mod the_clock` with its `#[path]` (`keep/diff/clock-move/the-sweep-file-hunks-from-the-tag-diff.txt`).
  The `Cargo.toml` pointer to the heading "The clock every age of the sweep is read on" still resolves
  (`src/control_group_sweep.rs:72`).
- The relative-record change is one function (`launcher_chain.rs:56` to `:111`):
  an absolute `real` is returned as written (`:82`),
  and a relative one is joined onto `program.parent()` (`:102`,
  `:111`).
  The four crates' copies of `launcher_chain.rs` and of `shadow_identity_tests.rs` are byte-identical at the tag
  (`keep/diff/launcher-chain-copies-at-alpha35.txt`;
  the tests file hashes equal in all four crates).
- The 6440 round,
  read whole:
  `not_a_build_tree` answers `None`,
  which means judge as before,
  for any profile directory,
  any of the three names,
  or a folder it could not list (`what_a_build_tree_holds.rs:163`,
  `:172`,
  `:187`),
  and answers "left alone" only otherwise.
  The listing asks it at one place for both layouts (`list_trees.rs:217`).
  The report prints at most twenty-five such lines and then a count (`lean_run_trees.rs:408`).
  The trash folder lies at the base and not under a shard (`lean_idle_trees.rs:175`),
  so it is never listed as left alone.

### Check 3: the built program

- (a) I read the crate's test `a_record_naming_its_target_relatively_leads_to_the_shadow_beside_it` first (the diff of
  `shadow_identity_tests.rs`).
  Each case is a folder under `keep/cases/` with `command.txt`,
  `exit-status.txt`,
  `stdout.txt` and `stderr.txt`
  (script:
  `keep/scripts/run-one-record-case.sh`).
  The fixture:
  the extracted program copied as `cargo` in a first `PATH` folder;
  a second folder with a launcher `cargo` (a copy of `/usr/bin/true`),
  its `cargo.launch` record and a copy of the shadow beside it;
  a third folder with a stub `cargo` that prints `STUB-REAL-CARGO`.
  The run starts in a folder that holds none of those names.
  - Relative `real: "cargo-shadow-copy"`:
    alpha.35 reaches the stub (exit 0,
    stub line printed).
    alpha.34 prints nothing and exits 0,
    which is the launcher run by its path.
    That is the red arm,
    and the positive control (`a-relative-record-from-another-folder-alpha35` and `...-alpha34-control`).
  - Absolute `real`:
    both versions reach the stub (`an-absolute-record-from-another-folder-alpha3[45]`).
    Relative,
    run from the record's own folder:
    both reach it
    (`a-relative-record-from-the-records-own-folder-alpha3[45]`),
    which shows that alpha.34's reading depends on the working folder.
  - Relative with a parent segment,
    from a deeper folder:
    alpha.35 reaches the stub and alpha.34 does not
    (`a-relative-record-with-parent-segment-from-a-deeper-folder-alpha3[45]`).
    The first parent-segment pair does not tell the versions apart,
    because its two folders are siblings and both resolve it;
    I ran the deeper one for that.
  - A relative `real` that names a program which is no shadow:
    both start the launcher
    (`...-to-a-program-that-is-no-shadow-alpha3[45]`).
    An empty `real` and `real: "."`:
    both start the launcher by its path,
    no difference (`a-record-with-an-empty-real-field-*`,
    `a-record-with-a-dot-real-field-*`).
    A relative record that names the launcher itself:
    alpha.35 skips it and reaches the stub,
    as alpha.34 does for the same record written absolute (`a-relative-record-naming-the-launcher-itself-*`,
    `an-absolute-record-naming-the-launcher-itself-alpha34-control`).
  - `--version` through the relative record:
    alpha.35 reaches the stub and prints its notice line naming the stub's path;
    alpha.34 printed `true --version` and a notice naming the launcher
    (`a-relative-record-and-the-version-request-alpha3[45]`).
- (b) `--help`,
  `--version` and `-V` of both releases exit 0 with empty stderr.
  `--version` prints `cargo-shadow 0.1.5-alpha.35` and `cargo-shadow 0.1.5-alpha.34`;
  the `--help` text is byte-identical
  (`keep/cases/help-and-version-alpha3[45]/`).
- (c) Two ordinary shadowed commands in a crate fixture with no dependency and no network,
  with a copy of the real `cargo` 1.102.0-nightly as the real tool,
  compared with alpha.34:
  `cargo metadata --no-deps --format-version 1` (a pass-through verb)
  and `cargo check --offline` (an install-step verb;
  it wrote the fixture's `Cargo.lock`).
  Both exit 0 under both versions.
  The `metadata` stdout is the same apart from the case folder's name and the build-directory hash;
  the `check` stderr is the same two lines but for the `Finished` time;
  the two `Cargo.lock` files are identical.
  (`keep/cases/ordinary-*`;
  the hard links to the shared `cargo` copy in those folders were removed after the runs to save space,
  and the scripts make them again.)
- The 6440 change,
  run.
  `cargo-shadow lean run --only trees` in a fixture checkout,
  with a `CARGO_HOME` whose `build.build-dir` names a fixture base holding three directories dated 2026-10-01:
  a tree built by a real `cargo`,
  a directory with only `CACHEDIR.TAG`,
  and a person's directory with one file.
  Dry run,
  alpha.34:
  "3 of 3 trees judged;
  would remove 3",
  the person's directory among them.
  Dry run,
  alpha.35:
  "2 of 2 trees judged;
  would remove 2",
  and one line that names the person's directory as left alone.
  Live run,
  alpha.35:
  both trees are removed,
  the person's directory and its file remain,
  and a second pass names it again
  (`keep/cases/lean-trees-dry-run-alpha34-control`,
  `lean-trees-dry-run-alpha35`,
  `lean-trees-live-run-alpha35`).
  `--why-tree` of that directory answers "it is not one of the trees of this base".
  The base is a throwaway,
  and the removal's proof was the real `/proc` scan of this host (481 processes read).
  This is the red-then-green pair for the round's fix,
  on a throwaway base.

### Check 4: the README and the docs at the tag

- The citations `src/control_group_sweep_tests.rs:759` and `:760` are right (`rg --line-number`).
- The numbers and the mended sentence of the test-task passage match the round's logs (L-1 holds the one part that
  does not).
- The new size-cap passage matches its sources:
  the decision section "The bar of the `cargo-shadow` cleanup does not count a mount placed inside a build tree" exists
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:7456`),
  `add_tree_bytes` is at `src/lean_sizes.rs:90`,
  and L-3 of the alpha.34 read is the limit for a host whose kernel cannot say.
- "extension" is what `src/lean_container_references.rs:51` compares (`READ_EXTENSIONS`).
- The service paragraph holds on this workstation today:
  `cargo-shadow-lean.service` is enabled and active,
  the section "The `cargo-shadow` cleanup is turned on" exists
  (`:7592`) and names `2026-12-03T22:17:06-05:00`,
  and `~/.config/user-tmpfiles.d/cargo-build.conf` holds comments only.
- The README pointers into the sweep still resolve (`README.md:2103` to `sweep_scopes`,
  `:2147` to the `CLOCK_MONOTONIC` age,
  `:2197` to `SCOPE_GLOB`,
  which is at `src/control_group_sweep.rs:354`),
  and so does the `rustix` comment in `Cargo.toml`.
- The crate's `doc/` at the tag,
  searched for the four things the release changes:
  what the listing takes for a tree,
  the sweep control and the `69` ending,
  where the clock reading lives,
  and how a record's `real` is read.
  The only page that says the listing takes every directory under a shard is the 6440 round page's section
  "The state on `main`,
  at `569318daa1`",
  a dated record of the state before the fix.
  No undated page states the old behaviour of the four.
  The one undated page that cites `src/control_group_sweep.rs`
  (`the-two-steps-that-decide-one-absence-and-the-switch-between-them.md`) cites the sweep's read of a group's
  `populated` line,
  which did not move.
- No README line about the trees pass is contradicted by the 6440 change;
  the added sentence (`README.md:2396` to `:2399`) says what the code does.

## Not checked

- The test suite,
  a build,
  `cargo clippy`,
  the repository's linter and `cargo fmt`:
  the bounds forbid a build and the suite.
  The README's runs (`1459 tests run: 1459 passed`,
  the red run,
  the no-route run) are the round's,
  read in its logs and not re-run.
  The control `a_run_sweeps_before_it_asks_for_its_own_scope` was not run by me.
- The aarch64 binary:
  this host is x86_64 and has no emulator.
  I checked its archive,
  checksum,
  attestation,
  its `file` line (an ELF aarch64 executable) and the lock row,
  not its behaviour.
- The sweep with a real user manager,
  and the clock it reads:
  the fixtures ran with no `XDG_RUNTIME_DIR` and no session bus,
  so that they would not reach the real manager.
  The clock move is shown by comparing the source,
  not by a run of the sweep.
- Whether `control_group_sweep.rs` is inside the code-line limit after the move.
- The dated pages and past reads under the crate's `doc/`,
  which are records:
  I searched the undated pages for the topics the release changes and read each hit,
  see check 4.
- The other three shadow crates' own releases;
  only the byte-identity of their copies at this tag.
- The workflow rewrite of `cargo-publish.yml`:
  I did not read the workflow,
  only its effects (the archive layout,
  the checksum file,
  the attestation).
- A real `lean run` on the real build base,
  and any removal in states other than the fixtures'.
- Whether the bumps of `rustls`,
  `http` and `anstream` change behaviour;
  only that they are in the binary.
