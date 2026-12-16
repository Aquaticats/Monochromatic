# Second pass of `monochromatic-search-shadow` 0.2.3-alpha.9, read on 2026-12-08T04:07:50-05:00

Status:
Unapproved and non-final.
A second pass by a Claude model (Sonnet),
on a release whose rounds were written and merged by agents of the same vendor,
so it is not an independent review.
Only the owner declares completion.
Nothing was run:
no build,
no test,
no linter,
no `cargo`,
no release archive and no installed program.
No file of the repository was changed and nothing was committed.
Every sentence about what the program prints or does is read from source,
with file and line,
and is read and not run.
The notes are in `~/temp/agent/search-shadow-second-pass-read-of-0.2.3-alpha.9-2026-12-08/`,
and they expire a day after their last change.

High means a person loses work or is misled into a wrong action.
Medium means a wrong or missing message,
or a claim nothing proves.
Low means wording,
or a gap no run has met.

## What was read

- The two releases.
  The tag `monochromatic-search-shadow-v0.2.3-alpha.8` names `cfc67dc1cd`,
  a merge commit ("Merge origin/main into main",
  2026-12-07T20:04:30-05:00),
  five seconds after the release commit `601bd6ae7a` (0.2.3-alpha.8,
  2026-12-08T01:04:25Z).
  `git diff --stat 601bd6ae7a <alpha.8 tag> -- package/search-shadow` prints nothing,
  so the crate's tree at that tag is the release commit's.
  The tag `monochromatic-search-shadow-v0.2.3-alpha.9` names `3fb311df2f` (0.2.3-alpha.9,
  2026-12-08T08:07:27Z).
- The diff.
  `git diff --stat <alpha.8 tag> <alpha.9 tag> -- package/search-shadow/cli` gives 7 files,
  1505 insertions and 84 deletions:
  `Cargo.lock`,
  `Cargo.toml`,
  `README.md`,
  the alpha.8 read page (764 lines,
  added by `f156168b19`),
  `doc/the-parts-of-a-refused-start-pinned-on-every-start-path-of-2026-12-07.md`,
  `src/refused_start.rs`
  and the new `tests/no_document_of_this_crate_says_what_a_sibling_shadow_prints.rs` (648 lines).
  The diff of every file but the two added ones was read whole.
- The record.
  `git log --first-parent --format='%h %cI %s' <alpha.8 tag>..<alpha.9 tag> -- package/search-shadow/cli` gives
  `3fb311df2f` (release),
  `9d9c8710a6` (the glibc merge,
  2026-12-08T02:47:26-05:00),
  `635bdf0b00` (the daily update,
  2026-12-08T01:54:57-05:00),
  `846740539b` (the three hand mends,
  2026-12-07T23:34:52-05:00),
  `0ddb20fadc` (the control's merge,
  2026-12-07T23:31:40-05:00) and `f156168b19`.
  The commits under those merges that touch the crate are `2ee7ba48ee`,
  `cad75f7b2c`,
  `597f5c98d3` and `c0584abdbc`.
  The messages of `0ddb20fadc`,
  `9d9c8710a6`,
  `846740539b`,
  `2ee7ba48ee`,
  `cdbc3690e3`,
  `bad5a2d933` and `642bf04613` were read,
  and so were those of `c0584abdbc` and `597f5c98d3` with each line cut at 400 characters.
- Read whole:
  the new control (648 lines),
  the alpha.8 read page (764 lines),
  `package/mpm-shadow/cli/tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs` (289 lines),
  and the diffs of `Cargo.toml`,
  `Cargo.lock`,
  `README.md`,
  the release page and `src/refused_start.rs`.
- Read by range:
  `README.md` lines 1 to 60,
  978 to 1090;
  `src/refused_start.rs` lines 226 to 300 and 553 to 653;
  `src/shadow_identity/launcher_chain.rs` lines 1 to 110 and 120 to 170;
  `src/real_binary.rs` lines 280 to 331;
  `src/output_cap/stopping_the_tool.rs` lines 100 to 175;
  `src/output_cap/what_a_stopped_or_failed_run_prints.rs` lines 1 to 100;
  `.github/workflows/cargo-publish.yml` lines 1037 to 1110 and 1216 to 1232;
  `doc/decision/container-base-distro.md` lines 88 to 135;
  `Cargo.toml` whole,
  and of `Cargo.lock` the entries of the four moved crates,
  `tempfile` and the crate's own.
