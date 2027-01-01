# Second pass of `monochromatic-pnpm-shadow` 0.1.3-alpha.5, read on 2026-12-06

Unapproved and non-final.
Second pass by a Claude Sonnet reader,
the same vendor as the author:
not an independent review.
Only the owner declares a release read final or approved.
Every claim here carries the path under `keep/` or the file and line it rests on;
a claim I reasoned and did not run says so.
`keep/` is `~/temp/agent/pnpm-shadow-second-pass-read-of-0.1.3-alpha.5-2026-12-06/keep/`.
Nothing was written in the repository,
nothing was built,
and no test suite was run.

## What was read

- Tags:
  `monochromatic-pnpm-shadow-v0.1.3-alpha.4` is `ae6123d6a8`,
  `monochromatic-pnpm-shadow-v0.1.3-alpha.5` is `51f92cf18a`
  (a bot commit,
  parent `831a49ead4`,
  changing only the version in `Cargo.toml` and `Cargo.lock`).
  `git diff 51f92cf18a HEAD -- package/pnpm-shadow/cli` is empty (checked at `d7c280befe`),
  so every `path:line` here is the tag.
- Release assets:
  both archives and the checksum file of alpha.5,
  and the same three files of alpha.4 as the control
  (`keep/release/downloaded-release-assets-untrusted/` and
  `keep/release/control-alpha4-downloaded-release-assets-untrusted/`).
  The aarch64 archives got hash,
  attestation,
  listing and `file` only.
- The diff of the crate between the tags without `doc/`:
  35 files,
  10718 added,
  326 removed (`keep/git/diff-between-the-two-release-tags-without-doc.patch`,
  `keep/git/numstat.txt`).
  I read,
  whole at the tag or as a diff without comment lines:
  `Cargo.toml`,
  `Cargo.lock`,
  `mise.toml`,
  `src/lib.rs`,
  `src/lookup_skip.rs`,
  `src/passed_over_line.rs`,
  `src/real_binary.rs`,
  `src/refused_start.rs`,
  `src/shim.rs`,
  `src/shadow_identity.rs` and,
  under `src/shadow_identity/`,
  `start_name_directory.rs`,
  `launcher_chain.rs`,
  `vetted_program.rs`,
  `arrival_stops.rs` and `arrival_marker.rs`.
  The commits that touched each of those files are in `keep/git/commits-per-source-file.txt`.
  Of the test files I read the 85 removed lines (`keep/git/removed-lines-of-test-files-all.txt`) and looked up each
  removed test name and removed assertion at the tag:
  each is there,
  reformatted by `25f292e3c8`,
  or reworded to follow the changed line,
  and one test was renamed with stronger assertions
  (`a_chain_that_keeps_changing_names_stops_at_the_limit_with_the_cap_line`).
  I did not read the added test lines one by one:
  I scanned all added lines for `#[ignore]`,
  `todo!`,
  `unimplemented!`,
  `dbg!`,
  `set_var`,
  `remove_dir_all`,
  `set_current_dir`,
  a `/tmp` path and a hard-coded home,
  and found none
  (`keep/git/added-lines-all.txt`);
  73 `#[test]` attributes are added,
  and the one `unsafe` is `euidaccess`.
- The README at the tag,
  whole (`keep/release/README-at-tag-alpha5.md`;
  equal byte for byte to the README inside both alpha.5 archives and to the working tree).
- The six documents of the crate's `doc/` that the range added or changed,
  whole:
  `a-candidate-whose-identity-cannot-be-read-is-no-verdict.md`,
  `the-arrival-stop-line-names-the-program-and-the-programs-on-path.md`,
  `the-line-for-no-real-pnpm-names-each-entry-it-passed-over.md`,
  `the-line-when-the-interpreter-or-loader-is-missing-names-the-file-and-what-is-missing.md`,
  `the-stop-at-the-cap-names-the-tool-the-count-and-the-way-out.md` and
  `the-three-parts-of-a-refused-start-name-the-repair-and-the-status.md`.
  Their test names,
  commit hashes and `src`/`tests` paths were looked up at the tag
  (`keep/git/doc-identifier-check.txt`).
  The two older reads of alpha.3 and alpha.4 are records and were read only where the README or a finding cites them.
