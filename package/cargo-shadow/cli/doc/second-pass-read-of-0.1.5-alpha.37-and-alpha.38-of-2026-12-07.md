# Second pass of `monochromatic-cargo-shadow` 0.1.5-alpha.37 and 0.1.5-alpha.38, written at 2026-12-07T18:35:54-05:00

Status:
unapproved and non-final.
This is a second pass by a Claude model (Sonnet),
on two releases whose rounds were written by agents of the same vendor.
It is not an independent review.
Only the owner declares completion.
Nothing in this page was run:
no build,
no test,
no released program,
no `cargo package`.
Every finding says "read,
not run" in that sense.

The severity scale is the one this read was asked to use,
and it differs from the scale of the alpha.36 read,
which is about wrong removals.
High means a person loses work or is misled into a wrong action.
Medium means a wrong or missing message,
or an unproven claim.
Low means wording,
or a gap no run has met.
Three Lows (L-2,
L-3 and L-4) are unproven holds:
each is Low because the claim it concerns is true in the code I read and only its test hold is missing.
M-2 is Medium because a claim of the README is contradicted by the code that handles a failed install step.

## What was read

### The tags and the two ranges

- `monochromatic-cargo-shadow-v0.1.5-alpha.36` is `c8bda7481e`.
- `monochromatic-cargo-shadow-v0.1.5-alpha.37` is `6a606e55bf` (2026-12-07T21:28:58Z).
- `monochromatic-cargo-shadow-v0.1.5-alpha.38` is `4d181e881d` (2026-12-07T23:14:19Z).
- Range alpha.36 to alpha.37 holds two merges under the package:
  `62698be27d` (2026-12-06T14:43:27-05:00,
  a `CACHEDIR.TAG` that is a symbolic link counts as no tag) and `245cedae72` (2026-12-07T16:24:07-05:00,
  the tag's bytes are read with a reader that refuses a link).
  It also holds the commits that mend the alpha.36 read's Lows
  (`6a372fdb37`,
  `1944639193`,
  `4b835cd7e0`) and that read's page (`162484c43b`).
- Range alpha.37 to alpha.38 holds two merges:
  `769d8a5cd4` (2026-12-07T16:33:04-05:00,
  the four shadow crates' shared start control reads only files its crate ships)
  and `3a1ec6c163` (2026-12-07T18:09:45-05:00,
  every refused start prints what its exit status means).
- I read the message of each of the four merges.
- The files changed by `git diff` of alpha.36 and alpha.38 under the package,
  by range:
  - alpha.36 to alpha.37:
    `src/lean_build_trees/what_a_build_tree_holds.rs`,
    `src/lean_build_trees/what_a_build_tree_holds_tests.rs` (new),
    `src/lean_run_tests.rs`,
    `src/lean_text.rs`,
    `src/shadow_identity/start_name_directory.rs` (three comment lines),
    `README.md` (the sweep sentence and the tag sentence),
    `doc/second-pass-read-of-0.1.5-alpha.36-of-2026-12-06.md` (new),
    the reads index,
    `Cargo.toml` and `Cargo.lock` (version only).
  - alpha.37 to alpha.38:
    `src/refused_start.rs` (new),
    `src/refused_start_tests.rs` (new),
    `src/lib.rs`,
    `src/shim.rs`,
    `tests/shim.rs`,
    `src/shadow_identity_tests.rs`,
    `README.md` (the new section),
    `Cargo.toml` and `Cargo.lock` (version only).
- No `SPEC.md` exists in the package at alpha.38.
- Neither release carries behaviour its commit title leaves out.
  What alpha.37's title does not name is comment-only or document-only
  (three doc lines,
  a README sentence,
  a constant's doc,
  an index note,
  the alpha.36 page).

### How much of each file was read, at alpha.38

Read whole:
`src/refused_start.rs`,
`src/refused_start_tests.rs`,
`src/shim.rs`,
`src/lean_build_trees/what_a_build_tree_holds_tests.rs`,
and the alpha.36 read page.

Read whole in code,
with unchanged doc prose skipped:
`src/lean_build_trees/what_a_build_tree_holds.rs` (lines 1 to 30 and 262 to 404 whole,
the diff for the rest),
`src/lean_text.rs` (lines 140 to 347 whole,
code lines of 1 to 140),
`src/shadow_identity/start_name_directory.rs` (lines 640 to 763 whole,
code lines of 1 to 640).

Read by diff and named excerpts,
not whole:
`README.md` (4960 lines;
the diff,
lines 108 to 140,
800 to 830,
868 to 1035 and 2436 to 2462,
and every line that mentions `CACHEDIR`,
`could not start`,
`126`,
`install step`,
`interpreter` or `loader`),
`tests/shim.rs` (2444 lines;
the diff and lines 114 to 135),
`src/lean_run_tests.rs` (1826 lines;
the diff,
which is two self-contained additions),
`src/shadow_identity_tests.rs` (2766 lines;
the diff and the whole body of the bounds control,
lines 1947 to 2100),
`src/lib.rs` and `Cargo.toml` (the diff and the `include` list).

### What else was read to weigh the findings

- The sibling `pnpm-shadow` print (`package/pnpm-shadow/cli/src/refused_start.rs`),
  its README section "The three parts of a refused start",
  and its page `package/pnpm-shadow/cli/doc/the-three-parts-of-a-refused-start-name-the-repair-and-the-status.md`.
- The status sentence of `mpm-shadow` (`package/mpm-shadow/cli/src/start_failure.rs`,
  line 285) and of `search-shadow` (`package/search-shadow/cli/src/refused_start.rs`,
  line 583),
  and `search-shadow`'s second-pass read of alpha.7
  (`package/search-shadow/cli/doc/second-pass-read-of-0.2.3-alpha.7-of-2026-12-07.md`).
- `AGENTS.md` line 1324,
  the rule `DGT`.
- Cargo's `src/ops/cargo_clean.rs` lines 158 to 178 at commit `17f7fa48a1`,
  fetched read-only through the GitHub contents API,
  because the tag's docs cite it.

## High

None shown.
I found no state in which a person loses work or is led to a wrong action by these releases.
Alpha.37 narrows what the trees pass judges,
and alpha.38 adds a line to a message and changes no status.

## Medium

### M-1: a refused start names no repair, and for a missing interpreter or loader it names the wrong file

Where:
`src/refused_start.rs` lines 195 to 231 (`the_cause`) and 251 to 265 (`the_status_part`),
`README.md` lines 996 to 1031,
`tests/shim.rs` lines 424 to 439 and 504 to 545.
The cause line is alpha.36's own text:
the `src/shim.rs` diff of alpha.36 to alpha.38 removes the identical `eprintln!` at the kernel-refusal sites.
Alpha.38 (merge `3a1ec6c163`) moved it into `the_cause`,
added the status sentence,
added the README list of states and its claim that the first part says what refused,
and pinned the line as correct in a control.
Read,
not run.

What is wrong.
The print has two parts,
the cause and the status sentence,
and no part says what to do.
For a start the kernel refuses,
the cause is the chosen program's path and the kernel's own words,
nothing else.
`README.md` lines 1003 to 1008 list the states that reach it:
the file went,
a script's interpreter is not there,
a compiled program's loader is not there,
a mode,
a file held open for writing.
The kernel answers the first three with the same words,
`No such file or directory (os error 2)`,
and the print names the chosen program,
which exists in two of the three.
The control in `tests/shim.rs` builds exactly the interpreter case
(its doc,
lines 424 to 426,
says `execve` answers that text "for the interpreter and not for this file")
and pins the first line as correct (line 539):
`could not start <that script>: No such file or directory (os error 2)`.
So the release holds as right the line that the `pnpm-shadow` page names as its defect.

A concrete input.
The first `cargo` on `PATH` is a compiled program whose dynamic loader is not installed
(a build for another libc,
copied into a container),
or a script whose `#!` line names a missing interpreter.
`cargo fmt --check`,
a command that takes the plain start,
prints `cargo-shadow: could not start /usr/local/bin/cargo: No such file or directory (os error 2)`
and then the status sentence.
`ls` shows the file.
Nothing on the screen says the loader or the interpreter is the missing thing,
so the person looks for a missing `cargo` that is there.
`pnpm-shadow` reads the program's first line to tell the two apart and prints a `what to do` part for every state;
`mpm-shadow` and `search-shadow` print the repair as well;
`AGENTS.md` rule `DGT` asks a diagnostic to explain every valid remediation path.
The merge note says the repair part was left out on purpose ("the task asked for the status part").

Why Medium and not High:
nothing is lost but time,
and the status sentence does say the program was found and could not be started.
I would fix it,
because the state is one the README itself lists and the sibling already has the arms.

### M-2: the install step's failure does not end the run at `1` for `build`, `check` and the rest, as the README says

Where:
`README.md` lines 1029 to 1031,
`src/refused_start.rs` lines 155 to 157,
`src/shim.rs` lines 334 to 369,
`src/install_step.rs` lines 590 to 600,
`tests/shim.rs` lines 504 to 520 and 564 to 573.
Came in alpha.37 to alpha.38.
Read,
not run.

What is wrong.
Both texts say the install step's own start failure says `could not start <the real cargo>: ...` and ends `1`.
The text is that of the runner's `Err(String)` at `src/cargo_run.rs` line 259.
For the commands in `INSTALL_STEP_VERBS` of `src/verb.rs` (`build`,
`check` and the others),
`run_cargo` in `src/install_stale_roots.rs` maps a runner message with `io_message` into `InstallError::Io`,
and `src/install_step.rs` lines 590 to 600 turn every failure of the step except `Refused` and `Unsettled`
into `StepOutcome::Failed`,
which `shadow_step.rs` hands on as `Preflight::Failed`.
For that outcome the shim prints the text,
prints the warning that `--locked` is added unless the person passed it,
and then runs the command (`shim.rs` lines 360 to 369).
So on this route the step's failure ends nothing at `1`.
What I did not trace:
how a start failure of the step's cargo reaches that match
(the step starts cargo inside a delegated scope,
`src/cargo_run.rs`,
and I did not read `output_within`),
and whether a failed step ends at `1` in the update command and the catalog CLI,
which is the one place the sentence could hold.
No control reaches the route:
the integration control runs `fmt --check` and `--version`,
neither of which runs the install step (`fmt` is not in `INSTALL_STEP_VERBS`,
and a version word passes through).

A concrete input.
A repository with a `rust-catalog.toml` and a stale `Cargo.lock`,
so that the step runs cargo,
and `cargo build`.
If the step fails the way the README describes,
the person gets the step's text,
the `--locked` warning,
and then whatever the command itself ends with,
and never the `1` the README gives for the step's failure.
A script author who reads "ends `1`" to build a status table writes a wrong row.

One more sentence of the print would be false in a state only a race reaches.
The status sentence says nothing of cargo ran.
If the step had already run `cargo update --workspace --offline` (the step list of `README.md`,
lines 121 to 126) and the real start is then refused,
because an upgrade holds the file open for writing between the two starts,
cargo ran and may have rewritten `Cargo.lock`.
No run has met that.

## Low

### L-1: a check's refusal on the spawn path prints as the kernel's refusal, with the path twice

Where:
`src/shim.rs` lines 222 to 224 and 496,
`src/refused_start.rs` lines 77 to 83,
`README.md` lines 1014 to 1016,
`tests/shim.rs` lines 554 to 573.
The three claims came in alpha.37 to alpha.38;
the `io::Error::other` wrapping is older and is named in the merge note.
Read,
not run.

What is wrong.
`run_program` turns the check's sentence into `io::Error::other(sentence)`,
and line 496 hands that to `refused_by_the_system`.
The doc of `RefusedStart` says that keeping the shape a value means no site can print one shape's words for the other.
README line 1015 says the second form carries "what the kernel found".
The integration control's comment says the two paths print one text for one fault.
All three hold for the kernel's refusal only.
The unit controls build `RefusedByTheCheck` by hand (`src/refused_start_tests.rs` lines 340,
394 and 443),
so no test runs the check's two sites in `shim.rs` (lines 436 and 440) or the spawn path's check arm.

A concrete input.
`cargo --version`,
with the chosen `cargo` removed between the lookup and the check.
The exec path (`cargo fmt`) prints `cargo-shadow: <P> cannot be opened (No such file or directory (os error 2))`.
The spawn path prints
`cargo-shadow: could not start <P>: <P> cannot be opened (No such file or directory (os error 2))`.
Two texts for one fault,
and the second names the path twice.
Nothing is lost.
The `pnpm-shadow` page records the same loss of kind at its exec site
and mends it by carrying the check's refusal as its own type;
the shape fits `run_program`.

### L-2: the record half of the shared bounds control compares a constant with the literals of its own file

Where:
`src/shadow_identity_tests.rs` lines 1979 to 1985 (the constant) and 2012 to 2094 (the control).
One blob in all four crates at alpha.38.
Came in alpha.37 to alpha.38 (merge `769d8a5cd4`).
Read,
not run.

What is wrong.
`record` is now `THE_RECORDED_RUN_SAID`,
five lines held in the same file.
The three asserts on it (no `hop=2`,
contains "the real tool never started",
contains "two shadow starts") hold by construction.
The comment at lines 2074 to 2078 says a record edited without the sentence beside it
would leave the figure resting on nothing,
but an edit to the page no longer reaches the control.
The constant's doc says so openly and relies on a round that "changes this copy in the same commit".
No test compares the copy with the page:
`git grep` of the alpha.38 tag finds no reader of the page under `src` or `tests` of the four crates.
The copy equals lines 416 to 420 of the page today (checked at the tag),
so nothing has drifted.

A concrete input.
A later measurement is written into the page with a `hop=2` marker in its printed lines.
The control stays green.
`tests/shadow_identity_copies.rs` already reads sibling crates and is not shipped,
so the comparison fits there without breaking a packaged build.
The `search-shadow` read of alpha.7 records the same finding as its L5,
also Low.

### L-3: nothing holds that the tag question calls the reader that refuses a link

Where:
`src/lean_build_trees/what_a_build_tree_holds.rs` lines 220 to 254,
`src/lean_build_trees/what_a_build_tree_holds_tests.rs` lines 124 to 226,
`src/lean_run_tests.rs` line 1687.
Came in alpha.36 to alpha.37 (merge `245cedae72`).
Read,
not run.

What is wrong.
The new control calls `read_unlinked_small_bytes` itself.
The end-to-end control (`a_cachedir_tag_that_is_a_symbolic_link_counts_as_no_tag`) puts a link at the name,
and `fs::symlink_metadata` at line 220 answers "no tag" before the reader is called.
So if line 254 were changed back to `read_small_bytes`,
every control would still pass.
The control's own doc (lines 10 to 13) says the swap cannot be staged.
The README (line 2449) and the doc of `holds_cargos_cache_directory_tag` say
the bytes behind a link are never read in its place,
and that rests on one call no control pins.
The open of `read_unlinked_small_bytes` already carries `O_NOFOLLOW` (`src/lean_text.rs` lines 265 to 280),
so the record step gives the same answer for a link at the name.
Removing it would let the end-to-end control pin the call:
it would turn red if line 254 followed links.

A concrete input.
A regular tag file replaced by a link between the two steps.
It needs a process of the same account,
in the instant between two calls,
and no run has met it.

### L-4: the status number is never held as 126, and one control's name claims more than it reads

Where:
`src/refused_start_tests.rs` lines 540 to 575,
`tests/shim.rs` lines 504 to 573,
`src/constants.rs` line 61.
Came in alpha.37 to alpha.38.
Read,
not run.

What is wrong.
`the_site_call_prints_the_text_and_answers_the_status_it_explains` reads no text.
It asserts that each of two functions returns `EXEC_FAILED_EXIT_CODE`,
and each function returns that constant by name.
The printing is held by `the_two_calls_print_the_text_a_person_reads_on_standard_error`
(`src/refused_start_tests.rs` lines 577 to 650),
which runs the calls in a child process.
The integration control compares the exit status with the same constant,
which it imports.
No test compares a status with the literal `126`
(a search of `src` and `tests` for `Some(126)`,
`== 126` and `(126` finds nothing),
while the printed sentence calls the number
"the shell convention for a program that was found but could not be started".
The merge note records that this unit control has no red in any kept log.
The not-found case pins its literal (`tests/shim.rs` lines 421 and 651).

A concrete input.
The constant is changed to another value.
Every control stays green,
and the printed sentence then states a convention the number does not have.
Nobody is likely to change it,
so the thing to mend is the name and the missing hold on the number.

### L-5: two tests of the library include files the packaged crate does not ship

Where:
`src/lean_clock_tests.rs` line 732 (`../doc/how-a-pass-tells-its-own-clock.md`),
`src/lean_rustup_toolchains_tests.rs` line 300 (`dates_lean_retires.txt`),
`Cargo.toml` lines 8 to 14 (the `include` list).
Not from these releases:
both files predate alpha.36 (the `.txt` was added 2026-11-28).
The alpha.38 round's claim is about one file only.
Read from the list,
not run.

What is wrong.
The list ships `src/**/*.rs`,
`Cargo.toml`,
`Cargo.lock`,
`README.md` and `LICENSES/*.txt`.
A page under `doc/` and a `.txt` under `src/` are not in it.
Both tests sit in `#[cfg(test)]` modules of the library (`src/lean_clock.rs` lines 722 to 724,
`src/lean_rustup_toolchains.rs` lines 452 to 454),
so by this reading `cargo package`,
which builds the library and the binaries and not the test modules,
would pass,
and `cargo test` in the unpacked crate would fail to compile (neither was run).
The new control `every_include_in_this_file_names_a_file_inside_the_src_folder_the_crate_ships` reads one file only.
The merge note of `769d8a5cd4` names `mpm-shadow`'s `.txt` hole and not these two.
No run has met it,
and alpha labels never reach crates.io.

### L-6: the sentence for a directory left alone does not say a link counts as no tag

Where:
`src/lean_build_trees/what_a_build_tree_holds.rs` lines 391 to 397,
`src/lean_run_tests.rs` lines 1796 and 1797.
Came in alpha.36 to alpha.37 (merge `62698be27d`).
Read,
not run.

What is wrong.
The printed reason is "it holds no profile directory,
no `.rustc_info.json`,
no `CACHEDIR.TAG` holding the header Cargo writes and no ledger ...,
so it is not a build tree".
For a directory whose `CACHEDIR.TAG` is a link to a file that does begin with the header,
`cat` shows the header and the line says no tag holds it.
The rule that decided it,
a link is no tag,
is in the README and the docs and not in the line a person reads.
The control asserts only the phrases "not a build tree" and "left alone".

A concrete input.
`lean run --dry-run --only trees` over a directory `notes-of-mine` that holds one link named `CACHEDIR.TAG`.
Nothing is lost,
because the directory is left alone,
and the person is left to guess why a tag that opens fine does not count.

### L-7: a path with a line break or a terminal escape is printed raw

Where:
`src/refused_start.rs` lines 214 and 226 to 229,
`README.md` lines 1010 to 1012 ("each on its own line").
The raw path is alpha.36's own behaviour (the removed `eprintln!` printed `program.display()` as it is).
Alpha.38 moved it into `the_cause` and added the README sentence about each part's own line.
Read,
not run.

What is wrong.
The print puts the chosen program's path into the first line unchanged,
and the check's sentences carry it unchanged as well.
A `PATH` entry whose name holds a line break splits the first part across lines,
and a terminal escape reaches the terminal.
`mpm-shadow` handles both (`src/a_path_in_a_printed_line.rs`,
whose doc says a home folder named with a line break turned one sentence into five lines),
and `search-shadow` writes a line break as `\n` (`shown_on_one_line`).
`pnpm-shadow`'s `the_message` formats `program.display()` as it is,
so it prints the path raw as well.

A concrete input.
A `PATH` entry `/tmp/a` followed by a line break and `b`,
holding an unstartable `cargo`.
The first part prints as two lines and the print as three,
while the unit controls count two lines for paths without a break.
No run has met it for this crate.

### L-8: two README sentences in the new section say more than the code holds

Where:
`README.md` line 1007 and lines 1021 to 1024.
Came in alpha.37 to alpha.38.

What is wrong.
Line 1007 is the fragment "a mode,"
in the list of states the kernel refuses.
It names no state;
the sentence the author meant is in the doc of a constant in `src/refused_start_tests.rs`
("A mode,
a folder on the way and a `noexec` mount all answer it").
Lines 1021 to 1024 say a person meets "the same sentence whichever shadow refuses".
`pnpm-shadow` prints these words as the third of three parts,
`search-shadow` wraps the tool's name in backticks,
and `mpm-shadow`'s sentence (`src/start_failure.rs` line 285) has no clause "and nothing of mpm ran".
For `pnpm-shadow` the words are the same apart from the name,
and for the others they are close,
not the same.

## Findings of the alpha.36 read

The alpha.36 read (`doc/second-pass-read-of-0.1.5-alpha.36-of-2026-12-06.md`) had four Lows and no High or Medium.

- L-1,
  the README's sweep sentence omitted the swap window the code's comment states,
  is mended.
  Commit `1944639193` (2026-12-06T15:16:37-05:00) added `README.md` lines 88 to 90,
  which say a name swapped for a pipe between the record and the open is still waited on,
  that only a process of the same account can make the swap,
  and that the doc of `open_start_folder` says why.
  That doc (`src/shadow_identity/start_name_directory.rs` lines 640 to 700) says the same.
- L-2,
  the doc of `CACHE_DIRECTORY_TAG_FILE` said holding the file makes a directory a tree,
  is mended.
  Commit `4b835cd7e0` (2026-12-06T15:19:12-05:00);
  `src/lean_build_trees/what_a_build_tree_holds.rs` lines 120 to 123 now say
  the file counts only when it begins with the signature and is no link.
- L-3,
  a stray `///` in three doc comments of the shared sweep file,
  is mended.
  Commit `6a372fdb37` (2026-12-06T15:13:11-05:00).
  A search of the shared identity files at alpha.38 finds no `///` inside a line,
  and the four crates' copies of `start_name_directory.rs` are one blob (`1d6234a377`).
- L-4,
  the reads index stops at alpha.30,
  is mended in part.
  Commit `4b835cd7e0` put a note at the head of the index:
  its sections stop at alpha.30,
  and each later read is a page named `second-pass-read-of-<version>-of-<date>.md`.
  The index holds no row for alpha.31 and later;
  the note is the mend,
  and it is true (pages for alpha.31 to alpha.36 stand beside it).
  This page is the read of alpha.37 and alpha.38.

## What holds

- The four sites that print a refused start in `src/shim.rs` (lines 436,
  440,
  455 and 496) call `refused_by_the_check` and `refused_by_the_system`,
  and the crate has no other print that ends `126`.
  `exit_code_of` returns `126` for a status with neither a code nor a signal (line 201),
  which is no refused start.
- The status sentence is spelt out with the tool's name in both tests
  (`src/refused_start_tests.rs` line 239,
  `tests/shim.rs` line 492) and agrees word for word with `src/refused_start.rs` line 263,
  so the words are held by a copy and not by the function that builds them.
  The format string of `the_status_part` holds the name of each of the two constants twice,
  which is what the comment at lines 252 to 254 says;
  the merge note of `3a1ec6c163` calls that comment wrong,
  and I did not settle what it meant.
- Cargo's `src/ops/cargo_clean.rs` refuses a link at lines 162 to 165
  and reads the signature's length at lines 174 and 175,
  at the commit the docs cite,
  as `what_a_build_tree_holds.rs` says.
- The five lines of `THE_RECORDED_RUN_SAID` equal lines 416 to 420 of the `mpm-shadow` page at the alpha.38 tag,
  and the shared test file and the shared sweep file are each one blob in the four crates.
- The README's tag sentence (lines 2448 to 2450) says what the code does for a link and for the bytes behind one.

## Weighed and left out

- The marks `.rustc_info.json` and the ledger are tested with `exists()` (`what_a_build_tree_holds.rs` line 367),
  and a profile marker with `is_dir()`,
  so a link of those names counts.
  The README says only the tag must be an ordinary file,
  and the specification and Cargo's refusal are about the tag.
  Not from these releases,
  and I would not fix it for a name nobody puts in a person's directory.
- `read_unlinked_small_bytes` repeats the body of `read_small_bytes`:
  style only.
- The dated page `doc/a-directory-that-holds-nothing-of-cargos-is-left-alone-2026-12-02.md`
  says "The third is `CACHEDIR.TAG`":
  a dated record of the rule before the signature and link rules.
- The alpha.36 read cites `keep/` evidence under `~/temp/agent`,
  which expires a day after its last change:
  its header says so,
  and the session decides what to copy into the repository.

## Not checked

- Any build,
  test,
  lint,
  or run of the released programs,
  and the GitHub release assets,
  attestations and lock row of either release.
- The aarch64 behaviour of the new print.
- The other three shadow crates beyond the byte identity of their shared files and the words quoted in this page.
- Whether the `cargo` found on `PATH` of a real machine is ever a shadow's copy
  that the lookup chose and the check then refused:
  the module doc says no fixture reaches that arm,
  and I did not try to build one.
