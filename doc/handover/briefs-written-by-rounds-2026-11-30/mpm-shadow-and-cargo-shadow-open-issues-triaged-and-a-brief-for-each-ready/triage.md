# Nine open `mpm-shadow` and `cargo-shadow` issues triaged on `main`, and a brief for each a round can take today

Unapproved and non-final:
the owner declares completion.

Every issue of this round's list was read with `gh issue view <number> --json number,title,state,labels,body,comments`
on 2026-11-30,
and each was checked against `main` at `699ac574cf3ff4d6c050afa22ff24643a8b02c8e`
(`git log -1 --format='%H %cI' origin/main`,
2026-11-30T06:02:24-05:00),
read in this round's worktree,
which was made from that commit.

After merging `origin/main` at `56eca3df91` (2026-11-30T06:11:27-05:00) every check was run again:
`git diff --name-only 699ac574cf..56eca3df91 -- package/mpm-shadow package/cargo-shadow AGENTS.md` answers nothing,
and so does the same command for `doc/handover/questions-for-the-owner.md` and
`doc/planning/cli-git-spawn-and-sync-reduction.md`,
so every path and line this file and the three briefs name still stands.
Every `QUOTE` line was checked against its file again by the script after that merge.

Nothing was built for this triage:
each verdict rests on a read of the code and the records,
on a search,
and on one read-only command where one settled a fact
(`findmnt`,
`git log`,
`git merge-base --is-ancestor`).
No package was built and no test was run,
because the task allowed neither for a triage
and because a build of either package is minutes of this host's work.

## The verdicts, in one list

- 6695:
  a brief is written,
  `6695-mpm-shadow-prune-removes-every-routes-version-directory.brief.md`.
- 6688:
  the owner's to decide.
- 6597:
  the owner's to decide.
- 6434:
  the owner's to decide.
- 6402:
  a brief is written,
  `6402-mpm-shadow-prints-every-remedy-with-its-runs-scope.brief.md`.
- 6304:
  done already,
  `682b1072df`.
- 6738:
  a brief is written,
  `6738-cargo-shadow-two-lean-age-pass-tests.brief.md`.
- 6577:
  the owner's to decide.
- 6303:
  done already,
  `353d5e06d7`.

## 6695: a third-party archive, go-install or android-sdk version directory stays when its row leaves the plan

**A brief is written.**

What the issue claims,
held against the code as it stands today.

`mpm-shadow prune --toolchain` is documented in `package/mpm-shadow/cli/README.md:809` to `:812`:
it "deletes the cargo tool versions no known lock names
and the superseded versions of this repository's release archives".
The two walks behind that sentence are the whole of it:

- `package/mpm-shadow/cli/src/toolchain/prune_cargo/the_versions_on_disk.rs:62`
  (`present_versions`) reads `toolchain_root.join(CARGO_NAMESPACE)` and nothing beside it,
  so `<toolchain root>/cargo/<crate>/<version>` is the only tree it sees.
- `package/mpm-shadow/cli/src/toolchain/prune_cargo/the_prune_itself.rs:155`
  (`prune_archives`) asks `present_archive_versions` about the map it is handed,
  and that map is `named` from `named_by_all`,
  which by `package/mpm-shadow/cli/src/toolchain/published_archive/what_a_lock_names.rs:184`
  holds only tools a known lock names as *repository-published*:
  "an archive directory nothing names is never judged,
  because its owner cannot be told from a third-party tool's".

The three routes the issue names install outside that walk:

- `archive` for a third-party release:
  `package/mpm-shadow/cli/src/toolchain/install_archive.rs:420` installs into
  `tool_install_dir(toolchain_root, id, version)`,
  which `package/mpm-shadow/cli/src/toolchain/layout/install_directories.rs:114` builds as
  `<toolchain root>/<install dir name>/<version>`.