- Working trees.
  `git diff --stat <alpha.9 tag> HEAD -- package/search-shadow` prints nothing at `HEAD` `de32eb42ac`
  (it printed nothing at `76f7e7f956` when the read began),
  so every crate line number here is the same at the tag and in the working tree.
  The same command over the workflow,
  the decision page,
  the `mpm-shadow` control,
  the three sibling READMEs,
  `package/mpm-shadow/cli/src/toolchain/runner`,
  `package/pnpm-shadow/cli/src/refused_start.rs` and `package/mpm-shadow/cli/src/notices.rs` prints nothing.
- Own counts and searches.
  `find src -name '*.rs'` lists 73 files and the control's `include_str!` lines under `src/` are 73;
  `diff` of the two sorted lists prints nothing (both lists are in the notes folder).
  `find tests -name '*.rs'` lists 16 files.
  `rg --ignore-case` of the control's shape (a sibling name,
  then a non-word character run,
  then one of its listed words) over `README.md` and `src` prints nothing,
  over `tests` prints nothing,
  and over `doc` finds the two read pages and `doc/the-bounds-on-the-stop-of-a-tool-the-cap-caught.md`.
  The same pattern found the `doc` hits,
  so it can hit.
  `rg` for `Duration::`,
  `thread::sleep`,
  `recv_timeout` and `timeout` over the non-test sources,
  and `git log -S` and `git log -G` for `from_secs(2)`,
  `from_millis(2000)` and `Duration::new(2` over `src`,
  with the 5 s constant as the positive control,
  which hit `7dd8b96dd1`.
  `gh release view monochromatic-search-shadow-v0.2.3-alpha.9 --json body,isPrerelease` read the remote release page,
  the only call that leaves the machine.

## High

None found.
The diff of `src/refused_start.rs` is comment and doc lines only,
and the `format!` strings that print the parts (`src/refused_start.rs` lines 273 to 285 and 591 to 594) are unchanged.
No message of the program changed.

## Medium

### M-1: the bounds page says this crate prints a line when a program is slow, and the crate prints none

Where:
`doc/the-bounds-on-the-stop-of-a-tool-the-cap-caught.md` lines 279 to 282:
"2 s,
which is the line this crate and `mpm-shadow` print when a program is slow:
that figure is about a program that is expected to answer,
and a killed program is not."
The page is the record that `src/output_cap/stopping_the_tool.rs` lines 112 to 114 cite as the evidence for the
shipped bound.

What the source does (read,
not run):
this crate has no wait that passes a figure and then prints.
The durations in the non-test sources are `STOP_GRACE` 5 s (`src/output_cap/stopping_the_tool.rs` line 83),
`STOP_POLL` 10 ms (line 100),
`STOP_KILL_BOUND` 300 ms (line 155) and `ABANDONED_AFTER` 60 s
(`src/shadow_identity/start_name_directory.rs` line 100,
a sweep of old folders;
that file holds no print site).
The wait on the tool's two pipes is given `NO_DEADLINE`,
which is `-1`
(`src/output_cap/the_loop_that_waits_on_both_pipes.rs` lines 86 and 374),
so a slow program is waited for in silence.
No commit of `src` ever added or removed a 2 s figure (`git log -S` and `-G`,
with the 5 s figure as the positive control).
`mpm-shadow` does have the line:
`package/mpm-shadow/cli/src/toolchain/runner/the_bounds_on_a_wait.rs` line 80 holds
`A_WAIT_LONGER_THAN_ORDINARY` as 2 s,
and `the_runner_that_starts_a_real_program.rs` lines 55 and 101 say it prints one line on standard error when the
wait passes it.

What a person meets:
a maintainer who reads the page's "ways not taken" learns that this crate says something after 2 s of waiting,
and may take its silence for a defect,
or look for a line that is not there.
The bound the page justifies (300 ms) does not rest on the sentence.

Whether a run has met it:
no record of a person acting on it.
The merge reader of `0ddb20fadc` named it as item (5) of "NAMED,
NOT HELD" and the release left it standing.
The sentence has the shape the new control bans (`mpm-shadow` then `print`),
and the control would flag it,
but the control reads `README.md` and `src` only,
by its own doc (`tests/no_document_of_this_crate_says_what_a_sibling_shadow_prints.rs` lines 25 to 27),
so the one folder that holds it is outside the control by design.

