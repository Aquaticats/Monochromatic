# Second-pass read of cargo-shadow 0.1.5-alpha.42

Unapproved and non-final.
Read by a Claude Sonnet 5.5 subagent for the coordinating session (an agent),
from 2026-12-08T09:01:14-05:00 to 2026-12-08T09:30:39-05:00.
This is a second pass by a model of the same vendor as the agents that wrote and merged the release,
so it is not an independent review.
Only the owner declares completion.

What was run:
no `cargo build`,
no test of the crate,
no change to the repository,
and no named unit or service.
The installed shim ran for a pass-through `cargo --version`,
to see that the installed `cargo` is the shim of this release,
and for `cargo metadata --offline` in each fixture (see the heading The boundary runs),
each run inside its own transient scope of `agent-work.slice` with the limits the session set.
The fixtures and their outputs stay in this folder:
`~/temp/agent/cargo-shadow-0.1.5-alpha.42-install-step-line-two-fixtures-2026-12-08/`.
What was used besides reading:
`git show`,
`git diff`,
`git log`,
`git grep`,
`git ls-tree`,
`git cat-file`,
`git merge-base`,
`git rev-parse`,
`git status`,
`git notes list`
and `git fetch origin --tags`;
read-only `gh` calls for the release,
its runs and one attestation check;
a download of the sums file and the x86_64 archive into a scratch folder,
read with `sha256sum`,
`tar` and `cmp`;
and the repository linter on this page.
Every sentence about what the program prints or decides is read from source at the tag,
with a file and a line,
unless it says that it was observed.

The sizes the session gives a finding are used as follows.
First kind:
a real run has met the state,
or work is lost when it is met.
Second kind:
nobody has met the state,
and work or a wrong pass could be lost.
Third kind:
nobody has met the state,
and nothing is lost.

## What was released

The tags are `monochromatic-cargo-shadow-v0.1.5-alpha.41`,
at commit `4e11cac3eb`,
and `monochromatic-cargo-shadow-v0.1.5-alpha.42`,
at commit `4ec729cf96` with parent `fadaec090a`.
`git fetch origin --tags` ran first and both tags were present.
The tag for alpha.42 is an ancestor of `main`.
The release commit changes only the version line of `Cargo.toml` and of `Cargo.lock` under `package/cargo-shadow/cli`,
and the crate's version at the tag is 0.1.5-alpha.42 (`Cargo.toml` line 3).
Its subject carries the release note.
The crate's files at the tag equal those of the merge `07f9dde094`,
apart from the version lines of `Cargo.toml` and `Cargo.lock`,
and equal those of `c520c91b68`,
the commit the release run checked out,
apart from the same version lines.
The path dependency `package/dependency-catalog/core-native` (`=0.2.1`) has an empty diff between the tags,
and nothing under `package/cargo-shadow` outside `cli` differs.

The commits that touch the crate between the tags are these:
- `59ff1bf0f7` (2026-12-08T07:24:13-05:00) holds documents only:
  the read of alpha.41,
  the page of stated limits,
  and `doc/handover/questions-for-the-owner.md`.
  It is a commit of `main` before the round and not part of it.
- The one round,
  merged as `07f9dde094` at 2026-12-08T08:36:46-05:00 with parents `5507aa97e9` and `70004e781c`.
  Its commits are these,
  all on 2026-12-08 at -05:00:
  - `3a68d77440` at 07:46:05 holds the controls.
  - `0fb5d70dc6` at 07:54:23 holds the change.
  - `da33c5cb95` at 07:56:40 holds the README and the page of stated limits.
  - `daefcc0d77` at 08:07:20 holds the clippy mend.
  - `c17327d8be` at 08:09:43 holds the line breaks.
- The release commit `4ec729cf96` (2026-12-08T13:42:55Z).

The release `monochromatic-cargo-shadow-v0.1.5-alpha.42` was published at 2026-12-08T13:46:32Z,
with `isPrerelease` false and `isDraft` false as `gh` reports them,
and its target is the tag's commit.
Its assets are an archive for `aarch64-unknown-linux-gnu`,
an archive for `x86_64-unknown-linux-gnu`,
and a sha256 sums file.
The body of the release page is the template text that alpha.41's page also holds,
so the release note stands in the commit subject and not in the release body.
I did not read the tag object.

The release run 48072955624 (`crate-release`,
dispatched at 2026-12-08T13:41:47Z,
checkout `c520c91b68`) ended with success.
The publish run 48073200420 (`cargo-publish`,
checkout `4ec729cf96`,
created at 2026-12-08T13:43:09Z) ended with success:
`cgs-publish-crate`,
`cgs-release-state`,
both `cgs-build-binary` jobs and `cgs-create-release` succeeded,
and every other job of that run was skipped.

The lock entry `cargo:monochromatic-cargo-shadow` in `toolchain.lock.json` holds version 0.1.5-alpha.42,
route `archive`,
and a `sha256` for `linux-arm64` and one for `linux-x64`;
it was committed in `f47adbf5d6` at 2026-12-08T08:48:34-05:00.
Each lock value equals the sums-file value for the matching archive.
I downloaded the x86_64 archive:
its `sha256sum` equals the sums-file value and the lock value,
`gh attestation verify` of it against the repository passes,
and the certificate names the source digest `4ec729cf96`,
the workflow `cargo-publish.yml` at `main`,
and the run 48073200420.
The binary inside it is byte for byte the installed one (`cmp`),
and `cargo-shadow --version` prints `cargo-shadow 0.1.5-alpha.42`.
The aarch64 archive was not downloaded.

