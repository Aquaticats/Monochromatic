# Second-pass read of `monochromatic-search-shadow` 0.2.3-alpha.8, read at 2026-12-07T22:07:47-05:00

Unapproved and non-final.
This is a second pass by a Claude model (Sonnet) on a release whose rounds were written by agents of the same vendor,
so it is not an independent review.
Only the owner declares completion.
Nothing was run:
no build,
no test,
no program of the release,
no container and no pseudo-terminal.
The reader changed no file of the repository and committed nothing.
A claim in a finding is either looked up in a named file at a named line,
or it says that it is reasoned and not run.
"No record of a run" means that the crate's pages,
the commit messages of the release and the kept logs were searched
for a run of that state and none was found.
Where runs happened but their logs are not in the repository,
the finding says so.

## What was read

- The release.
  `git log --format='%h %cI %s' --max-count=4 -- package/search-shadow/cli/Cargo.toml` gives
  `601bd6ae7a` (0.2.3-alpha.8,
  2026-12-08T01:04:25Z,
  a version bump of `Cargo.toml` and `Cargo.lock` only),
  `871ab7abee` (0.2.3-alpha.7,
  2026-12-07T22:52:03Z),
  `8afd698d27` and `b951bb7fcc`.
  The release is on `main` and carries the tag `monochromatic-search-shadow-v0.2.3-alpha.8`.
- `git diff 871ab7abee 601bd6ae7a -- package/search-shadow` was read whole.
  Its paths are `Cargo.lock`,
  `Cargo.toml`,
  `README.md`,
  the alpha.7 read page,
  the new page `doc/the-parts-of-a-refused-start-pinned-on-every-start-path-of-2026-12-07.md`,
  the edited `README.md` and `red-before-the-change-three-controls.txt` of `doc/the-parts-of-a-refused-start-of-2026-12-07/`,
  `src/announce.rs`,
  `src/launch.rs`,
  `src/lib.rs`,
  `src/link.rs`,
  `src/link_tests.rs`,
  `src/output_cap.rs`,
  `src/refused_start.rs`,
  `src/refused_start_tests.rs`,
  `src/shadow_identity/vetted_program.rs`,
  `src/shim.rs`,
  `tests/a_candidate_the_caller_may_not_execute.rs`,
  `tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs` and `tests/shim.rs`.
- The working tree equals the tag for this crate:
  `git diff --stat 601bd6ae7a -- package/search-shadow`,
  run at the repository root,
  prints nothing (`HEAD` is `bb23a856c7`).
  Every line number in this page is therefore the same at the tag and in the working tree.
  The sibling crates were read at the tag (extracted with `git archive` into the notes folder),
  and `cargo-shadow` also at `HEAD`,
  where `git diff --stat 601bd6ae7a HEAD` shows the sources of `pnpm-shadow` and `mpm-shadow` that the findings name unchanged
  and `package/cargo-shadow/cli/src/refused_start.rs` rewritten.
- The messages of `89d994bc0f`,
  `3bf3814a39`,
  `ed50852bb5`,
  `8587b3ab04`,
  `42733c7f31` and `601bd6ae7a` were read whole.
  The first four of the six named points come from the merge readers' "named,
  not held" lines in the two merge messages;
  the fifth and the sixth are the task's own.
- Read whole,
  as they stand:
  `src/refused_start.rs`,
  `src/refused_start_tests.rs`,
  `src/shadow_identity/vetted_program.rs`,
  the new page of this release,
  the previous read page,
  and the diff of every file.
- Read in ranges,
  with the diff beside them:
  `src/link.rs` lines 60 to 415,
  `src/link_tests.rs` lines 380 to 562,
  `src/cli.rs` lines 150 to 342,
  `src/shim.rs` lines 255 to 430,
  `src/announce.rs` lines 380 to 488,
  `src/output_cap.rs` lines 196 to 346,
  `src/launch.rs` lines 1 to 193 (comment lines dropped from line 95),
  `src/lib.rs` lines 160 to 190,
  `README.md` lines 278 to 311,
  446 to 460 and 930 to 1290,
  `tests/shim.rs` lines 262 to 345,
  1560 to 1600 and 2296 to 2860,
  `tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs` lines 86 to 355 and 560 to 803,
  `tests/a_candidate_the_caller_may_not_execute.rs` lines 440 to 564.
  The rest of those files was not read;
  every "no control reaches this" claim in a finding rests on a search of `src` and `tests`,
  and each such search is named in the finding.