What is lost:
belief,
not work.

Why Medium and not Low:
the scale puts a wrong claim in Medium,
this one is about this crate's own printed behaviour,
and shipped source cites the page as its evidence.
It sits at the Low edge:
no message of the program and no shipped file is wrong.
The smallest repair is one clause:
say that `mpm-shadow` prints the line and this crate does not.

## Low

### L-1: the README says the control reads every source file, and it reads the README and `src/` only

Where:
`README.md` line 1019 ("A control reads this page and every source file of the crate"),
the control's doc lines 18 to 27,
and `THE_SOURCES` (lines 144 to 368) with `THE_README` (line 115).

What it does:
`tests/` holds 16 `.rs` files,
15 of them besides the control,
among them `tests/shim.rs` (3270 lines);
`doc/`,
`Cargo.toml`,
`mise.toml` and `Containerfile` are read by nothing.
The control's doc says its own file is "excepted",
but that file is under `tests/`,
not `src/`,
so the exception reads as if `tests/` were in scope.
`doc/` is left out on purpose and the doc says so;
`tests/` is not mentioned as left out.

What a person meets:
a writer who adds a sentence about a sibling's output to a test file's doc comment reads "every source file" and
expects the control to catch it.
The same pattern run over `tests/` with `rg` prints nothing,
so no such sentence stands now.

Whether a run has met it:
no record of a run,
and nothing is lost today.
Smallest repair:
"every file under `src/`" in the README sentence.

### L-2: no test of this crate holds the README's glibc sentence, and the control that does cannot see one runner move

Where:
`README.md` lines 33 to 41;
`package/mpm-shadow/cli/tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs`
(the clauses at line 53,
the runner at line 100,
`matrix_block` at line 163,
the skip of an absent README at line 215,
the matrix `contains` at lines 246 and 251).

What it does (read,
not run):
`rg` for `glibc`,
`GLIBC_` and `musl` over this crate's `src`,
`tests`,
`README.md`,
`Containerfile` and `mise.toml` finds the README section,
a comment about the system's `-1` (`src/output_cap/carrying_a_stop_signal.rs` line 234)
and `Containerfile` line 4 (the test image's glibc,
about a locally built binary),
and no test.
The `mpm-shadow` control holds four substrings of each README (`glibc 2.39`,
two clauses and the record's path).
It reads the `ss-build-binary` block of the workflow,
which ends at the first `    runs-on:` line (workflow line 1054),
and asks that the block `contains("ubuntu-24.04")` and not `-musl`.
The block holds `runner: ubuntu-24.04` (line 1051) and `runner: ubuntu-24.04-arm` (line 1053),
and the second contains the first as a substring,
so the x86_64 runner could move to `ubuntu-latest` and the control stay green.
A sibling README that is absent is skipped (line 215).
The words "Ubuntu 24.04 runner" and "linked against" are held by nothing.
The `mpm-shadow` alpha.43 read page records the same limits as its L-6.

What a person meets:
an x86_64 archive built on a newer runner would carry a higher floor than the README states,
and nothing would go red.

Whether a run has met it:
no record of such a move.
The control was committed red (16 findings,
four clauses of each of four READMEs,
message of `cdbc3690e3`),
and no message of the glibc branch (`9d9c8710a6^1..9d9c8710a6^2`) records a green run of the control
after `2ee7ba48ee` added the section to this README.
What would be lost if the runner moved:
a person on a host with glibc 2.39 installs an archive that does not start.

### L-3: the glibc figure is measured in a Docker image, and no step reads the built binary's own floor

Where:
`README.md` lines 33 to 41;
`doc/decision/container-base-distro.md` lines 92 to 111;
`.github/workflows/cargo-publish.yml` lines 1046 to 1054 and 1084.

What the sentence rests on:
the owner's choice to keep the Ubuntu 24.04 runners (decision page lines 98 to 100),
and one measurement,
`ldd --version` in `docker.io/library/ubuntu:24.04` printing `ldd (Ubuntu GLIBC 2.39-0ubuntu8.9) 2.39` (line 111).
That image is not the GitHub runner image,
and no workflow step reads the symbol versions of the built binary:
the file's only hits for `glibc floor` are two comments (lines 301 and 1923),
and `rg` for `GLIBC_`,
`objdump`,
`readelf` and `ldd` finds no command.
So "linked against glibc 2.39" is the build host's version by inference,
and "starts on a host with glibc 2.39 or newer" is the safe direction (sufficient,
not necessary):
the binary's own floor may be lower.
The second half,
"no archive of it runs on a `musl` machine",
rests on the matrix naming two `gnu` targets
(workflow lines 1050 and 1052,
and no `musl` line between lines 1037 and 1177)
and on a measurement of another tool's archive (`cmake` in `docker.io/library/alpine:latest`,
message of `642bf04613`),
which says in the same message that nobody measured whether the archives of those names start on `musl`.
The cited path `doc/decision/container-base-distro.md` is not in the archive (`Cargo.toml` lines 7 to 13).

