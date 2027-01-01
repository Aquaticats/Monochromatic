# Second pass of `monochromatic-pnpm-shadow` 0.1.3-alpha.6, read on 2026-12-06

Unapproved and non-final.
Second pass by a Claude Sonnet reader,
the same vendor as the author:
not an independent review.
Only the owner declares a release read final or approved.
Every claim here carries the path under `keep/` or the file and line it rests on;
a claim I reasoned and did not run says so.
`keep/` is `~/temp/agent/pnpm-shadow-second-pass-read-of-0.1.3-alpha.6-2026-12-06/keep/`.
Nothing was written in the repository,
nothing was built,
and no test suite was run.

## What was read

- Tags:
  `monochromatic-pnpm-shadow-v0.1.3-alpha.5` is `51f92cf18a`,
  `monochromatic-pnpm-shadow-v0.1.3-alpha.6` is `c89645c90c`
  (a `github-actions[bot]` commit,
  parent `f3e48b6292`,
  changing only the version in `Cargo.toml` and `Cargo.lock`;
  `keep/diff/commits-between-the-two-release-commits.txt`).
  `git diff` from the tag to the working tree (`HEAD` `eadf14de33`) is empty for the crate without `doc/`,
  and no commit touches the crate after the tag (`keep/diff/crate-after-the-tag.txt`),
  so every `path:line` here is the tag.
- The release and its runs:
  `crate-release` run `47689767199` ended `success` (jobs `release` and `publish`),
  `cargo-publish` run `47689894278` ended `success` with `detect`,
  `ps-publish-crate` and `ps-release-state` successful and `publish-crate` skipped
  (`keep/release/runs/`).
  The release is published 2026-12-06T19:13:35Z,
  `isPrerelease` false (`keep/release/release-view-alpha6.json`).
