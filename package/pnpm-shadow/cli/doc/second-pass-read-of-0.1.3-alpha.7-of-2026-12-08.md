# Second pass of `monochromatic-pnpm-shadow` 0.1.3-alpha.7, read on 2026-12-08T04:06:49-05:00

Status:
unapproved and non-final.
A second pass by a Claude model (Sonnet),
the same vendor as the agents that wrote and merged the rounds,
and not an independent review.
Only the owner declares completion.
Nothing was run:
no program of the crate or of its release was built,
tested,
linted or started,
no file of the repository was changed and nothing was committed
(two read-only programs that were run are named in "What was read").
Every sentence about what the program prints is read from source and says so.
My notes are in `~/temp/agent/pnpm-shadow-second-pass-read-of-0.1.3-alpha.7-2026-12-08/`,
and they expire a day after their last change.

High is a person who loses work or is misled into a wrong action.
Medium is a wrong or missing message,
or a claim nothing proves.
Low is wording,
or a gap no run has met.

## What was read

- The two release commits.
  `monochromatic-pnpm-shadow-v0.1.3-alpha.6` is `c89645c90c` (2026-12-06T19:11:20Z),
  `monochromatic-pnpm-shadow-v0.1.3-alpha.7` is `e9ac8bf2e3` (2026-12-08T08:11:12Z);
  both tags resolve to those commits by `git rev-parse`.
  `gh release view` gives the release as published 2026-12-08T08:13:51Z,
  not a prerelease,
  with the two Linux archives and the checksum file.
- The diff of the crate folder between the tags:
  7 files,
  852 insertions and 27 deletions,
  of which 520 insertions are the page of the read before mine.
  Without `doc/`:
  6 files,
  332 insertions and 27 deletions
  (`git diff --numstat`:
  `Cargo.lock` 9 and 9,
  `Cargo.toml` 2 and 2,
  `README.md` 24 and 1,
  `start_name_directory.rs` 3 and 3,
  `vetted_program.rs` 1 and 1,
  `shadow_identity_tests.rs` 293 and 11).
  I read whole every hunk of `Cargo.toml`,
  `Cargo.lock`,
  `README.md` and the two `src/` files,
  and the 349-line diff of `src/shadow_identity_tests.rs`.
  The crate at `HEAD` (`76f7e7f956`) is the crate at the tag:
  `git diff --stat monochromatic-pnpm-shadow-v0.1.3-alpha.7 HEAD` is empty for the crate folder,
  so every `path:line` here is the tag.
- Sources read at the tag.
  Whole:
  `src/refused_start.rs`.
  By range:
  `src/shim.rs` 100 to 599,
  `src/main.rs` 45 to 69,
  `src/shadow_identity/vetted_program.rs` 170 to 338,
  `src/shadow_identity/start_name_directory.rs` 440 to 535 and 636 to 725,
  `src/shadow_identity/launcher_chain.rs` 36 to 100,
  `src/refused_start_tests.rs` 255 to 345 and 520 to 620 (the rest by `rg` over test names and assertions),
  `tests/what_a_refused_start_says.rs` 1 to 534,
  `tests/the_line_when_the_interpreter_is_missing.rs` 556 to 846 (comment lines left out),
  `.github/workflows/cargo-publish.yml` 1608 to 1634,
  `.github/workflows/push-checks.yml` 312 to 330,
  `doc/decision/container-base-distro.md` 80 to 135,
  and the glibc control of mpm-shadow,
  whole without its comment lines:
  `package/mpm-shadow/cli/tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs`.
  The page of the read before mine (`doc/second-pass-read-of-0.1.3-alpha.6-of-2026-12-06.md`) whole,
  and the page before that one by its headings and the two findings I needed.
- The record this crate keeps is the merges.
  `git log --first-parent` over the crate folder between the tags lists:
  `e9ac8bf2e3`,
  `9d9c8710a6`,
  `635bdf0b00`,
  `89d994bc0f`,
  `769d8a5cd4`,
  `be3c0a7270`,
  `f6bba904c7`,
  `1944639193`,
  `6a372fdb37`.
  I read the full messages of `769d8a5cd4`,
  `89d994bc0f` and `e9ac8bf2e3`,
  and ran `git blame -s` at the tag on each changed README,
  doc and `Cargo.toml` line to name the commit that wrote it.