What a person meets:
a reader on glibc 2.36 may skip an archive that would start.

Whether a run has met it:
no record of the archive started on an older glibc or on `musl`.
What is lost:
a skipped install,
at most.

### L-4: the release page's note says "about ninety minutes later", and the page's own records give no such span

Where:
`doc/the-parts-of-a-refused-start-pinned-on-every-start-path-of-2026-12-07.md` line 106 and the heading at line 98.

What it says and what the records give:
the note says `cargo-shadow` "merged a part of its own about ninety minutes later (`b9de35260d`,
2026-12-07T19:26:31-05:00)".
The section is dated by the day only ("Read on 2026-12-07").
The page was first committed by `a3b5dcdf34` at 2026-12-07T19:14:24-05:00,
twelve minutes before `b9de35260d`,
and the merge into `main` (`29a391941e`) is at 21:25:51,
two hours and eleven minutes after the page's first commit.
The merge reader of `0ddb20fadc` named the pairing as item (3).

What a person meets:
a span nothing in the repository supports.
Whether a run has met it:
this is wording in a dated note,
and nothing is lost.

### L-5: the page's note points by position, and one bullet lost what it was the same as

Where:
`doc/the-parts-of-a-refused-start-pinned-on-every-start-path-of-2026-12-07.md` lines 92 ("This crate prints the same
three parts"),
96 and 121:
line 96 sends the reader to the note by a word of position,
and line 121 points to the account of this crate's output the same way.

What it does:
the sibling bullets that "the same" referred to were removed by `597f5c98d3`,
so the bullet has no antecedent,
and two sentences point by position instead of by heading (the lines named in Where).
Whether a run has met it:
no;
wording only.

## What the named points answer

### 1. The control that reads the README and the sources

What it catches (read,
not run):
`findings_in` (control lines 474 to 514) searches each line for a sibling's name as a case-sensitive substring
(`cargo-shadow`,
`mpm-shadow`,
`pnpm-shadow`,
lines 65 and 487),
then takes the word after the name (`the_word_that_follows`,
lines 426 to 458):
the first run of letters and digits in the rest of the line,
or,
when the rest holds none,
the first word of the next line that has one,
with comment markers stripped.
So backticks,
commas and a wrap after the name are skipped,
and a sentence split across two lines is caught.
The word is compared without regard to case with `describe`,
`describes`,
`print`,
`printed`,
`printing`,
`prints`,
`said`,
`say`,
`says`,
`spell`,
`spells`,
`word` and `words` (lines 87 to 101).
It reads `README.md` through `include_str!` and the 73 files of `src` that `THE_SOURCES` names (lines 144 to 368).
Its recorded reds:
eight sentences on the tree before the change (`README.md` lines 996,
1002,
1012 and 1058,
`src/refused_start.rs` lines 282,
566,
572 and 582,
message of `c0584abdbc`),
and one planted sentence,
`README.md` line 1009,
put back for one run (message of `597f5c98d3`).
The log files are in a lane folder outside the repository (the merge message of `0ddb20fadc` names one),
and `git ls-files` finds neither.

What it cannot catch:
- any other word after the name:
  "also prints",
  "now prints",
  "does not print",
  "ends",
  "reports",
  "shows",
  "answers" and "gives" all pass,
  because the first word after the name is `also`,
  `now`,
  `does` and so on.
  `write` and `name` are left off on purpose (control lines 78 to 81),
  and both of the doc's examples exist (`src/shadow_identity_tests.rs` lines 145 and 501).
- the possessive:
  for `` `pnpm-shadow`'s sentence `` the first word after the name is `s`,
  so it passes.
  That is the shape at `README.md` lines 1005 and 1065 and `src/refused_start.rs` line 566.
  Those passages say what a sibling's words were when this crate's were written ("as it stood when this crate's was
  written"),
  so the date is their only guard,
  and it is a real one.
- a sibling referred to without its crate name ("the other three shadows"),
  or spelled with a capital letter or a space.
- any file outside `README.md` and `src`:
  the 16 files of `tests/`,
  `doc/`,
  `Cargo.toml`,
  `mise.toml`,
  `Containerfile` (L-1).
- a sentence about a sibling that is not about printing:
  `src/shadow_identity/arrival_marker.rs` lines 36 to 49 name sibling releases and what "the other three installed
  tools" answer with,
  and `README.md` lines 443 to 445 say every shadow carries the same text in an ELF section.
  These are outside the class the control states,
  and whether they are stale was not checked.

The session's own sentence (`README.md` lines 1019 to 1024):
confirmed for the shape,
"a sibling's name followed at once by a word for printing or saying",
and for "a passage worded another way passes it".
Two corrections of fact:
"at once" skips punctuation,
backticks and line ends to the next word,
and "every source file of the crate" is the files under `src/` and the README (L-1).

Is a new file under `src/` red until the list names it?
Yes,
in one of the two tests.
`every_source_file_of_this_crate_is_one_the_ban_reads` (control lines 630 to 648) walks `src` with
`source_files_below` (lines 534 to 573),
which descends into folders and takes every name ending in `.rs`,
and compares the sorted result with the written list by `assert_eq!` (lines 644 to 647),
so a file not on the list fails it.
The first test (lines 591 to 613) does not read the new file,
so it stays green while the second is red.
The message of `c0584abdbc` records the second test red on a file put in `src/` for one run and taken out again.
Today the two lists are equal (73 and 73,
`diff` empty).
A listed file that is removed stops the test target compiling,
by the language's rule for `include_str!`:
the control's doc (lines 621 to 622) says the second test takes a removed file out of the list "the same way",
which reads as a named red and would be a build error (reasoned,
not run,
and loud either way).
No workflow line names `search-shadow/cli:` with a task (`rg` over `.github/workflows`),
`push-checks.yml` names no `search-shadow`,
and `crate-release.yml` line 46 lists the crate as a choice only,
so the control runs when the crate's `test` task runs (`mise.toml` line 25,
`cargo nextest run --release`);
the aggregate task's selector was not read.
`846740539b` records "2 tests run,
2 passed,
both by name" after the three hand mends;
nothing was run by this read.

### 2. Both Medium findings of the alpha.8 read

Both are mended by `597f5c98d3` (2026-12-07T23:07:29-05:00),
with `c0584abdbc` as the control that holds the class.
The alpha.8 M-1 (the launcher of `mpm-shadow` prints three parts) and M-2 (every refusal of `cargo-shadow` is two parts)
were sentences in `README.md`,
the doc of `exit_status_part` and the release page.
The README's per-sibling account is gone:
`README.md` lines 1005 to 1018 now say the shape and words were borrowed from `pnpm-shadow`'s
"when this crate's were written",
"This page says what this crate prints and no more",
and name three sibling READMEs.
The doc of `exit_status_part` says the same at `src/refused_start.rs` lines 566 to 576.
The page's M3 section (lines 86 to 125) keeps only this crate's account and carries a dated note.
`rg` over `README.md` and `src` for `every refusal of that shadow`,
`launcher mode`,
`its own launcher` and `prints no repair part`
finds only this crate's own lines (`src/refused_start.rs` lines 268 and 279 and a test comment at
`src/refused_start_tests.rs` line 572).
The pointers hold:
`package/pnpm-shadow/cli/README.md` line 267 is "The three parts of a refused start",
`package/cargo-shadow/cli/README.md` line 1020 is "A start that did not happen",
and `package/mpm-shadow/cli/README.md` has no section of that name,
but lines 3104 to 3198 under "The launcher" (line 3050)
say what its launcher prints (`mpm-shadow: not starting <path>: no file exists there` and the `126` sentence).
The README names that file without the section.