- The built program:
  the extracted x86_64 `pnpm-shadow` of alpha.5 against the extracted x86_64 alpha.4 as control,
  each arm in its own fresh fixture of a throwaway `HOME`,
  runtime folder,
  temporary folder and working folder
  (`keep/cases/<case>/<arm>/`).
  Environment:
  at most the four fixture variables `HOME`,
  `XDG_RUNTIME_DIR`,
  `TMPDIR` and `PATH`.
  The program was started by the absolute path of a link in the fixture,
  in a `systemd-run --user --scope` with a task limit and a 30 second bound per run;
  `h5` ran copies of the extracted program at modes `0100` and `0500`;
  some runs went through `prlimit`,
  one through `strace`,
  and one through `bash` and `env` (the `PATH` bytes).
  Driver:
  `keep/tools/run-release-cases.ts`.
  Stand-ins for the real `pnpm` only;
  no real `pnpm` was started.

Are the five commits named by the session all that the release carries?
No.
`git merge-base --is-ancestor` finds all five (`ddae803b9b`,
`1baabf00c6`,
`6e045c3879`,
`686c3e7891`,
`8335bf54fd`) in `51f92cf18a` and in none of alpha.4 (`keep/git/the-five-named-commits-ancestry.txt`).
Alpha.4 was cut at 2026-12-01T04:34 (-05:00).
The range holds 66 non-merge commits that change a file of the crate,
from `51752cd0aa` (2026-12-01T04:59:40-05:00) to the release commit
(`keep/git/crate-nonmerge-commits-touching-the-crate.txt`;
with merges,
`keep/git/crate-commits-between-the-release-commits.txt`).
The others are the mends of the alpha.4 read and the rounds after it:
the start folder passed over when it is not the account's own (`20f3721434`,
`f0d3e5460a`),
`PATH` read as operating-system text (`fd5422219f`),
the line for no real pnpm naming every entry passed over (`7485b81283`),
the stop at the cap naming the tool,
the count and the way out (`8be9756165`),
the stop line escaping names (`51752cd0aa`),
the stop line saying when the stopped copy cannot read its own file (`72a3d68384`),
the `format:rust` task (`6ecfa07cf6`),
the daily lock update (`1d9784d16b`,
which moved the `anstream` family of crates in `Cargo.lock`),
and tests that stop any test reading the account's own folders (`801921c144`,
`82e414dabe`,
`b336f40ed5`).
The five named commits are the work of 2026-12-06 only.

## High

None.
No state I ran makes a normal `pnpm` command start a program other than the one the lookup chose,
or fail to end,
or send a person the wrong way,
apart from what is listed under Medium and Low.

## Medium

### M1. A named pipe called `start-*` in the start-name folder hangs every compiled start, with no output

What is wrong.
`open_start_folder` (`src/shadow_identity/start_name_directory.rs:658`) opens each entry named `start-*` with
`fs::File::open` before it looks at what the entry is,
and the open has no `O_NONBLOCK`,
`O_NOFOLLOW` or `O_DIRECTORY`.
Opening a pipe for reading blocks until a writer comes,
so the sweep that every compiled start runs (`StartName::make`,
`sweep_abandoned`) never returns.
Alpha.4 read `symlink_metadata` and `is_dir` first and never opened a non-folder
(`keep/git/start_name_directory-at-alpha4.rs:493-501`).
`20f3721434` opened with `O_NOFOLLOW | O_DIRECTORY`;
`f0d3e5460a` took the flags out to avoid a crate the four shadows do not share;
`31e5fd7708` added a comparison of the entry's own record after the open,
which cannot help a blocked open.
`libc` is a direct dependency of this crate now anyway (`Cargo.toml:67`).
The file's own comment cites the owner rule "nothing waits without end" for its bounds
(`start_name_directory.rs:77-80`).

Evidence.
A pipe `start-444-0` made by `mkfifo` in the start-name folder of the runtime folder,
a compiled stand-in on `PATH`
(`keep/cases/j-sweep-meets-a-named-pipe-named-like-a-start-folder/`):