- Sibling claims were checked against the sibling code:
  `package/pnpm-shadow/cli/src/refused_start.rs` (`the_message`,
  `describe_refused_start`),
  `package/cargo-shadow/cli/src/refused_start.rs` (`printed`,
  `the_status_part`) at the tag and at `HEAD`,
  the `cargo-shadow` README lines 985 to 1135 at `HEAD` and lines 996 to 1031 at the tag,
  `package/mpm-shadow/cli/src/toolchain/launcher/starting_it.rs` lines 225 to 430,
  and `package/mpm-shadow/cli/src/start_failure.rs` lines 270 to 400.
- Also read:
  the `Cargo.toml` `include` list,
  the `test:container` task of `mise.toml` and the `Containerfile`,
  `doc/container-check-runs/`,
  `toolchain.plan.jsonc` lines 378 to 420,
  `toolchain.lock.json` at `HEAD` lines 770 to 830,
  the workflow files by a search for the crate's name,
  and the alpha.8 release page (`gh release view`,
  read only).

### The previous read's findings, as this release leaves them

- M1 (no control pins the status part's words) is mended as the read asked:
  the helper `the_status_part_holds_its_own_words` (`src/refused_start_tests.rs` lines 144 to 160,
  `tests/shim.rs` lines 1808 to 1825) types the label and reads the number and the tool's name.
  What it leaves unpinned is L-1.
- M2 (the replacing start and the check's two child arms had no control) is mended by three controls
  (`tests/shim.rs` lines 2054,
  2108 and 2233).
  What remains is L-3 and L-6.
- M3 (the README said every shadow prints these parts) is mended in the README and the doc of `exit_status_part`.
  The sentences that mended it are themselves wrong or stale:
  M-1 and M-2.
- L1 (three parts,
  then two) is mended:
  `README.md` lines 990 to 993 now say "two parts or three".
- L2 (words that say one line) is mended for the printed sentence
  (`src/refused_start.rs` line 417 now ends "if this part comes back") and for most doc comments,
  pseudocode and test names;
  the leftovers are L-7.
- L4 (the `'\r'` arm) is mended by `a_program_path_that_holds_a_carriage_return_keeps_it_on_one_line`
  (`src/refused_start_tests.rs` lines 641 to 677).
  The second half of that finding (`a_fault_no_arm_knows_keeps_the_systems_words_alone` had a green reading only) has no recorded status:
  the control now also reads the status words (`src/refused_start_tests.rs` lines 591 to 594),
  and whether its red reading is among those the merge message counts was not looked up,
  since those logs are outside the repository (L-6).
- L6 (the kept red log lost three colons) is mended:
  the diff of `red-before-the-change-three-controls.txt` puts a colon back after each `<build scratch path>`.
- The alpha.6 read's L4 (musl rows naming gnu archives),
  which the alpha.7 read carried as not mended,
  is moot:
  the lock row of `HEAD` holds a `linux-arm64` row and a `linux-x64` row and no musl row,
  and their sha256 values equal the release's asset digests.
- The alpha.7 read's L3 and L5,
  and the alpha.6 read's L2 (the release page body),
  which the alpha.7 read carried as not mended,
  were not touched by this release;
  they are carried in L-8.

## High

None found.
The one change of what the program prints is the tail of one sentence;
every other change is a comment,
a doc,
a test,
or the version.

## Medium

### M-1: the README says the launcher of `mpm-shadow` prints three parts, and only the arm for a file open for writing does

Where:
`README.md` lines 1012 to 1017,
`src/refused_start.rs` lines 582 to 587 (the doc of `exit_status_part`),
and `doc/the-parts-of-a-refused-start-pinned-on-every-start-path-of-2026-12-07.md` lines 108 to 110.

What the sentences say:
"`mpm-shadow` prints three parts for a start its own launcher mode meets,
whose status part says the number and the shell convention and leaves out that nothing of the tool ran".

What the code does,
in `package/mpm-shadow/cli/src/toolchain/launcher/starting_it.rs` (the file is the same at `HEAD`):

- a program that is not a file (line 315 and `report_program_not_found`,
  lines 444 to 454):
  two notices,
  `not starting ...: no file exists there` and the advice,
  no status sentence,
  and status 127;
- a chain that leads back to the launcher (lines 334 to 343):
  one notice,
  `mpm-shadow: {problem}`,
  and status 126;
- a file the kernel finds open for writing (lines 372 to 387):
  three notices,
  the cause,
  `what to do` and the status sentence,
  and status 126;
- `NotFound` (lines 389 to 401):
  two notices,
  the cause and `what to do`,
  no status sentence,
  and status `NOT_FOUND_EXIT_CODE`,
  which is 127;
- any other answer (lines 402 to 412):
  two notices,
  the cause and the status sentence,
  no `what to do`,
  and status 126.

So only the arm for a file open for writing prints three parts;
the other arms print one part or two.
The shadow mode half of the sentence (`package/mpm-shadow/cli/src/start_failure.rs` lines 355 to 392) matches the code.

What a person meets:
a reader who takes the README's word for what a launcher refusal prints is wrong for every state but one.
A launcher start of a program that is gone prints a cause and a repair and ends 127 with no sentence about the number;
an unknown cause prints no repair.
The merge message of `89d994bc0f` records that the reader of that merge matched "launcher mode three parts" to the source,
so the sentence passed one review.

Whether a run has met it:
no record of a run.
This is prose about another crate,
and no control of this crate reads it.

Read and not run.

Smallest repair:
name only the arm that prints three parts,
or drop the per-arm account of `mpm-shadow` and point at its own README.

### M-2: the README says every refusal of `cargo-shadow` is two parts; that held at the tag and is false on `main`

Where:
`README.md` lines 1001 to 1011,
`src/refused_start.rs` lines 571 to 581,
and the new page lines 98 to 107.

What the sentences say:
"`cargo-shadow` prints its cause and then a status part of its own,
...
and it prints no repair part before them,
so every refusal of that shadow is two parts".

What the code does:

- At the tag,
  `package/cargo-shadow/cli/src/refused_start.rs` `printed` (lines 165 to 176) is
  `format!("{}\n{}", self.the_cause(), the_status_part())`,
  and its README (lines 1010 to 1019) says "prints two parts".
  The sentence was true when it was written and shipped.
- On `main`,
  `printed` (lines 204 to 217) answers the cause,
  `what to do` and the status part.
  The change is `b9de35260d`,
  which is an ancestor of `main` and of the `cargo-shadow` 0.1.5-alpha.39 release
  (`29bf93ad05`,
  2026-12-08T02:30:31Z,
  about an hour and a half after this release).
  `package/cargo-shadow/cli/README.md` lines 1012 to 1028 now says "prints three parts" and,
  of this crate,
  "`search-shadow` prints its repair part only when it has advice for the state,
  so it prints two parts or three".

So the two READMEs contradict each other on `main`,
and the `search-shadow` one is the stale one.
No test or script holds either sentence;
the only guard is the date in the prose ("read on 2026-12-07").
The README of this crate ships in the release archive (`.github/workflows/cargo-publish.yml` line 1120),
so a person with the alpha.8 archive reads this sentence beside a `cargo-shadow` that prints a repair part.

What a person meets:
a wrong statement about a sibling's output,
in a file they were given with the binary.

Whether a run has met it:
no record of a run;
the change of `cargo-shadow` is in that crate's release note ("a refused start says what refused and what to do for each state").

Read and not run.

Smallest repair:
the same as M-1,
since a per-sibling account of another crate's output has no guard and went stale within hours.

## Low

### L-1: the status part is pinned at three tokens, and the README promises more

Where:
`src/refused_start_tests.rs` lines 144 to 160,
`tests/shim.rs` lines 1808 to 1825,
`src/refused_start.rs` lines 599 to 605,
`README.md` lines 1058 to 1064.

What the code does:
the helper asserts `starts_with("search-shadow: exit status: ")`,
`contains("exits with 126")` (with 126 read from `EXEC_FAILED_EXIT_CODE`) and ``contains("`rg`")``.
The README says the part also says that 126 is "the shell convention for a program that was found and could not be started",
that it is not "a status of the tool's own",
and "that nothing of the tool ran".

What a person meets:
change the builder to ``search-shadow: exit status: search-shadow exits with 126, `rg` `` and every control stays green,
because the equality compares the print with the builder.
A person would then read a status part that no longer says that nothing of the tool ran.

Whether a run has met it:
no record of a run.
The helper's own doc says the crate's status is "pinned against a literal status elsewhere";
that holds (`Some(126)` stands at `tests/a_candidate_the_caller_may_not_execute.rs` lines 479 and 540),
so the number cannot drift;
the clauses can.
The previous read's M1 asked for exactly the three tokens,
so this is the residue of the fix and not a miss of it.

Read and not run.
Smallest repair:
one more `contains` for the clause "nothing of `rg` ran".

### L-2: the one printed sentence this release changed has no control

Where:
`src/refused_start.rs` line 417:
"... Run the command again;
a lookup that finds nothing at all says so instead,
and if this part comes back,
install the real `{tool}` again".

What the controls read:
`a_gone_program_says_no_file_is_there_and_what_to_run` (`src/refused_start_tests.rs` lines 352 to 390) reads
"is no longer there" and "Run the command again" (lines 382 to 389).
A search of `src` and `tests` for `comes back`,
`install the real` and `this line returns` finds the source line alone.

What a person meets:
put "this line returns" back,
or delete the advice to install the real tool,
and every control stays green.
The page (its section "L2:
words that said one line") reports the change as mended.

Whether a run has met it:
no record of a run.
Read and not run.
Smallest repair:
one `contains` on the tail in `a_gone_program_says_no_file_is_there_and_what_to_run`.

### L-3: the two terminal controls need a pseudo-terminal, fail where there is none, and rest on a claim that is not true

Where:
`tests/shim.rs` line 1639 (`assert!(master_number >= 0, "a pseudo-terminal is opened")`),
line 1675 (`.expect("the terminal's slave opens")`),
the controls at lines 2054 and 2108,
and the claims at lines 1620 to 1621 and 1688 to 1689
("the only wiring that reaches the start replacing the shadow's process").

What the code does:
both controls fail,
and do not skip,
where `posix_openpt` or the open of the slave fails.
The messages read as statements of success and name neither `/dev/ptmx`,
`/dev/pts` nor the error.
The crate's other controls that need a terminal return silently when `script` is missing
(`tests/the_output_cap.rs` lines 693,
763 and 859,
`tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs` line 571),
and the comment at `tests/the_output_cap.rs` lines 679 to 680 itself says that a silent skip "would look green while proving nothing".
Failing is the safer of the two choices;
the gap is that the failure does not say what the host lacks.

The claim is not true:
`cap_applies` is `!stream_is_terminal && !cap_never_applies_to(tool_name)`
(`src/output_cap/what_the_cap_applies_to.rs` lines 182 to 195),
and `src/shim.rs` lines 382 to 384 and 410 to 412 skip both child paths when the shadow is inside a chain.
So a link named `ncdu` with piped streams,
or a shadow reached from a chain,
also reaches `replace_process` (`src/shim.rs` line 417) with no terminal.
`make_world` (`tests/shim.rs` lines 299 to 320) links `rg`,
`grep`,
`find` and `bfs` only;
an `ncdu` link and stand-in would be two lines.

What a person meets:
a maintainer whose host has no devpts (a chroot or a sandbox) meets two failures that read "a pseudo-terminal is opened".
Which hosts that is,
the repository's records do not say.

Whether a run has met it:
no record of a run;
every recorded run of the suite (the page's section "What was run",
and the merge messages) was on a host with a pseudo-terminal.
The merge message of `89d994bc0f` names the gap and leaves its size to the coordinating session.
No workflow of the repository runs this crate's tests
(`push-checks.yml` does not name the crate;
`cargo-publish.yml` packages it and starts the built binary with `--version`);
that rests on a search of the workflow files,
not of the task selector.

Read and not run.
Smallest repair:
reach the replacing start with an `ncdu` link and no terminal,
or name `/dev/ptmx` and the error in the two asserts.

### L-4: the waits and bounds of the new and changed controls cite a reason and no measurement

Where:
`tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs` lines 94 to 120 (600 polls,
5 ms apart) and lines 260 to 276 (`wait_until_the_process_is_named`,
which the descriptor control calls at line 670);
`tests/shim.rs` lines 1739 to 1740 (`Duration::from_secs(60)`),
1657 (`[0; 128]`),
1744 (`[0; 4096]`) and 1762 (`from_millis(5)`).

What the code does:
the doc of the polls says "A start takes microseconds and a slow machine still finishes one well inside three seconds",
which is a reason and not a measurement or a decision.
The comment at `tests/shim.rs` line 1736 says why a bound exists and not why it is a minute.
The helper's other numbers are unnamed literals.
The repository's rule against magic numbers in tests (`AGENTS.md` line 1664) reaches them;
its rule that a limit cite a measurement or a decision (line 1673) names shipped limits,
and the `include` list of `Cargo.toml` (lines 7 to 13) does not ship `tests/`.

What a person meets:
on a slow host the wait ends on its bound and the control fails with the last name read.
It cannot pass that way (see point 5).

Whether a run has met it:
no record of a run that timed out.
The one recorded failure of the descriptor control was the sixteen-character literal,
and the message of `42733c7f31` says "Not shown:
the failing interleaving itself".

Read and not run.

### L-5: half of `every_link_of_two_installs_resolves_after_the_older_folder_goes` cannot fail for the regression it names

Where:
`tests/shim.rs` lines 2747 to 2755 (the newer version is installed,
`current` is pointed at it,
`link` runs through `current`),
lines 2804 to 2838 (the older folder is removed,
every link is resolved and started),
lines 2792 to 2802 (the `read_link` equality).

What the code does:
`link` runs from the newer program,
so under the writer before the fix the link would name the newer version's folder.
The control then removes the older folder,
which that link survives.
The resolve and the start through the link cannot fail for the writer's regression;
only the `read_link` equality can.
The same equality stands in `a_dangling_link_from_an_older_release_is_repaired_and_then_survives_an_upgrade`
(lines 2687 to 2694),
and `a_link_written_in_a_version_folder_resolves_after_an_upgrade_removes_it` (lines 2582 to 2609)
already fails for the writer through its resolve after the removal,
because it runs `link` while only the older version is installed.

The message of `ed50852bb5` says that,
run against the writer before the fix,
this control's "links dangled once the older version's folder went".
By that trace this is not what the control does:
it would fail at the equality before the removal.
The log of that run is outside the repository (the merge message names a lane folder),
so which assertion failed could not be looked up.

What a person meets:
nothing;
the name promises a removal that the control does not test for the writer.

Whether a run has met it:
the merge message records a FAIL by name for the control with `cli.rs` line 220 reverted;
which assertion failed is not recorded in the repository.
Read and not run.
Smallest repair:
one sentence in the control's doc that the equality is the part that can fail.

### L-6: the red readings of this release's controls are not kept in the repository, and the guard control has none

Where:
the new page (its sections "M1",
"M2" and "L4",
which say the readings "were shown to fail" and that the control "is red when"),
the merge message of `89d994bc0f`,
and `tests/shim.rs` line 2054.

What the records hold:
the alpha.7 round committed its red log
(`doc/the-parts-of-a-refused-start-of-2026-12-07/red-before-the-change-three-controls.txt`);
this round and the link round did not.
The merge message gives counts from logs in a lane folder:
7,
7 and 3 FAIL for the three planted builders,
1 FAIL for the removed `'\r'` arm,
1 FAIL for the joined parts.
The guard control `a_terminal_on_both_streams_reaches_the_start_that_replaces_the_shadow` has "no red in any log" by the same message.
It can fail only when the marker does not begin `exec <the shadow's process number> `,
which `arrival_value` (`src/shadow_identity/arrival_marker.rs` lines 269 to 284) and `src/shim.rs` lines 409 to 412 make true of a capped start;
that is reasoned,
not run.

What a person meets:
a reader of the page cannot look up the readings it reports.
Runs happened;
their logs are not in the repository.

Read and not run.

### L-7: words and descriptions that the code does not match exactly

- "line" for a part.
  The new page says the doc comments,
  pseudocode and test comments of the files it lists "say parts now";
  `src/launch.rs` line 11 ("instead of this crate's line") and `tests/a_candidate_the_caller_may_not_execute.rs` line 456 are in those files.
  The same word also stands in `src/refused_start.rs` lines 42,
  52,
  168,
  188,
  394 and 423,
  in the test name `a_program_the_check_accepts_is_started_and_prints_no_line` (`src/refused_start_tests.rs` line 680),
  and in the assert messages at `tests/shim.rs` lines 1859,
  1863,
  1868,
  1951,
  1955 and 1959.
- A comment that implies a start mode the run does not take:
  `tests/a_candidate_the_caller_may_not_execute.rs` lines 548 to 549 say "this is the mode a search runs in:
  the announcement's child start is the other one",
  which reads as the replacing start against the announced child start.
  `World::run` (lines 201 to 214 of that file) ends in `command.output()`,
  which pipes both streams,
  and a piped run takes the capped child path (`src/shim.rs` lines 409 to 412),
  which is the premise the previous read's M2 corrected in `tests/shim.rs`.
- The third part is described as `pnpm-shadow`'s apart from the label and the tool's name
  (`README.md` lines 1058 to 1059,
  `src/refused_start.rs` lines 566 to 568).
  `package/pnpm-shadow/cli/src/refused_start.rs` line 217 holds "pnpm-shadow exits with 126 ... not an exit status of pnpm's own,
  and nothing of pnpm ran",
  and `src/refused_start.rs` line 603 holds "search-shadow exits with 126 ... not an exit status of `rg`'s own,
  and nothing of `rg` ran":
  the shadow's own name also stands in the body,
  and this crate puts the tool's name in backticks where the other does not.
- The comment at `src/refused_start.rs` line 282 says "`pnpm-shadow` and `mpm-shadow` print `what to do:` here,
  so one reading serves all of them";
  the launcher of `mpm-shadow` prints no `what to do` in one of its arms (M-1).

None of these changes what a person does.
No record of a run;
read and not run.

### L-8: findings of the earlier reads that this release did not touch

- The alpha.7 read's L3:
  `shown_on_one_line` (`src/refused_start.rs` lines 632 to 663) still spells only `\n` and `\r`,
  so an escape sequence,
  a backspace,
  a vertical tab or a form feed in a path or in the system's words reaches the terminal.
  `Path::display` is still used at lines 276,
  418,
  427,
  461,
  472,
  481,
  503 and 547,
  so a path with bytes that are not UTF-8 shows U+FFFD in the first part and in `chmod u+x <path>`,
  which then name a file that does not exist;
  `src/readable_path.rs` exists for this and `link` uses it.
  No record of a run:
  `README.md` line 1202 says this machine's file system refuses such names.
- The alpha.7 read's L5:
  `src/shadow_identity_tests.rs` is not in the diff of this release,
  so the bounds control still reads its record from the constant it checks;
  this read did not re-read that file.
- The alpha.6 read's L2,
  carried by the alpha.7 read as not mended:
  the release page body of alpha.8 (`gh release view monochromatic-search-shadow-v0.2.3-alpha.8`) is the same text as before:
  "monochromatic-search-shadow v0.2.3-alpha.8.
  Not published to crates.io:
  a version labelled alpha or beta goes to GitHub releases only.. Linux only (x86_64 and aarch64 gnu)...".
  It names none of the changes,
  still has the doubled full stop (built at `.github/workflows/cargo-publish.yml` line 1226),
  and `isPrerelease` is false.

All three are read and not run.

### L-9: two gaps the merge readers named, which no run has met

- The arm where `current` leads elsewhere has no control at the writer's level.
  `a_current_link_that_leads_to_another_program_is_not_named` (`src/link_tests.rs` lines 547 to 562) calls `surviving_target` alone,
  and no control hands its answer to `link_shadows` or runs `link` from an older install's own path while `current` names a newer one.
  A person reaches the arm by starting an older install by its own path.
  `link_into` then prints `linked <link> -> <that version folder's path>` (`src/cli.rs` lines 281 to 287),
  the link names a folder the next install removes,
  and a search through it then runs the next tool on `PATH` unshadowed
  until the next `link` repairs it (`src/cli.rs` lines 299 to 306).
  `README.md` lines 1213 to 1227 do say that such a link dangles.
  No record of a run in this state.
  Smallest repair:
  one fixture control that runs `link` from the older folder's own path while `current` names the newer,
  and reads the link.
- The container task has no recorded run since `doc/container-check-runs/run-of-2026-11-30T20-25-46-05-00.txt`,
  so none for the releases between that run and this one
  (searched in the crate's `doc` folder only).
  The task checks no part of this release (point 4),
  so this is a gap in the crate's habit and not a miss of this release.
  No record of a run;
  the crate's pages give the network the image build needs as the reason.

Both are read and not run.

## What the six named points answer

### 1. Would `a_link_written_from_an_installed_program_names_the_current_path_not_the_version_folder` fail if `cli.rs` handed the writer the version folder again?

No.
The control (`src/link_tests.rs` lines 491 to 542) calls `surviving_target(&program)` itself and hands that answer to `link_shadows`,
so it never enters `link_into` (`src/cli.rs` lines 194 to 342),
where line 220 is `let target: PathBuf = surviving_target(&executable);`.
The merge message of `3bf3814a39` records that the control passed with that line reverted,
and `8587b3ab04` corrected the control's doc to say so:
the TSDoc now says it "does not see which path `cli.rs` hands the writer".
What the control holds is that `link_shadows` spells its argument as given
and that `surviving_target` answers `<tool folder>/current/search-shadow` for the install layout.
Its `assert_ne!` against the program's own path cannot fail once the `assert_eq!` passes,
since the two paths differ by construction.
Its only recorded red came from editing the test's own argument.
A `cli.rs` regression is caught,
by reasoning,
by the fixture controls in `tests/shim.rs`:
`every_link_of_two_installs_resolves_after_the_older_folder_goes` (the equality,
see L-5),
`a_dangling_link_from_an_older_release_is_repaired_and_then_survives_an_upgrade` (lines 2687 to 2694),
and `a_link_written_in_a_version_folder_resolves_after_an_upgrade_removes_it` (lines 2602 to 2609).
None was run by this read.

### 2. Do the two terminal controls need `/dev/pts` and fail, not skip?

Yes.
`tests/shim.rs` line 1639 asserts that `posix_openpt` answered a descriptor,
and line 1675 expects the slave to open;
there is no early return.
The crate's other terminal controls return silently when `script` is missing (see L-3).
No record of a run on a host without a pseudo-terminal.

### 3. Does a control at the writer's level hold the arm where `current` leads elsewhere?

No.
`a_current_link_that_leads_to_another_program_is_not_named` (`src/link_tests.rs` lines 547 to 562) calls `surviving_target` alone.
No control hands that answer to `link_shadows`,
and no fixture runs `link` from an older version's own path while `current` names a newer one.
Confirmed by search:
`surviving_target` is called in `src/cli.rs` and `src/link_tests.rs` and nowhere else.
A person reaches the arm only by starting an older install by its own path;
`link_into` then prints `linked <link> -> <that version folder's path>` (`src/cli.rs` lines 281 to 287)
and nothing says the link names a folder the next install removes.
`README.md` lines 1213 to 1227 do say that such a link dangles at the next upgrade.
The documented step runs the program after the install has moved `current`
(`toolchain.plan.jsonc` lines 385 to 407;
`package/mpm-shadow/cli/src/toolchain/install_archive.rs` points `current` and removes the older archives at lines 278 to 283,
and the module doc of `package/mpm-shadow/cli/src/toolchain/sync.rs` lines 5 to 6 puts the postinstall commands after the installs;
the order was not traced further).
No record of a run in this state.
This is L-9.

### 4. Did neither round run the container task, and does it matter?

Confirmed by the new page (its section "What is not done") and by the merge message of `3bf3814a39`.
The task (`mise.toml`,
`test:container`) builds an image from `Containerfile`,
copies the release binary to `/usr/local/bin/search-shadow`,
and checks which names `link` lists,
that `--version` is the real tool's plus one line,
the disk priority,
the process names,
and the refusals at a repository root.
It reads no refused-start part and no `current` layout (a binary in `/usr/local/bin` takes the fallback of `surviving_target`).
This release changes the tail of one printed sentence and nothing the task checks,
so the unrun task would have shown nothing about it.
The last recorded run is `doc/container-check-runs/run-of-2026-11-30T20-25-46-05-00.txt`;
the crate's `doc` folder holds no record of a run for the releases since,
and other pages of the crate give the network the image build needs as the reason (L-9).

### 5. Can the descriptor control's new wait pass when the process is never named, and does its bound cite a measurement?

It cannot pass unnamed.
`wait_until_the_process_is_named` (`tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs` lines 260 to 276)
returns on the first reading equal to the name,
and otherwise returns the last reading after 600 polls;
the caller at line 670 then runs `assert_eq!(name, number, ...)`,
so a process that is never named the descriptor's number fails there with the last reading in the message.
The wait goes on after its bound,
and the assertion is what ends the control.
The loop it replaced compared the name with `"a_shadowed_start"`,
which is sixteen characters,
and the test's own comment (lines 666 to 667) and the message of `42733c7f31` say the kernel keeps fifteen,
so that guard held nothing out;
the diff of `42733c7f31` is the fix.
The bound cites a reason ("a start takes microseconds and a slow machine still finishes one well inside three seconds"),
no measurement and no decision (see L-4).
The fix itself is reasoned from the kernel's naming (`fs/exec.c` and `fs/proc/base.c`,
as the helper's own doc cites them at lines 248 to 250);
the message of `42733c7f31` says the failing interleaving "one run met and no run was made to repeat".

### 6. Is "two parts or three" what `src/refused_start.rs` does on every start path, and does this crate's README say the same?

Yes to both,
for this crate.
The five sites that meet a refused start,
`src/shim.rs` lines 417 to 429,
`src/announce.rs` lines 434 to 447 and 454 to 468,
and `src/output_cap.rs` lines 241 to 259 and 307 to 327,
all call `RefusedStart::say` (`src/refused_start.rs` lines 312 to 320),
which prints `parts()` (lines 249 to 298):
the cause,
the repair part when `advice()` (lines 333 to 348) answers something,
and the status part.
`advice()` answers for a shadow,
`NotFound`,
`PermissionDenied` and `ENOEXEC`,
and nothing for any other answer of the system,
which is the two-part case.
`README.md` lines 990 to 993 and 1065 to 1068 say the same.
The three-part case has a control that reads the printed parts at each of the five sites
(`a_start_check_refusal_prints_the_three_parts_through_both_child_paths` calls two of them as functions,
the other controls start the built program);
the two-part case is held only at the level of `parts()` by `a_fault_no_arm_knows_keeps_the_systems_words_alone`
(`src/refused_start_tests.rs` lines 561 to 601).
So the sentence in the `cargo-shadow` README (lines 1027 to 1028 at `HEAD`) is true of this crate.
What is not true on `main` is this crate's README sentence about `cargo-shadow` (M-2).

## What was not verified

- Nothing ran.
  Every "would fail" and "cannot fail" in this page is reasoned from the code,
  not seen.
- The red logs that the merge messages name are in lane folders outside the repository and were not read.
- No host without a pseudo-terminal was tried,
  and no pseudo-terminal behaviour was checked beyond the recorded green runs.
- The ranges of `tests/shim.rs`,
  `README.md` (lines 1 to 277,
  312 to 445,
  461 to 929 and 1291 to 1344),
  `src/link.rs` (lines 1 to 60),
  `src/link_tests.rs` (lines 1 to 380) and the other files
  that "What was read" does not name were not read.
  The searches that stand in for reading them:
  `comes back`,
  `install the real` and `this line returns` (L-2);
  the literal `126` (L-1);
  `posix_openpt`,
  `openpty`,
  `/dev/pts` and `ptmx` in `src` and `tests` (L-3);
  `surviving_target` (point 3);
  `test:container` in the crate's docs (point 4);
  `search-shadow` in the three workflow files (L-3);
  `126`,
  `could not start`,
  `refused start`,
  `what to do`,
  `three parts` and `two parts` in the unread ranges of `README.md`,
  whose hits (lines 290 to 305 and 454) say nothing that the code contradicts.
- The sibling crates were read only at the sentences this crate's README and docs make about them.
  The other arms of `cargo-shadow` 0.1.5-alpha.39 were not read.
- The CI task selector was not read.
- No release archive was downloaded;
  the lock row's two sha256 values were compared with the digests `gh release view` lists,
  and they are equal.
- The state of issue 6772 on GitHub was not read;
  the merge message of `3bf3814a39` says it stays open.
- The previous read's L5 file (`src/shadow_identity_tests.rs`) was not re-read.