### 3. The nine Low findings of the alpha.8 read, each checked on this release

- L-1 (the status part is pinned at three tokens):
  standing.
  `src/refused_start_tests.rs` lines 144 to 162 and `tests/shim.rs` lines 1806 to 1825 are unchanged and still pin
  the label,
  `exits with 126` and the tool's name.
  No run has met it,
  and what is lost is the notice that a future edit dropped "nothing of `rg` ran".
- L-2 (the tail of the gone-program sentence has no control):
  standing.
  `src/refused_start.rs` line 417 is unchanged,
  and `rg` over `src` and `tests` for `comes back`,
  `install the real` and `this line returns` finds only that line
  (positive control:
  `Run the command again` hits once).
  No run has met it,
  and what is lost is an advice sentence that could change silently.
- L-3 (two terminal controls fail without a pseudo-terminal and the message hides why):
  standing.
  `tests/shim.rs` lines 1639 and 1675 are unchanged.
  No run on a host without a pseudo-terminal is recorded:
  the only `devpts` records are a refused mount in a nested podman build
  (`doc/troubleshooting/podman-pulls-but-cannot-run-containers-inside-podman-build.md` lines 49,
  59 and 131),
  which is not this suite.
  What is lost:
  a maintainer's time,
  with two messages that read as success.