## The diff between the tags, change by change

The files under `package/cargo-shadow/cli` that differ between the tags are:
`Cargo.lock`,
`Cargo.toml`,
`README.md`,
`src/git_base.rs`,
`src/install_step.rs`,
`src/install_step_tests.rs`,
`src/shadow_step.rs`,
and in `doc/`:
the new read of alpha.41 and the page of stated limits.
The figures for Rust outside test files,
83 added and 3 removed,
equal those of the merge message (`install_step.rs` 70 and 2,
`shadow_step.rs` 12 and 0,
`git_base.rs` 1 and 1).

### Changes outside tests

`src/install_step.rs`:
- Line 125 imports `crate_root_spelled_for_a_person` from `src/git_base.rs`,
  where it stands at line 202 and answers `.` for an empty crate dir (lines 202 to 207).
- `StepOutcome` gains the variant `SkippedWithALine(String)` (line 241),
  and the doc of `Skipped` gains the clause that a skip a person must read is `SkippedWithALine` (line 229).
- `line_for_a_crate_at_the_catalog_root` (lines 508 to 517) builds the text of the line,
  and names the root through `crate_root_spelled_for_a_person("")`.
- In `run_install_step` (line 535),
  the arm of `relative_crate_dir` that answers `None` (lines 568 to 581) gains `if cargo_root == catalog_root`
  (line 573),
  which returns `SkippedWithALine`.
  The old return of `Skipped("the Cargo workspace is not below the catalog repository")` stands after it,
  unchanged (lines 576 to 580).

`src/shadow_step.rs`:
`preflight_of` (line 878) gains the arm `StepOutcome::SkippedWithALine(line)` (lines 886 to 891),
which writes `eprintln!("{WARNING_LEAD}{line}")` (line 888) and returns `None`,
and its doc gains the sentences at lines 869 to 872.
No other non-test place matches on `StepOutcome` (`git grep` at the tag).

`src/git_base.rs`:
line 449 only,
the TypeScript sketch in the doc of `base_lock_without_an_answer` gains `limit: Duration`.
That is one of the drifts finding N-5 named.

`Cargo.toml` line 3 and `Cargo.lock`:
the crate's own version line.

### Changes in tests

Only `src/install_step_tests.rs` changes.
It gains imports and constants:
`CATALOG`,
`MANIFEST`
and `MANIFEST_AT_THE_CATALOG_ROOT`.
The existing helper `repository` now reads `CATALOG` and `MANIFEST`,
whose text is the same as the literals it replaced (the diff shows both).
It gains helpers:
`repository_at_the_catalog_root` (line 375),
`outside_every_catalog_repository` (line 396),
and `assert_a_quiet_skip` (line 422).
It gains controls,
which the heading The tests describes.
Commits of the round after the controls change the file without changing what a control asserts:
`daefcc0d77` names bindings and adds `return` in closures for clippy,
and `c17327d8be` joins one doc line.

### Documents

`README.md` gains lines 130 to 132.
The page of stated limits is rewritten in its bullet for the install step and elsewhere,
and the heading The page of stated limits checked against this release reads it against the release.
The read of alpha.41 is added by `59ff1bf0f7` and is not part of the round.

## Which answers changed

### When the new line is printed

The line is printed when all of these hold:
- The binary is started under the name `cargo` (`src/main.rs` line 59,
  `SHADOWED_NAME` is `"cargo"` at `src/constants.rs` line 34).
  Under its own name the binary goes to `run_cli`,
  which never reaches the install step.
- `treatment_of` (`src/verb.rs` line 323) answers `InstallStep`.
  That needs a command word in `INSTALL_STEP_VERBS` (lines 105 to 138),
  no help or version word before `--`,
  and not `metadata` with `--no-deps`.
  `update` and `generate-lockfile` take the update route,
  `add`,
  `remove` and `rm` take the catalog warning,
  and every other word passes through.
- `run_shim` calls `before_cargo` (`src/shim.rs` lines 354 to 358) with `hops == 0`,
  and `hops` is the constant 0 (line 278).
- `prepare` (`src/shadow_step.rs` line 481) answers `Some`:
  a `rust-catalog.toml` stands on the ancestors of the start folder (line 525),
  the real cargo is found (line 568),
  `toolchain.lock.json` is readable (line 584),
  and the catalog parses (line 612).
  When the real cargo,
  the toolchain file or the catalog fails,
  `before_cargo` answers `Preflight::Failed` (lines 833 to 841),
  the shim prints that message (`src/shim.rs` lines 380 to 382),
  and the new line is not printed.
  When no catalog stands above the start folder,
  `prepare` answers `None` (line 537) and the shim prints nothing.
