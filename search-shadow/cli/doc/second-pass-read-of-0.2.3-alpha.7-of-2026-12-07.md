# Second-pass read of `monochromatic-search-shadow` 0.2.3-alpha.7, read at 2026-12-07T18:08:18-05:00

Unapproved and non-final.
This is a second pass by a Claude Sonnet model,
the same vendor as the author of the release,
so it is not an independent review.
The reader changed no file of the repository,
committed nothing,
built nothing,
ran no test and ran no program of the release.
No archive was downloaded.
The release page and the lock row were read as text (`gh release view` for the page,
`git show HEAD:toolchain.lock.json` for the row).
A claim below is either looked up in a named file at a named commit,
or it says that it is reasoned and not run.

## What was read

- The release is the tag `monochromatic-search-shadow-v0.2.3-alpha.7` (`871ab7abee`,
  a version bump of `Cargo.toml` and `Cargo.lock` only).
  The release before is `monochromatic-search-shadow-v0.2.3-alpha.6` (`8afd698d27`),
  an ancestor.
  The merge `7c426ae3ff` is an ancestor of the alpha.7 tag;
  its message was read with `git show --no-patch`.
- `git diff alpha.6 alpha.7 -- package/search-shadow/cli` changes eighteen paths:
  `Cargo.lock`,
  `Cargo.toml`,
  `README.md`,
  the alpha.6 read page,
  the new folder `doc/the-parts-of-a-refused-start-of-2026-12-07/` (a page and five logs),
  `src/announce.rs`,
  `src/output_cap.rs`,
  `src/refused_start.rs`,
  `src/refused_start_tests.rs`,
  `src/shadow_identity/start_name_directory.rs`,
  `src/shadow_identity_tests.rs`,
  `src/shim.rs` and `tests/shim.rs`.
- `package/search-shadow/cli/SPEC.md` does not exist at the alpha.7 tag.
- Read whole,
  as they stand at the tag:
  `README.md`,
  `src/refused_start.rs`,
  `src/refused_start_tests.rs`,
  the previous read
  (`doc/second-pass-read-of-0.2.3-alpha.6-of-2026-12-06.md`),
  the new folder's page,
  and four of its five logs.
  The fifth log,
  the whole-suite run,
  was read at its head and tail and searched for `FAIL`.
- Read whole,
  with the diff beside them:
  `src/shadow_identity/start_name_directory.rs` (lines 1 to 130 and 540 to 764 with comments,
  130 to 540 with comment lines dropped),
  `src/shadow_identity/vetted_program.rs` from line 90,
  `src/shim.rs` lines 255 to 430 with comments,
  1 to 254 with comment lines dropped,
  `src/announce.rs` lines 380 to 488,
  `src/output_cap.rs` lines 196 to 375,
  `src/launch.rs` lines 53 to 152.
- Read only at the changed hunks with their surroundings,
  and searched by `grep` across all of `src` and `tests`:
  `tests/shim.rs` (lines 186 to 218 and 1440 to 1700) and `src/shadow_identity_tests.rs` (the diff and the new controls).
  Every "no control reaches this" claim below rests on those searches,
  not on reading each test file line by line.
- Checked against sibling crates at the same tag:
  `package/cargo-shadow/cli/src/shim.rs`,
  `package/mpm-shadow/cli/src/start_failure.rs`,
  `package/pnpm-shadow/cli/src/refused_start.rs`,
  `package/pnpm-shadow/cli/README.md`,
  and the four crates' copies of the shared identity files.
- Checked against other commits:
  `8bc4e263a2` (the red controls),
  `663511afaa` (the change),
  `dbb629ca7f` (the masking commit).

## High

None found.

## Medium

### M1: no control pins what the third part says, and the content check of the red commit was dropped

Where:
`src/refused_start_tests.rs` lines 290 to 295 and 538 to 543,
`tests/shim.rs` lines 1568 to 1573 and 1650 to 1655.

Every check of the status part is `assert_eq!(parts[N], exit_status_part("rg"))`,
where N is the last part.
The program's output is compared with the function that builds it.
The words of that function (`src/refused_start.rs` lines 579 to 585) are asserted nowhere else:
a search of `src` and `tests` for `exit status:` and `exits with` finds only the builder and its pseudocode.
`a_shadow_is_named_and_the_line_says_what_to_put_first_on_path` reads parts one and zero and never the third.

Input and what goes wrong:
make `exit_status_part` return the empty string.
`parts()` still has three entries,
the shim controls still read three lines (`str::lines` yields the empty third),
and every equality holds.
A person then sees a blank line where the README promises `search-shadow: exit status: <what the number means>`,
and all controls stay green,
including the three whose names say "says what the status 126 means".