- alpha.5 was killed by the 30 second bound,
  `signal=SIGKILL`;
  `elapsed.txt` says 30031 milliseconds
  (`alpha5/start-with-a-pipe-in-the-root.status.txt`,
  `alpha5/elapsed.txt`);
- alpha.4 ended status 0 in 35 milliseconds with the stand-in's own output (`alpha4/elapsed.txt`);
- `strace` of alpha.5 ends on `openat(".../start-444-0", O_RDONLY|O_CLOEXEC` with no result
  (`alpha5/strace-openat.txt`,
  last line);
- the same arrangement without the pipe ends status 0 with the stand-in's output and sweeps
  (`keep/cases/d2-start-folder-sweep-with-a-compiled-stand-in/alpha5/`).

What a person loses.
Every `pnpm` command of that account that reaches a compiled real `pnpm` stops and prints nothing,
until someone finds and removes the entry.
The state needs the account's own process to make a pipe,
or a link to one,
with a `start-` name in a folder only that account may enter,
so no real run is known to have met it.
`start_name_directory.rs` is the same blob (`f94f48d7`) in all four shadow crates at `HEAD`,
so `cargo-shadow`,
`mpm-shadow` and `search-shadow` share the state (reasoned,
not run).
Size of the repair:
one sentence,
check the entry's type with `symlink_metadata` before opening,
or open with the three flags.

## Low

### L1. The line for a missing interpreter says the interpreter is not there when it is there and broken

What is wrong.
`the_words_of_a_start_the_kernel_could_not_find` (`src/refused_start.rs:513`,
text at `:583`) reads the first line of the file and,
when it starts with `#!`,
says "the interpreter its first line names is not there" and advises "name an interpreter that is there on that line".
`ENOENT` also comes back when the interpreter exists and is itself a script naming a missing interpreter,
or a program whose loader is missing.
The crate's record knows the first of these,
in lines 124 to 130 of `doc/the-line-when-the-interpreter-or-loader-is-missing-names-the-file-and-what-is-missing.md`,
and argues that the sentence "does not claim that the interpreter file is the one missing",
which the printed words do claim;
the record does not mention the second.

Evidence.
A script whose first line names an existing executable that is itself broken,
at the `run task` site:
`keep/cases/h1-interpreter-is-there-but-is-a-script-whose-own-interpreter-is-missing/alpha5/refused-exec.stderr.txt`
and `keep/cases/h2-interpreter-is-there-but-is-a-program-whose-loader-is-missing/alpha5/refused-exec.stderr.txt`
print that sentence for a first line that names a file that exists.
Alpha.4 printed only `No such file or directory (os error 2)` there,
so the sentence is the release's.

What a person loses.
A pointer to the wrong file.
The first line is quoted,
so the person can see it,
but the advice does not fit.
The exit status and the "nothing of pnpm ran" line are right.
No real run is known to have met it.
That the common `#!/usr/bin/env node` shape does not reach it,
because `env` exists and answers for itself,
is my reasoning and was not run.

### L2. The README says "every" start goes through the link, and that `argv[0]` is the name the caller used

What is wrong.
`README.md:144-147` says the program is started "the way every shadow of this family starts one":
through a link,
in a folder made for the start.
The code does that only for a readable compiled program with no launcher record
(`src/shadow_identity/vetted_program.rs`,
`through_descriptor`).
`README.md:155-156` says `argv[0]` "is the name the caller used",
but the started program is always told `pnpm`.
Both are finding L4 of the alpha.4 read (`doc/second-pass-read-of-0.1.3-alpha.4-of-2026-12-01.md:200-213`),
and neither is mended in alpha.5.

Evidence.
With a script stand-in no start folder and no link are made,
and the abandoned folder is not swept
(`keep/cases/d-start-folder-sweep-leaves-a-link-alone/alpha5/listing-before.txt` equals `listing-after.txt`).
With a compiled stand-in a folder and a link appear
(`keep/cases/d2-start-folder-sweep-with-a-compiled-stand-in/alpha5/listing-after.txt`).
A compiled stand-in told to print its usage shows `Usage: pnpm` whether the caller typed the absolute path of the link
or the bare word (`keep/cases/m1-what-the-started-program-is-told-its-own-name-is/alpha5/`,
two `.stdout.txt` files).

