# Second pass of `monochromatic-cargo-shadow` 0.1.5-alpha.40, read on 2026-12-08T03:37:26-05:00

Status:
unapproved and non-final.
This is a second pass by a Claude model (Sonnet),
on a release whose rounds were written and merged by agents of the same vendor.
It is not an independent review.
Only the owner declares completion.
Nothing was run:
no build,
no test,
no linter,
no `cargo`,
no release archive,
no installed program of this crate,
and no file of the repository was changed or committed.
What was used besides reading files:
Git read commands (`git log`,
`git diff`,
`git show`,
`git status`,
`git rev-parse`),
`man` for `gitrevisions` and `git-ls-tree`,
`grep` and `sed`,
and three fetches of public upstream text (the `ureq` change log,
Git's `object-name.c`,
the `aws-lc-rs` requirements page).
Every sentence on this page about what the program prints or does was read from source with file and line,
and was not run.
The notes of this read are in `~/temp/agent/cargo-shadow-second-pass-read-of-0.1.5-alpha.40-2026-12-08/`
and expire with the scratch folder.

The severity scale is the one this read was given.
High means a person loses work or is misled into a wrong action.
Medium means a wrong or missing message,
or a claim nothing proves.
Low means wording,
or a gap no run has met.
A claim that is true in the code and has no control is graded Medium only when it is a headline of the release,
as in the read of alpha.39.

## What was read

### The release and its range

- `monochromatic-cargo-shadow-v0.1.5-alpha.39` is `29bf93ad05` (2026-12-08T02:30:31Z).
- `monochromatic-cargo-shadow-v0.1.5-alpha.40` is `950f8c6564` (2026-12-08T08:02:39Z).
- The first-parent commits between them that touch `package/cargo-shadow/cli` are these,
  with their commit times:
  `d8b360545b` (2026-12-07T22:06:27-05:00,
  the page of the read of alpha.39),
  `ef0e3aed6d` (2026-12-07T22:45:46-05:00,
  the mend of the sibling-output sentences),
  `c4988cd448` (2026-12-07T23:30:17-05:00,
  the unreadable-base line and its controls),
  `846740539b` (2026-12-07T23:34:52-05:00,
  two comments of `src/verify.rs`),
  `63e8e047fc` (2026-12-08T00:19:38-05:00,
  the docs of a stopped read),
  `8ad6a83f9e` (2026-12-08T00:21:42-05:00,
  the doc of an unreadable base),
  `1ef95ae347` (2026-12-08T01:10:00-05:00,
  the catalog-root path),
  `635bdf0b00` (2026-12-08T01:54:57-05:00,
  the daily update of the locks),
  `9d9c8710a6` (2026-12-08T02:47:26-05:00,
  the README glibc section),
  and the release commit `950f8c6564`.
- The diff between the tags is 12 files,
  1267 insertions and 102 deletions (`git diff --numstat`).
  The page of the read of alpha.39 is 799 of those insertions,
  so the other 11 files are 468 insertions and 102 deletions.
- Rust outside the test files changed in `src/git_base.rs`,
  `src/verify.rs`,
  `src/install_stale_roots.rs` and `src/refused_start.rs`.
  By reading each hunk,
  the code lines that changed are one (`src/git_base.rs` line 248,
  the object name now `{commit_text}:./{path}`) and two format strings (`src/verify.rs` line 617,
  `src/install_stale_roots.rs` line 548);
  every other changed Rust line outside the test files is a comment line.
- Every path cited on this page was compared with the tag:
  `git diff --stat monochromatic-cargo-shadow-v0.1.5-alpha.40 HEAD` over `package/cargo-shadow/cli`,
  `package/mpm-shadow/cli/tests`,
  `.github/workflows/cargo-publish.yml`,
  `doc/decision/container-base-distro.md`,
  the bound page and `rust-catalog.toml` printed nothing,
  and `git status --short` over the crate printed nothing,
  so the line numbers here are the tag's,
  except `.github/workflows/ide-release.yml`,
  which was read in the working tree and not compared.

### How much of each file was read