- In `run_install_step`,
  `find_catalog_root` and `find_cargo_root` (`src/workspace.rs` lines 81 and 139) both answer the same folder.
  Then `relative_crate_dir` answers `None` for the empty relative path:
  `src/install_step.rs` line 326 defines it and lines 370 to 380 return `None`,
  and `cargo_root == catalog_root` (line 573) is true.
  Inside that arm the condition is the same fact as an empty relative path,
  because both values are copies of ancestors of the same start folder,
  so they are equal exactly when they are the same ancestor,
  and the other way into the arm,
  a Cargo root outside the catalog root,
  fails it and keeps the old silent skip.
- The condition stands before the lockfile test (line 584),
  so the line is printed with or without a `Cargo.lock`,
  and with or without `--locked` or `CI`.

The line is written on standard error (`eprintln!`,
`src/shadow_step.rs` line 888).
Observed in the root run:
standard output held cargo's JSON only,
and no occurrence of the line's text.

How many times in one run:
once for each shim process,
because `before_cargo` is called once (`src/shim.rs` line 358) and `hops` never rises.
Observed once in the root run.
A second shim process,
started through `PATH` by a script or plugin that cargo runs,
may print the line again,
and that is not shown:
`hops` is a constant,
so every shim process acts as the first,
and the guard and arrival checks at `src/shim.rs` lines 284 to 333 stop only a process they were left for;
I did not follow them further and did not run it.

Before which step:
`before_cargo` runs at `src/shim.rs` line 358,
before the real cargo is looked for (lines 396 to 411),
vetted (lines 453 to 457),
and started by `exec` (line 481) or by `run_program` (line 493).
When `prepare` has a toolchain notice (`src/shadow_step.rs` line 596),
that notice comes first.
The install step itself reads nothing in this layout:
no lockfile,
no stamp,
no registry,
no cargo run.
Observed:
in the root run the line was the first line of standard error and cargo's own warning was the next,
and the root fixture held no `.cache` folder afterwards.

### What the line says, clause by clause

The line as the program printed it is quoted whole in the heading The fixture whose crate is the catalog root.
The merge reader quoted the same text,
and I compared the printed text to the format string,
at `src/install_step.rs` lines 514 to 516 with the root spelled `.`:
equal.
Its clauses:

- "the install step checks no dependency of the crate whose folder is the catalog root (.)":
  true when a crate stands at the root,
  and the noun is wrong when none does (heading Layouts that print the line).
  The `.` is the helper's answer for the empty crate dir.
- "because it reads a crate only when that crate's folder stands below the catalog root":
  true.
  `run_install_step` goes on only with `Some(crate_dir)` from `relative_crate_dir`,
  which answers `None` for an empty relative path.
- "nothing this command resolves is held to the catalog policy":
  true for the verbs of `INSTALL_STEP_VERBS`,
  the only ones that print the line.
  The step reads no lockfile for this layout and `before_cargo` calls no other check.
  A run met this state:
  I read the round's kept log `probe-before-0.1.5-alpha.41-locked-and-downloaded-itoa.log`,
  which holds the shim's toolchain notice and then only cargo's own lines,
  `Locking 1 package`,
  `Adding itoa v1.0.19`
  and `Downloaded itoa v1.0.19`,
  with no line from the step,
  so alpha.41 locked and downloaded a new dependency of a crate at the root with no check.
  The kept log of the branch build shows the same cargo lines after the new line,
  so the line is new and the check is still missing.
  That nothing is checked rests on code,
  as the merge message says,
  and I read the code.
- "`cargo update` does check that crate":
  true by the code path that this item lists,
  read and not run by me.
  `run_shim` sends `update` to `run_update_command` (`src/shim.rs` lines 339 to 344).
  `run_update_command` (`src/shadow_update.rs` line 235) calls the same `prepare` (line 250),
  and takes `crate_dir` from `prepared.crate_dir` (line 311).
  `prepare` computes that value from the same `find_cargo_root` (`src/shadow_step.rs` lines 622 to 628),
  and it is `Some("")` at the root because an empty relative path is not tested for emptiness there.
  `crate_dirs` is that one entry (`src/shadow_update.rs` line 334),
  and the plans reach `run_full_update` or `run_update`,
  called at `src/shadow_update.rs` lines 416 and 432 and 444,
  defined at `src/shadow_update/run.rs` lines 155 and 513,
  then `update_rust_lockfiles` (`src/update.rs` lines 221 and 275),
  then the transaction in `src/update_run.rs` (line 467),
  which reads the lockfiles of `crate_dirs` (line 605) and calls `verify_update` (line 621).
  `verify_update` (`src/update_verify.rs` lines 43 to 85) checks the versions new since the base under `trustLockfile`,
  and every locked entry without it.
  So the claim holds for the lockfile of the root,
  and the check is of what the update leaves,
  after cargo has resolved,
  where the install step of another layout checks before the command runs.

### Layouts that print the line

The condition is `find_cargo_root(start)` equal to `find_catalog_root(start)`.
`find_cargo_root` (`src/workspace.rs` line 139) walks up from the start folder,
keeps the nearest folder that holds a manifest,
and returns the first ancestor whose manifest declares `[workspace]`,
else the nearest.
It reads no `members` or `exclude`.
So the layouts that print are:
- A crate at the catalog root,
  with or without a `[workspace]` table,
  the command run at the root or in a folder with no nearer manifest.
  The words are true.
- A root crate that declares `[workspace]`,
  the command run in a member crate.
  The words are true of the root crate,
  and the members share its lockfile.