- The assets:
  both archives and the checksum file of alpha.6 in `keep/downloaded-release-assets-untrusted/`,
  and the x86_64 archive and checksum file of alpha.5 as the control in
  `keep/control-0.1.3-alpha.5-downloaded-release-assets-untrusted/`.
  Extracted into `keep/extracted-x86_64-untrusted/`,
  `keep/extracted-aarch64-untrusted/` and `keep/control-0.1.3-alpha.5-extracted-x86_64-untrusted/`,
  and treated as data:
  nothing was started from inside an extracted folder,
  and every start ran in a fixture folder with a fixture-only `PATH`.
  The extracted programs were started by absolute path,
  with one departure:
  in `keep/cases/d-readme-claims-about-the-start-route/compiled/` two runs gave the fixture link the bare word `pnpm`
  (found through the fixture `PATH`) and the relative path `../shadow-bin/pnpm`
  (from the fixture's `work/` folder),
  to see what `argv[0]` the started program gets.
  Both name the fixture link to the extracted program,
  and neither ran in the real environment.
- One run was outside the fixtures.
  At the start of the read I ran the installed `pnpm-shadow --version` once from the repository folder,
  with this machine's real environment;
  it printed `pnpm-shadow 0.1.3-alpha.6`.
  The README says that under its own name the program answers only `--help` and `--version` (section "Modes"),
  so I take it that no start folder is made and no sweep runs on that path
  (a reading of the README,
  not of the source).
  The output was not saved;
  the note is `keep/release/installed-version-run-disclosure.txt`.
  I did not run the installed program again.
- The crate diff between the two tags without `doc/`:
  7 files,
  340 added and 21 removed,
  564 lines,
  read whole (`keep/diff/crate-diff-without-doc-folder.diff`,
  `keep/diff/stat-crate-without-doc-folder.txt`).
  The files are `Cargo.toml`,
  `Cargo.lock`,
  `README.md`,
  `src/shadow_identity/arrival_stops.rs`,
  `src/shadow_identity/start_name_directory.rs`,
  `src/shadow_identity_tests.rs` and `tests/never_start_another_shadow/the_arrival_stop_line.rs`.
  The two tags sit on a busy `main` (691 files differ in the whole repository),
  so for the rest of the repository I read only what builds the release:
  the path dependency `catalog-specifier/core-rust`,
  `.github/workflows/crate-release.yml`,
  `.github/workflows/cargo-publish.yml`,
  `.github/actions/rust-toolchain-setup` and `rustfmt.toml` are in the tree at both tags and unchanged between them
  (`keep/diff/build-inputs-outside-the-crate.txt`,
  `keep/diff/merges-and-sums-check.txt` for the `git ls-tree` of each path);
  `rust-toolchain.toml` and a root `Cargo.toml` are in the tree at neither tag.
- The sources at the tag:
  `src/shadow_identity/start_name_directory.rs` whole,
  `src/shadow_identity/vetted_program.rs` lines 170 to 338,
  and the README whole (`keep/diff/README-at-tag-alpha6.md`),
  including the sections "The list of folders the search reads",
  "Never starts a shadow" and "A candidate whose identity cannot be read".
  Beyond the sentences the release changed,
  I looked for a sentence the release makes false:
  every identifier,
  file and page the README cites is present at the tag
  (`keep/diff/names-the-readme-cites-at-the-tag.txt`),
  and the sentences about the unreadable candidate (`O_PATH`,
  started by its path) agree with `vetted_program.rs` and with case `d` (see L2).
  I found none the release makes false.
  The crate's `doc/` was searched for the sweep and for the names the README cites;
  the pages the release range touched are two second-pass reads (records),
  the alpha.5 one read in parts and the alpha.4 one not re-read.
- The built program:
  the extracted x86_64 `pnpm-shadow` of alpha.6 against the extracted x86_64 alpha.5 as control,
  each arm in its own fixture of a throwaway `HOME`,
  runtime folder,
  temporary folder and working folder under `keep/cases/<case>/<arm>/`.
  Environment:
  `env --ignore-environment` plus the four fixture variables `HOME`,
  `XDG_RUNTIME_DIR`,
  `TMPDIR` and `PATH`.
  Every start ran in a `systemd-run --user --scope` with `CPUQuota`,
  `MemoryMax`,
  `TasksMax` and `IOWeight` set;
  only the two pipe runs were bounded by `timeout` (30 seconds).
  Driver:
  `keep/tools/driver-library.sh`.
  A stand-in for the real `pnpm` only,
  a copy of `/usr/bin/echo` or a script;
  no real `pnpm` was started.

Does the range hold anything else than the three things the session named?
Yes,
and none of it changes what a run does.
`git log 51f92cf18a..c89645c90c` for the crate names seven non-merge commits
(`keep/diff/commits-between-the-two-release-commits.txt`):

- `87d9c27e05` is the merge of the sweep mend;
  its own commits are `ae344956c9` (the control,
  274 test lines added and 4 removed,
  the four removed lines are the two loops that counted `0..600` looks and slept `from_millis(5)`,
  which now use the new constants `THE_LOOKS_A_START_IS_GIVEN` and `A_PAUSE_BETWEEN_TWO_LOOKS`;
  `keep/diff/readme-and-test-lines-by-commit.txt`) and `7b6cac14e4` (the code change and three README lines).
- `7723fb6719` holds the alpha.5 read page and three README hunks:
  the compiled-program sentence and the `argv[0]` sentence of the section "The name the started program shows",
  and the wording of the `2` bullet of the exit codes.
  These are the mends of that read's L2 and L3.
  The subject names the first two and not the exit-code bullet.
- `68a152c679` and `734f3c49d4` change in the crate only the alpha.4 read page
  (line breaks and one heading level;
  with whitespace taken out the two versions differ by one byte,
  `keep/diff/alpha4-read-at-alpha5-no-whitespace.txt` against `alpha4-read-at-alpha6-no-whitespace.txt`).
- `07a6edb1d5` breaks doc lines in `arrival_stops.rs`,
  `shadow_identity_tests.rs` and `the_arrival_stop_line.rs`;
  for the first and the last,
  the text with whitespace and `///` markers taken out is equal at both tags
  (`keep/diff/line-break-only-files-check.txt`).
- `f7cb5ba3d3` is the merge of the documentation lint round
  (`docs/lint-debt-markdown-errors-in-doc-and-small-package-docs-are-fixed`);
  it is an ancestor of alpha.6 and of no part of alpha.5,
  and it carries `734f3c49d4`,
  so the one heading line is the session's "one line of another session's documentation round"
  (`keep/diff/merges-and-sums-check.txt`).
- `5946962bc1` is the merge of a Rust lint round (`refactor/lint-debt-rust-errors-in-small-crates-are-fixed`)
  that the session did not name;
  it carries `07a6edb1d5`,
  and in the crate its only effect is the line breaks of that commit.
  `841b67bd0e` is a merge of `main` into the sweep branch,
  and `87d9c27e05` is the merge of the sweep branch into `main`.
- The release commit `c89645c90c`.
- No merge adds a change of its own to the crate:
  for each file of the diff without `doc/`,
  the added and removed lines of the non-merge commits sum to the tag diff's numbers
  (`keep/diff/sum-of-commit-numstat.txt` equals `keep/diff/tag-diff-numstat.txt`).

## High

None.
No state I ran makes a normal `pnpm` command start a program other than the one the lookup chose,
or fail to end,
or send a person the wrong way,
apart from what is listed under Low.

## Medium

None.
M1 of the alpha.5 read is answered (see "What holds").

## Low

### L1. A folder replaced by a named pipe between the two reads of the sweep still waits, and the README does not say so

What is wrong.
`open_start_folder` (`src/shadow_identity/start_name_directory.rs:672`) now reads the entry's own record
with `symlink_metadata` (`:679`) and returns before the open unless it is a folder (`:685`),
then opens (`:692`).
An entry swapped for a named pipe between the first read and the open still blocks the open,
and the second read (`:712`) is never reached.
The function's own doc says so (`:661` to `:663`) and gives the reason it leaves it:
the flags `O_NONBLOCK`,
`O_DIRECTORY` and `O_NOFOLLOW` need a crate the four shadows do not share (`:664` to `:666`).
That reason holds as far as I read:
`libc` is a dependency of `pnpm-shadow` and `search-shadow` only (`Cargo.toml:67` and `:55`),
`cargo-shadow` and `mpm-shadow` depend on `rustix` instead
(`keep/diff/status-of-the-alpha5-findings-at-alpha6.txt`).
The README says the sweep "never opens a name whose own record is not a folder" (`README.md:178` to `:180`),
which is true of the record read and is read by a person as a guarantee about the open.

What a person loses.
A start that meets the swap waits with no output,
the same effect as M1 of the alpha.5 read.
The state needs a process of the same account to swap a start folder for a pipe in the microseconds between two calls,
so no real run is known to have met it,
and I did not stage it (a race);
the claim is read from the code and its doc.
One sentence in the README naming the window would match what the doc says.

### L2. The README says a compiled program is started through a link, and an execute-only one is not

What is wrong.
`README.md:144` to `:149` says a compiled program with no launcher record is started through a link in a start folder.
The code makes the folder only for a program this account can read
(`src/shadow_identity/vetted_program.rs:216` to `:226`:
`looks_compiled` needs `readable`),
and the doc of `command` says an unreadable program keeps its path (`vetted_program.rs:311` to `:314`).
The README's parenthesis names only scripts as the exception.

Evidence.
A compiled stand-in at mode `0111`,
started with `pnpm run task` in a fresh fixture:
it ran (`run task`),
status 0,
and the start-name folder holds no entry after the run
(`keep/cases/d-readme-claims-about-the-start-route/execute-only/run-task.stdout.txt`,
`run-task.status.txt`,
`listing-after.txt`);
the readable compiled stand-in leaves one start folder with the link `pnpm -> /proc/self/fd/3`
(`keep/cases/d-readme-claims-about-the-start-route/compiled/listing-after.txt`,
`inside-the-new-start-folder.txt`).

What a person loses.
A reader gets another route than the one described for an execute-only program.
Nothing is lost in a run;
the program runs.
Whether a real `pnpm` of that mode exists is not known to me.

### L3. Three doc lines of the shared sweep file hold a second `///` inside the line

`src/shadow_identity/start_name_directory.rs:77`,
`:82` and `:223` each hold the text `///` in the middle of a doc line
(for example `when an /// earlier process had this number`),
which `rustdoc` renders as text.
The lines are identical at alpha.5 and alpha.6 (`keep/diff/stray-doc-markers-in-start-name-directory.txt`),
so the release did not add them,
and the file is one blob in all four shadow crates
(`keep/diff/shared-file-copies-across-the-four-crates.txt`).
A reader of the generated docs meets it;
no run does.

### L4. Findings of the alpha.5 read this release does not answer

The release changes only the seven files of the diff,
so each of these stands as it did at alpha.5.
I re-read the lines named here at the tag;
I did not run the interpreter cases again.

- L1 of the alpha.5 read (the line for a missing interpreter blames a file that is there and broken):
  `src/refused_start.rs` is not in the diff (`keep/diff/stat-crate-without-doc-folder.txt`).
  Read from the diff,
  not run again.
- L4 (docs name functions,
  a type and a test the code no longer has):
  `doc/the-three-parts-of-a-refused-start-name-the-repair-and-the-status.md:78` to `:81` still names
  `AStartTheCheckRefused`,
  `the_checks_refusal` and `into_error`,
  and `doc/the-line-when-the-interpreter-or-loader-is-missing-names-the-file-and-what-is-missing.md:97` and `:103`
  still name `into_error`.
  Evidence:
  `keep/diff/status-of-the-alpha5-findings-at-alpha6.txt`.
- L5 (the README's Cost section predates the start-name folder):
  the section "Cost" still reads "Measured on 2026-11-01" (`README.md:778` to `:781`).
- L6 (the glibc floor is not stated,
  and the lock maps `musl` keys to the `gnu` archives):
  both x86_64 binaries need symbols up to `GLIBC_2.39`
  and the aarch64 one too (`keep/release/binary-facts.txt`);
  the lock row maps `linux-x64-musl` and `linux-arm64-musl` to the `gnu` archives
  (`keep/release/lock-row-at-head.json`);
  the README names no floor.
  Reasoned,
  not run on an older distribution.
- L7 (a unit test includes a file of another crate):
  `src/shadow_identity_tests.rs:1985` to `:1987` still uses `include_str!` on a path in `mpm-shadow/cli/doc/`,
  and `Cargo.toml` `include` still ships `src/**/*.rs`,
  `Cargo.toml`,
  `Cargo.lock`,
  `README.md` and `LICENSES/*.txt` only.
  Alpha labels are not published to crates.io,
  so no one has met it.
- L8 (nothing records what the release changes):
  the release body is the same single generic sentence with the doubled full stop as alpha.5's
  (`keep/release/release-view-alpha6.json`,
  `keep/release/release-view-alpha5.json`),
  and says nothing of the sweep mend.
  The release commit subject does name it.
  A reader meets this;
  no run does.

## What holds

- Assets.
  `sha256sum --check` prints `OK` for both alpha.6 archives and ends 0
  (`keep/release/sha256sum-check-alpha6.out`,
  `sha256sum-check-alpha6.status`),
  and for the alpha.5 x86_64 control (`sha256sum-check-alpha5-control.out`).
  The computed hash,
  the checksum file,
  the API `digest` and both lock keys of each architecture are equal,
  and the lock URLs equal the release asset URLs (`keep/release/four-sources-agree.txt`).
  The lock row at `HEAD` is the row of `c28bf81e12`
  (`keep/release/lock-row-at-c28bf81e12.json`,
  `lock-row-at-head.json`).
- Attestation.
  `gh attestation verify --repo Aquaticats/Monochromatic` exits 0 for both architectures
  (`keep/release/attestation/alpha6-x86_64-verify.status`,
  `alpha6-aarch64-verify.status`),
  and so does the strict form with `--signer-workflow` of `cargo-publish.yml`,
  `--source-digest c89645c90c50fc990591fdaa3f9fd79a10f9dbd4` and `--source-ref refs/heads/main`
  (the `-strict.status` files;
  the command prints nothing on success).
  The certificate says source commit `c89645c90c`,
  signer `cargo-publish.yml@refs/heads/main`,
  run `47689894278`,
  trigger `workflow_dispatch`,
  runner `github-hosted`,
  predicate `https://slsa.dev/provenance/v1`,
  and its subject digest is the archive's hash (`alpha6-x86_64-verify-summary.json`,
  `alpha6-aarch64-verify-summary.json`).
  The alpha.5 control also verifies (`keep/release/attestation/alpha5-control-x86_64-verify.out`).
- Archives and programs.
  Each alpha.6 archive lists one folder holding `pnpm-shadow`,
  `README.md` and two licence files:
  no absolute path,
  no `..`,
  no link (`keep/release/tar-listing-alpha6-x86_64.txt`,
  `tar-listing-alpha6-aarch64.txt`).
  The alpha.6 x86_64 program differs from alpha.5's in hash (`keep/release/binary-hashes.txt`);
  the identity section of each says its own version
  (`keep/release/identity-section-of-each-binary.txt`);
  both x86_64 programs carry the same `rustc` (`20ddd0171`),
  `/lib64/ld-linux-x86-64.so.2` and the same highest glibc symbol version (`keep/release/binary-facts.txt`).
  The `README.md` inside each archive equals the README at its tag byte for byte
  (`keep/release/readme-in-each-archive-equals-readme-at-its-tag.txt`;
  the aarch64 archive's README too).
  The program the toolchain installed (the record `.cache/toolchain-launchers/pnpm-shadow.launch` of the repository
  names `.local/share/monochromatic-dev/toolchain/cargo-monochromatic-pnpm-shadow/current/pnpm-shadow`)
  is byte for byte the extracted x86_64 program
  (`keep/release/installed-program-by-launch-record.txt`),
  and the installed `--version` printed `pnpm-shadow 0.1.3-alpha.6` once
  (see "What was read";
  that output was not kept).
- The diff holds what the commits say.
  The only non-comment code change is `open_start_folder` (own record read,
  return before the open unless a folder;
  `keep/diff/crate-diff-without-doc-folder.diff`,
  the hunks of `start_name_directory.rs`);
  the open,
  the record read from the descriptor,
  the second `symlink_metadata` with the device and inode comparison,
  the owner check and the age rule are untouched.
  The rest is doc text,
  README sentences,
  test constants and the new control,
  line breaks,
  and the version.
  Two things the named commits do not say:
  the exit-code bullet of the README (see "What was read"),
  and the new control starts `/usr/bin/mkfifo` and `/usr/bin/touch` by absolute path.
- M1 of the alpha.5 read is answered.
  The pipe case (`keep/cases/a-the-pipe-case/`).
  Source first:
  the sweep reads the folder `monochromatic-shadow-start-names-<uid>` inside the first usable of `$XDG_RUNTIME_DIR`,
  `$TMPDIR`,
  `$HOME/.cache` and `/tmp`
  (`start_name_directory.rs:444` to `:453`,
  name at `:457`,
  first usable wins at `:458` to `:462`,
  `usable_root` at `:503` to `:531` requires an owner equal to the account and no group or other mode bits),
  and `sweep_abandoned` (`:583` to `:634`) acts on names starting `start-` (`:599`).
  The test-only override of the base (`:426` to `:439`) is compiled for tests only,
  so a release is steered by `XDG_RUNTIME_DIR`,
  which the fixture sets.
  A named pipe `start-444-0` (`mkfifo`),
  aged an hour with `touch --no-dereference`,
  an aged ordinary start folder `start-222-0` with a link,
  in a fixture base of mode 0700 under `keep/cases/a-the-pipe-case/`,
  and a compiled stand-in on `PATH`:
  - alpha.6 started once returned status 0 in 21 milliseconds with the stand-in's output `run task`,
    left the pipe a pipe (`release-alpha6/pipe-stat-after.txt`),
    removed the aged ordinary folder
    and made its own start folder (`release-alpha6/listing-after.txt`);
  - alpha.5 started once as the control was killed by the 30 second bound,
    status 124 in 30020 milliseconds,
    no output,
    the pipe still a pipe (`control-alpha5/start-with-the-pipe-present.status.txt`,
    `start-with-the-pipe-present.elapsed.txt`,
    `listing-after.txt`);
    the aged ordinary folder was removed and no start folder was made,
    which is consistent with a sweep that removed the ordinary folder and then blocked at the pipe
    before the start folder was made (reasoned from the listing;
    the alpha.5 read saw the same wait stop on the `openat` of the pipe under `strace`),
    so the arrangement reaches the pipe,
    and the two runs differ in the one thing under test;
  - the base is the fixture:
    the alpha.6 start folder is in the fixture base,
    and the record of the real fallback root `/tmp/monochromatic-shadow-start-names-1000` was read without opening it
    and last changed at 14:30:56,
    before the runs (`keep/cases/a-the-pipe-case/tmp-root-not-touched-by-these-runs.txt`).

  Afterwards both pipes were removed by literal path and then both fixture bases by literal path
  (`cleanup.txt`),
  and `ps` shows no program of mine left waiting
  (`ps-after-both-runs-before-cleanup.txt`,
  `ps-after-cleanup.txt`).
  This was one run of each arm,
  and the control's wait is the behaviour under test,
  so I did not repeat either.
  A real run has not met the state:
  the pipe has to be made by hand in a folder only the account or root can write.
- A link named like a start folder stays
  (`keep/cases/b-a-link-named-like-a-start-folder/`,
  in a fresh fixture base built the same way,
  because the pipe case's base was removed as the bound requires).
  A link `start-111-0` aged an hour,
  leading to a folder with two files (also aged),
  in the fixture base with an aged ordinary start folder,
  a fresh one and a folder not named like a start:
  after one start of alpha.6 (status 0,
  `run task`,
  no standard error) the link,
  the folder and both files are still there and the file hashes are equal
  (`release-alpha6/hashes-target-before.txt`,
  `hashes-target-after.txt`,
  `listing-root-after.txt`,
  `listing-target-after.txt`),
  the aged ordinary folder is gone (the sweep did act),
  and the fresh folder and the unrelated folder stay.
  The alpha.5 control does the same,
  so this holds in both and is no mend of this release.
- `--help` and `--version`
  (`keep/cases/c-help-and-version/`).
  By the absolute path of the extracted program:
  `pnpm-shadow 0.1.3-alpha.6` and the help text,
  status 0 each,
  nothing on standard error;
  the control prints `pnpm-shadow 0.1.3-alpha.5`.
  Started as `pnpm` (a fixture link) with a stand-in behind it,
  `--version` ends with `pnpm-shadow 0.1.3-alpha.6, shadowing pnpm at <the stand-in>`.
- The README sentences this release adds hold.
  `argv[0]` is `pnpm` whatever path the caller typed:
  a compiled stand-in that prints its usage printed `Usage: pnpm` for the absolute path of the link,
  the bare word and a relative path
  (`keep/cases/d-readme-claims-about-the-start-route/compiled/argv0-typed-*.stdout.txt`).
  A script `pnpm` is started by its own path with no start folder and no link
  (`.../script/listing-after.txt` holds no entry,
  the script printed its own path as `$0`).
  A compiled program leaves its start folder after a start that replaces the process
  (`.../compiled/listing-after.txt`).
  The `2` bullet's "eighth shadow start" matches `MAX_ARRIVAL_HOPS` of 8
  (`src/shadow_identity/arrival_marker.rs:129`);
  that is a reading of the constant,
  and no run reached the cap.
  "One of the nine files this crate carries byte for byte with the other three shadows" (`README.md:198`):
  the nine files under `src/shadow_identity.rs` and `src/shadow_identity/`,
  and `shadow_identity_tests.rs`,
  are one blob in the four crates at the tag
  (`keep/diff/shared-file-copies-across-the-four-crates.txt`).
- Answers to the alpha.5 read:
  M1 is answered by the code and the README sentence;
  L2 and L3 are answered by the README text of `7723fb6719`
  (the sentences read at the tag and the cases of `d-readme-claims-about-the-start-route`);
  L1 and L4 to L8 are not (see L4 under Low).

## Not checked

- Any build or test.
  The crate's own control `the_sweep_leaves_a_name_that_is_a_named_pipe_alone` was read whole
  (`keep/diff/crate-diff-without-doc-folder.diff`) and not run,
  so I cannot say it is red with the check removed,
  and the claim in its doc that it is red rests on the author.
  The control starts `/usr/bin/mkfifo` and `/usr/bin/touch`,
  which exist here;
  that it fails by name on a machine where they are elsewhere is reasoned from its assertions,
  not run.
- The aarch64 program:
  no run,
  there is no emulator here;
  hash,
  attestation,
  listing,
  and `readelf` facts only.
- The dry run that the session says preceded the release,
  and the logs of both workflow runs beyond their job conclusions.
- The installed program under a throwaway `HOME`:
  I ran its `--version` once in the real environment (see "What was read"),
  saved no output,
  and did not run it again;
  its bytes equal the extracted program's,
  which every fixture case ran.
- The race of L1 (a swap between the two reads).
- A start folder owned by another account (needs a second account),
  the fallback to the descriptor path when no start folder is usable (the last candidate is the real `/tmp`),
  and a candidate on a `noexec` mount.
- The launcher handshake through markers in `XDG_RUNTIME_DIR`,
  the cap of eight shadow starts,
  and a real `mpm-shadow` launcher:
  they need a chain of starts.
- Any real `pnpm`:
  every case used a stand-in,
  so what the shadow does with pnpm 12's own output is not read.
- The alpha.5 cases of refused starts
  (a missing interpreter,
  a loader,
  a descriptor shortage,
  and the other arms of `src/refused_start.rs`):
  the file is not in the diff,
  so I did not run them again.
- The README's "Checks" claims (`format:rust -- --check` exits 0,
  lint,
  nextest):
  building and testing are barred here.
- The crate's other `doc/` pages beyond the searches named in "What was read":
  records of past rounds,
  not re-read whole.