- Searches,
  each with a positive control where it came back empty.
  `rg -n 'glibc|musl'` over `src` and `tests` of this crate:
  no hit (control:
  `rg -c glibc README.md` hits).
  `rg -n '#\[path|include_bytes|include!\('` over `src`:
  no hit (control:
  the same pattern over `tests` hits `tests/what_a_refused_start_says.rs:28`).
  `rg -n 'include_str'` over `src`:
  the two calls are `src/shadow_identity_tests.rs:2027` and `:2280`,
  and no other file of the crate holds one.
  `rg -n 'stopped after|keeps leading back|MAX_HOPS' src tests`:
  `MAX_HOPS` hits in `src/guard.rs:49` and `src/shim.rs`,
  and `stopped after` only at `src/shim.rs:363`.
  `rg -n 'RefusedByTheCheck|LeadsToShadow|NotOpened|describe_refused_start|describe_start_refusal|run_program\('`
  over `src/*_tests.rs` and `tests`:
  only unit tests in `src/refused_start_tests.rs`,
  `src/shim_tests.rs` and `src/shadow_identity_tests.rs`;
  `run_shim` is named only in `src/main.rs:24` and `:58`.
- Programs other than `git`,
  `rg`,
  `sed` and `awk` that I ran,
  so that "nothing was run" is exact.
  `gh release view monochromatic-pnpm-shadow-v0.1.3-alpha.7 --repo Aquaticats/Monochromatic`
  with `--json tagName,publishedAt,isPrerelease,body,assets`,
  a read of GitHub's metadata for the release.
  Several `node --input-type=module-typescript -e` one-liners that parse text:
  the pnpm-shadow row of `toolchain.lock.json` at the two tags,
  at `HEAD` and at each lock commit between the tags (from `git show`),
  and `Cargo.lock` of the crate.
  No program of the repository,
  no release archive and no installed program was started.
  One `git diff` run from inside the package folder was refused by the repository's git wrapper (`require-root`)
  and was run again from the repository root.

## High

None.
No state I read makes a normal `pnpm` command start a program other than the one the lookup chose,
fail to end,
or send a person the wrong way.

## Medium

None.
I looked for a wrong message and for a claim nothing proves.
The findings that came nearest are `L-1`,
`L-4` and `L-8`,
and they are Low because no record shows a run that met their states and nothing a person runs differs.

## Low

### L-1: The check's refusal printed at the two start sites has no run through the sites

What a person meets.
When the start check refuses the program the lookup just chose
(a shadow,
or a program that could not be opened),
the exec site prints `describe_refused_start` and returns 126 (`src/shim.rs:532` to `:533`),
and the spawn site gets the same shape from `run_program` (`src/shim.rs:216` to `:218`)
and prints `describe_start_refusal` (`:595` to `:596`).
The words are held by unit controls on the builder only:
`a_refused_start_that_is_a_shadow_says_which_shadow_it_found` (`src/refused_start_tests.rs:150`),
`a_refused_start_that_could_not_be_opened_keeps_the_systems_own_answer_and_its_kind` (`:196`),
`a_stand_in_for_a_file_this_account_may_not_open_says_to_let_it_search_and_read` (`:411`)
and `a_start_the_check_refused_and_a_start_the_system_refused_are_told_apart` (`:538`).
No test calls `run_shim` (named only in `src/main.rs`),
and the one test of a failing `run_program` asserts `is_err()` and nothing about the shape or the words
(`src/shim_tests.rs:106` to `:110`).
The binary-level controls all reach the system's refusal.
Release context:
`89d994bc0f` is a round of `search-shadow`,
and its branch name says the refused start's parts are pinned by their words on every start path of that crate.
The doc of its new control says the check's arms there "had no run of their own"
(`package/search-shadow/cli/tests/shim.rs`,
function `a_start_check_refusal_prints_the_three_parts_through_both_child_paths`).
For this crate the merge changes one doc word (`src/shadow_identity/vetted_program.rs:242`,
written by `0a2e13b57d`) and nothing else,
so the gap is the one the search-shadow round closed in its own crate,
and it predates this release.

Has a real run met it.
No record I found does:
the state needs the open of the chosen program to fail between the lookup and the start
(a race,
or a shortage of descriptors,
`src/shadow_identity/vetted_program.rs:201` to `:205`).