What a person loses.
A reader who installs `pnpm` as a script gets another route than the one described,
and a caller that typed a path does not see that path in the program's own messages.
Neither loses work.
The real `pnpm` on this machine is a compiled program (`/usr/bin/pnpm`,
`file`),
so a run here takes the described route;
I did not check how common the script form is,
so whether a real run has met the script state is not known.

### L3. The `2` bullet of the README's exit codes still says the cap is about changing names

What is wrong.
`README.md:226-228` says status `2` comes "at the eighth start of a chain that keeps changing names".
`8be9756165` changed the printed line to
"this chain of starts has made as many shadow starts as one chain of starts may"
(`src/shadow_identity/arrival_stops.rs`;
the commits of that file are in `keep/git/commits-per-source-file.txt`),
and `README.md:571-572` says the chain "has already made eight shadow starts".

What a person loses.
A reader who matches the exit code to the README looks for a rename that never happened.
Read from two places in one file;
no run needed,
so no real run has met it beyond a reader.

### L4. Docs and comments name functions, a type, a test and line numbers that the tag no longer has

What is wrong.
`doc/the-three-parts-of-a-refused-start-name-the-repair-and-the-status.md:77-81` says a refusal of the check travels as
its own type `AStartTheCheckRefused`,
"read by `the_checks_refusal`",
and that `into_error` takes the program;
its line 211 names the control `the_refusal_a_start_carries_is_the_message_built_for_it`.
`doc/the-line-when-the-interpreter-or-loader-is-missing-names-the-file-and-what-is-missing.md:97` and `:103` name
`into_error` (`src/refused_start.rs`) as a function that keeps the error's kind,
and its line 113 says `describe_refused_start` "keeps its signature and its test".
`grep` over `src/` and `tests/` at the tag finds none of the three names or the test name;
the code has `StartRefusal::RefusedByTheCheck`,
`describe_start_refusal` and `describe_failed_start`,
`describe_refused_start` now takes a `&VetRefusal`,
and the control is
`a_start_the_check_refused_and_a_start_the_system_refused_are_told_apart` (`f6346ebd59` made the change).
`doc/a-candidate-whose-identity-cannot-be-read-is-no-verdict.md` holds,
in its section "What holds each sentence of the README" and elsewhere,
`path:line` references that were true at its base:
`launcher_chain.rs:75` to `:80` (the `File::open` is at `:134` now),
`shim.rs:430` to `:442` (the vet and `exec` are at `:525` to `:539` now),
`shim.rs:186` and `:199` (`:209` and `:226`),
`real_binary.rs:203` and `:208`
(a comment of the new `find_in_path`),
and `vetted_program.rs:170` (`:173`);
its quoted `if shadow_behind(&candidate).is_some() { continue; }` is no longer the code either.
The doc says "at this base" for some of them and for the rest does not.
`src/real_binary.rs:120-121` says `find_in_path` "takes three borrowed inputs";
the signature takes four (`name`,
`path_variable`,
`own`,
`skip`),
as the pseudocode in the same TSDoc lists.
A note,
not a defect:
`README.md:813` says the reformat commit holds "73 hunks";
`git show 25f292e3c8` shows 61 at git's default context and 73 with one line of context.

What a person loses.
Time:
a reader who searches for the names or opens the lines finds something else.
No effect on a run;
a reader meets it,
and no run does.

### L5. The README's Cost section still predates the start-name folder

`README.md:770-785` is measured 2026-11-01 and has no figure for the folder,
link and sweep that every compiled start now pays (finding L3 of the alpha.4 read,
not mended).
`README.md:186-188` points to the search shadow's measurements,
none of which is `pnpm`.
A reader of Cost who wants what the shadow adds to a start gets a figure older than the part that now adds to it.
I did not measure the cost,
so this is a statement about the text;
a reader meets it,
no run does.

### L6. The glibc floor is not stated, and the lock maps `musl` keys to the `gnu` archives

