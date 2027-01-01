# Second pass of `monochromatic-cargo-shadow` 0.1.5-alpha.39, written at 2026-12-07T21:55:29-05:00

Status:
unapproved and non-final.
This is a second pass by a Claude model (Sonnet),
on a release whose rounds were written by agents of the same vendor.
It is not an independent review.
Only the owner declares completion.
Nothing of the crate was built or run:
no build,
no test,
no released program,
no `cargo package`.
Every finding says "read,
not run" in that sense.
The one use of a command beyond reading files was a few read-only Git probes,
named in "What was not verified".

The severity scale is the one this read was asked to use.
High means a person loses work or is misled into a wrong action.
Medium means a wrong or missing message,
or an unproven claim.
Low means wording,
or a gap no run has met.
Two rules were applied the same way to every finding.
A wrong or missing message is Medium when the release newly creates the state it describes or a recorded run has met that state,
and Low when the state needs a race or a configuration that no record shows and the message is imprecise rather than false.
A claim that is true in the code I read and has no test is Medium when it is the headline of the release or decides what a person meets,
and Low otherwise.

## What was read

### The tags and the range

- `monochromatic-cargo-shadow-v0.1.5-alpha.38` is `4d181e881d` (2026-12-07T23:14:19Z).
- `monochromatic-cargo-shadow-v0.1.5-alpha.39` is `29bf93ad05` (2026-12-08T02:30:31Z).
- The five commits of work between them are:
  `fcd7e68c1c` (2026-12-07T20:18:59-05:00),
  the base lockfile read;
  `749d705cb0` (2026-12-07T20:24:40-05:00),
  the refused start prints three parts;
  `f0ad5aee3c` (2026-12-07T20:25:16-05:00),
  style;
  `29a391941e` (2026-12-07T21:25:51-05:00),
  the README,
  a module doc and one control on a failed install step;
  and `cca7e07d22` (2026-12-07T21:28:49-05:00),
  three sentences.
  The range also holds the page of the previous read,
  `ad59f3353d` (2026-12-07T18:43:26-05:00),
  and the version commit.
- I read the whole message of `fcd7e68c1c`,
  `749d705cb0`,
  `fcc2e4ae97`,
  `29a391941e`
  and `cca7e07d22`.
  The two merge notes of the code rounds hold the rounds' claims and their named holds,
  and several findings here weigh a state against them.
- No `SPEC.md` exists in the package.

### How much of each file was read

Read whole:
`src/refused_start.rs`,
`src/refused_start/what_to_do.rs`,
`src/real_binary/check_refusal.rs`,
`src/update_verify.rs`
and `src/refused_start_tests.rs`
(lines 1 to 224 hold imports and constants,
and their code lines were read).

Read whole in the part that bears on a finding,
with its callers:
`src/git_base.rs` (lines 1 to 510;
the `git check-ignore` code that follows is unchanged and was not read),
`src/install.rs` (lines 255 to 719),
`src/install_stale_roots.rs` (lines 380 to 626),
`src/install_verify.rs` (lines 150 to 448),
`src/install_step.rs` (lines 296 to 353 and 380 to 658),
`src/install_error.rs` (lines 240 to 340),
`src/shim.rs` (lines 150 to 570),
`src/real_binary.rs` (lines 170 to 430,
and every code line of the diff),
`src/cargo_run.rs` (lines 150 to 318),
`src/bounded_run_start.rs` (lines 225 to 295 and 395 to 445),
`src/commands.rs` (lines 500 to 646),
`src/shadow_update.rs` (lines 235 to 459 and 536 to 596),
`src/shadow_update/run.rs` (lines 146 to 570),
`src/update_run.rs` (lines 520 to 660),
`src/shadow_step.rs` (lines 690 to 1022),
`src/options.rs` (lines 285 to 340),
`src/update_error.rs` (lines 95 to 175).

Read by diff only,
not whole:
`src/verify.rs` (the diff and lines 463 to 480),
`src/git_base_tests.rs`,
`src/verify_tests.rs`,
`src/install_tests.rs`,
`src/install_step_tests.rs`,
`src/update_tests.rs`,
`src/real_binary_tests.rs`,
`src/shadow_identity/vetted_program.rs`,
`src/update.rs` (a search,
and the lines 298 to 344 it showed),
`Cargo.toml`,
`Cargo.lock`,
`tests/shim.rs` (every added line of the diff,
and lines 3030 to 3070;
the other lines of its 3098 were not read),
and `README.md` (the diff,
lines 100 to 225,
595 to 645,
1004 to 1130 and 2150 to 2200,
and a search for each phrase a finding rests on).