What is lost.
Nothing today:
the sites read right (`src/shim.rs:532` to `:533`,
`:595` to `:596`).
If an edit made a site print another builder's text or end with another status,
no test would fail,
and a person would meet a refused start with the wrong repair or status.

### L-2: Two arms of the first-line read have no control, and two arms are pinned at the exec site only

In `src/refused_start.rs` the arm for a first-line read that fails with `NotFound` after the probe
(`:550` to `:552`) has no test of any kind.
The arm for a first-line read that fails for a reason other than a denied read (`:665`) has none either;
its shared repair (`what_to_do_about_a_system_answer`) is held by the `EMFILE` unit control at
`src/refused_start_tests.rs:467`,
which reaches the repair through another arm.
The denied-read arm (`:661`) and the loader arm (`:601`) are held by binary controls that run the exec site only:
`a_pnpm_this_shadow_may_not_read_is_told_how_the_next_line_names_what_is_missing`
(`tests/what_a_refused_start_says.rs:471`) and `a_program_whose_loader_is_missing_is_named_as_a_file_that_exists`
(`tests/the_line_when_the_interpreter_is_missing.rs:722`).
Both sites call the same builders,
and the spawn site is run for the busy,
denied and script arms,
so a break specific to the spawn site's use of these two arms is what no run would show.
No record shows a run that met either missing arm (a file that vanishes in microseconds,
an input/output error),
and what is lost is a pin,
not a message a person has read.

### L-3: The loop guard's stop line has no control and does not say what status 126 means

`src/shim.rs:361` to `:367` ends a start with one line that begins `pnpm-shadow: stopped after `,
names the hops and the entries tried,
and returns `EXEC_FAILED_EXIT_CODE` (126).
`rg 'stopped after'` over the crate's `src`,
`tests` and `doc` hits only `src/shim.rs:363`,
and `README.md:785` says only that "a hard limit of eight hops stops anything else with a message".
The part of the refused start that explains 126 (the one beginning `pnpm-shadow: exit status: `) is not printed here.
The arrival stop (`src/shim.rs:322` to `:340`) runs first and the README calls the guard "older" (`README.md:759`),
so reaching the guard's cap needs a ring the arrival marker does not see;
no record I found met it.
What is lost is the pin on the words and the explanation of the status,
for a state nobody has met.
No page in the crate's `doc/` names this line (`rg` for its first words over `doc/` is empty);
the pages that mention hops discuss the arrival cap.

### L-4: The start control's page half now reads a constant in the same file

`the_sentence_beside_the_bounds_quotes_no_marker_the_recorded_run_could_not_have_printed`
(`src/shadow_identity_tests.rs:2012`) now takes `record` from `THE_RECORDED_RUN_SAID` (`:1979`,
read at `:2028`).
Its three assertions about the record (`:2071`,
`:2086`,
`:2090`) are about that constant,
so they fail only if the constant is edited.
The page the constant copies is read by no run:
lines 416 to 420 of `package/mpm-shadow/cli/doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`.
The control's own comment says a record edited without the sentence beside it would leave the figure
resting on nothing (`:2078`).
The five lines equal the page's lines at the tag (my `git show` of the page at the tag,
lines 414 to 421),
and the page has no `hop=2` anywhere at the tag (`rg` empty),
so the old whole-page assertion also passed at the base and nothing is wrong now.
The constant's doc states the trade in so many words:
"nothing inside a packaged crate can read the page to notice a drift".
`rg` for the constant and for the page's name over the four crates' `src` and `tests` finds no control
that compares them.
No run met a drift (the page last changed in `9da9c5aead`,
2026-12-01T23:11:49-05:00).
What is lost is a failing control on the day someone changes the page to quote a marker.

### L-5: The new include control does not see four shapes of include