Read as a whole diff:
every changed file of the 11 other than the page.
Read by range,
with the callers named in each finding:
`src/git_base.rs` (1 to 60 and 158 to 470),
`src/verify.rs` (1 to 50,
120 to 140,
440 to 680),
`src/install.rs` (330 to 470 and 520 to 660),
`src/install_stale_roots.rs` (470 to 640),
`src/install_verify.rs` (156 to 172,
259 to 296 and 298 to 370),
`src/install_error.rs` (196 to 225 and 255 to 300),
`src/install_step.rs` (575 to 640),
`src/update_verify.rs` (40 to 120),
`src/update_run.rs` (600 to 660),
`src/update.rs` (260 to 345),
`src/shadow_update.rs` (215 to 460 and 549 to 580),
`src/shadow_update/run.rs` (520 to 570),
`src/set_aside.rs` (340 to 362 and 385 to 500),
`src/shim.rs` (296 to 420),
`src/commands.rs` (540 to 650),
`src/checks.rs` (281 to 345 and 585 to 660),
`src/http.rs` (205 to 250 and 338 to 360),
`src/git_refs.rs` (380 to 470),
`src/test_scratch/probe_test_in_a_child.rs` (every code line),
`src/install_tests.rs` (36 to 275 and 930 to 985,
and the rest of 790 to 985 by diff),
`src/update_tests.rs` (225 to 280,
and 2135 to 2170 and 2305 to 2400 by diff),
`src/git_base_tests.rs` (20 to 50,
295 to 470 and 955 to 1012),
`src/verify_tests.rs` (240 to 275),
`README.md` (176 to 200,
618 to 656,
1058 to 1078 and the diff),
`.github/workflows/cargo-publish.yml` (3093 to 3160),
`.github/workflows/ide-release.yml` (354 to 362),
`package/mpm-shadow/cli/tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs`
(every code line),
`doc/decision/container-base-distro.md` (88 to 130),
`doc/troubleshooting/cargo-shadow-base-lockfile-read-times-out.md` (1 to 60),
`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md` (55 to 70 and 1285 to 1310).
Not read whole:
`tests/shim.rs`,
`src/refused_start/what_to_do.rs`,
the README outside those ranges,
and the large test files outside those ranges.
For the nine Low findings of the read of alpha.39,
a file with no hunk in the diff is reported unchanged since alpha.39,
and a line of each was re-read.

### The record read

- The page of the read of alpha.39,
  read in full in ranges.
- The messages of the merges `c4988cd448`,
  `63e8e047fc`,
  `1ef95ae347` and `9d9c8710a6`,
  of the commit `8ad6a83f9e`,
  and of the release commit (a subject only).
- The commit `25a3e132fe` (2026-12-08T03:15:58-05:00),
  which moved the toolchain lock row of this crate to alpha.40.

### Counts and searches

- `grep -rn 'treated as absent at the base'` over `src` and `tests` has two hits:
  `src/git_base.rs` line 291 (the stop's warning) and line 406 (the unreadable warning,
  where the words are "not treated as absent at the base").
  The search must hit and does:
  both sentences are in the source.
  No test file holds the stop's sentence.
- `grep -n 'LockBaseRead'` over `src` shows two places that match the three states of a read:
  `src/verify.rs` line 610 and `src/install_stale_roots.rs` line 541.
- `grep -rln 'UreqFetcher'` over `src` and `tests` lists `src/http.rs`,
  `src/commands.rs` and `src/shadow_step.rs`,
  and no test file.
  The same search finds the definition,
  so a null for the tests is a null of a search that works.
- `grep -rn 'glibc 2.39'` over the crate finds the README and nothing in the crate's own sources or tests;
  the control that holds the sentence is in `package/mpm-shadow/cli/tests`.
- `grep -n 'cargo-shadow: '` over `src/install_tests.rs` finds no assertion on the lead
  (the helper at line 918 is read whole),
  and the three assertions of the update control were read in its diff.

## High

None shown.
I found no state in which a person loses work or is misled into a wrong action.
The one state that comes near it is the local route after a stopped read (L-7),
which can rewrite a committed lockfile,
and no record shows a run that met it.

## Medium

### M-1: the README and three doc comments state what a stopped read answers, and no control holds either answer

Where:
`README.md` lines 640 to 652,
`src/git_base.rs` lines 188 to 207 and 276 to 294,
`src/verify.rs` lines 470 to 482,
the subject of the release commit ("a read stopped at its bound answers as before"),
`src/git_base.rs` lines 263 and 373 (the bound).
Read,
not run.