- A workspace with no crate at its root whose root is the catalog root,
  the command run in a member crate,
  and equally the command run at that root.
  The line names "the crate whose folder is the catalog root" where no crate stands.
  The other clauses are true,
  and `cargo update` checks the root's lockfile by the same code path.
- A crate under a root that declares `[workspace]` without listing it as a member,
  where cargo treats the crate as its own workspace (an `exclude` entry).
  `find_cargo_root` still answers the root,
  so the line names the root crate,
  and `cargo update` run there checks the root's lockfile,
  not the lockfile of the crate the command is for.
  The last clause is then about another lockfile.

The layouts that do not print are these:
- A catalog root with no manifest of its own,
  where `find_cargo_root` answers another folder or none.
- A workspace that stands above the catalog root,
  which takes the old silent skip whose sentence is true there.
- Every crate below the catalog root.

### What is checked before and after the change

Before (alpha.41,
`src/install_step.rs`):

```text
// package/cargo-shadow/cli/src/install_step.rs, run_install_step, at alpha.41
None => {
    return StepOutcome::Skipped(
        "the Cargo workspace is not below the catalog repository".to_string(),
    );
}
```

and in `src/shadow_step.rs`:

```text
// package/cargo-shadow/cli/src/shadow_step.rs, preflight_of, at alpha.41
StepOutcome::Skipped(_) | StepOutcome::FastPath | StepOutcome::Passed => return None,
```

After (alpha.42):

```text
// package/cargo-shadow/cli/src/install_step.rs, run_install_step, at alpha.42
None => {
    if cargo_root == catalog_root {
        return StepOutcome::SkippedWithALine(line_for_a_crate_at_the_catalog_root());
    }
    return StepOutcome::Skipped(
        "the Cargo workspace is not below the catalog repository".to_string(),
    );
}
```

and a new arm that writes the line and returns `None`:

```text
// package/cargo-shadow/cli/src/shadow_step.rs, preflight_of, at alpha.42
StepOutcome::SkippedWithALine(line) => {
    eprintln!("{WARNING_LEAD}{line}");
    return None;
}
```

Both arms of `preflight_of` answer `None`,
so the condition `let Some(preflight) = before_cargo(&arguments)` at `src/shim.rs` line 358 is not entered for either,
and the command runs as typed,
with no `--locked` added and no refusal.
No condition that decides whether a crate is checked,
refused or passed changed:
the other skips (no catalog above,
no manifest above,
no lockfile yet),
`FastPath`,
`Passed`,
`Failed`,
`Refused` and `Updated` are the same text in both files.
Every dependency of a crate at the catalog root is still not held to the catalog policy by the install step,
and that is the question with the owner (`doc/handover/questions-for-the-owner.md`,
heading at line 98).

### The release note

The note is the subject's text after `release 0.1.5-alpha.42: `:

```text
A crate whose folder is the catalog root: the install step now prints that it checks none of its dependencies before the command runs. What is checked is unchanged: that layout is still not checked.
```

Counted by script,
it is 198 characters,
as the session says.
Each statement is true of the diff:
the step now prints the line (`src/shadow_step.rs` lines 886 to 891),
before the command runs (`src/shim.rs` line 358 before lines 481 and 493),
and what is checked is unchanged (see the heading What is checked before and after the change).
The note names only the crate at the root,
and the line also prints for the layouts in the heading Layouts that print the line.

## The boundary runs

The program is the installed one:
`cargo-shadow --version` prints `cargo-shadow 0.1.5-alpha.42`,
and its binary equals the archive's (heading What was released).
Started as `cargo` through `PATH`,
the first hit is the link `.cache/cargo-shadow-bin/cargo` of this repository,
which starts the installed binary,
and the shim mode ran,
as the extra line on `--version` and the runs of this page show;
`cargo-shadow metadata` would go to `run_cli` and never reach the step.
A pass-through `cargo --version` printed cargo's own version line (`cargo 1.102.0-nightly (17f7fa48a 2026-12-05)`),
then a line that names `cargo-shadow 0.1.5-alpha.42` on standard output,
and nothing on standard error.

The command:
`cargo metadata --offline`,
a verb of `INSTALL_STEP_VERBS` that resolves and does not compile.
Without `--format-version` cargo writes one warning of its own on standard error,
which shows the order of the lines.
Each run was started inside a transient scope with the session's limits,
through `env`,
which set the working folder to the fixture (`--chdir`),
`CARGO_HOME` and `CARGO_TARGET_DIR` to new folders of mine,
and `RUSTUP_AUTO_INSTALL` to `0`,
and then ran `cargo metadata --offline`,
with standard output and standard error kept in separate files.
`HOME` was unchanged,
because rustup needs it for the toolchain.
`RUSTUP_TOOLCHAIN` is set in this session (its value was not printed),
so `cargo_toolchain` (`src/toolchain.rs`) returned it and no toolchain notice came before the line.
`CARGO_HOME` is a new empty folder of mine in each run,
which keeps cargo's files out of the real cargo home,
and keeps the keyed build folder rule of `src/lean_keyed_folder.rs` from reading a real `config.toml`.
Cargo wrote only `.global-cache` and `.package-cache` there.