`every_include_in_this_file_names_a_file_inside_the_src_folder_the_crate_ships` (`src/shadow_identity_tests.rs:2270`)
matches only the text `include_str!(` (`:2107`) and only in this one file (`:2280`).
`resolved_against` (`:2204`) skips an empty path piece,
so an absolute argument is read as if it were relative to `src` and passes (`:2317`).
A path inside `src` passes whatever its kind,
while `Cargo.toml:8` to `:14` ships only `src/**/*.rs`,
`Cargo.toml`,
`Cargo.lock`,
`README.md` and `LICENSES/*.txt`.
The doc names two limits (an argument built by a call,
and a comment that spells a call),
and the merge message of `769d8a5cd4` names the kind-inside-`src` one;
the other include macros and the other files are not named.
In this crate none of them is met:
the two includes are a `.rs` file inside `src` (`:2027`) and the file itself (`:2280`),
and the searches under "What was read" find no other include macro and no `#[path` in `src`.
Alpha labels are not published to crates.io (the release body says so),
so no packaged crate has met a compile error of this kind.
What is lost is a compile error in a future published version of a crate whose test file gains one of these shapes.

### L-6: The glibc control checks the runner by a substring that two matrix entries share

`THE_RUNNER` is `ubuntu-24.04` (the mpm-shadow control,
`:100`),
tested by `block.contains` (`:246`) over the text from `  ps-build-binary:` to the first `    runs-on:`
(`matrix_block`,
`:163` to `:172`).
That block holds both `runner: ubuntu-24.04` and `runner: ubuntu-24.04-arm`
(`.github/workflows/cargo-publish.yml:1628` to `:1631`),
and the second contains the first,
so changing the x86_64 runner alone leaves the check green.
The control is in mpm-shadow's `tests/`,
which no crate ships:
this crate's own tests do not hold its README sentence,
and the control skips a sibling README that is absent (`:215` to `:217`),
requiring only mpm-shadow's own (`:209` to `:213`).
No run met a runner change.
What is lost is a README that states a floor the x86_64 archive no longer has,
until someone measures an archive.

### L-7: A dated note sits inside a README sentence that still speaks of a deleted workflow in the present tense

`README.md:17` to `:26` (written by `71777c34e7`,
2026-12-06T15:32:21-05:00) says the workflow
`.github/workflows/catalog-specifiers.yml` refuses a literal version in CI,
then,
after a semicolon,
opens `Note 2026-12-06T15:40:00-05:00:` and says the workflow was deleted that day.
The file is absent at the tag (`git ls-tree` empty;
deleted by `23344eba5e`,
2026-12-06T15:26:55-05:00),
and a replacing step exists (`.github/workflows/push-checks.yml:323` to `:333`,
which runs `check --all --policy mono/catalog-specifiers`).
The note's stamp matches no commit time in the log.
The clause "when a manifest,
its settings file,
the toolchain lock,
its installer files or the workflow changed,
and once a day" depends on a planner script that I did not read (see "What was not verified").
A reader meets a capitalised note in mid-sentence;
no run does,
and nothing is lost but a moment's reading.

### L-8: The release subject names a refused-start change this crate does not have

`e9ac8bf2e3` says "the refused start names its parts".
`src/refused_start.rs` is byte for byte the same at both tags (empty `git diff --stat`),
and its message was already built in parts at alpha.6 (`:212` to `:222`);
the one change in this area is a doc word in `vetted_program.rs:242`.
The release body begins `monochromatic-pnpm-shadow v0.1.3-alpha.7. Not published to crates.io:`
and goes on in the same generic sentence as alpha.5 and alpha.6 with the doubled full stop after `only`,
and it says nothing of any change.
A reader of the log may think this release changed the message;
no run is affected.

## What the named points answer

### Point 1: the refused start, its parts, and the controls

The parts.
`the_message` (`src/refused_start.rs:212` to `:222`) builds the same lines for every refusal,
each on standard error,
in this order:

- the first part begins `pnpm-shadow: could not start `,
  names the program the lookup chose,
  a colon,
  and the cause;
- the second part begins `pnpm-shadow: what to do: ` and holds the repair;
- the third part begins `pnpm-shadow: exit status: `,
  says 126 is "the shell convention for a program that was found but could not be started",
  and that the command reports 126,
  "not an exit status of pnpm's own,
  and nothing of pnpm ran".