What the code does.
A `git show` that ends at its bound answers `Absent` and prints
`cargo-shadow: warning: ...; the lockfile is treated as absent at the base, so every version in it is checked`
(`src/git_base.rs` lines 285 to 294).
A `git ls-tree` that ends at its bound,
or any other failure of that second call,
falls to the `Err(error)` arm and answers `Unreadable` (lines 399 to 409).
The README and the three doc comments say exactly that,
and name the third question of the bound page as what decides whether the first answer stays.
I found no sentence that says the state is fixed;
the release subject says "as before",
which is true for both calls.

What is held.
Nothing:
the search for the stop's sentence finds no test,
and the only control of a failed read (`src/git_base_tests.rs` line 464) uses a stand-in `git` that ends at once.
The bound is the constant `GIT_CALL_SECONDS` (60 seconds,
`src/git_refs_environment.rs` line 127),
and `git_lock_reader_at` takes no bound,
so a control of either stop would wait out a minute or need the injected bound that `is_git_ignored_with` already has
(`src/git_base_tests.rs` lines 960 to 1012).

Whether a run has met it.
The first state has a record:
the troubleshooting page records a build refused after a stopped read,
and the read of alpha.39 cites the bound page for five stops of 2026-11-26;
I did not re-read that part of the bound page.
The second state has none.
What is lost when it is met is a refused build for the first state and an unchecked run for the second;
no work is lost.

Why Medium:
by the rule stated on this page,
the clause is a headline of the release and decides what a person meets.
The answer itself is the owner's open question and stands;
this finding is only that the sentences have nothing behind them.
The cheapest repair is one control for each call,
with the bound given as the argument.

## Low

### L-1: the three controls of the unreadable-base line hold three substrings and none holds the lead

Where:
`src/install_tests.rs` lines 918 to 928 (the helper) and 937,
`src/install_tests.rs` line 966,
`src/update_tests.rs` lines 2319 to 2394.
Read,
not run.

The helper asserts that the message contains the crate root,
`could not be read` and `no version new since the base was checked against the release-age and trust policy`;
the update control asserts the same three on `refused.to_string()`.
None asserts `cargo-shadow: `,
the lead the release added to the line,
and none asserts that the line ends with the sentence that points at the warning.
Deleting the lead from either format string (`src/verify.rs` line 617,
`src/install_stale_roots.rs` line 548) leaves all three green by this reading;
the merge note of `c4988cd448` names the same gap.
No run has met a state where it matters;
nothing is lost,
because the first words of the line still name the lockfile.

### L-2: the local-route control reaches no restore with anything to put back, and its failure text says it does

Where:
`src/install_tests.rs` lines 807 to 876 (the fixture),
966 to 984 (the control),
`src/install.rs` lines 570 to 584 (the restore),
`src/journal.rs` lines 418 to 432.
Read,
not run.

The restore is `restore_if_unchanged(request.root, &before, &produced.borrow())`,
run after `update_stale_roots` returns an error
(`keep` is false for every `Err`,
`src/install.rs` line 570).
It puts a snapshot back only where this run's child wrote one (`src/journal.rs` lines 418 to 424).
The fixture's lockfile starts with `# satisfied`,
so the fake cargo answers that nothing is stale (`src/install_tests.rs` lines 100 to 112),
nothing is written,
and the restore has nothing to do;
the assertion message `the local route puts every lockfile back` describes a restore that never ran in this control.
The state that reaches the restore with something in it is the local route with `trustLockfile = true`,
a stale lockfile,
no remembered pass,
and an unreadable base:
the offline update writes (`src/install_stale_roots.rs` lines 484 to 514),
then the base read fails (lines 541 to 555),
then the restore runs.
The update's own control does reach its rollback with a changed file:
the fake cargo writes `lock_with("1.0.1")` over a lockfile of two versions (`src/update_tests.rs` lines 102 to 104),
and the control asserts the file is the original (line 2394).
The restore is the same code that other errors reach in other controls,
which is why this is Low.
No run has met an unreadable base outside a stand-in `git`.

### L-3: the line says nothing new since the base was checked, and on one local state the update's versions were

Where:
`src/install_stale_roots.rs` lines 514 and 547 to 555.
Read,
not run.