- L-4 (waits and bounds cite a reason,
  not a measurement):
  standing.
  `tests/shim.rs` lines 1657,
  1740,
  1744 and 1762 and `tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs` lines 106 and 120 are
  unchanged.
  No run that timed out is recorded,
  and nothing is lost:
  a wait that ends on its bound fails the control.
- L-5 (half of `every_link_of_two_installs_resolves_after_the_older_folder_goes` cannot fail for its regression):
  standing.
  `tests/shim.rs` line 2736 and the `read_link` equality at line 2793 are unchanged.
  No person's state is involved and nothing is lost:
  the equality still catches the regression.
- L-6 (red readings are not kept):
  standing for the alpha.8 controls,
  and the same for the new control.
  The kept log is `doc/the-parts-of-a-refused-start-of-2026-12-07/red-before-the-change-three-controls.txt` (alpha.7's);
  the new control's reds are in two commit messages and a lane folder,
  not a kept file.
  No run is involved and nothing is lost but the reader's ability to look the readings up.
- L-7 (words that do not match the code):
  - "line" for a part:
    standing at `src/launch.rs` line 11,
    `src/refused_start.rs` lines 42,
    52,
    168,
    188,
    394 and 423,
    `src/refused_start_tests.rs` line 680 and `tests/shim.rs` lines 1859,
    1863,
    1868,
    1951,
    1955 and 1959 (all unchanged).
    No run has met it,
    and nothing is lost.
  - the comment that implies a start mode:
    standing at `tests/a_candidate_the_caller_may_not_execute.rs` lines 548 to 549.
    No run has met it,
    and nothing is lost.
  - "the third part is `pnpm-shadow`'s":
    partly mended.
    `README.md` lines 1065 to 1069 now say "as it stood when this crate's was written" and give the section of the
    sibling's README,
    but still say the shadow's name is "in its label",
    while the printed body also holds `search-shadow exits with`
    (`src/refused_start.rs` lines 591 to 594).
    No run has met it,
    and nothing is lost.
  - the comment at line 282:
    mended by `597f5c98d3` and `846740539b`.
    `src/refused_start.rs` lines 281 to 283 now say the label is this crate's own,
    and `rg` for `what to do` over the non-test sources
    finds the printed label `search-shadow: what to do:` only in that file (lines 244 and 284),
    and the other hits are prose.
- L-8 (findings that older reads left):
  - `shown_on_one_line` spells only `\n` and `\r` and `Path::display` stands at lines 276,
    418,
    427,
    461,
    462,
    472,
    473,
    481,
    503 and 547:
    standing.
    No run has met it,
    because `README.md` lines 1211 to 1212 say this machine's ZFS answers `EILSEQ` for such a name.
    What is lost,
    on a file system that accepts the bytes:
    a first part and a `chmod u+x <path>` that name a file that does not exist,
    or an escape sequence that reaches a terminal.
  - the bounds control reads its record from a constant (`src/shadow_identity_tests.rs` lines 1979 to 1985 and 2000):
    standing,
    not touched.
    The constant still equals the sibling page's text
    (`package/mpm-shadow/cli/doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`
    lines 416 to 420),
    so no run has met a drift and nothing is lost.
  - the release page body:
    standing,
    and met by this release.
    The body of the 0.2.3-alpha.9 release page is the template again,
    with the doubled full stop,
    names none of the changes,
    and `isPrerelease` is false
    (the text is built at `.github/workflows/cargo-publish.yml` line 1226).
    A reader of the release page learns nothing of the README's new glibc section or of the control.
- L-9 (two gaps the merge readers named):
  - the arm where `current` leads elsewhere has no control at the writer's level:
    standing.
    `surviving_target` is called in `src/cli.rs` line 220 and in `src/link_tests.rs` only.
    A search of `tests/shim.rs` and `src/link_tests.rs` for a fixture naming an older install finds `tests/shim.rs`
    line 2636 alone,
    whose body this read did not re-read,
    and the alpha.8 read found no fixture that runs `link` from an older folder's own path
    while `current` names a newer one.
    No run in this state is recorded.
    What is lost:
    a link that names a folder the next install removes,
    so a search through it runs the next tool unshadowed and uncapped
    until `link` repairs it (`README.md` line 1231 says such a link dangles).
  - the container task has no recorded run since `doc/container-check-runs/run-of-2026-11-30T20-25-46-05-00.txt`:
    standing.
    Nothing in this release is something the task checks,
    and nothing is lost.

### 4. The README's glibc sentence

It claims four things (`README.md` lines 33 to 41):
the Linux archive is built on the Ubuntu 24.04 runner of its release job;
so it is linked against glibc 2.39 and starts on a host with glibc 2.39 or newer;
no archive of it runs on a `musl` machine,
because no build job names a `musl` target;
and `doc/decision/container-base-distro.md`,
section "Shipped release binaries keep their glibc floor",
records the figure.
The first is true as read:
the matrix has `ubuntu-24.04` for x86_64 and `ubuntu-24.04-arm` for aarch64 (workflow lines 1051 and 1053),
and the build is `cargo build --release --locked` (line 1084).
The number comes from the decision page lines 109 to 111:
Launchpad's `2.39-0ubuntu8.9` for noble and the `ldd --version` reading in the Docker Hub image,
and from the commit message of `2ee7ba48ee`,
which repeats it.
This crate's own tests do not hold the sentence.
The control that does is in `mpm-shadow`,
skips a sibling README that is absent,
and is weak where L-2 says.
Which half nothing proves:
that 2.39 is the binary's floor and that the `musl` refusal was seen on this archive (L-3).
The same section is in all four READMEs,
by the messages:
`2ee7ba48ee` added it to this one,
`cargo-shadow`'s and `pnpm-shadow`'s,
and `642bf04613` to `mpm-shadow`'s.

### 5. The dependency change

`635bdf0b00` (2026-12-08T01:54:57-05:00,
the daily update) moved,
in `Cargo.lock`:
`getrandom` 0.4.3 to 0.4.4 (lines 117 to 120),
`memchr` 2.8.3 to 2.8.4 (lines 152 to 155),
`r-efi` 6.0.0 to 7.2.0 (lines 198 to 201) and `serde_json` 1.0.154 to 1.0.157 (lines 246 to 249),
each with its checksum;
in `Cargo.toml`:
line 82,
`serde_json = ">=1.0.154"` to `">=1.0.157"`.
The release commit `3fb311df2f` moved only the crate's own version (`Cargo.toml` line 3,
`Cargo.lock` line 159).
The calls:
- `serde_json` is called on a path a person meets.
  `serde_json::from_str(&text)` at `src/shadow_identity/launcher_chain.rs` line 60 is in `record_target`,
  reached by `shadow_behind` (line 126) from `src/real_binary.rs` line 308,
  for each candidate the PATH lookup would return,
  and from `src/link.rs` line 203.
  It parses only when a file `<candidate>.launch` is readable (line 59 returns first),
  that is,
  for a person whose tool stands behind an `mpm-shadow` launcher.