Every alpha.5 and alpha.4 binary needs symbols up to `GLIBC_2.39` and names the glibc loader
(`keep/release/glibc-requirement-of-each-binary.txt`,
`keep/release/file-kind-of-each-binary.txt`).
The release body says only "Linux only (x86_64 and aarch64 gnu)",
and the README names no floor.
The lock row maps `linux-x64-musl` and `linux-arm64-musl` to the same `gnu` archives
(`keep/release/lock-row-cargo-monochromatic-pnpm-shadow-at-HEAD.json`).
A person on a distribution older than glibc 2.39,
or on `musl`,
who installs from the lock would get the loader's error before the shadow can say anything;
that consequence is reasoned from the files and was not run.
Unchanged from alpha.4,
so not new in this release;
no real run is known to have met it.

### L7. A unit test includes a file of another crate, so `cargo test` of the packaged crate cannot compile

`src/shadow_identity_tests.rs:1714-1716` uses `include_str!("../../../mpm-shadow/cli/doc/...")`.
`Cargo.toml` `include` ships `src/**/*.rs` only,
so that path does not exist in a packaged copy
(finding L8 of the alpha.4 read,
not mended;
reasoned from the two files,
not run).
Alpha labels are not published to crates.io,
so no one has met it.

### L8. Nothing records what alpha.5 changes beyond five commits

The GitHub release body is one generic sentence with a doubled full stop (`keep/release/release-body-alpha5.txt`),
the release commit subject names four changes,
and the lock commit `3f67c49979` names five commits as what the release "carries".
The range holds 66 non-merge commits (see What was read).
A person choosing between alpha.4 and alpha.5 cannot learn from the release that the start folder is now owner-checked,
that `PATH` is read as operating-system text,
or that the cap stop line changed.
The release is not marked a pre-release (`isPrerelease` false,
as for alpha.4 in `keep/release/release-view-alpha4.json`),
and `releases/latest` answers with alpha.5
(`keep/release/releases-latest-answer.json`,
`keep/release/release-view-alpha5.json`).
A reader meets the missing notes;
no run does.

## What holds

- Assets.
  `sha256sum --check` prints `OK` for both alpha.5 archives and ends 0 (`keep/release/sha256sum-check-alpha5.out`),
  and the same for alpha.4 (`keep/release/sha256sum-check-alpha4.out`).
  For each archive the computed hash,
  the checksum file,
  the API `digest` and both lock keys of its architecture are equal,
  and the lock URLs equal the release asset URLs (`keep/release/four-sources-agree.txt`).
  `gh attestation verify --repo Aquaticats/Monochromatic` exits 0 for both architectures
  (`keep/release/attestation/alpha5-x86_64-verify.json`,
  `alpha5-aarch64-verify.json`),
  and so does the strict form with `--signer-workflow` of `cargo-publish.yml`,
  `--source-digest 51f92cf18a3a85d9da93e9121857ab3b96a32a3e` and `--source-ref refs/heads/main`
  (`alpha5-x86_64-verify-strict.json`,
  `alpha5-aarch64-verify-strict.json` and their `.status` files;
  the first strict run's `.out` files are empty,
  since the command prints nothing on success).
  The certificate says:
  source commit `51f92cf18a`,
  signer `cargo-publish.yml@refs/heads/main`,
  run `47676592640`,
  trigger `workflow_dispatch`,
  runner `github-hosted`,
  predicate `https://slsa.dev/provenance/v1`
  (`alpha5-x86_64-verify-summary.json`,
  `alpha5-aarch64-verify-summary.json`).
  Runs `47676450709` and `47676592640` ended `success`,
  with the `ps-build-binary` jobs of both targets
  (`keep/release/runs/`);
  the crates.io steps were skipped,
  as the release body says.
  Each archive lists one folder holding `pnpm-shadow`,
  `README.md` and two licence files:
  no absolute path,
  no `..`,
  no link (`keep/release/tar-listing-alpha5.txt`).
  The four binaries differ in hash (`keep/release/binary-hashes.txt`),
  and the extracted x86_64 program prints `pnpm-shadow 0.1.3-alpha.5` for `--version`.
- Lock row.
  `cargo:monochromatic-pnpm-shadow` is `0.1.3-alpha.5` in `toolchain.lock.json` (commit `3f67c49979`),
  with route `archive`,
  tag prefix `monochromatic-pnpm-shadow-v`,
  and the link `pnpm-shadow` to `pnpm`.