On the local route with a stale lockfile,
`set_aside_pass(request, &before_sources, produced)` (line 514) judges the versions the offline update newly locked
against the release-age and trust policy before the base is read.
Those versions are also new since the base.
When the base then proves unreadable,
the line says that no version new since the base was checked against that policy.
The lockfile is restored;
under the shim the command then runs with `--locked` and stops on its own lock error,
so nothing unchecked is built.
Low:
the sentence is imprecise for one state that needs a stale lockfile and a failed read,
and no run has met it.

### L-4: the docs of the consequence leave out `cargo update` under the shim and the local `cargo-shadow install`

Where:
`src/git_base.rs` lines 204 to 206,
`src/verify.rs` lines 478 to 481,
`README.md` lines 648 to 652.
Read,
not run.

The three passages say that a cargo command runs under the shim with `--locked` added,
and that `cargo-shadow install` and `cargo-shadow update` end `1`
(the README says `cargo-shadow install --frozen-lockfile`).
`cargo update` and `cargo generate-lockfile` under the shim take the update route
(`src/verb.rs` lines 340 and 341,
`src/shim.rs` lines 338 to 343),
which prints the text and ends `1` (`src/shadow_update.rs` line 574 and `src/shadow_update/run.rs` line 568),
so for those verbs "runs with `--locked` added" is not what happens.
A cargo command with no install step never meets the state.
The local `cargo-shadow install` takes the same text and ends `1` (`src/commands.rs` line 564).
`README.md` lines 1070 to 1073 name `cargo update` correctly.
Low:
wording,
for a state no run has met.

### L-5: the README and a doc comment say the base check is for trust, the code and the new line say more