History:
the red commit `8bc4e263a2` had `parts[2].starts_with("search-shadow: exit status: ")` in `a_refusal_of_a_shadow_says_what_the_status_means`.
`663511afaa` replaced that literal with the equality,
so the one typed anchor went when the change landed.
The committed red reading (`doc/the-parts-of-a-refused-start-of-2026-12-07/red-before-the-change-three-controls.txt`)
is of the controls of `8bc4e263a2`,
which read `line()` and fail on the count (`left: 1`,
`right: 3`) before any content is read.
The controls at the tag have a green reading only.
So none of them was shown to fail on content.

Fix:
assert the label as a typed literal,
assert that the sentence holds the status number and the tool's name,
and keep the equality as the check that print and builder agree.

### M2: both "exec path" arms of the end-to-end controls are the capped child path, and the replacing start's arm has no control

Where:
`tests/shim.rs` lines 1481 to 1497 (`run_in_its_own_world` ends in `command.output()`,
which pipes standard output and standard error),
line 1512 (the comment "The exec path:
a search,
so the shadow is replaced by the program"),
and the two controls at lines 1504 and 1595.

By `src/shim.rs` lines 409 to 412 and `src/output_cap/what_the_cap_applies_to.rs` lines 87 to 127 and 182 to 195,
a run in which either stream is not a terminal goes to `run_capped`,
and the shadow replaces its process only when both are terminals.
So the first arm of each control runs `run_capped` (`src/output_cap.rs` lines 239 to 259 and 305 to 328),
and the second arm (`--version`) runs `run_announced` (`src/announce.rs` lines 430 to 468).
The assertion "the exec path and the spawn path must print the same parts for one fault" compares capped with announced.

The arm at `src/shim.rs` lines 417 to 429,
where a person at a terminal who typed `rg needle` lands,
has no control that reads its parts:
- `run_shim` is called only from `src/main.rs`.
- `replace_process` and `.say()` appear in no test.
- The only test route to a replacing start is a chain through the arrival marker
  (`tests/the_signals_a_shadowed_run_keeps.rs`,
  `a_replacing_start_hands_the_tool_the_pipe_signal_a_direct_start_gives`),
  which stages no refused start.
- Every test that expects status 126 pipes its streams
  (`tests/shim.rs`,
  `tests/announce.rs` lines 420 to 432,
  `tests/a_candidate_the_caller_may_not_execute.rs` lines 479 and 540).

The same is true of the start check's refusal arms (`src/announce.rs` lines 434 to 447,
`src/output_cap.rs` lines 241 to 259):
the only control of a shadow's refusal is the unit control on `parts()`,
and no run reaches those arms.

The doc page says its real invocation ran "once as a search (the path that replaces the process)"
(`doc/the-parts-of-a-refused-start-of-2026-12-07/README.md`).
The kept reading (`a-real-invocation-at-both-start-paths.txt`) records captured standard error and no stream wiring;
if standard error was captured,
that run was the capped path too.

What goes wrong:
a later edit of `src/shim.rs` line 428 (back to one `eprintln!` of the joined parts,
or a status part dropped for the replacing start only) ships green,
while the release message and the README say every start prints the three parts.
Read,
not run:
no terminal was available to this read.

Fix:
a control that gives the shadow a terminal on both streams (a pseudo-terminal pair),
or a chain staged to a refused start,
and a control that makes the start check refuse a shadow through each of `run_capped` and `run_announced`.

### M3: the README says every shadow prints these parts, and `cargo-shadow` prints one line

Where:
`README.md` lines 990 to 993 ("so a person meets the same parts whichever shadow refuses"),
`src/refused_start.rs` lines 566 to 569 ("so one reading serves every shadow this project ships").

At the alpha.7 tag `package/cargo-shadow/cli/src/shim.rs` lines 445 to 448 and 491 to 494 print `cargo-shadow: could not start <path>: <system words>` and end 126,
with no repair part and no status part.
`package/mpm-shadow/cli/src/start_failure.rs` words the status two ways,
at lines 283 to 287 (no "nothing ran" clause) and 462 to 466 (a different sentence),
neither of them this crate's sentence.
Only `pnpm-shadow` prints the same three parts (`package/pnpm-shadow/cli/src/refused_start.rs` lines 208 to 217).
The red commit's message records the owner's choice as "every shadow tool's refused start prints the exit status as `pnpm-shadow`'s does",
so `cargo-shadow` is still to do at this tag,
and the README states it as done.

What goes wrong:
a person who reads the README and then meets a `cargo-shadow` refusal expects a repair part and a status part and finds neither,
and reads its 126 as `cargo`'s own,
which is the confusion this release set out to end.