- `go-install`:
  `package/mpm-shadow/cli/src/toolchain/install_managers.rs:233`
  sets `GOBIN` to `go_bin_dir_of(toolchain_root, id, version)`,
  which `.../layout/install_directories.rs:141` builds as `<toolchain root>/<install dir name>/<version>/bin`.
- `android-sdk`:
  `package/mpm-shadow/cli/src/toolchain/install_rust_android.rs:165`
  extracts under `tool_install_dir(toolchain_root, id, version)`.

So a version directory of any of the three stays when the last lock naming it moves on,
which is what the issue measured on 2026-11-28
(a `uv` row's version directory and program still there after the row left,
and `prune --toolchain --dry-run --global` printing that it had nothing to delete).
Nothing landed on `main` since that measurement that reaches these directories.
The newest two commits that touch `prune_cargo/` touch the lock read and the manager record
(`git log --oneline -6 -- package/mpm-shadow/cli/src/toolchain/prune_cargo/`:
`3c2def2335` and `bb3cb660b8`),
and inside `prune_cargo/` the only `tool_install_dir` use is the archive plan's
(`.../prune_cargo/the_prune_itself.rs:48` and `:166`),
while `rg --line-number 'go_bin_dir_of' package/mpm-shadow/cli/src/toolchain/prune_cargo` answers nothing.