Where:
`README.md` lines 629 and 630 ("are checked,
for trust"),
`src/verify.rs` lines 466 to 469 ("and only for trust;
release age is a resolution-time rule"),
against `src/verify.rs` line 641,
`src/checks.rs` lines 622 to 624,
`src/checks.rs` lines 281 to 291,
`rust-catalog.toml` line 15 (`minimumReleaseAge = 1440`),
and the new line (`src/verify.rs` line 617,
`README.md` line 649).
Read,
not run.

`verify_added_since_base_outcome` calls `check_policy`,
which runs `check_release_age` and `check_trust`;
the age check returns early only when `minimum_release_age` is zero,
and this repository sets it.
The new line says "release-age and trust policy",
which agrees with the code,
and sits in the same list item and the same doc comment as the older "for trust".
The older sentences were not written by this release;
the release put the new line in the same passage.
No line a person is shown at run time is wrong,
so this is wording.
Nothing is lost.

### L-6: four test docs headed `Issue 6555:` read as if the recorded state were fixed

Where:
`src/install_tests.rs` lines 930 to 932 and 956 to 958,
`src/update_tests.rs` lines 2312 to 2314,
`src/verify_tests.rs` lines 245 to 249 (older).
Read,
not run.

They say that a read that does not answer "stops it instead of checking every version in that lockfile as new".
That holds for `Unreadable`.
The one state the troubleshooting page records for this issue is a read stopped at its bound,
which still checks every version.
No message is wrong and no person reads these lines.

### L-7: the README says a stopped first call widens the check, and does not say what widening does on the local route

Where:
`README.md` lines 640 to 644,
`src/install_stale_roots.rs` lines 545 and 564,
`src/set_aside.rs` lines 350 to 358 and 405 to 470.
Read,
not run.

On the local route an `Absent` answer is the empty baseline (line 545),
`set_aside_pass` judges every locked version,
and a refused one is moved to an older release by a cargo `update --package <name>@<version> --precise <older>` call,
so `Cargo.lock` may be written;
a finding with no candidate stands and refuses (`src/install_stale_roots.rs` lines 587 to 617).
The recorded run of the troubleshooting page printed `verifying 323 versions newly locked since the base`,
which is the print of `src/verify.rs` line 631;
the local route never reaches it,
so that run was the frozen route (or an update),
which refuses and writes nothing.
The write after a stop on the local route is therefore a state no record shows met.
What is lost if it is met:
a committed lockfile changes in the working tree,
which the owner's rule on lockfiles treats as a change to review
(`doc/decision/rust-dependency-catalog.md` lines 107 to 112),
and Git can restore it.

### L-8: the quoted `git show` names a folder-relative path, which needs a work tree, and the warning names no folder

Where:
`src/git_base.rs` lines 248,
263 to 266,
300 and 406 (the quoted object),
lines 366 to 368 and 393 to 394 (the `git ls-tree` quotes),
`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md` line 570.
Read,
not run.

The control at `src/git_base_tests.rs` line 464 and the three messages now quote `<commit>:./<path>`.
Git reads `./` against the folder the call runs in (`gitrevisions(7)`),
and the call runs in the catalog root,
so at the top of the worktree the quoted command and the old one name one file.
Below the top,
a person who pastes the quoted command from another folder reads another path;
the warning never says which folder it ran in.
The `git ls-tree` quotes keep `-- <path>` with no `./`,
which Git also reads against the folder (`git-ls-tree(1)`),
so the two quotes in one warning differ in spelling and agree in meaning.
The planning page still lists `git show <commit>:<crate dir>/Cargo.lock` and pins `git_base.rs:166`.
Separately,
`resolve_relative_path` in Git's `object-name.c` (master,
fetched 2026-12-08,
not the installed 2.56.1) dies with `relative path syntax can't be used outside working tree`
for a `./` name when the call is not inside a work tree,
while `<rev>:<path>` and `git ls-tree` do not need one.
So in a bare repository,
`git show` would now end 128 while `git ls-tree` lists the path,
and the answer would be `Unreadable` where alpha.39 read the text.
A catalog root is a checkout,
no record shows such a layout,
and no control reaches it.
Low:
a state no run has met,
and the loss is a policy check skipped with a warning that says so.

### L-9: the glibc sentence is true today, and its control can drift in ways listed here

Where:
`README.md` lines 16 to 24,
`.github/workflows/cargo-publish.yml` lines 3093 to 3158,
`package/mpm-shadow/cli/tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs`.
Read,
not run.

The sentence is true by reading the workflow:
the release job `cgs-build-binary` names `ubuntu-24.04` and `ubuntu-24.04-arm`
and no `musl` target (lines 3103 to 3107).
Nothing is wrong with the sentence.
The ways the control can pass while the sentence goes stale:
it asks once whether the whole matrix text contains `ubuntu-24.04`,
so one leg moved to another runner still passes while the other keeps it;
it looks for `-musl` only in the text before the job's `runs-on:` line;
it skips this README when the file is absent;
it lives in the `mpm-shadow` crate,
so this crate's own test task never runs it;
and the figure is held against constants in the control and a record of `ldd --version` in the
`docker.io/library/ubuntu:24.04` container of 2026-10-29,
not a measurement of the runner or of the archive.
The release job smoke-runs `--version` only (lines 3144 to 3158);
`ide-release.yml` lines 356 to 358 fails a run when a newer glibc symbol appears,
and no such step exists for this archive.
No run has met a drift.

### L-10: the daily update switched the TLS library of the registry client, and no control or record reaches it

Where:
`Cargo.toml` lines 60,
107 and 112,
`Cargo.lock` lines 513 to 525 and 537 to 546,
`src/http.rs` lines 215 to 231,
353 and 411.
Read,
not run.

The floor of `ureq` rose to `>=3.6.0`.
The upstream change log of 3.6.0 says "Default to aws-lc-rs for rustls for hybrid post-quantum (PQC) key exchange".
The lock agrees:
`rustls` lists `aws-lc-rs` where it listed `ring`,
and `rustls-webpki` lists both.
The code sets no provider (`src/http.rs` lines 215 to 231),
so every HTTPS call of the policy check (the sparse index,
the API and the database dump) now goes through the new library.
No test constructs `UreqFetcher`,
the release job's smoke step runs `--version`,
and the release commit and the README say nothing of it.
I found no record of a run of the alpha.40 archive against crates.io,
though the toolchain lock moved to it at 2026-12-08T03:15:58-05:00.
`aws-lc-rs` needs a C compiler and never CMake for its non-FIPS build (its requirements page),
and `cc` was already in the lock through `ring`.
If the handshake failed,
the registry lookups would fail and the step would warn and run unchecked.
Low:
no evidence of a failure,
and a gap no run has met.

## What the named points answer

### 1. A read stopped at its bound, by consumer

Superseded after this read, on 2026-12-11 for issue 6555:
a stop in either call is answered `Unreadable`
(`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
"Read the base lockfile only when Git can answer").
The consumers below list what an `Absent` answer reached in 0.1.5-alpha.40.

A stop in the first call (`git show`) answers `Absent` (`src/git_base.rs` lines 285 to 294):

- The frozen install (`src/install.rs` lines 428 to 455:
  the shim in CI or with the person's `--locked`,
  and `cargo-shadow install --frozen-lockfile`):
  `src/verify.rs` line 614 pushes the empty text,
  every locked version counts as new,
  the line `verifying <n> versions newly locked since the base` prints (line 631),
  and `check_policy` (line 641) can refuse;
  nothing is written.
- The local route (`src/install_stale_roots.rs` lines 545 and 564):
  the baseline is empty,
  every version is judged,
  a refused one is moved to an older release,
  and `Cargo.lock` may be written (L-7).
- The update (`src/update_verify.rs` lines 62 to 71):
  the same widening as the frozen install,
  and a refusal rolls back.

A stop in the second call (`git ls-tree`),
or any other failure of it,
answers `Unreadable` (lines 399 to 409),
and all three consumers fail with the line of point 2 and a status of `1` or a warn-and-run under the shim.

No sentence of the release says the state is fixed.
The sentences that say more than the code does are the four `Issue 6555:` test docs (L-6),
the `Unreadable` consequence sentence (L-4),
and "no version new since the base was checked" for one local state (L-3).
The release subject ("answers as before"),
the `Absent` doc (`src/git_base.rs` lines 188 to 194),
the stop's comment (lines 276 to 282),
`src/verify.rs` lines 470 to 482 and `README.md` lines 640 to 644 each say what the code does
and name the page's third question.

### 2. The unreadable-base line

The text,
the same in `src/verify.rs` line 617 and `src/install_stale_roots.rs` line 548,
with the crate root in place of `{dir}`:

```text
cargo-shadow: the lockfile of the verification base could not be read for the crate root {dir}, so no version new since the base was checked against the release-age and trust policy; the warning above says what happened to that read
```

Printed at:
`src/shim.rs` line 382 (through `src/install_step.rs` line 600 and `src/shadow_step.rs` line 877),
followed by the shim's warning that `--locked` is added;
`src/commands.rs` line 564 (`cargo-shadow install`) and line 626 (`cargo-shadow update`);
`src/shadow_update/run.rs` line 568 and `src/shadow_update.rs` line 574 (`cargo update` under the shim).
Each prints `{error}` as it is,
so no print site adds a second lead.
Several unreadable roots give several lines,
each with the lead.

The three controls are `a_frozen_install_over_a_base_lockfile_nobody_read_refuses_and_says_what_was_not_checked`
(`src/install_tests.rs` line 937),
`a_local_install_over_a_base_lockfile_nobody_read_refuses_and_says_what_was_not_checked` (line 966),
and `an_update_over_a_base_lockfile_nobody_read_refuses_and_says_what_was_not_checked`
(`src/update_tests.rs` line 2319).
Each asserts the text that the function returns,
which is the text the print sites named in this answer print,
and not a line captured from a run of the shim.
Each asserts the crate root,
`could not be read` and the policy clause.
None asserts the lead (L-1).

The restore of the local route is `src/install.rs` lines 575 to 584.
The state that reaches it with something to put back is a stale lockfile,
`trustLockfile = true`,
no remembered pass,
and an unreadable base (L-2).
No control reaches it with this error,
and no run on record has met an unreadable base outside a stand-in `git`.

### 3. The catalog root below the top of the worktree

Before the fix,
`git show <commit>:<path>` read the path from the top of the tree and `git ls-tree <commit> -- <path>` from the folder;
both calls run in the catalog root (`current_dir`).
Now `git show` names `<commit>:./<path>` (`src/git_base.rs` line 248),
which Git reads from the folder the call runs in,
and `git ls-tree` is unchanged.
They agree for a catalog root at the top (`./` is the top),
for one below the top (the control),
and for one reached through a symbolic link,
because both calls share one `current_dir` and so one prefix;
how Git resolves a symlinked current folder was not probed (see "What was not verified").
One new disagreement is in L-8 (a call outside a work tree).

The warnings that quote the object now print `./` before the path
(`src/git_base.rs` lines 266,
300 and 406).
The meaning is unchanged for a catalog at the top.
Below the top,
the quoted command is right only from the catalog root,
and the warnings do not name that folder (L-8).

The control `a_catalog_root_below_the_top_of_the_worktree_reads_the_lockfile_the_base_holds`
(`src/git_base_tests.rs` lines 295 to 370) builds a work tree with the lockfile at `catalog/package/a/one/Cargo.lock`,
points the reader at `catalog`,
and runs the test again in a child process with `PATH` set to a scratch folder
that holds a link named `git` to `/usr/bin/git`,
then `/usr/bin:/bin`.
The child asserts the answer is `Text` that starts with the lockfile's text.
The helper fails the outer half unless the child succeeds and prints one passing test
(`src/test_scratch/probe_test_in_a_child.rs`).
With the fix removed,
`git show` would read the path from the top and end 128,
`git ls-tree` would list the entry from the folder,
and the answer would be `Unreadable`,
so the assertion fails;
the merge note records the control red first on the unfixed code.
It cannot pass with the fix removed by this reading.
No run met the layout outside that control,
and the merge note says no repository of the project has such a catalog.

### 4. The README's glibc sentence

It claims that the Linux archive is built on the Ubuntu 24.04 runner of its release job,
is linked against glibc 2.39 and starts on a host with glibc 2.39 or newer,
and that no archive of it runs on a `musl` machine because no build job names a `musl` target.
The number comes from `doc/decision/container-base-distro.md` lines 92 to 111
(the `ldd --version` record of the `ubuntu:24.04` container of 2026-10-29)
and from the runners named at `.github/workflows/cargo-publish.yml` lines 3103 to 3107.
Yes,
it can go stale without a control failing:
L-9 lists the ways,
and none has happened.

### 5. The nine Low findings of the read of alpha.39

In this point and the next section,
"alpha.39" before a number names a finding of that read,
and a bare number names a finding of this page.

- alpha.39 L-1 (the install step's failure line):
  standing.
  `src/cargo_run.rs` lines 257 to 262,
  `src/bounded_run_start.rs` lines 418 to 423,
  `src/shim.rs` line 382 and `tests/shim.rs` lines 408 to 415 are unchanged.
- alpha.39 L-2 (the README claim for `cargo update`,
  `cargo-shadow install` and `cargo-shadow update`):
  standing;
  the README sentence is now at lines 1070 to 1073,
  and no control was added.
- alpha.39 L-3 (loader and mode controls assume x86-64 glibc and a user who cannot bypass permissions):
  standing;
  `tests/shim.rs` and `src/refused_start_tests.rs` have no hunk for them.
- alpha.39 L-4 (the check-refusal control cannot fail for the print):
  standing;
  the comment is at `src/refused_start_tests.rs` line 1290 and the file still ends with that control.
- alpha.39 L-5 (the interpreter sentence):
  standing;
  `src/refused_start/what_to_do.rs` is untouched (line 276 holds the sentence).
- alpha.39 L-6 (`Exec format error`):
  standing;
  the same file is untouched.
- alpha.39 L-7 (two doc comments and a test doc repeat a corrected claim):
  mended by hand in `ef0e3aed6d`
  (2026-12-07T22:45:46-05:00):
  `src/refused_start.rs` lines 23 to 27 and 510 to 517 and `src/refused_start_tests.rs` lines 334 to 337
  now say that each shadow's README says its own parts.
- alpha.39 L-8 (the docs of the reader and its factory describe a text):
  standing;
  `src/install.rs` line 307,
  `src/update_request_and_report.rs` line 149,
  `src/git_base.rs` line 17,
  `src/install_verify.rs` line 265 and `src/shadow_step.rs` lines 634 and 691 are unchanged and still say text.
- alpha.39 L-9 (the two Git calls resolve the path against different bases):
  mended by `c6309d6662`
  (2026-12-08T00:38:51-05:00) at `src/git_base.rs` line 248,
  with its control committed first as `7952ed46a4` (2026-12-08T00:38:32-05:00),
  merged as `1ef95ae347`.

### 6. The dependency change

`Cargo.toml` floors:
`serde_json` from `>=1.0.154` to `>=1.0.157`,
`ureq` from `>=3.5.2` to `>=3.6.0`.
`Cargo.lock` versions moved:
`serde_json` 1.0.154 to 1.0.157,
`ureq` 3.5.2 to 3.6.0,
`ureq-proto` 0.7.1 to 0.7.2,
`getrandom` 0.4.3 to 0.4.4,
`memchr` 2.8.3 to 2.8.4,
`r-efi` 6.0.0 to 7.2.0.
Added:
`aws-lc-rs` 1.19.0,
`aws-lc-sys` 0.47.0,
`cmake` 0.1.58,
`dunce` 1.0.5,
`fs_extra` 1.3.0,
`jobserver` 0.1.35,
`pkg-config` 0.3.34;
`cc` gained `jobserver` and `libc` as dependencies.
The package version of the crate moved to `0.1.5-alpha.40`.

Calls on a path a person meets:
`ureq` at `src/http.rs` lines 215 to 231 (the agents),
353 (`self.agent.get(url).call()`) and 411 (the dump stream),
built by `CratesIo::with_defaults` (`src/commands.rs` lines 413 to 422) and by `prepare` in `src/shadow_step.rs`,
on every registry lookup of the install and update checks;
the library behind them changed (L-10).
`serde_json` at `src/arrival.rs` lines 256 to 268,
`src/dump.rs` lines 89 and 217 (the cold-cache fill from the database dump)
and `src/lean_podman_real.rs` lines 229 to 250.
`memchr` is reached through `serde_json` and `winnow`.
`getrandom` is reached through `ring` at run time,
through `jobserver` at build time and through the dev-dependency `tempfile`.
`r-efi` is listed only under `getrandom` and belongs to the UEFI target,
so no Linux path calls it.
By reading the release job,
`cargo build --release --locked` compiles `aws-lc-sys` (C code) into the archive;
no build log was read.

## What the earlier read's findings became

"alpha.39" before a number names a finding of the read of alpha.39.

- alpha.39 M-1 (an unreadable base runs the command unchecked and the local message does not say so):
  mended in the two respects it named,
  by `c924dcc93e` (2026-12-07T22:56:15-05:00,
  the lead and the clause on both texts) and `c48bc685b9` (2026-12-07T22:56:25-05:00,
  the README list of operational failures at `README.md` line 185),
  merged as `c4988cd448`.
  Standing from it:
  the line names no repair,
  and the claim about the consequence is in L-4 of this page.
- alpha.39 M-2 (a stopped read still answers `Absent`):
  the docs are mended by `63e8e047fc` and `8ad6a83f9e`
  (the three doc comments and the README),
  and the answer is unchanged and is the owner's open question.
  What stands is that no control holds either answer (M-1 of this page).
- alpha.39 M-3 (the consumers have no control):
  mended for the mapping of each consumer by `98daa0dfbc`
  (2026-12-07T22:53:08-05:00),
  merged as `c4988cd448` (the three controls of point 2).
  Standing:
  the restore of the local route has no control with something to put back (L-2 of this page),
  no passing control reaches the arm where `git ls-tree` lists the path
  (the control that reached it did so only on the unfixed code),
  and the spawn-failure arms and the stop arms have none.
- alpha.39 L-1 to L-6:
  standing.
- alpha.39 L-7:
  mended by hand in `ef0e3aed6d`.
- alpha.39 L-8:
  standing.
- alpha.39 L-9:
  mended by `c6309d6662`,
  with its control `7952ed46a4`,
  merged as `1ef95ae347`.
  The lines and the files read for each are under point 5.

## What was not verified

- No build,
  no test,
  no lint,
  no run of any program of this crate,
  no archive of alpha.40,
  and no `objdump` of one.
  The glibc floor of the archive and the TLS handshake of the new library were not observed.
- How Git handles a symbolic link as the current folder was not probed;
  point 3 answers from the two calls sharing one `current_dir`.
- Git's `object-name.c` was read at master,
  not at the tag of the installed Git (2.56.1),
  and `git ls-tree` path matching was read from its manual page only.
- Whether `set_aside_until_clean` writes a lockfile on the local route after a stop was read from
  `src/set_aside.rs` and not run.
- The five stops of 2026-11-26 are cited from the read of alpha.39,
  and that part of the bound page was not re-read.
- `tests/shim.rs`,
  `src/refused_start/what_to_do.rs`,
  the sibling crates' READMEs and the `mpm-shadow` suite's result were not read or run.
- Whether `crate_dir` is always a path under `package/` for the shim's install step was not traced;
  only `locked_crate_dirs` in `src/crates.rs` was read.
- Whether any person or CI job ran the alpha.40 archive after the toolchain lock moved to it
  (commit `25a3e132fe`) was not looked up.
- The three fetched upstream texts were taken from the public pages named under "Status" as they stood on 2026-12-08.
