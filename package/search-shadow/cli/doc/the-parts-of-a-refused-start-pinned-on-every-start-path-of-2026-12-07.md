# The three parts of a refused start, pinned on every start path, on 2026-12-07

Unapproved and non-final.
This page records what the second-pass read of `0.2.3-alpha.7`
(`doc/second-pass-read-of-0.2.3-alpha.7-of-2026-12-07.md`) named Medium and Low,
and what a later round changed for it.
The read changed no file and ran no program;
everything below was run by the round that mended it.

## What changed, finding by finding

### M1: the controls read the status part's own words

Every control that holds a part equal to `exit_status_part` still does,
and beside that equality each one now reads what the printed part itself says.
`the_status_part_holds_its_own_words` is one function per test file
(`src/refused_start_tests.rs` and `tests/shim.rs`),
and it fails unless the part

- begins with the label `search-shadow: exit status: `,
  typed as a literal in the control,
- names the status number the crate ends with,
  `126`,
  read from `EXEC_FAILED_EXIT_CODE`,
- names the tool whose status the part says is not its own.

The label is typed rather than read from the builder on purpose:
a builder that answered the empty string keeps every equality true,
because the print and the builder then hold the same nothing.
`a_shadow_is_named_and_the_first_part_says_what_to_put_first_on_path` reads the third part too,
which it used to leave unread.

Each of the three readings was shown to fail on its own,
by a change to the builder in `src/refused_start.rs` and nothing else:

- the builder answering the empty string made the **label** reading fail in all controls that read the part;
  the equality stayed green,
  which is what M1 said would happen;
- a builder that kept the label and dropped the number made the **number** reading fail in all of them;
- a builder that kept the label and the number and named no tool made the **tool** reading fail in all of them.

### M2: the start that replaces its own process, and the check's two child arms

A run whose standard output or standard error is not a terminal takes the capped child path
(`src/output_cap/what_the_cap_applies_to.rs`,
`cap_applies`).
Both end-to-end controls of a refused start piped both streams,
so both ran `run_capped`,
and the arm a person at a terminal meets,
at the end of `run_shim` in `src/shim.rs`,
had no control at all.

Three controls are added,
and the older arms are renamed and reworded to say which path each runs:

- `a_terminal_on_both_streams_reaches_the_start_that_replaces_the_shadow` is the guard of the control below.
  It opens a pseudo-terminal pair and hands the shadow its slave end as both streams,
  and the real tool behind it prints the arrival marker it was started with.
  That marker begins `exec <the shadow's process number> ` only on the start that replaces the process:
  `arrival_for_exec` in `src/launch.rs` writes that form for the replacement,
  and `mark_start` writes `spawn` for the two child paths.
- `a_refused_start_at_a_terminal_prints_the_three_parts_the_replacing_start_writes` uses the same wiring
  with a file the kernel refuses,
  and reads three parts and status 126 off the terminal.
  The terminal turns each line end into a carriage return and a line feed,
  and the control turns that pair back into the line end the parts were written with before it counts them.
  The read is non-blocking with a one-minute deadline,
  so a run that never ends cannot hold the suite.
- `a_start_check_refusal_prints_the_three_parts_through_both_child_paths` makes the start check refuse a
  shadow through `run_capped` and through `run_announced`.
  A shadow cannot stand on a fixture's `PATH`,
  because the lookup skips it before either function is reached,
  so the two functions are called directly rather than reached through a binary.
  Each call runs in a child of the test binary,
  which the parent tells its arm and its role through
  `SEARCH_SHADOW_START_CHECK_ARM` and `SEARCH_SHADOW_START_CHECK_CHILD`,
  because both functions print to their caller's standard error,
  and a child returns before the parent role is read,
  so no child can start another.

The arm the replacing start writes was shown to be the one under control by a change to `src/shim.rs` alone:
with that arm joining its parts into one line,
`a_refused_start_at_a_terminal_prints_the_three_parts_the_replacing_start_writes` failed on the count of
parts while the capped and announced controls stayed green.

### M3: which shadow prints these parts

Read on 2026-12-07 against `main`,
this is what this crate prints of a refused start,
and where to read what the other three shadow crates print:

- This crate prints its three parts,
  and the label,
  the number and the tool's name are now pinned by the controls of M1.