Where a view stripped comment lines to find code,
the line numbers cited on this page are still the file's own.

`src/real_binary/find_in_path.rs` was compared with the code it was moved out of by a normalized `diff` of the two texts:
the only difference is the new imports and three items that stayed in `real_binary.rs`,
so it is a move.

### What else was read to weigh the findings

- `doc/planning/cargo-shadow-update.md` (lines 75 to 190 and 555 to 680),
  `doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md` (lines 1 to 60,
  730 to 780 and 1285 to 1375),
  `doc/troubleshooting/cargo-shadow-base-lockfile-read-times-out.md`,
  and `doc/planning/cargo-shadow-guarantees.md` (lines 2283 to 2291).
- The siblings,
  only where this crate's README or docs make a claim about them:
  `package/pnpm-shadow/cli/src/refused_start.rs` (the non-comment lines of 120 to 330),
  `package/search-shadow/cli/src/refused_start.rs` (lines 240 to 300 and 436 to 486,
  and the `ENOEXEC` arm),
  `package/mpm-shadow/cli/src/start_failure.rs` (the non-comment lines of 296 to 400).
  The README's claims about them hold:
  `pnpm-shadow` prints three parts in one format string,
  `search-shadow` prints its repair part only when it has advice,
  `mpm-shadow` prints the command,
  the program,
  the stage,
  the cause,
  what to do,
  the status
  and a `what completed:` part,
  and its status sentence ends before the clause that says nothing of the tool ran.
- `.github/workflows/cargo-publish.yml` by search:
  the build matrix builds and smoke-runs the aarch64 and musl targets and has no test step.
- `package/cargo-shadow/cli/mise.toml` (lines 1 to 60),
  for the way the test task reports a test that cannot reach its state.

### Findings of the read of alpha.37 and alpha.38, and what this release did to them

- M-1 (a refused start names no repair) is mended by `749d705cb0`.
  A refused start prints a repair part chosen by the state,
  with arms in `src/refused_start/what_to_do.rs`,
  and `src/refused_start_tests.rs` pins each arm with a sentence written out as a literal,
and `tests/shim.rs` pins the interpreter,
loader,
mode and busy states through the built program.
  Two states still get a sentence that does not fit them (L-5 and L-6 of this page).