The status is `EXEC_FAILED_EXIT_CODE`,
126 (`src/constants.rs:84`),
returned by `run_shim` and passed to `std::process::exit` (`src/main.rs:58` to `:59`).
Where each is printed (all in `src/shim.rs`,
all read and none run):
the exec site for the check's refusal (`:532` to `:533`),
the exec site for the system's refusal (`:545` to `:554`),
and the spawn site,
used only for a lone `--version` or `--help` word (`top_level_request`,
`src/shadow_notice.rs:81`),
for both shapes (`:595` to `:596`,
with the shapes made at `:216` to `:218` and `:236` to `:241`).

The control that pins each arm's words,
by test file and name:

- The shape of the parts and the status,
  through the built binary at both sites:
  `a_pnpm_held_open_for_writing_is_told_to_let_the_write_end_and_that_the_start_never_ran`
  (`tests/what_a_refused_start_says.rs:283`)
  and `a_pnpm_whose_interpreter_this_account_may_not_run_is_told_what_to_check_and_the_repair_works` (`:387`),
  through `the_three_parts` (`:224`),
  which fails unless there are exactly three lines with those prefixes,
  `nothing of pnpm ran` and the number 126.
  The busy arm (`Text file busy`,
  `wait for the write`) is pinned only here;
  the denied arm (`chmod u+x`,
  `the interpreter its first line names`,
  `noexec`) here and by the unit control at `src/refused_start_tests.rs:538`.
- The script whose interpreter is missing,
  at both sites:
  `a_script_whose_interpreter_is_missing_is_named_as_a_file_that_exists`
  (`tests/the_line_when_the_interpreter_is_missing.rs:568`)
  and the unit control `a_failed_start_of_a_script_whose_interpreter_is_missing_says_the_file_is_there`
  (`src/refused_start_tests.rs:264`);
  it checks the prefix and substrings of the second and third parts,
  not the number of lines.
- The loader that is missing,
  at the exec site only:
  `a_program_whose_loader_is_missing_is_named_as_a_file_that_exists`
  (`tests/the_line_when_the_interpreter_is_missing.rs:722`).
- The first line that cannot be read,
  at the exec site only:
  `a_pnpm_this_shadow_may_not_read_is_told_how_the_next_line_names_what_is_missing`
  (`tests/what_a_refused_start_says.rs:471`).
- A program that is gone:
  `a_program_that_is_really_gone_still_reads_as_a_program_that_is_gone` (`src/refused_start_tests.rs:337`) and,
  for the check's shape,
  `a_refused_start_that_could_not_be_opened_keeps_the_systems_own_answer_and_its_kind` (`:196`).
- A shadow the check refused:
  `a_refused_start_that_is_a_shadow_says_which_shadow_it_found` (`:150`),
  unit only.
- A file the check could not open for permission:
  `:411`,
  unit only;
  a fault no arm names (`EMFILE`):
  `:467`,
  unit only.
- Held by none:
  the first-line read that fails with `NotFound` (`src/refused_start.rs:550`),
  and the first-line read that fails for another reason (`:665`) (L-2).

Other lines the crate prints for a start it did not make,
each with its status and control:

- `PATH` unset,
  status 127 (`src/shim.rs:453` to `:456`):
  `an_unset_path_says_the_variable_is_missing` (`tests/shim.rs:434`).
- No real `pnpm` on `PATH`,
  status 127,
  with one line per entry passed over (`src/shim.rs:457` to `:482`):
  the controls of `tests/the_line_when_no_real_pnpm_is_found.rs`,
  one per kind of entry.
- The arrival stops,
  status 2 (`src/shim.rs:322` to `:340`,
  `src/shadow_identity/arrival_marker.rs:80`):
  `tests/never_start_another_shadow.rs` and `tests/never_start_another_shadow/the_arrival_stop_line.rs`;
  I read their function names and not their bodies.
- The loop guard's stop,
  status 126 (`src/shim.rs:361` to `:367`):
  none (L-3).

Is any start path left with no control?
No site is wholly without one:
the exec site and the spawn site are each run through the built binary for the busy,
denied and script arms.
Two gaps are real and both predate this release:
the check's refusal at both sites has no run through the sites (L-1),
and the loop guard's stop has no control (L-3).
Nothing in this release changed either.

### Point 2: the start control and the packaged crate