- The diff holds what the commits say.
  Every non-comment hunk I read belongs to a commit of the range
  (`keep/git/commits-per-source-file.txt`):
  `lookup_skip.rs` and `passed_over_line.rs` to `5e04cc031d` and `7485b81283`,
  `refused_start.rs` and `shim.rs` to `2cd2b72acc`,
  `9d46a0fdc1` and `f6346ebd59`,
  `launcher_chain.rs` to `e7740b32f2`,
  `start_name_directory.rs` to `20f3721434`,
  `f0d3e5460a` and `31e5fd7708`,
  `arrival_stops.rs` and `arrival_marker.rs` to `8be9756165`,
  `51752cd0aa` and `72a3d68384`,
  `Cargo.toml` and `mise.toml` to the `libc` and `format:rust` commits.
  Two things the five named commits do not say.
  The `Cargo.lock` moves of `anstream`,
  `anstyle`,
  `anstyle-parse`,
  `anstyle-query`,
  `anstyle-wincon` and `colorchoice` come from `1d9784d16b` (patch versions,
  no change of the crate's source).
  The compiler differs:
  the rustc inside the alpha.4 binary is `0ef1bc3860`,
  inside alpha.5 `20ddd01716`
  (`keep/release/build-toolchain-of-each-x86_64-binary.txt`),
  because `crate-release.yml` now installs the lock's nightly through `.github/actions/rust-toolchain-setup`
  instead of the floating one.
  The `path` dependency `catalog-specifier/core-rust` did not change between the tags.
- The four copies are one:
  `src/shadow_identity.rs` with its eight parts,
  `src/shadow_identity_tests.rs` and
  `tests/shadow_identity_copies.rs` have the same blob in all four shadow crates at `HEAD`.
- Check 3,
  alpha.5 against the alpha.4 control,
  outputs under `keep/cases/`:
  - (a) Each of these prints the three parts and ends `126` at both start sites (`run task` and `--version`):
    a script with a missing interpreter (`a1-...`),
    a program with a missing loader (`a2-...`),
    a program held open for writing
    (`a3-...`,
    `Text file busy`;
    the same command runs the stand-in once the write ends),
    an interpreter this account may not run (`a4-...`;
    `chmod u+x` on it makes the command run it,
    status 0),
    and a program this shadow may not read (`a5-...` and `a5b-...`,
    mode `0111`;
    `chmod u+r` makes the next line name the loader).
    A first line that cannot be read for a system reason prints the three parts at the `run task` site only
    (`a6-...`,
    `prlimit --nofile=4`:
    "reading its first line answered Too many open files (os error 24)");
    at the `--version` site limits 4 and 5 printed the interpreter line instead (`a6b-...`).
    The what-to-do and exit-status lines equal the README's measured blocks at `README.md:319-321` and `:333-335`.
    Alpha.4 prints one line,
    the system's own words,
    in every one of these.
  - (b) `PATH` of the link,
    a file of mode `0010`,
    a stand-in:
    alpha.5 runs the stand-in (nothing on standard error;
    `--version` prints the notice),
    alpha.4 ends `126` with `Permission denied` (`b-pnpm-this-account-may-not-run-is-passed-over/`).
    Without the stand-in alpha.5 ends `127` and names the masked entry with the `chmod +x` sentence.
  - (c) A script whose interpreter is missing names it,
    as the quoted first line,
    in `a1-...`.
  - (d) A real abandoned start folder is removed,
    a link named like one is left alone together with the files in the folder it leads to,
    and a young folder and an unrelated folder stay
    (`d2-start-folder-sweep-with-a-compiled-stand-in/`).
    The control is not red:
    alpha.4 leaves the link alone as well,
    because its sweep read `symlink_metadata` first.
    `686c3e7891` mends a regression that `f0d3e5460a` brought in after alpha.4 and before alpha.5
    (2026-12-01T05:56 and 2026-12-06T11:08),
    so a person moving from alpha.4 sees no change here,
    and I cannot show the intermediate state red:
    no released binary of it exists.
    A child start (`--version`) removes its own folder and an exec start leaves one,
    as the README says (`k1-...`).
  - (e) A relative launch record is read in its folder:
    alpha.5 skips the launcher and runs the stand-in,
    alpha.4 starts the launcher (`launcher-was-started`);
    the same with `../name`;
    with an absolute `real` both skip (`e-relative-launch-record/`).
  - (f) `--version` and `--help` of the program under its own name print `pnpm-shadow 0.1.3-alpha.5` and the help text,
    and an argument it does not know ends `2` (`f-version-and-help/`).
    Under the name `pnpm`,
    with a stand-in that succeeds,
    `--version`,
    `-v`,
    `--help`,
    `-h` and `help` add the notice line or section,
    and `install --help` and `--version extra` add nothing
    (`f-version-and-help/alpha5/shadow-help.stdout.txt` for `--help`;
    `f2-...` for the others).
  - Also.
    The README's block for no real pnpm is reproduced for a dangling link,
    a folder,
    a pipe,
    an empty entry and a name holding a newline,
    which is shown as `\n` on one line (`g2-...`).
    `PATH` not set ends `127` with the README's sentence (`g-...`).
    A `PATH` entry of bytes `0xFF 0xFE` no longer hides the real tool (`i1-...`).
    An execute-only copy of the shadow ends `2` with the sentence about its own file that the release adds,
    and a readable copy is skipped (`h5-...`).
    The catalog warning for `"zod": "^4.6.7"` is the same in both arms (`n1-...`).
    The README's rules for which commands scan hold in both arms:
    `install --help` and `--filter install list` say nothing,
    `add` from a folder inside the workspace and `recursive install` warn and name `package.json5` by its file name,
    and `install` outside any workspace says nothing (`n2-...`).
- The docs.
  The refused-start doc's "What is not covered" holds:
  an executable text file named `pnpm` is run through `/bin/sh`
  and the shadow prints nothing of its own (`h4-...`,
  standard output `never-ran`,
  status 0,
  both arms).
  Every commit hash the six documents cite exists,
  and every test name they cite exists at the tag except the ones
  named in L4 and two that belong to `search-shadow`'s own tests (`keep/git/doc-identifier-check.txt`).
- The README's repository paths all exist at the tag (`keep/release/readme-path-like-tokens.txt`).
- Nothing real was touched.
  The real start-name folders held no link named `pnpm` before the first run and none after the last
  (`keep/cases/real-start-folders-before-the-first-run.txt`,
  `keep/cases/real-start-folders-after-the-last-run.txt`);
  the entries that appeared in between are links named `cargo`,
  made by other sessions' `cargo` shadow.
  No process of mine was left with a working folder in `keep/`.

## Not checked

- Four arms of the refused-start sentence that no fixture reaches,
  as `README.md:344-358` says:
  a program that is or leads to a shadow (only a swap between the search and the start),
  a program that went between the search and the check (a race),
  a file the check may not open even by path alone (the lookup passes such a candidate over first),
  and an answer no arm names at the check's open
  (a descriptor shortage there stops the dynamic loader first:
  `a6-.../alpha5/nofile-limit-3.stderr.txt`).
  I read their sentences in `src/refused_start.rs`;
  I did not see the real binary print them.
- The aarch64 program:
  no run,
  there is no emulator here;
  hash,
  attestation,
  listing and `file` only.
- The cap of eight shadow starts and a marker naming another tool (`MONOCHROMATIC_SHADOW_STARTED_BY`):
  they need a chain of starts,
  which is this family's recorded ring,
  and the crate's tests for them were not run.
- A start folder owned by another account (needs a second account),
  the fallback to the descriptor path when no start folder is usable (the last candidate is the real `/tmp`),
  and a candidate on a `noexec` mount (needs a mount).
- The launcher handshake through markers in `XDG_RUNTIME_DIR`,
  and a real `mpm-shadow` launcher.
- Any real `pnpm`:
  every case used a stand-in,
  so what the shadow does with pnpm 12's own output is not read.
- The README's "Checks" claims (`format:rust -- --check` exits 0,
  lint,
  nextest):
  building and testing are barred here.
- The added test lines (7354 of the 10718 added lines,
  by `keep/git/numstat.txt`) beyond the scan for constructs,
  and the older two reads of alpha.3 and alpha.4 as documents.