- M-2 (the README said the install step's failure ends `1` for `build`) is mended by `29a391941e`.
  The README and the module doc now say the step warns and the command runs with `--locked`,
  and `a_build_whose_install_step_cannot_start_cargo_warns_and_runs_the_command_with_locked` (`tests/shim.rs` line 347) pins both halves:
  the command ran once with `--locked` added,
  and the run ended with the command's own status and not `1`.
  What that control does not reach is L-1 and L-2 of this page.
- L-1 (a check's refusal on the spawn path printed as the kernel's) is mended in code.
  `CheckRefusal` rides inside the error (`src/refused_start.rs` lines 561 to 654),
  so the print resolves it.
  Since 2026-12-10 the refusal is the shared `VetRefusal` (`src/shadow_identity/vetted_program.rs`,
  issue 6761),
  and `impl std::error::Error for VetRefusal` in `src/refused_start.rs` is what lets the same error carry it.
  Its control is weaker than its doc says (L-4 of this page).
- L-8 (two README sentences said more than the code holds) is mended in the README:
  the fragment "a mode,"
  now names the mode,
  a folder on the way and a `noexec` mount,
  and the sentence that every shadow prints the same parts is replaced by `cca7e07d22`.
  The same claim stands in two doc comments (L-7 of this page).
- L-4 (the status number is never held as 126) is still open.
  A search of `tests/shim.rs` and `src/refused_start_tests.rs` finds no literal `126`;
  only `src/constants.rs` line 61 holds the number,
  and the new controls compare with that constant.
- L-7 (a path printed raw) is still open and a little wider.
  Every arm of `what_to_do.rs` that names the program prints `program.display()` as it is,
  and the script arm prints the interpreter text read from the file (L-5 of this page).
- L-2,
  L-3,
  L-5
  and L-6 of that read are untouched:
  no file they name is in the diff of this release.

## High

None shown.
I found no state in which a person loses work or is misled into a wrong action.
The one change of direction (M-1 of this page) is a trade and not a loss:
the new arm leaves no lockfile changed,
and alpha.38 on the same state could set a release aside and write a lockfile against a base nobody read
(`README.md` lines 134 to 137;
the comment at `src/install_stale_roots.rs` lines 536 and 537).
I graded the unchecked run Medium and not High because the first line a person reads says that the read failed.

## Medium

### M-1: an unreadable base lockfile runs the command with the policy check skipped, and the local message does not say so

Where:
`src/install_stale_roots.rs` lines 536 to 556 (the local route),
`src/install.rs` lines 442 to 455 (the frozen route),
`src/verify.rs` lines 600 to 620 (the text of the frozen route),
`src/install_step.rs` lines 591 to 600,
`src/shim.rs` lines 380 to 388,
`src/install_error.rs` lines 263 to 289,
`README.md` lines 171 to 190 and 628.
Came in this release (`fcd7e68c1c`).
Read,
not run.

What the code does.
The local route is the install a person runs outside CI without `--locked`,
and the frozen route is the one used in CI or with the person's own `--locked`.
The reader answers `LockBaseRead::Unreadable`.
Both routes turn it into `InstallError::Io`:
`install.rs` line 447 builds it,
and `install_stale_roots.rs` line 555 wraps the text with `io_message`.
`install_step.rs` line 600 sends every `Io` to `StepOutcome::Failed`,
and `shim.rs` prints the step's text,
prints its warning that the install step did not complete and that `--locked` is added to the command,
and runs the command with `--locked`.
`--locked` keeps cargo from rewriting the lock,
and `README.md` lines 188 to 190 say that it does not check publisher trust.
So on this route the release-age and trust checks of the versions new since the base do not run,
and the command runs,
build scripts of those versions included.
In alpha.38 the same read was checked as absent:
every version was judged,
and a refused one either stopped the command or,
on a local run,
was set aside with a lockfile written.

What a person meets.
On a local run with `trustLockfile = true` and a base whose lockfile `git show` cannot read,
the lines printed on standard error include three that bear on this.
The first is the warning of `git_base.rs`:
it names the call,
the status git ended with,
git's own last line,
whether `git ls-tree` says the base holds that lockfile,
and that the lockfile is not treated as absent.
That line says what failed.
The second is the step's text,
printed bare with no `cargo-shadow: ` lead:
on the local route it says the base's lockfile could not be read for the crate root and that the versions new since the base cannot be told,
and it ends by sending the reader to the warning printed before it.
It does not say that nothing was checked;
the text of the frozen route in `verify.rs` line 610 does.
The third is the shim's warning,
which speaks only of the lock.
No line says how to repair the read,
and none says the command now runs unchecked.
The README lists the operational failures that warn and run (no network,
a registry lookup that fails,
a cargo error,
an unreadable catalog) and does not list this one,
and line 628 says only that a lockfile absent at the base counts as new in full.
The doc of `verify_added_since_base` (`src/verify.rs` lines 473 to 476) says the read "refuses the run",
while the install turns it into warn and run;
the merge note says "refuses" there means the failure and not a stop of the command.

Whether a run has met it:
no record of a run.
The merge note of `fcd7e68c1c` says the line was read from a stand-in `git` and never from a real broken object store,
and it flags the choice to warn and run as open to veto.

Why Medium:
the change follows the project's recorded rule that an operational failure of the step warns and runs with `--locked`
(`doc/planning/cargo-shadow-update.md` lines 90 to 95,
168 and 565),
and the arm that already existed for a base that names no commit does the same (`src/install_verify.rs` lines 290 to 295).
What is wrong is the missing words,
in a state this release newly creates.
The smallest repair is to put "nothing was checked" and the `cargo-shadow: ` lead on the local text,
and one sentence in the README list of operational failures.

### M-2: a read stopped at its bound still answers `Absent`, which is the one state a recorded run met

Answered after this read,
on 2026-12-11 for issue 6555:
a stop in either call is answered `Unreadable`
(`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
"Read the base lockfile only when Git can answer").
What follows is the read of 0.1.5-alpha.39 it is.

Where:
`src/git_base.rs` lines 261 to 275 (the arm),
lines 180 to 195 (the type's docs),
`src/verify.rs` lines 473 to 476,
`src/verify_tests.rs` lines 245 to 251,
`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md` lines 773 to 778,
`doc/troubleshooting/cargo-shadow-base-lockfile-read-times-out.md`.
The arm is old;
the headline is this release's.
Read,
not run.

What the code does.
A first call that ends at its bound answers `LockBaseRead::Absent`.
It prints a warning that says the lockfile is treated as absent at the base
and that every version in it is checked.
The doc of `Absent` says the base holds no lockfile for that crate root.
The doc of `Unreadable` says the read did not answer.
A stopped read did not answer,
and it answers `Absent`.
The release title says a base lockfile that cannot be read is no longer read as absent,
the doc of the control in `verify_tests.rs` cites issue 6555 as what was fixed,
and the commit message of `fcc2e4ae97` cites the troubleshooting page.
That page records one state only:
the read stopped at its bound,
and the check widened to every version.
The bound page records that all five recorded lockfile-read stops of 2026-11-26 were followed by the line `verifying <n> versions newly locked since the base`,
and the troubleshooting page records one build refused that way on the same day.
So the state the page names is the state this release leaves as it was.
The commit message and the merge note say so ("a read stopped at its bound still answers absent as the brief asked");
the title and the code docs do not.
The README says nothing about either arm.

The two Git calls also answer opposite ways for one cause.
A stop of the first call answers `Absent` (the check widens and can refuse the build).
A stop of the second call,
`git ls-tree` (`src/git_base.rs` lines 374 to 377),
answers `Unreadable` (the command warns and runs unchecked).
The merge note calls the second state one nobody has met.
No test holds either direction:
a search of the test files for the stop arm's sentence "is treated as absent at the base" finds nothing,
and the two hits for "not treated as absent" (`src/git_base_tests.rs` lines 400 and 449) belong to the controls of the unreadable state.

What a person meets.
A busy host that stalls the first call gives the refusal the troubleshooting page describes,
after a release that says it fixed the read.
Which way a stall ends depends on which of the two calls it falls in.
The smallest repair is one sentence in the docs of `Absent` and in the README that a stop at the bound still reads as absent until the owner answers the third question of the bound page,
and the same answer for a stop of the second call.

### M-3: the consumers of the new answer have no control, and the claim about them rests on one comparison

Where:
`src/install.rs` lines 444 to 455,
`src/install_stale_roots.rs` lines 541 to 556,
`src/update_verify.rs` line 74,
`src/git_base.rs` lines 332 to 385,
the commit message of `fcc2e4ae97`.
Read,
not run.

What is held.
`src/verify_tests.rs` line 251 holds that the comparison refuses an unreadable base and looks up no version.
`src/git_base_tests.rs` holds that a stand-in `git` that ends 128 for every call gives an answer that is not `Absent` and a line with git's words
(the control never names `Unreadable`),
and that a real repository's absent path gives `Absent` with no line.
The merge note of `fcd7e68c1c` names the rest:
the unreadable arms of `install.rs` and `install_stale_roots.rs` have no test of their own.

What is not held.
No control runs the shim,
the install or the update with an unreadable base and reads the outcome the commit message claims:
the install reports `InstallError::Io`,
the update reports its own operational failure,
and no release is judged against a base nobody read.
`update_verify.rs` line 74 is read by no control either.
Inside `base_lock_without_an_answer`,
the stand-in ends 128 for every call,
so only the arm where `git ls-tree` also ended with a status runs.
No control runs the arm where `git ls-tree` succeeds and lists the path
(the state a missing blob in a partial clone or a corrupt object makes),
the arm where it fails to start or stops,
the arm where the first call fails to start,
or the stop arm of the first call.
The claim "no lockfile is written for one" holds for the final state of the local route only through the restore at `src/install.rs` lines 575 to 638,
because `cargo update --workspace --offline` and the first set-aside pass have already written when the unreadable answer is returned (`src/install_stale_roots.rs` lines 484 to 514);
no control reaches that restore with this error.

Whether a run has met it:
no record of a run for a real broken store.
Why Medium:
these arms decide what a person meets after the headline change.
The smallest repair is one control for each consumer that hands it `LockBaseRead::Unreadable` and reads the error it returns.

## Low

### L-1: the install step's failure line has no lead, names the program twice, and says "not found" for a file that exists

Where:
`src/cargo_run.rs` lines 257 to 262,
`src/bounded_run_start.rs` lines 418 to 423,
`src/shim.rs` line 382,
`tests/shim.rs` lines 408 to 415,
`README.md` lines 1053 to 1059.
Came in the control of `29a391941e`;
the texts are older.
Read,
not run.

What the code does.
The runner builds `"could not start {}: {error}"` from the program's path,
and the start of a scope builds `format!("{:?} was not found (os error 2)", command.get_program())`.
The composed line for the control's state is `could not start bin/cargo: "bin/cargo" was not found (os error 2)`.
The shim prints it as it is,
with no `cargo-shadow: ` lead.
It names the program twice.
It says the program was not found,
while the control builds a `bin/cargo` that `ls` shows from the folder the shadow stands in:
the step looks for the relative path from the crate folder it runs in.
When the step's check refuses the program instead,
the sentence travels through `From<CheckRefusal> for String` (`src/cargo_run.rs` lines 182 to 187) with neither "could not start" nor a lead,
so the README's quoted form holds for the `RunError::Io` arm only.
Since 2026-12-10 (`From<CheckRefusal> for String` is gone with issue 6761)
the step words the check's two answers itself in `src/cargo_run.rs`:
`could not start <the program>: <the system's answer>` for an open failure,
and the check's own sentence for a shadow.
The control asserts only the opening words `could not start bin/cargo` (line 413).

The state needs a relative `PATH` entry,
and the only run that met it is the control.
Low because the line is imprecise rather than false for the folder the step searched,
and the command then runs.
The smallest repair is to add the lead and drop the second name.

### L-2: the README's claim for `cargo update`, `cargo-shadow install` and `cargo-shadow update` is held by no control

Where:
`README.md` lines 1060 to 1064,
`src/commands.rs` lines 562 to 566 and 624 to 628,
`src/shadow_update.rs` lines 573 to 576 (the install plan of `cargo update`),
`src/shadow_update/run.rs` lines 567 to 569,
`src/update_run.rs` lines 381 to 397,
`src/install_stale_roots.rs` lines 290 to 310.
Read,
not run.

What the code does.
The runner's `Err(String)` becomes an error without a lead on both routes.
`cargo update` and `cargo-shadow update` run `run_or_fail`,
which hands the text to `other` (`src/update_run.rs` line 397),
so it becomes `UpdateError::Other`,
the variant that prints its message as it is;
the variant that names the crate and prints cargo's output is kept for a cargo that ran and exited non-zero.
`cargo-shadow install` and the install plan of `cargo update` run `run_cargo`,
which hands the text to `io_message` (`src/install_stale_roots.rs` line 310),
so it becomes `InstallError::Io`.
Each is printed with `eprintln!("{error}")` and ended with `INSTALL_FAILED_EXIT_CODE`.
The update rolls back what it changed (`src/update.rs` lines 298 to 332).
So the sentence "print the step's text and end `1`" holds by this reading.
The only control of a start failure is the `build` control of L-1 (`tests/shim.rs` line 347),
and a search of `src` and `tests` for "could not start" finds two more uses,
both in `src/update_tests.rs` (lines 1685 and 1852) and both for `file-enforcer`.
No round measured the three commands with a step that cannot start.
Low:
the claim is true in the code I read and is not the headline of the release.

### L-3: the loader and mode controls assume an x86-64 glibc host and a user who cannot bypass permissions, and report a failure where the crate has a form for "not run"

Where:
`tests/shim.rs` lines 703 to 741 (the loader),
line 1047 (`0o111`) and line 1056,
`src/refused_start_tests.rs` lines 430 to 476 (`0o000`) and 943 to 957 (`0o111`).
Came in this release.
Read,
not run.

What the code does.
`write_a_cargo_whose_loader_is_not_there` reads `/bin/true`,
looks for the bytes `/lib64/ld-linux-x86-64.so.2` and ends with `.expect("/bin/true is built for another loader path on this machine, ...")`.
It has no platform gate.
On a host whose `/bin/true` names another loader (aarch64,
musl,
NixOS) the control panics.
That is loud and not a false pass.
The panic does not open with `cargo-shadow tests: not run [`,
the form that the test task of `package/cargo-shadow/cli/mise.toml` (lines 35 and 36) reports as a test left out,
so the task counts a failure.
The two controls that rely on a mode that denies a read or a search answer another state when the user is root,
because root reads a file of mode `0o111` and searches a folder of mode `0o000`:
`a_start_of_a_program_this_program_may_not_read_says_which_mode_to_change` would print the loader sentence in place of the sentence about the mode,
and `every_arm_a_refused_start_has_prints_its_own_what_to_do_part` would meet the same loader sentence for its `0o111` file
and a program that is not refused at all behind its `0o000` folder.
`doc/planning/cargo-shadow-guarantees.md` lines 2288 to 2290 record that two permission-based tests of this package skip when the user can bypass permissions;
these do not.
The merge note of `749d705cb0` names the loader gap and says no recorded run has met such a host;
`.github/workflows/cargo-publish.yml` builds aarch64 and musl and runs no suite.
Low:
no record of a run on another host,
and the machine that runs the suite is x86-64 glibc.
The smallest repair is the `not run [` panic text for both.

### L-4: the control for the spawn path's check refusal cannot fail for the print, and its comment points at a control that is not there

Where:
`src/refused_start_tests.rs` lines 1267 to 1336 (the comment at line 1291),
`src/refused_start.rs` lines 204 to 217 and 725 to 754.
Read,
not run.

What the code does.
The control calls `run_program` on a path nothing stands at and keeps the error.
It calls `refused_by_the_system`,
whose text goes to the test process's own standard error and is not read.
It then resolves the shape itself with `the_start_a_system_error_carries`
and builds `printed` from the shape it picked.
`RefusedStart::printed` resolves the shape too,
through `the_start()`.
If that call were removed,
the site would print the check's refusal as the kernel's and name the path twice,
while this control's own resolution would still pick the check's shape and pass.
Removing the downcast in `the_checks_refusal_inside` would turn it red,
so the wrapping and the downcast are held;
the dispatch inside `printed` is not.
The comment at line 1291 says the words are read "in the control after this one",
and the file ends with this control.
`tests/shim.rs` reaches the spawn path only with a kernel refusal.
The state needs a swap between the lookup and the start,
which the control's doc says no fixture holds.
Low:
no record of a run.
The smallest repair is to read the child's standard error as `the_two_calls_print_the_text_a_person_reads_on_standard_error` does.

### L-5: the interpreter sentence says "which is not there" without looking, and prints the file's bytes as they are

Where:
`src/refused_start/what_to_do.rs` lines 264 to 278 and 598 to 661.
Came in this release.
Read,
not run.

What the code does.
For a program the kernel answered with `No such file or directory` and whose first line begins `#!`,
the sentence says the file exists and is executable,
that the first line names an interpreter X,
and that X "is not there".
X is the file's text up to the first space or tab;
the code never looks for X.
Two states print wrongly by that reading.
An interpreter that exists but cannot itself be started (its own loader or interpreter is missing) gets the same `ENOENT`,
and the sentence calls a file `ls` shows "not there".
A script saved with CRLF line endings leaves a carriage return in X by the rule the doc states at lines 605 to 609,
so the terminal moves to the start of the line and overprints the sentence.
`search-shadow` looks for the interpreter and has an arm for one that is present
(`package/search-shadow/cli/src/refused_start.rs` lines 436 to 486,
`MissingInterpreter::SaysNothing`).
No record of a run of either state.
The smallest repair is the look `search-shadow` makes,
and writing a control character as text.

### L-6: an `Exec format error` gets the sentence meant for other states

Where:
`src/refused_start/what_to_do.rs` lines 172 and 387 to 398,
`src/refused_start_tests.rs` lines 995 to 1011,
`README.md` line 1110 (the last arm of the list of arms).
Came in this release.
Read,
not run.

What the code does.
A program built for another architecture,
or a script with no interpreter line,
answers `Exec format error (os error 8)`.
It reaches the arm for any other answer,
whose sentence names too many open files and an input/output error,
says that freeing or repairing that is the way out,
and ends "run the command again afterwards".
The repair for this state is a build for this machine,
and running again changes nothing.
`search-shadow` gives `ENOEXEC` an arm of its own (`package/search-shadow/cli/src/refused_start.rs` lines 88 to 103 and 359 to 380).
The control pins the generic sentence for it.
No record of a run.
Low:
the first line carries the system's words,
which name the state,
and the sentence sends the reader to them.
The smallest repair is an arm for `ENOEXEC`.

### L-7: two doc comments and one test doc still say what the README sentence was corrected to stop saying

Where:
`src/refused_start.rs` lines 26 to 28 ("A person meets the same three parts whichever shadow of this repository refuses"),
and 514 to 517 ("so a person meets the same sentence whichever shadow refuses"),
`src/refused_start_tests.rs` lines 337 and 338 (the doc that says `mpm-shadow` and `pnpm-shadow` print the same lead for the same event).
Came in this release.
Read,
not run.

The commit `cca7e07d22` corrects the README to say the four shadows do not print the same parts,
and its message names three sentences it mends.
The same claim stands in the module doc and the doc of `the_status_part`.
The sibling code the README now describes contradicts them:
`search-shadow` prints its repair part only when it has advice (`package/search-shadow/cli/src/refused_start.rs` lines 273 to 289),
`mpm-shadow` prints more parts,
and its status sentence ends before the clause that says nothing of the tool ran (`package/mpm-shadow/cli/src/start_failure.rs` lines 296 to 400),
and its lead for the repair is the words `what to do:` indented by two spaces,
with no tool name (line 376 of that file),
which is not the lead `cargo-shadow` prints.
Nothing a person reads is wrong.
The smallest repair is the README's own sentence in those three places.

### L-8: the docs of the reader and its factory still describe a text

Where:
`src/install.rs` line 307,
`src/update_request_and_report.rs` line 149,
`src/git_base.rs` line 17,
`src/install_verify.rs` line 265,
`src/shadow_step.rs` lines 634 and 691.
Came in this release,
because the reader's type changed in `fcd7e68c1c`.
Read,
not run.

Each says the reader answers the lockfile's text,
"empty when absent there",
or shows `(crateDir: string) => string` in its pseudocode.
The reader answers `LockBaseRead`.
Nothing a person reads is wrong.
The smallest repair is to name the three states in those lines.

### L-9: the two Git calls resolve the path against different bases

Where:
`src/git_base.rs` lines 224 to 235 and 341 to 345.
Read,
not run,
with two read-only probes.

What the code does.
`git show <commit>:<path>` reads `<path>` from the top of the tree,
and `git ls-tree <commit> -- <path>` reads it from the folder the call runs in.
Both calls run in the catalog root.
From a subfolder of the Git top-level,
`git show HEAD:cli/Cargo.lock` ended 128 with a hint,
and `git ls-tree HEAD -- cli/Cargo.lock` printed the entry and ended 0 (probe in "What was not verified").
So if a catalog root were a subfolder of the Git top-level,
every read would end `Unreadable` with the line "the base holds that lockfile",
where alpha.38 answered `Absent` and checked every version.
The base is resolved from `root.join(".git")` (`src/git_refs.rs` line 400),
and this repository's catalog sits at the top-level,
so no record of a run.
Low:
a configuration nobody has used.
The smallest repair is to give both calls the same base for the path.

## What the six named points answer

### 1. An unreadable base lockfile is now an operational failure

The paths that can reach the arm,
and what each does:

- The frozen route under `trustLockfile` (`src/install.rs` lines 435 to 455),
  used in CI and by a person's own `--locked`.
  `cargo-shadow install --frozen-lockfile` prints the text and ends `1` (`src/commands.rs` lines 562 to 566),
  so a CI job that runs it first fails closed.
  The shim in CI,
  or with the person's `--locked`,
  prints the text and runs the command.
  The lockfile is untouched and the policy check did not run.
- The local route with a lockfile that satisfies its manifests (`src/install_stale_roots.rs` lines 528 to 556).
  Nothing was written;
  the command runs with `--locked` and the policy check did not run.
- The local route with a stale lockfile.
  `cargo update --workspace --offline` and the first set-aside pass have run (lines 484 to 514);
  the caller restores the lockfiles (`src/install.rs` lines 575 to 638);
  the command then runs with `--locked` on the restored stale lock and cargo stops with its own lock error.
  No unchecked run.
- `cargo update` and `cargo-shadow update` (`src/update_verify.rs` line 74).
  The update rolls back and ends `1`.
- A refused route.
  Either Git call can answer `RunError::RouteRefused` when a stale job stands on the slice.
  The text passed up begins "the lockfile of the verification base",
  not with `ROUTE_REFUSED_OPENING`,
  so `io_message` (`src/install_error.rs` lines 281 to 285) answers `Io` and never `Refused`,
  though its doc says a refused route must stop the command.
  Alpha.38 answered `Absent` for it with no line,
  so it never stopped there either (`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md` lines 749 to 754);
  it now warns and runs.

Whether running with `--locked` is safe:
for the lockfile,
yes on every path,
because the one path that wrote before failing is restored first.
For the policy,
no on the first three paths:
`--locked` does not check publisher trust (`README.md` lines 188 to 190),
and no check of the versions new since the base ran.
The record decides that an operational failure warns and runs (`doc/planning/cargo-shadow-update.md` lines 90 to 95,
168 and 565),
and lines 673 to 675 name "a fatal or signalled Git" an operational failure,
which is the base resolution and not the lockfile read.
No record names the lockfile read.
The arm for a base that names no commit already did the same (`src/install_verify.rs` lines 290 to 295),
and the merge note flags the new choice as open to veto.
Alpha.38 would have checked every version here,
and on a local run could have rewritten the lockfile against a base nobody read.

Does the warning say what failed:
yes,
in its first line,
which carries the call,
the status,
git's last line and whether the base holds the lockfile.
For a repository git refuses on ownership grounds,
that last line would be the `git config` command git prints last,
by my reading of git's usual message and not by a run.
It does not say the command runs unchecked on the local route,
carries no lead,
and names no repair (M-1).

### 2. The unreadable arms of `install.rs` and `install_stale_roots.rs` have no test of their own

Confirmed,
and wider:
`update_verify.rs` line 74 has none,
and the arms of the reader and of `base_lock_without_an_answer` that M-3 names have none.
A search of `src` and `tests` for `Unreadable` finds one test file that names the variant,
`src/verify_tests.rs` line 260;
`src/git_base_tests.rs` asserts only that the answer is not `Absent` and that a line was printed.

### 3. A stopped second call answers unreadable while a stopped first call answers absent

Confirmed in `src/git_base.rs`:
the first call's stop is lines 264 to 275 and answers `Absent`,
and every other failure of the second call,
a stop included,
falls to the `Err(error)` arm at lines 374 to 377 and answers `Unreadable`.
The two stops are opposite:
the first widens the check and can refuse the build,
and the second runs the command unchecked.
The first state has five recorded runs (2026-11-26),
and the merge note calls the second one nobody has met.
No test holds either direction (M-2).

### 4. The loader control reads `/bin/true` and expects the x86-64 glibc loader path with no platform gate

Confirmed at `tests/shim.rs` lines 703 to 741.
It panics on a host whose `/bin/true` names another loader,
so it cannot pass for the wrong reason,
and it panics in a form the test task counts as a failure and not as a test left out.
The controls that depend on a mode are also wrong under root,
and the project has a recorded skip for two other permission-based tests.
No record of a run on such a host:
the release workflow builds aarch64 and musl and runs no suite,
and the merge note says the same (L-3).

### 5. The install step's failure line has no `cargo-shadow: ` prefix and names the program twice

Confirmed.
The two format strings are `"could not start {}: {error}"` (`src/cargo_run.rs` lines 258 to 261) and `"{:?} was not found (os error 2)"` (`src/bounded_run_start.rs` lines 419 to 422),
and the composed line is `could not start bin/cargo: "bin/cargo" was not found (os error 2)`.
`src/shim.rs` line 382 prints it bare,
and the two texts for an unreadable base are bare as well (M-1).
The control pins only the opening words (L-1).

### 6. `cargo update` with a step that cannot start was not measured by any round

Confirmed:
no control and no round measured it.
By reading,
the runner's error is wrapped as `UpdateError::Other` (`src/update_run.rs` line 397) for `cargo update` and `cargo-shadow update`,
and as `InstallError::Io` (`src/install_stale_roots.rs` line 310) for `cargo-shadow install`,
printed bare,
the update rolls back,
and the run ends `1`,
so the README sentence at lines 1060 to 1064 holds for the three commands (L-2).

## What was not verified

- No build,
  no test,
  no lint,
  no run of a released program,
  no `cargo package`,
  and no check of the GitHub release assets,
  the attestations or the toolchain lock row of alpha.39.
- A few read-only Git probes were run,
  and they cover two of the three outcomes the doc of `base_lock_without_an_answer` claims.
  From the repository's top-level folder,
  `git show HEAD:<path that does not exist>` ended 128 with "does not exist in 'HEAD'",
  `git ls-tree HEAD -- <path that does not exist>` printed nothing and ended 0,
  and `git ls-tree HEAD -- <path that exists>` printed the entry and ended 0.
  The third outcome,
  status 128 for a commit git cannot read,
  was not probed,
  and no real broken object store,
  partial clone or ownership refusal was exercised.
  A pair of probes with `/usr/bin/git -C package/cargo-shadow` showed that `show` reads from the top of the tree and `ls-tree` from the folder (L-9).
  The Git on this host's `PATH` is the repository's wrapper;
  it forwarded `ls-tree` and `show` without a finding.
- The wording git prints for an ownership refusal is from memory.
- The kernel behaviour behind L-5 (an interpreter that is itself unstartable,
  and a carriage return kept in the interpreter's name) is from the rule the crate's own doc states and from recall,
  and no script was started.
- L-9 assumes the base resolves for a catalog in a subfolder,
  and I did not trace what `src/git_refs.rs` does there.
- The aarch64 and musl behaviour of the new controls,
  and any run as root.
- The sibling crates beyond the lines named in "What else was read".
- `tests/shim.rs`,
  `README.md` and `src/verify.rs` were read by diff and excerpt,
  and the files listed under "Read by diff only" were not read whole.
- Whether the rounds' kept logs hold the red runs the merge notes name.
  I read the notes and did not open the logs,
  which live under `~/temp` and expire.