What it reads.
`the_sentence_beside_the_bounds_quotes_no_marker_the_recorded_run_could_not_have_printed`
(`src/shadow_identity_tests.rs:2012`) reads `src/shadow_identity/arrival_marker.rs` by `include_str!` (`:2027`),
and the five lines of `THE_RECORDED_RUN_SAID` (`:1979`) in place of the page it used to include.
That the packaged crate ships the file:
`Cargo.toml:8` to `:14` lists `src/**/*.rs`,
`Cargo.toml`,
`Cargo.lock`,
`README.md` and `LICENSES/*.txt`,
and `src/shadow_identity/arrival_marker.rs` matches the first pattern.
The same test file is one blob (`c8dcf8ef9e`) in the four shadow crates at the tag (`git rev-parse` of the four paths).
The copy equals lines 416 to 420 of the mpm-shadow page at the tag.

Whether it can fail for the regression it names.
By hand trace of `src/shadow_identity_tests.rs:2204` to `:2230` and `:2314` to `:2330`,
the removed argument
`../../../mpm-shadow/cli/doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
resolved from `<crate>/src` where `<crate>` ends in `package/pnpm-shadow/cli`,
pops `src`,
`cli` and `pnpm-shadow`,
then pushes `mpm-shadow`,
`cli`,
`doc` and the file name.
That text does not start with `<crate>/src/` (`:2317`),
so it lands in `outside` and the assertion at `:2330` fails with the path named.
At `9a032c9d9c` (the commit that added the control) the page include was still in the file
(`:1985` to `:1987` of that tree),
so the control had a real case to fail on there.
The merge message of `769d8a5cd4` says each of four kept red logs shows it failing by name;
that rests on its author and I did not open the logs.
The limits of the control are in L-5,
and what the page half still proves is in L-4.

### Point 3: the findings of the read before mine

Answered in the section "What the earlier read's findings became".

### Point 4: the README's glibc sentence

What it claims (`README.md:32` to `:40`):
the Linux archive is built on the Ubuntu 24.04 runner of its release job,
so it is linked against glibc 2.39 and starts on a host with glibc 2.39 or newer,
and no archive of it runs on a `musl` machine because no build job of it names a `musl` target,
with the decision record cited for the `ldd --version` measurement.

Where its number comes from.
The runner:
`.github/workflows/cargo-publish.yml:1615` to `:1632`,
job `ps-build-binary`,
which builds `x86_64-unknown-linux-gnu` on `ubuntu-24.04` and `aarch64-unknown-linux-gnu` on `ubuntu-24.04-arm`.
The `musl` claim:
that matrix names no `musl` target,
and the release step checks only the two `gnu` archives (`:1775`) and says "Linux only (x86_64 and aarch64 gnu)"
(`:1801`);
the matrices of other tools in the same file do name `musl` targets,
so the absence is this tool's.
The number:
`doc/decision/container-base-distro.md:92` to `:111`,
which records `ldd --version` in `docker.io/library/ubuntu:24.04` printing
`ldd (Ubuntu GLIBC 2.39-0ubuntu8.9) 2.39` (line 111).
That is a measurement of the image and not of the runner or of an archive;
the runner's glibc follows from its label by the record's own reasoning.
The one measurement of built programs in the repository is in the page of the read before mine:
the highest `GLIBC_` symbol version of the alpha.5 and alpha.6 x86_64 programs
and of the alpha.6 aarch64 program is 2.39
(`doc/second-pass-read-of-0.1.3-alpha.6-of-2026-12-06.md:269` to `:277`,
which says reasoned,
not run).
No record measures the alpha.7 archives,
and I measured nothing.

Whether this crate's own tests hold it.
No:
`rg 'glibc|musl'` over this crate's `src` and `tests` finds nothing.
The control is in mpm-shadow
(`tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs`).
It reads this README by the path `../../pnpm-shadow/cli/README.md` (`:145`),
checks the floor `glibc 2.39`,
the clause `starts on a host with glibc 2.39 or newer`,
the clause ``no archive of it runs on a `musl` machine``
and the decision path (`:53` to `:70`,
`:220` to `:224`),
skips a README that is absent (`:215` to `:217`),
checks the four build jobs for the runner and for no `-musl` (`:238` to `:257`),
and checks the decision file for the measurement (`:266` to `:276`).
This README holds all four strings (read at `README.md:32` to `:40`),
and the workflow and the decision file are unchanged from the tag to `HEAD`.
Its weak point is L-6.
The sentence is right as I read it;
a remark that is no finding is that the packaged README names a decision path the packaged crate does not carry.

### Point 5: the dependency change

`Cargo.toml` (the hunks keep their line numbers at the tag):
`:3` the version `0.1.3-alpha.6` to `0.1.3-alpha.7` (`e9ac8bf2e3`),
and `:91` the catalog entry `serde_json = ">=1.0.154"` to `">=1.0.157"` (`635bdf0b00`).
`Cargo.lock`:
`getrandom` 0.4.3 to 0.4.4 (`:175`,
checksum `:177`),
`memchr` 2.8.3 to 2.8.4 (`:251`,
`:253`),
`monochromatic-pnpm-shadow` version (`:268`),
`r-efi` 6.0.0 to 7.2.0 (`:310`,
`:312`),
and `serde_json` 1.0.154 to 1.0.157 (`:384`,
`:386`).

Which moved crate the code calls on a path a person meets.
`serde_json`:
`src/shadow_identity/launcher_chain.rs:60`,
`serde_json::from_str(&text).ok()?` in `record_target`,
which the start check reaches through `identity_of_open_file_unless_launcher` (`vetted_program.rs:207`) on every start;
the parse runs only when a record `<program>.launch` exists beside the chosen program,
because the read at `:59` ends the function with `None` otherwise.
`memchr`:
not called by this crate;
the lock shows it under `serde_json` and under `ignore`,
and `ignore` is called by the workspace walk (`src/scan.rs:339`,
`WalkBuilder::new`),
which every dependency command in a workspace meets.
`getrandom` and `r-efi`:
the lock shows them only under `tempfile`,
which `Cargo.toml:69` to `:71` declares a dev-dependency,
and `r-efi` only under `getrandom`;
so neither is in the shipped program as far as the manifest and the lock say
(the `cfg` that selects `r-efi` is in `getrandom`'s own manifest,
which I did not read).
The path dependency `package/catalog-specifier/core-rust` changed between the tags in its own `Cargo.lock`,
`Cargo.toml` and `mise.toml` and in no `src/` file,
and its `serde_json` is a dev-dependency (its `Cargo.toml:40` to `:42`),
so the manifest rule a person meets through the warning uses none of the moved crates.
I did not read any changelog of the four crates.

### Point 6: every `src/` hunk outside test files

- `src/shadow_identity/start_name_directory.rs`,
  the doc comments at `:77`,
  `:82` and `:223`:
  each loses a stray `///` in the middle of a doc line (`6a372fdb37`).
  It changes the text `rustdoc` renders and nothing for a person running `pnpm`.