Both fixtures hold the catalog text of the round's tests,
`trustPolicy = "no-downgrade"`,
`minimumReleaseAge = 0`,
and an empty `[catalog]` table,
and a manifest with `[package]` and an empty `[workspace]` table,
as the tests' manifests do,
so that `find_cargo_root` stops at the fixture.
Neither has a dependency,
and nothing was fetched.
No fixture is a Git repository,
and no `git init` was run.

### The fixture whose crate is the catalog root

Layout:
`rust-catalog.toml`,
`Cargo.toml` (package `rooted`),
and an empty `src/lib.rs`,
in one folder,
with no `Cargo.lock`.
Run at 2026-12-08T09:12:51-05:00 in that folder.
Exit status 0.
Standard error whole:

```text
cargo-shadow: warning: the install step checks no dependency of the crate whose folder is the catalog root (.), because it reads a crate only when that crate's folder stands below the catalog root; nothing this command resolves is held to the catalog policy, and `cargo update` does check that crate
warning: please specify `--format-version` flag explicitly to avoid compatibility problems
```

The line stands once,
as the first line,
before cargo's own warning.
Standard output was cargo's JSON and held no text of the line.
The fixture gained one file,
`Cargo.lock`,
which cargo wrote,
and no `.cache` folder:
the step read,
stamped and journalled nothing.
That the line was printed with no `Cargo.lock` present is the observation behind finding S-3.

### The control fixture whose crate is one folder below the catalog root

Layout:
`rust-catalog.toml` in the fixture folder,
and the crate in `y/` below it:
`y/Cargo.toml` (package `y`),
an empty `y/src/lib.rs`,
and a `y/Cargo.lock` of the form cargo writes for a package with no dependency (`version = 4`,
one `[[package]]` entry).
Run at 2026-12-08T09:12:58-05:00 in `y/`.
Exit status 0.
Standard error whole:

```text
cargo-shadow: snapshotted 1 lockfiles
cargo-shadow: y: lockfile already satisfies its manifests
warning: please specify `--format-version` flag explicitly to avoid compatibility problems
```

The line does not stand.
The install step ran:
the fixture gained `.cache/cargo-shadow/` with a journal folder,
a lock file,
`stamps/y.json`
and `verified/y.<hash>.ok`,
all inside the fixture,
and `y/Cargo.lock` is byte for byte what it was.
So the control's silence is not a skip:
the step read the crate and passed it.

What the runs do not show:
the program's own bookkeeping outside the fixture,
for example markers in the session's runtime directory that the shim claims (`src/shim.rs` lines 489 to 492),
was not inspected.

## The tests

The round adds controls in `src/install_step_tests.rs`.
The round's kept logs are in this folder:
`~/temp/agent/cargo-shadow-cli-a-crate-at-the-catalog-root-is-not-skipped-without-a-line-scratch/keep/`,
scratch that expires a day after its last change,
so the lines of those logs that matter are quoted here.

`a_crate_at_the_catalog_root_is_not_skipped_without_a_line` (line 517):
- The child half builds the fixture of `repository_at_the_catalog_root`,
  a root crate with its own `[workspace]` table and a lockfile,
  runs `run_install_step` through the test's `step` helper with a fake cargo,
  and asserts these:
  the outcome equals `StepOutcome::SkippedWithALine(line_for_a_crate_at_the_catalog_root())`,
  `preflight_of` of it answers `None`,
  and the fake cargo was never started.