- What each of the other three prints is its own README's account,
  which this page no longer gives
  (see "A note of 2026-12-07T23:03:33-05:00:
  the sibling accounts are removed from this section").

#### A note of 2026-12-07T23:03:33-05:00: the sibling accounts are removed from this section

This section,
as the round of this note found it,
listed what each of the other three shadows prints for a refused start,
each account copied from that shadow's source on 2026-12-07.
Two of the three were wrong within hours of being written,
and nothing went red anywhere:
`cargo-shadow` merged a part of its own the same evening
(`b9de35260d`,
2026-12-07T19:26:31-05:00),
so the count this section gave that shadow was already out of date,
and the account this section gave of `mpm-shadow`'s launcher
named one of the five arms that launcher had when this list was read.
Both wrong accounts passed a read and a merge reader that each opened the sibling's source.
The list is removed rather than corrected:
no check of this crate reads a sibling's output,
so any such sentence here is true only until that shadow's next release,
and a copy of a sibling's output kept here would go stale again the same way.
Each of the three says what its own refused start prints in its own README:
`package/pnpm-shadow/cli/README.md`,
`package/cargo-shadow/cli/README.md`,
`package/mpm-shadow/cli/README.md`.
What this crate prints stands in the first item of the list under "M3:
which shadow prints these parts",
unchanged.
Before this round the README and the doc of `exit_status_part` said that one reading served every shadow,
which is the claim M3 answered and M-1 mended;
both now say this crate's parts alone and name those three pages,
and `tests/no_document_of_this_crate_says_what_a_sibling_shadow_prints.rs`
fails on a document of this crate that says what another shadow prints.

### L1: the README says two parts or three

The paragraph that gives the shape says two things,
before the block that shows the three parts:
a start this crate cannot make prints three parts,
and a fault it has no sentence for prints two,
the cause and the status.
The paragraph further down that says the same of an unknown fault is unchanged and agrees with it.

### L2: words that said one line

The printed sentence for a program that is gone ended `if this line returns`,
and it stands in the second of three parts,
so `this line` named nothing.
It ends `if this part comes back` now (`src/refused_start.rs`,
`missing_advice`).
The module doc calls the status the shell's convention,
as the printed part and `src/constants.rs` both do.
The doc comments,
pseudocode and test comments of `src/lib.rs`,
`src/announce.rs`,
`src/launch.rs`,
`src/shim.rs`,
`src/shadow_identity/vetted_program.rs`,
the module doc of `src/refused_start_tests.rs`,
the two pseudocode lines of `src/output_cap.rs` that still called a `line(...)` function,
and the comments of `tests/a_candidate_the_caller_may_not_execute.rs` say parts now.
The two test names that said `the line` say `the part` or name the path they run.

### L4: the carriage return has a control

`a_program_path_that_holds_a_carriage_return_keeps_it_on_one_line` holds a path that holds `\r`,
and fails unless that character is shown as two and no part holds the character itself.
It is red when the `'\r'` arm of `shown_on_one_line` is removed,
which is the arm the line-break control never reached,
and green with the arm in place.

### L6: the kept log keeps the colon

The first part of a refused start is built as ``search-shadow: could not start `rg` at <the program>: <the cause>``.
The mask that hides this account's build path in
`doc/the-parts-of-a-refused-start-of-2026-12-07/red-before-the-change-three-controls.txt`
replaced the path together with the colon after it,
so a reader of that log was shown output the program does not print.
The three colons are back,
and that folder's page says so.

## What each start path is, and what reaches it

- The capped child path:
  `run_shim` reaches `run_capped` when at least one stream is not a terminal.
  Both end-to-end controls of a refused start reach it with pipes on both streams,
  and `a_program_the_kernel_refuses_ends_with_the_shadow_parts_and_126` runs it.
- The announced child path:
  `run_shim` reaches `run_announced` when the whole argument list is one version
  or help flag.
  The second arm of the same control runs it with `--version`.
- The announced and capped arms of the start check's refusal:
  reached through the functions themselves,
  as M2 above says.
- The start that replaces the process:
  reached through a terminal on both streams,
  shown by the arrival marker as M2 above says.

## What was run

- `mise run //package/search-shadow/cli:test` over the whole crate after the last merge of `main`
  and the last change to `src`:
  338 tests run,
  338 passed,
  1 skipped,
  no failure.
- `mise run //package/search-shadow/cli:lint:clippy` over the library,
  the binary and every test target:
  no warning,
  exit 0.
- `mise exec -- cargo fmt --check` from the package folder:
  no file to rewrite,
  exit 0.
- The four copies of `src/shadow_identity/vetted_program.rs` are equal byte for byte again:
  `every_shadow_crate_carries_the_same_files_in_the_identity_folder` passed in that run,
  and it failed in a run before the other three crates took the same one-line change.

## What is not done

- The container task (`test:container`) and any aarch64 machine were not run.
- The `red-before-the-change-three-controls.txt` reading still names the test names of its own day,
  which is what a record of a run keeps.