- `src/shadow_identity/vetted_program.rs:242`:
  a doc word,
  "line" to "parts" (`0a2e13b57d`).
  Nothing for a person.
- No other `src/` file outside test files differs (`git diff --numstat` lists none).
  `src/shadow_identity_tests.rs` (293 added,
  11 removed) is a test file by name and I did not read it as program code.

What a person running `pnpm` through the tool meets differently:
the version string,
which `--version` and the help section print from the crate version
(`src/shadow_notice.rs:111` to `:117`) and which the identity text carries
(`src/shadow_identity/identity_text.rs:28` to `:30`),
and the compiled-in dependency patch versions of Point 5.
No behaviour of the program as I read it changed.
The README says more (the glibc section,
the note,
the execute-only clause at `README.md:163` to `:165`,
the swap sentence at `:201` to `:203`),
and I checked the last two against the code.
A program this account may run but not read has `readable` false (`vetted_program.rs:171` to `:197`),
so `looks_compiled` is false (`:216` to `:217`) and the start keeps its path (`:334` to `:336`,
doc `:311` to `:315`).
The swap sentence matches the doc of `open_start_folder` (`start_name_directory.rs:661` to `:666`)
and the owner and mode check on the root (`start_name_directory.rs:523`).

## What the earlier read's findings became

The read before mine is the alpha.6 page.
Its `L4` carries the findings of the alpha.5 read under their alpha.5 numbers,
which I keep.

### L1 of the alpha.6 read: a pipe swapped in between the two reads of the sweep still waits

Mended by this release:
`README.md:201` to `:203`,
written by `1944639193` (2026-12-06T15:16:37-05:00).
The sentence matches the doc of `open_start_folder` (`start_name_directory.rs:661` to `:666`).