The brief takes the one thing the issue asks for:
`prune --toolchain` covers every route that installs into a version directory under the toolchain root.
The issue's second half
("a row of the `rustup-components` route installs nothing of its own,
so a leaving row leaves components and targets on a toolchain another row asked for")
is put into that brief's report as a question,
not as a second piece of work,
so the round reads it and says what it finds.

## 6688: a plan row cannot state the environment or toolchain its build needs

**The owner's to decide.**

The issue is a feature request whose trigger the owner has already removed.
In its own words:
"The row has since been taken out of the plan by the owner's decision,
so nothing waits on this."
and the request is conditional:
"Wanted,
if a tool like that is ever asked for again:
a row can carry a build's environment and toolchain as data the install applies and `list` shows".

What exists today is a different thing,
and reading it settles that nothing is half-built here.
A lock entry's `env` block names the variables the *installed tool* needs in every process that uses it,
and `package/mpm-shadow/cli/src/toolchain/tool_env.rs:1` writes them into
`.config/mise/conf.d/30-toolchain-env.local.toml` for the repository scope.
No field of a plan row or a lock entry states what a *build* needs:
`package/mpm-shadow/cli/src/toolchain/model.rs:294` is the tool's `env: Vec<(String, String)>`,
and the `cargo-git` build in `package/mpm-shadow/cli/src/toolchain/cargo_git.rs`
sets no environment of its own for the build.
So a round would have to choose the plan syntax,
the lock field,
what `list` prints,
and what the build does when the variable is missing,
and none of those is decided anywhere this round could find
(`rg --files-with-matches 'CCC_OVERRIDE_OPTIONS' doc/decision doc/planning` answers nothing).

The record the issue rests on is `doc/troubleshooting/below-global-install.md`,
whose recipe the plan row carried as a comment,
and that row is gone from the plan.
The coordinating session should put the choice to the owner as:
build the feature now,
or leave the issue open until a row needs it.

## 6597: the five seconds a refused start is repeated for cites no measurement and no decision

**The owner's to decide.**

The value the issue names is still five seconds and still uncited:
`package/mpm-shadow/cli/src/start_retry.rs:57`
(`pub const START_RETRY_BUDGET: Duration = Duration::from_secs(5)`,
one line under a doc that says what it is for),
and `package/git-policy/cli/src/native/push/start_retry.rs:42` has the same shape.
The design it came from is `doc/planning/cli-git-spawn-and-sync-reduction.md`,
"Process-start retry (slice R)",
and that section gives no measurement.
No `doc/decision/` file names the value.

The choice is already written down and already the owner's,
in `doc/handover/questions-for-the-owner.md`,
section "### What the five seconds of the start retry rest on",
which says the value "came with the design `doc/planning/cli-git-spawn-and-sync-reduction.md`,
"Process-start retry (slice R)",
which gives no measurement,
and no decision record names it (issue 6597)".
The issue's closing comment reaches the same place in one sentence:
"so this goes to the owner as a choice:
record five seconds as decided,
or wait for a refusal in ordinary work and size it from that."
What a round would need is a measurement of how long a refusal lasts,
and the issue itself rules that out:
"How long a refused start stays refused on this host cannot be measured on purpose here (making that load is banned)".

The question file holds three shapes (C:
record it decided now and size it again from the first refusal met in ordinary work;
A:
record five seconds as decided and leave it;
B:
leave it uncited until a refusal is met and measured) and ranks them "C > A > B".
Nothing a round can build settles it:
making the load that refuses a start is banned on this machine,
and the issue says so itself.

## 6434: the toolchain runner waits for every program it starts with no deadline, so a postinstall that never exits holds an install and its commit hook

**The owner's to decide.**

The defect the issue describes is real and wider than the issue knew:
`package/mpm-shadow/cli/src/toolchain/runner.rs:244` (`wait_for_the_program`) takes a `bound`,
and the shipped call at `:412` passes `A_WAIT_LONGER_THAN_ORDINARY`,
but the bound only decides when one line goes to standard error.
The helper's own doc at `:302` says that a bound of `None` is the wait that has no end and no deadline,
and the line the runner prints at `:222` ends "no deadline ends that wait".

That is deliberate,
and the sentence that makes the verdict is the package record's,
`package/mpm-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
section "L-7:
an install waited on `rustup` with no word,
and the README named the wait for `list` only":
"Whether a deadline should end such a wait,
and at what bound,
is not decided here:
the owner decides,
and what each answer costs is in the report of the round that wrote this section."
The README says the same at `package/mpm-shadow/cli/README.md:804`
("No deadline is shipped for those waits") and at `:1276` ("No deadline ends any of those waits").

The choice is already queued for the owner in `doc/handover/questions-for-the-owner.md`,
section "## Open:
whether a deadline ends `mpm-shadow`'s wait for a program it started,
with three picks beside it (recorded 2026-11-28T03:35:24-05:00)",
with four shapes and the ranking "2 > 1 > 4 > 3",
and the round that built the line recommends shape 1 (no deadline).
A brief here would hand a round a design the project has not picked,
so the coordinating session carries it to the owner with that section.

One part of the issue is not answered by that choice and should travel with it:
the issue asks for "a bounded read of the child's pipes (a grandchild holding a pipe must not keep the request past its deadline)".
`runner.rs:267` reads the child with `wait_with_output` inside a scoped thread,
so a grandchild that holds a pipe open keeps the request after the child ends.
With no deadline there is nothing for that read to be bounded by,
which is why it belongs to the same owner decision.

## 6402: a remedy printed by a global run names its verb without -g, so the printed command refuses

**A brief is written.**

Every site the issue names still prints its command with no scope word on `main` today:

- `package/mpm-shadow/cli/src/toolchain/load.rs:154` and `package/mpm-shadow/cli/src/toolchain/lock_cmd.rs:89`,
  the same sentence:
  "{} does not exist;
  run `mpm-shadow update` to resolve the plan's tools and write it".
- `package/mpm-shadow/cli/src/toolchain/segment.rs:97`,
  the `PLAN_REMEDY` constant:
  "rename it in toolchain.plan.jsonc and run `mpm-shadow update` to write the lock again".
- `package/mpm-shadow/cli/src/toolchain/install_support.rs:107`:
  "run `mpm-shadow update` on a machine that resolves it".
- `package/mpm-shadow/cli/src/toolchain/agree.rs:364`,
  `:374`,
  `:407` and `:411`,
  the four refusals the issue names.
- `package/mpm-shadow/cli/src/toolchain/sync/the_frozen_policy.rs:78`:
  "run `mpm-shadow update <ids>` (or `mpm-shadow install --no-frozen-lockfile`),
  commit the lock,
  then install again".
- `package/mpm-shadow/cli/src/toolchain/sync/preparing_the_lock.rs:106` and `:176`.
- `package/mpm-shadow/cli/src/toolchain/binstall_no_archive.rs:133` and `:137`.
- `package/mpm-shadow/cli/src/toolchain/old_copy_remove.rs:105`:
  "fix what cargo reports and run `mpm-shadow install` again".
- `package/mpm-shadow/cli/src/toolchain/install_argument/the_words_a_refusal_says.rs:70`.
- `package/mpm-shadow/cli/src/toolchain/update_select.rs:208`.

Two places already do it right,
and the issue names one of them:
`package/mpm-shadow/cli/src/toolchain/cargo_installs/the_older_lock_sentence.rs:155`
prints "upgrade the global lock with `mpm-shadow update -g {word}`" for the global scope,
and `package/mpm-shadow/cli/src/toolchain/launcher_current_link.rs:254`
prints "run `mpm-shadow install -g` to make the machine-global links again".
Both take a `ScopeKind`.

The fix is a defect fix and not a choice:
the issue's own "What would settle it" decides the wording rule
("the scope word follows the scope of the run that prints it"),
and the package record has already decided the principle twice,
in `.../doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
sections "L1:
the remedy names the repair that works there" and "L1:
the remedy names commands that work where it is printed".
The test harness the controls go into exists:
`package/mpm-shadow/cli/tests/printed_remedy.rs`,
with `the_global_remedy_runs_as_printed_and_clears_the_warning.rs` running a printed sentence in a fresh shell.

## 6304: package/mpm-shadow/cli: lint:clippy fails after the daily update (unnecessary use of `.to_string()`)

**Done already**,
by `682b1072df`
("fix(mpm-shadow):
a membership check asks a string vector without cloning its needles",
2026-11-14T02:35:23-05:00).

What was checked,
so that this is done and not only attempted:

- The commit is an ancestor of `main`
  (`git merge-base --is-ancestor 682b1072df HEAD` answered 0).
  Its message says the nightly-2026-11-14 move brought 18 findings of `clippy::unnecessary_to_owned` over the crate,
  one in the prerequisite retry and seventeen in tests,
  and that `mise run //package/mpm-shadow/cli:lint:clippy` then exited 0 where it had exited 101.
- The site the issue quotes no longer has that shape.
  The file has since been split into `.../src/toolchain/update/`,
  and the one check the commit names is `package/mpm-shadow/cli/src/toolchain/update/the_update_itself.rs:239`,
  `if !ids.iter().any(|held| return held == *prerequisite) {`,
  the shape the lint asks for.
- No site of the flagged shape is left in the crate:
  `rg --line-number 'contains\(&[^)]*\.to_string\(\)' package/mpm-shadow/cli` answers nothing
  (2026-11-30).

What was not checked:
`lint:clippy` itself was not run,
because a triage may not build the package.
A later change could break the check again,
and that would be a new report,
not this issue.

## 6738: cargo-shadow: two lean age-pass tests need a mount that records access time, and this machine's home records none

**A brief is written.**

Both tests fail for the reason the issue gives,
and the code shows it without a run:

- `package/cargo-shadow/cli/src/lean_age_pass_tests.rs:123` to `:124` assert
  `assert_eq!(recording, crate::lean_age_record::ReadRecording::Recorded, "this fixture's mount records reads")`.
  `recording` comes from `crate::lean_age_record::recording_of` (`.../lean_age_record.rs:174`),
  which decides from `/proc/self/mountinfo` (`.../lean_age_record.rs:155`:
  a mount with `noatime` among its options is `NotRecorded`).
- The fixture is made by `crate::test_scratch::scratch()` (`.../test_scratch.rs:107`),
  which is `tempfile::tempdir_in(scratch_root())`,
  and `scratch_root()` (`.../test_scratch.rs:91`) is the package's own `target/test-scratch` inside the worktree.
- Measured today:
  `findmnt --target <this worktree> --output TARGET,FSTYPE,OPTIONS --noheadings` answered
  `/home zfs rw,noatime,xattr,posixacl,casesensitive`,
  so every file the tests make is on a mount that records no read.
- The second test,
  `.../lean_age_pass_tests.rs:153`,
  is on the same mount and reads the pass's summary line:
  under `noatime` the pass prints the line at `.../lean_age_record.rs:394`
  ("nothing is removed by age,
  because the mount … records no access time (`noatime`)")
  where the test asserts "nothing is removed by age yet" (`:144`).

The crate already has a way for a test to say it cannot run on this host:
`.../src/cgroup_test_support.rs:64` (`NOT_RUN_PREFIX`),
the `test` task in `package/cargo-shadow/cli/mise.toml` reads those lines and leaves those tests out of its totals,
and `.../src/test_scratch.rs:130` (`skip_or_fail`) holds the older shape.
The crate's own doc `.../doc/a-cleanup-removes-a-unit-whole-when-nothing-read-it-for-a-day.md`
already records both facts about this machine's mounts
("The two facts about this machine's dataset").

What the issue leaves open,
the brief leaves open as the round's design choice:
skip the two tests on a mount that records no access time,
or give them a fixture that records one.
Both are the issue's own words for done,
and neither is decided on `main`.

## 6577: cargo-shadow: the 5 s the stop gives a killed scope was sized on a quiet host, and what refused under heavy disk load on 2026-11-26 is still not known

**The owner's to decide.**

The bound is still five seconds and still a delegated pick with veto open:
`package/cargo-shadow/cli/src/bounded_run.rs:297`
(`pub(crate) const QUIESCE_BOUND: Duration = Duration::from_secs(5)`),
sized in the doc above it from the probes of 2026-11-04 (1 ms to 5 ms on a host without load).
The issue's part 1 (what refused on 2026-11-26) is unrecoverable by its own account,
and part 3 (a command can still be refused under the load this host normally has) follows from the bound.

The choice is already the owner's and already written down,
`doc/handover/questions-for-the-owner.md`,
section "## Open:
how long cargo-shadow's stop waits for a killed scope (issue 6577,
recorded 2026-11-27T07:45:45-05:00)",
which holds the three shapes (A:
keep 5 s and rely on the message;
B:
keep waiting while every member is killed and in an uninterruptible wait,
up to a ceiling;
C:
raise the fixed bound to a figure sized from the next occurrence) and ranks them "B > C > A".
The issue's own last line says what makes this verdict:
"Which one is the owner's choice (`doc/handover/questions-for-the-owner.md`)."
A round cannot settle it by measuring:
the load that produces the refusal may not be made here,
so the only measurement left is the next occurrence in ordinary work,
which is what shape C needs and what no brief can schedule.

## 6303: package/cargo-shadow/cli: lint:clippy fails after the daily update (unnecessary use of `.to_string()`)

**Done already**,
by `353d5e06d7` ("fix(cargo-shadow):
clippy six findings in three test files",
2026-11-14T02:43:41-05:00).

What was checked:

- The commit is an ancestor of `main`
  (`git merge-base --is-ancestor 353d5e06d7 HEAD` answered 0),
  and it changed exactly the three files it names:
  `src/acceptance_rows_tests.rs`,
  `src/update_plan_tests.rs` and `tests/shim.rs`,
  each a `contains(&"…".to_string())` replaced by an iterator comparison.
- The assertion the issue quotes is still in the test and no longer clones:
  `package/cargo-shadow/cli/tests/shim.rs:406` to `:411` now read
  `!lines.iter().any(|line| { return line == "update"; })`,
  with the same message,
  "the bare cargo update must not reach cargo:
  {lines:?}".
- No site of the flagged shape is left in the crate:
  `rg --line-number 'contains\(&[^)]*\.to_string\(\)' package/cargo-shadow/cli` answers nothing
  (2026-11-30).

What was not checked:
`lint:clippy` itself was not run,
because a triage may not build the package.