- The outer half runs the same test in a child process and reads only the child's standard error
  (`the_same_test_in_a_child` returns the child's standard error and asserts the pass marker on standard output).
  It asserts that one line of it equals `WARNING_LEAD` plus the line from the function,
  that the line does not contain "not below the catalog repository",
  that it contains `(.)` as `crate_root_spelled_for_a_person("")` spells it,
  and that it contains `cargo update`.
- Red on the code before the change:
  the kept log `control-red-on-main.log` shows it red at `src/install_step_tests.rs` line 504 on alpha.41's code,
  with the message that the shim printed no line and the child said an empty text.
  That log is of the form in commit `3a68d77440`,
  where the control only asserted that the child printed something;
  the assertion starts at line 504 of that commit's file.
  The form at the tag asserts more,
  and cannot be compiled on the code before the change,
  because it names `SkippedWithALine` and `line_for_a_crate_at_the_catalog_root`.
  So the equality and the facts have no red of their own,
  as the merge message names in its note (2).
  The kept logs name no commit,
  so this mapping is mine,
  by the line of the panic in each form of the file.
- What it does not assert:
  how many times the line is printed,
  that it comes before cargo starts,
  the clause "because it reads a crate only when that crate's folder stands below the catalog root",
  and the clause "nothing this command resolves is held to the catalog policy".
  It calls `run_install_step` and `preflight_of`,
  not `before_cargo` and not `run_shim`,
  and no committed test starts the built binary in this layout,
  as the merge message says in its note (4).
  The root run of this page is the only observation of the order and of the count.

`a_skip_that_is_not_a_crate_at_the_catalog_root_carries_no_line` (line 448):
- The child half runs these legs and asserts a quiet skip for each:
  a workspace outside every catalog repository,
  a catalog repository with no manifest above the working folder,
  and a catalog repository whose nearest workspace stands above it (the sentence "not below the catalog repository",
  true there).
  `assert_a_quiet_skip` asserts the outcome is `Skipped`,
  and that `preflight_of` answers `None`.
  The child asserts that no cargo was started,
  and the outer half asserts that the child's standard error is empty after trimming.
  The legs for a workspace outside every catalog repository,
  and for a repository with no manifest above,
  need a folder outside every catalog repository,
  and the control takes it from `XDG_RUNTIME_DIR` and panics with a message when that is unset.
- The fourth skip of the step,
  a crate below the root that has no lockfile yet,
  has no leg here;
  an older control (`outside_a_catalog_repository_and_without_a_lockfile_the_step_does_nothing`,
  line 563) asserts only its outcome,
  and `preflight_of` prints only `SkippedWithALine`,
  so that skip is quiet by construction.
- Red:
  the kept log `plant-three-skips-say-a-line.log` shows the control red at `src/install_step_tests.rs` line 496,
  with the skip sentences printed,
  when a plant made `preflight_of` print every skip.
  Line 496 is the outer assertion of the form in commit `0fb5d70dc6`.
  `silence-control-green-on-main.log` shows green on alpha.41's code,
  and is of the form in commit `3a68d77440`;
  the form with these legs at the tag has no log on the code before the change,
  as the merge message names in its note (3).
  `plant-two-legs-say-a-line.log` is red at line 484,
  and I did not map that line to a form of the file.

I did not run the controls,
and do not claim they pass beyond the merge message and the kept logs,
`green-both-controls-after-the-restore.log`
and `the-two-controls-on-the-final-tree.log`,
which show both passing by name.
The merge reader's entry is in `~/temp/agent/merge-owner-digest-2026-11-29/stretch-ten-lane-b/final-message-ledger.md`,
under the heading 9908 (line 2287 of that file),
and its text says the same:
the finding for the owner is yes,
the merged build prints the line on standard error before the command,
and one line is left for the session to size,
the layout in finding S-2.

## The findings of the read of alpha.41

The files named here have an empty `git diff --name-only` between the tags unless this page says otherwise.
The lines of `README.md` that the read of alpha.41 cites are three higher at the tag for alpha.42,
because the added lines 130 to 132 stand before them.

- N-1 (the install step does not check a crate at the catalog root,
  and no line says so):
  answered in part.
  The missing line is answered by this release:
  the line is printed,
  observed in the root run.
  The state itself stands:
  the install step still checks nothing for the layout,
  and a run has met it (the round's kept probe log on alpha.41),
  with a lock and a download of a new dependency and no check.
  What is checked is with the owner.
  The documents:
  the owner question carries a correction appended in `59ff1bf0f7`,
  at line 148 of `doc/handover/questions-for-the-owner.md`,
  and a measured paragraph from line 157 on at the head of `main`,
  which the tag does not have.
  The sentences the correction contradicts still stand in place (finding S-4).
- N-2 (the blank crate roots were met in a probe):
  still stated.
  The files that print a crate dir as nothing,
  for example `src/update_resolve.rs` (lines 215 to 216) and `src/shadow_update.rs`,
  are not in the diff.
  The page of stated limits still says "nobody has met on a real repository" at line 11,
  and gives no place where the state was seen.
- N-3 (the sentences the page of briefs promised were not written):
  answered.
  `59ff1bf0f7` adds to the page of stated limits the heading
  "The ten findings of the read of 0.1.5-alpha.40 that stand" (line 101),
  with one sentence for each of L-1 to L-10 (lines 109 to 126),
  in the order of the read.
  The states themselves stand:
  none of the files they name differs between the tags
  (`src/install_tests.rs`,
  `src/update_tests.rs`,
  `src/verify_tests.rs`,
  `src/git_base_tests.rs`,
  `src/verify.rs`,
  `src/install_stale_roots.rs`,
  `src/http.rs`),
  and `README.md` differs by the added lines 130 to 132 only.
- N-4 (one sentence of the stated limits is out of date,
  and some limits of the merge messages have no sentence):
  answered in part.
  The sentence "Nobody builds `main`'s own tip after either merge" is replaced (lines 92 to 95),
  and the sentence on the rule `rust/avoidable-closure` is added (lines 96 to 97).
  Not added:
  the layout lint and the `source_guard` module of the wrapper crate,
  the `expect(avoidable_closure)` attribute on `git_lock_reader_within`,
  and the prose copies of the 60-second number.
  The merge message of this round repeats the layout lint and the `source_guard` module in its note (8).
  The replaced sentence names alpha.41's publish run,
  and is out of date for this release,
  as the heading The page of stated limits checked against this release shows.
  For the open question of N-4 whether continuous integration runs those lints:
  `.github/workflows/push-checks.yml` has a step named "Lint the changed Markdown,
  Rust and workflow files" at line 278,
  and its job `quick checks` succeeded on `f47adbf5d6`,
  but I did not read what that step covers or whether `rust/avoidable-closure` runs in it.
  The run on `f47adbf5d6` ended with failure of its last job,
  `one status for this commit`,
  at the step "Compare what was planned with what concluded";
  I did not read its log.
  By a keyword search,
  neither `push-checks.yml` nor `cargo-publish.yml` names this crate's test,
  clippy or format tasks:
  the heavy job's outputs list units for other crates (lines 419 to 433 of `.github/workflows/push-checks.yml`),
  and the publish job runs `cargo package`,
  `cargo build --release --locked`,
  and a smoke run of `--version`.
  I did not read the plan step and the `tasks` step that pick the work of `push-checks.yml`,
  so a search of names does not show what CI runs.
- N-5 (wording and drift in documents and doc comments):
  answered for each item.
  The sketch of `base_lock_without_an_answer` now ends with `limit: Duration` (`src/git_base.rs` line 449).
  The page of stated limits now says the reader asks Git once,
  and a second time when the first call fails (lines 64 to 66).
  Its remark on the first option now reads this,
  at lines 59 to 60:
  "the change that widens them gives those printed lines the helper",
  which no longer says that one change does it.

## The page of stated limits checked against this release

The page is `what-is-stated-and-not-built-after-the-second-pass-read-of-0.1.5-alpha.40-2026-12-08.md`.
It has no difference between the tag and the head of `main` (`git diff` empty),
so the lines are the same in both.
Sentences that this release makes out of date or that its code does not support,
each with the sentence that would replace it:

- Line 11,
  "Their merge reads named states that nobody has met on a real repository and in which nothing is lost":
  the install-step bullet (lines 37 to 49) is a state in which a wrong pass is lost,
  and a scratch run met it (the round's kept probe).
  Replacement:
  "Their merge reads named states that nobody has met on a real repository,
  and in all but the install step's skip nothing is lost;
  that skip let a new dependency of a crate at the catalog root be locked and downloaded unchecked in a scratch run,
  and it still does."
- Lines 45 to 46,
  "the owner's first option on `doc/handover/questions-for-the-owner.md` makes the step read and compare there,
  and that option is not built":
  the first option in the question changes the walk of the repository-wide commands,
  and the step is separate code (finding S-1).
  Replacement:
  "the owner's first option,
  in `doc/handover/questions-for-the-owner.md`,
  makes the repository-wide commands read a crate at the catalog root;
  neither option changes the install step,
  and a third option that makes the step read that crate is not in the question."
  This replacement is right only if the session means what the question says;
  if the session means the question to cover the step,
  the question's text is the sentence to change.
- Lines 37 to 42,
  the description of the line,
  and lines 47 to 49,
  "its words are held by the control `a_crate_at_the_catalog_root_is_not_skipped_without_a_line`":
  the control holds that the shim prints what the function builds,
  and these facts of it:
  `(.)`,
  `cargo update`,
  and no "not below the catalog repository".
  The line also prints for a workspace with no crate at its root,
  and for a crate that a root workspace excludes,
  with no `Cargo.lock` present,
  and in CI.
  Replacement for the last sentence:
  "The line was run on the installed 0.1.5-alpha.42,
  started as `cargo` in a scratch fixture whose crate is the catalog root,
  and a second fixture one folder below printed no line.
  The control holds facts of the line,
  not its other clauses,
  and no committed test starts the binary in this layout."
  And for the layouts:
  "The same line prints for a workspace whose root is the catalog root,
  when the command runs in a member crate or at the root,
  including a workspace with no crate at its root,
  where it names a crate the root does not hold;
  the other clauses stand there,
  and for a crate that the root workspace excludes,
  `cargo update` checks the root's lockfile and not that crate's."
- Lines 92 to 95,
  "The publish run of 0.1.5-alpha.41 built the tagged tree for both Linux targets.
  The crate's test task,
  its clippy task and its format check were run by each merge read on its merged tree,
  and not again on the tag":
  true of alpha.41 and silent on this release.
  Replacement:
  "The publish run of 0.1.5-alpha.42 (48073200420) built the tagged tree for both Linux targets,
  and ran `--version` on each binary.
  The crate's test task,
  its clippy task and its format check were run by the merge read of `07f9dde094` on its merged tree,
  whose crate folder equals the tag's apart from the version lines,
  and not again on the tag;
  whether continuous integration runs those tasks is not shown."
- After line 137,
  a sentence for this release's note,
  because the page ends with the note of alpha.41:
  "The note of 0.1.5-alpha.42 says the install step now prints,
  before the command runs,
  that it checks none of the dependencies of a crate at the catalog root,
  and that what is checked is unchanged.
  Both are true of the diff."

The other sentences hold at the tag.
The remaining bullets of that section (lines 50 to 54),
the base-lockfile section (lines 62 to 88),
the remaining bullets of lines 96 to 99,
and the findings that stand (lines 101 to 126) are true of the files at the tag,
by the unchanged-files result in the heading The findings of the read of alpha.41,
and by the same reading as the read of alpha.41.

## New findings

The release's own diff changes no answer of the program:
it prints a line and returns the answer it returned before.
The findings come from the layouts,
the owner question and the documents.
S-2 and S-3 are first kind only by the definition,
because a scratch run met the state,
and neither loses more than a noun or a sentence.

### S-1: the page of stated limits says the owner's first option makes the step check the layout

Has a real run met the state:
no.
What is lost when it is met:
a wrong pass,
through a decision taken on a wrong belief.
The page of stated limits says,
at lines 45 to 46,
that the owner's first option makes the step read and compare a crate at the catalog root.
The question's first option adds the catalog root as a candidate at depth zero for `cargo-shadow install`,
`update` and `verify`
(`doc/handover/questions-for-the-owner.md` lines 128 to 135,
the same at the tag and at the head of `main`).
Those commands take their crates from `locked_crate_dirs` (`src/crates.rs` line 252),
whose only caller is `src/commands.rs` line 489.
The step skips because `relative_crate_dir` answers `None` for the empty path,
and it is defined at `src/install_step.rs` line 326,
with one caller,
`run_install_step` (line 563).
The first option does not mention it.
So after the first option the line,
and the skip it reports,
would stand.
The question says,
in the paragraph that begins "Corrected by the coordinating session",
at line 148 at the tag and at the head of `main`,
that "the first makes the tool check the layout",
which is true,
as the option is written,
of the repository-wide commands and not of the step.
Second kind.
Smallest remedy:
one sentence in the page of stated limits and one in the question,
saying whether the first option changes the commands or the step,
and,
if the owner is to decide whether the step reads that crate,
that this is not yet one of the options.

### S-2: the line's words are off for some layouts that print it

Has a real run met the state:
one probe has,
for the workspace with no crate at its root,
by the merge message's note (1):
a probe on a virtual workspace,
exit 0,
the same line naming `the crate whose folder is the catalog root (.)` though the root holds no crate.
I did not run it on the installed binary.
This read was asked to treat that layout as one nobody has met,
and that probe is a run in a scratch repository,
so by the definition of the kinds the state has been met.
What is lost:
a noun in a warning,
and nothing else for that layout.
For a crate that the root workspace excludes,
nobody has met the state,
and the last clause of the line sends a person to a check of another lockfile;
the skip that the line reports lost the same before the line existed.
The layouts and their words are in the heading Layouts that print the line.
The command run at the root of a workspace with no crate at its root prints too,
not only the command run in a member as the question's text says.
Kind:
first for the virtual workspace,
by the definition,
with a loss of one wrong noun;
third for the excluded crate.
Smallest remedy:
one stated sentence,
which is how this read was asked to size it;
if the session sizes the first kind by its own rule,
the change is the words,
for example "the workspace whose folder is the catalog root",
with one control,
and I did not build it.

### S-3: the README says the step does nothing without a lockfile, and a crate at the root is told anyway

Has a real run met the state:
yes,
the root run of this page,
which had no `Cargo.lock` and printed the line.
What is lost:
nothing.
`README.md` lines 127 to 129 say that in a workspace without a `Cargo.lock` the step does nothing,
and lines 130 to 132 then say a crate at the root is not checked and a line is printed.
The condition that prints the line stands before the lockfile test (`src/install_step.rs` lines 573 and 584),
so a person with a root crate and no lockfile yet is told,
and the sentence of lines 127 to 129 has an exception that the page does not state.
First kind by the definition,
because my run met it,
with nothing lost.
Smallest remedy:
one clause in the README after "it does nothing":
"except a crate whose folder is the catalog root,
for which it prints one line".

### S-4: the owner question keeps sentences that its own correction contradicts

Has a real run met the state:
no.
What is lost:
nothing.
Line 139 says that a repository whose crate is the catalog root "is checked by the shim's install step only",
and line 146 says both options "leave the shim's check in place".
The correction at line 148 says the step does not check that layout.
The correction is appended after the ranking,
so a reader of the second option meets the false sentence first.
Line 103 still says "Nobody has met the state on a real repository",
while the paragraphs from line 157 record scratch-repository runs.
Third kind.
Smallest remedy:
edit lines 139 and 146 in place to say what the correction says,
and leave line 103 or add "except in scratch repositories".

## What I did not check

- The aarch64 archive:
  only its sums-file value was compared to the lock value,
  and its bytes and attestation were not read.
- The members of the x86_64 archive other than the binary (`README.md`,
  `LICENSES/`):
  listed and not read.
- Any run of `cargo update` at the catalog root,
  and any run on the installed binary of the workspace layouts other than the crate at the root:
  those layouts are read from `find_cargo_root`,
  and the virtual workspace is the merge reader's probe on a branch build.
  A third fixture with a virtual workspace would need one more run of the installed binary,
  and I did not make it.
- Whether a plugin or script that cargo starts through `PATH` prints the line again.
- The tests:
  none was run,
  by the instruction.
  The kept logs were read,
  and I did not reproduce the merge reader's plants.
  I mapped the lines of the kept logs to forms of the test file by `git show` of each form,
  and did not map one of them (`plant-two-legs-say-a-line.log`).
- The release workflow and the push workflow:
  I searched them for the crate's tasks and read the steps of the crate's publish and build jobs,
  and did not read the whole files.
  I read the job names and outcomes of the push-checks run on `f47adbf5d6`,
  and not its logs.
- The states of L-1 to L-10:
  checked as unchanged by file diff,
  not re-read.
- The program's own bookkeeping outside the fixtures,
  with `HOME` unchanged (the markers in the session's runtime directory),
  and the differences the extra environment variables of my runs could make
  (`CARGO_HOME`,
  `CARGO_TARGET_DIR`,
  `RUSTUP_AUTO_INSTALL=0`).
  Each fixture was run once,
  and no run was repeated.
- Other Git versions and other platforms:
  the release is for Linux only,
  and nothing was read about the others.
- `isPrerelease` false on an alpha version:
  observed and not judged,
  as in the read of alpha.41.