### L2 of the alpha.6 read: the README's link sentence and the execute-only program

Mended by this release:
`README.md:163` to `:165`,
`1944639193`;
read against `vetted_program.rs:216` to `:220` and `:334` to `:336`,
not run.

### L3 of the alpha.6 read: three doc lines of the shared sweep file hold a second `///`

Mended by this release:
`6a372fdb37` (2026-12-06T15:13:11-05:00),
and the lines are clean at `start_name_directory.rs:77`,
`:82` and `:223`.

### L4 of the alpha.6 read, by alpha.5 number

- L1 (the missing-interpreter line blames a file that is there and broken):
  standing.
  `src/refused_start.rs` is unchanged between the tags and its words are still at `:583`.
  A real run met it only in the alpha.5 read's own fixtures;
  a person is pointed at the wrong file for an interpreter that exists and is itself broken.
- L4 (docs name functions,
  a type and a test the code no longer has):
  standing.
  `doc/the-three-parts-of-a-refused-start-name-the-repair-and-the-status.md:78` to `:81` and `:211`,
  and `doc/the-line-when-the-interpreter-or-loader-is-missing-names-the-file-and-what-is-missing.md:97` and `:103`,
  still name `AStartTheCheckRefused`,
  `the_checks_refusal`,
  `into_error` and a test the code lacks,
  and `src/refused_start.rs:19` still lists `intoError` in the module's pseudocode (a place that read did not name).
  No run meets it;
  a reader loses time.
- L5 (the README's Cost section predates the start-name folder):
  standing,
  `README.md:801` to `:803` still reads "Measured on 2026-11-01".
  No run meets it;
  a reader gets a figure that predates the folder's cost (that read's claim;
  I did not measure).
- L6 (the glibc floor is not stated,
  and the lock maps `musl` keys to the `gnu` archives):
  the floor half is mended by `2ee7ba48ee` (`README.md:32` to `:40`).
  The lock half is no longer true at the tag:
  the `toolchain.lock.json` row of `cargo:monochromatic-pnpm-shadow` holds only `linux-arm64` and `linux-x64`,
  because `e9bd07060b` (the daily update of 2026-12-08T01:49:16-05:00,
  a message without a reason) removed the two `musl` keys;
  at the alpha.6 tag the row had both.
  What `mpm` does for a `musl` host with no key I did not read.
  The row at the tag still names alpha.6,
  as a lock follows a release.
- L7 (a unit test includes a file of another crate):
  mended by `9a032c9d9c` (the control) and `b5934e6f05` (the copy),
  merged in `769d8a5cd4`;
  see Point 2,
  L-4 and L-5 for what the mend proves.
- L8 (nothing records what the release changes):
  standing.
  The alpha.7 body is the same generic sentence with the doubled full stop (`gh release view`),
  and the commit subject names changes one of which this crate does not have (L-8).
  No run meets it;
  a reader of the release page learns nothing of the change.

## What was not verified

- Anything run:
  the alpha.7 archives (no download,
  hash,
  attestation,
  `readelf` or start),
  so the highest `GLIBC_` version of the alpha.7 programs is unmeasured;
  no build,
  test or lint of the crate.
- The red logs and the unpacked-tarball run that the merge message of `769d8a5cd4` cites.
- The planner script behind `steps.plan.outputs.check-catalog-specifiers-runs` in `push-checks.yml`,
  so the clause of the README note about when the check runs is unread.
- The bodies of `tests/never_start_another_shadow.rs`,
  `tests/never_start_another_shadow/the_arrival_stop_line.rs`,
  `tests/the_line_when_no_real_pnpm_is_found.rs` and `tests/shim.rs`:
  I know their function names and a few assertions,
  not the whole of them.
- `src/shim.rs` lines 1 to 99 and the unchanged files of the crate beyond the ranges named;
  the numstat shows none of them changed.
- Any changelog of `serde_json`,
  `memchr`,
  `getrandom` or `r-efi`,
  and the `cfg` in `getrandom`'s manifest that picks `r-efi`.
- What `mpm` installs on a `musl` host now that the lock row has no `musl` key.
- Whether a real person has met any state named here:
  I searched the crate's `doc/` and the merge messages and found no record of one,
  which is not proof that none exists.