Fix:
name `pnpm-shadow` and this crate,
say that `cargo-shadow` and `mpm-shadow` word it differently or not yet,
and correct the module doc line.

## Low

### L1: the README says every start prints three parts, then says some print two

`README.md` line 979 says "Every start this crate cannot make prints three parts",
and lines 1040 to 1043 say a fault no sentence knows prints two.
`a_fault_no_arm_knows_keeps_the_systems_words_alone` (`src/refused_start_tests.rs` lines 509 to 544) holds the two.
A reader of the first sentence expects a repair part for an unknown cause such as `E2BIG`.

### L2: words still say "one line", including a sentence the program prints

- Printed:
  `src/refused_start.rs` line 417 ends "and if this line returns,
  install the real `{tool}` again",
  and it stands in the second of three lines,
  so "this line" names nothing.
- Code docs:
  `src/lib.rs` lines 176 to 178,
  `src/announce.rs` line 48,
  `src/launch.rs` lines 60 and 120,
  `src/shadow_identity/vetted_program.rs` line 242,
  and the module doc of `src/refused_start_tests.rs` lines 2 to 8.
- Pseudocode that calls a `line(...)` function which no longer exists:
  `src/output_cap.rs` lines 237 and 303.
- Tests:
  the comments at `tests/shim.rs` lines 1498 to 1501 and 1574,
  `tests/a_candidate_the_caller_may_not_execute.rs` lines 300,
  505 and 548 to 556,
  and the names `a_program_the_kernel_refuses_ends_with_the_shadow_line_and_126` and `a_shadow_is_named_and_the_line_says_what_to_put_first_on_path`.
- `src/refused_start.rs` line 15 calls the status "this shadow's own convention" while the printed part says "the shell convention" and `src/constants.rs` line 45 does too.

### L3: the part writer escapes two characters, and paths are written lossily

`shown_on_one_line` (`src/refused_start.rs` lines 612 to 643) spells only `\n` and `\r`,
and its doc says those "are the ones that end or repaint a line".
An escape character (0x1b) sequence,
a backspace,
a vertical tab and a form feed also move the cursor or erase a line.
The arrival stop already spells every unprintable character (`README.md` lines 553 to 573,
`path_text` in `src/shadow_identity/arrival_stops.rs`).
Input:
a `PATH` folder whose name holds `ESC [ 2 K`,
with a program in it that fails to start;
the first part writes the sequence to the terminal.
The identity sentence of a shadow (`vet`,
`src/shadow_identity/vetted_program.rs` lines 207 to 213) carries text read from the file's own section the same way.

Every program path in the parts goes through `Path::display`
(`src/refused_start.rs` lines 276,
418,
427,
461,
472,
481,
503 and 547),
which writes U+FFFD for a byte that is not UTF-8.
The crate's own `src/readable_path.rs` says that form "names a different file than the one the program handled" (issue 6783) and `link` uses it.
For a program under such a path the first part,
and the `chmod u+x <path>` of `denied_advice`,
name a file that does not exist.
No run has met either:
this machine's file system refuses such names (`README.md` line 1177),
so this stays Low.

### L4: an arm and a test case that no control shows to fail

- The `'\r'` arm of `shown_on_one_line` (`src/refused_start.rs` line 629) has no control:
  the path in `a_program_path_that_holds_a_line_break_keeps_it_on_one_line` (`src/refused_start_tests.rs` lines 547 to 582) holds `\n` only.
  Delete the arm and every control stays green,
  while `README.md` lines 996 to 997 promise `\r` is shown.
- `a_fault_no_arm_knows_keeps_the_systems_words_alone` has a green reading only:
  the red reading holds three other controls,
  and the plant reading holds the line-break control alone.

### L5: the record half of the bounds control now compares a copy with itself

`the_sentence_beside_the_bounds_quotes_no_marker_the_recorded_run_could_not_have_printed` (`src/shadow_identity_tests.rs` lines 2012 to 2092)
reads `record` from the constant `THE_RECORDED_RUN_SAID` (lines 1979 to 1985,
line 2028).
Its asserts at lines 2071,
2086 and 2090 therefore check the constant against text the constant holds.
The doc says "nothing inside a packaged crate can read the page to notice a drift",
but the crate's `include` list ships only `src/**/*.rs` and the other files named in `Cargo.toml`,
and `tests/shadow_identity_copies.rs` already finds sibling crates from `CARGO_MANIFEST_DIR`.
So a guard that reads the mpm-shadow page could sit in `tests/` without breaking a packaged build.
The copy matches lines 416 to 420 of the page today (checked at the tag),
so no drift has happened.
The change is documented openly in the constant's doc,
which is why this is Low and not Medium.