- `memchr` is no line of this crate's;
  the lock gives it as a dependency of `serde_json` only (line 252),
  so it runs inside `serde_json` on that same path (read from the lock,
  not from the crate's source).
- `getrandom` is a dependency of `tempfile` only (lock line 282),
  and `tempfile` is a dev-dependency (`Cargo.toml` lines 61 to 63),
  used by `tests/` and by `src/test_scratch.rs`,
  declared `#[cfg(test)]` (`src/lib.rs` lines 263 and 264).
  It is not in the shipped binary.
- `r-efi` is a dependency of `getrandom` only (lock line 124),
  and no line of this crate names it.
  The lock does not say for which targets,
  so whether the Linux binary links it was not read.
The shipped build uses the lock (`--locked`,
  workflow line 1084).
The cargo registry folder was not opened and the changes of the four crates were not read.

### 6. What the crate prints when a program is slow or stopped at a cap

The statement that this crate prints no such line is true,
and the bounds page is wrong for this crate (M-1).
The sentence "this crate and `mpm-shadow` print [a line] when a program is slow" is true of `mpm-shadow` alone.
This crate prints nothing for slowness.
The only timed print is `did_not_go_line` (`src/output_cap/what_a_stopped_or_failed_run_prints.rs` line 254,
printed at `src/output_cap.rs` line 483),
for a killed tool the system did not report gone within `STOP_KILL_BOUND`,
300 ms after the `SIGKILL` the shadow sent.
The other two prints are `stopped_line` (line 162,
printed at `src/output_cap.rs` line 591) when a stream passes the cap,
and `could_not_pass_on` (line 299,
printed at `src/output_cap.rs` lines 575 and 636) when the output cannot be delivered.
The grace of 5 s (`STOP_GRACE`) is spent in silence,
and a wait on the pipes has no deadline.
The alpha.8 read page does not hold that statement:
`rg` over `package/*/cli/doc/second-pass-read-*.md` for `prints no such line`,
`prints no line`,
`when a program is slow` and `a program is slow` finds two hits about other lines in other crates' pages
and none about this crate (positive control:
`monochromatic-search-shadow` hits in this crate's pages).
The statement is in the merge message of `0ddb20fadc`,
item (5) of "NAMED,
NOT HELD".

## What the earlier read's findings became

- M-1:
  mended by `597f5c98d3` (README lines 1005 to 1024,
  `src/refused_start.rs` lines 566 to 576,
  the page's M3 section).
- M-2:
  mended by `597f5c98d3`,
  the same lines.
- L-1:
  standing (point 3).
- L-2:
  standing (point 3).
- L-3:
  standing (point 3).
- L-4:
  standing (point 3).
- L-5:
  standing (point 3).
- L-6:
  standing (point 3).
- L-7:
  first and second bullets standing;
  third partly mended by `597f5c98d3`;
  fourth mended by `597f5c98d3` and `846740539b`.
- L-8:
  all three bullets standing;
  the release page body met again by this release (point 3).
- L-9:
  both bullets standing (point 3).

## What was not verified

- Nothing ran.
  Every "would fail",
  "cannot fail" and "passes" here is read from the code,
  not seen,
  including the control's behaviour on a removed listed file and on the possessive.
- The red logs and the test logs that the merge messages name are in lane folders outside the repository and were not
  read.
- No release archive was downloaded,
  so the binary's glibc symbol versions,
  and whether it starts on `musl`,
  were not looked at.
- The changes of `serde_json`,
  `memchr`,
  `getrandom` and `r-efi` were not read,
  and the cargo registry folder was not opened.
- Whether `r-efi` is linked on the Linux target was not read.
- `README.md` was read at lines 1 to 60 and 978 to 1090,
  and elsewhere only by search
  (`dangle`,
  `utf-8`,
  the sibling names,
  `glibc`,
  `musl`);
  `tests/` files other than the control were not read,
  only searched;
  `src/shadow_identity/arrival_marker.rs` was read at lines 28 to 56 only.
- The messages of `c0584abdbc` and `597f5c98d3` were read with long lines cut at 400 characters.
- The task selector of the continuous checks was not read:
  only the workflow lines that name a test task or this crate.
- Sibling crates were read only at the sections the crate's README and docs name,
  and the `mpm-shadow` alpha.43 read page only at the control's passages.
- The first reading of the working tree was at `HEAD` `76f7e7f956`;
  `HEAD` moved to `de32eb42ac` during the read,
  and the crate's tree was checked equal to the tag at both.