### L6: the kept red log lost the colons the program printed

In `doc/the-parts-of-a-refused-start-of-2026-12-07/red-before-the-change-three-controls.txt` the masked lines read
"could not start `rg` at <build scratch path> Exec format error" and "... at <build scratch path> No such file or directory",
where the program prints a colon after the path.
The span replaced held the path and its colon.
The commit message of `dbb629ca7f` says "nothing else in any line changed",
and the merge note names this and did not hold it.
A reader of the log is shown output the program does not print.
The fix is to restore the colon after each `<build scratch path>` and say so in the page.

## The previous read's findings

- L1 (the release note says a refused start says what to do next,
  and the crate's refused start did not change):
  mended in the code.
  A refused start now prints a cause part,
  a repair part when a sentence is known,
  and a status part (`src/refused_start.rs` lines 249 to 298).
  The page's own "Answered" note and the README now say so.
  What the release proves of it is narrower than it says:
  see M1 and M2.
- L2 (the release page body names no change):
  not mended.
  The body of the alpha.7 release page,
  read with `gh release view`,
  is the same template as alpha.6,
  including the doubled full stop after "GitHub releases only",
  and names none of the changes of this release.
  Both releases are also not marked as prereleases on GitHub;
  that is unchanged and not raised here.
- L3 (a stray `///` inside three doc sentences):
  mended.
  `src/shadow_identity/start_name_directory.rs` lines 77,
  82 and 223 read as one sentence each at the tag.
  A search of `src` finds no `///` inside a line (the two hits are string literals `"\n/// What:"` in a test).
  The four shadow crates' copies of that file,
  of `src/shadow_identity.rs` and of `src/shadow_identity_tests.rs` are byte-identical at the tag (sha256 prefixes equal),
  so the premise of `tests/shadow_identity_copies.rs` holds.
- L4 (the two musl platform entries of the lock row name the gnu archives):
  not mended.
  The row was read at `HEAD` with `git show HEAD:toolchain.lock.json`,
  because the working tree's copy is modified.
  Lines 806 to 817 give `linux-arm64-musl` the aarch64 gnu archive and `linux-x64-musl` the x86_64 gnu archive.
  The release holds only the two gnu archives and the checksum file.
  The row's four hashes equal the release's asset digests,
  so the row is consistent with the release and still names gnu archives for musl.
- The previous read's "not checked" window (a start folder replaced by a named pipe between two reads) is now written in the README (lines 345 to 347)
  and matches the doc of `open_start_folder` (`start_name_directory.rs` lines 661 to 666).
  That the wait is not ended by a stop signal stays reasoned and unrun,
  as in the previous read.

## What holds

- `Cargo.toml` and `Cargo.lock` agree on the version,
  and the lock row's hashes equal the release's asset digests.
- The five places that meet a refused start (`src/shim.rs` one,
  `src/announce.rs` two,
  `src/output_cap.rs` two) all call `RefusedStart::say`,
  as the doc of `say` says.
- The red controls of `8bc4e263a2` fail at the lines the red log names (`src/refused_start_tests.rs` line 262,
  `tests/shim.rs` lines 1542 and 1619,
  each an `assert_eq!` in that commit).
- The README's causes (gone,
  interpreter or loader missing,
  not executable,
  kernel refuses,
  shadow) match `system_advice` and its helpers.
  The README's new sentence on the swap window matches the source.
- The third part's words equal `pnpm-shadow`'s apart from the shadow name and `pnpm`'s own against `rg`'s own.

## Checked and not raised

- The `open_start_folder` doc says the three flags that would close the window belong to a crate the four shadows do not share.
  `cargo-shadow` and `mpm-shadow` use `rustix`,
  `pnpm-shadow` and this crate use `libc`,
  so that holds,
  and `O_DIRECTORY` and `O_NOFOLLOW` differ between x86_64 and aarch64 (the `O_PATH` literal in `vetted_program.rs` does not),
  so a literal needs a per-architecture value.
- The suite log's sentence "run after the last change to `src`" is off by one doc-comment line (`dbb629ca7f`),
  which changes no behaviour.
- Three `eprintln!` calls can interleave with another process's writes to a shared standard error;
  the single line had two writes already,
  so this is not new in kind.

## Not checked

- No terminal run,
  so the replacing start's refused-start arm was not seen printing.
- No build,
  no test,
  no program of the release;
  no aarch64 machine.
- `tests/shim.rs` and `src/shadow_identity_tests.rs` were not read line by line outside the hunks named above.
