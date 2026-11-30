```text
NAME: mpm-shadow-prints-every-remedy-with-the-scope-of-the-run-that-printed-it
KIND: fix
ISSUES: 6402
TITLE: Every remedy mpm-shadow prints names the scope of the run that printed it, so the command a person pastes does what that run was doing
 CPU: 800
MEMORY: 24G
QUOTE: AGENTS.md :: User-facing diagnostics: name the affected input and calls plainly; explain uncertainty and every valid remediation path; no unexplained implementation terms; length is unconstrained.
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail:
QUOTE: package/mpm-shadow/cli/src/toolchain/load.rs :: {} does not exist; run `mpm-shadow update` to resolve the plan's tools and write it
QUOTE: package/mpm-shadow/cli/src/toolchain/segment.rs :: rename it in toolchain.plan.jsonc and run `mpm-shadow update` to write the lock again
QUOTE: package/mpm-shadow/cli/src/toolchain/install_support.rs :: run `mpm-shadow update` on a machine that resolves it
QUOTE: package/mpm-shadow/cli/src/toolchain/sync/the_frozen_policy.rs :: run `mpm-shadow update <ids>` (or `mpm-shadow install --no-frozen-lockfile`), commit the lock, then install again
QUOTE: package/mpm-shadow/cli/src/toolchain/old_copy_remove.rs :: fix what cargo reports and run `mpm-shadow install` again
QUOTE: package/mpm-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md :: L1: the remedy names the repair that works there
QUOTE: package/mpm-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md :: L1: the remedy names commands that work where it is printed
QUOTE: package/mpm-shadow/cli/src/toolchain/cargo_installs/the_older_lock_sentence.rs :: upgrade the global lock with `mpm-shadow update -g {word}`
QUOTE: package/mpm-shadow/cli/src/toolchain/launcher_current_link.rs :: run `mpm-shadow install -g` to make the machine-global links again
QUOTE: package/mpm-shadow/cli/tests/printed_remedy/the_global_remedy_runs_as_printed_and_clears_the_warning.rs :: a sentence naming a program that shell cannot find leaves the lock where it was.
QUOTE: package/mpm-shadow/cli/tests/printed_remedy.rs :: every sentence that names `mpm` or `mpm-shadow` must name a program the scope's own install puts on `PATH`
REPORT: for each site: the path and line, the sentence before and after in each scope, the control that holds it, its red output and its green; the search for sites the issue did not list and what it found; how each pure function learned the scope and why; each README passage and exact-sentence test changed; what you did not verify, and why
```
BODY:
## What this is

`package/mpm-shadow/cli` builds `mpm-shadow`,
the program that stands in for `mpm` in this repository.
It reads `toolchain.plan.jsonc`,
resolves it into `toolchain.lock.json`,
and installs every tool the lock names into a version directory under a toolchain root.
It works in two scopes:
the worktree's own tree,
and the machine-wide one under the per-user configuration directory,
chosen with `-g` or `--global`.

Many of its refusals end with a sentence a person is meant to copy and run.
A reader who has never seen this package should know what the defect is:
the sentence is the whole remedy,
and when the run
that printed it was a global run,
several of those sentences name their verb without `-g`,
so the pasted command is a second refusal instead of the repair.

GitHub issue 6402 is open,
and this is what it saw,
in its words,
measured on 2026-11-11 in a disposable home that held a global plan and lock:
`mpm-shadow install --global --lockfile-only --offline` printed "run `mpm-shadow update` to resolve the plan's tools and write it",
and that command,
run as printed,
exited 2 with "no toolchain.plan.jsonc in <dir> or any parent directory;
run mpm-shadow inside the repository,
set MONOCHROMATIC_WORKTREE_ROOT,
or use --global".

The issue also decides the wording rule,
and this brief takes it as the project's:
"A wording decision for each site (the scope word follows the scope of the run that prints it),
because `package/mpm-shadow/cli/README.md` quotes the message text and the tests assert the exact sentences,
which change with it."

The sites the issue names,
as they stand on `main` today,
each still printing its command with no scope word:

- `package/mpm-shadow/cli/src/toolchain/load.rs:154` and `package/mpm-shadow/cli/src/toolchain/lock_cmd.rs:89`,
  the same sentence,
  quoted above.
- `package/mpm-shadow/cli/src/toolchain/segment.rs:97`,
  the `PLAN_REMEDY` constant:
  "rename it in toolchain.plan.jsonc and run `mpm-shadow update` to write the lock again".
- `package/mpm-shadow/cli/src/toolchain/install_support.rs:107`:
  "the toolchain lock has no artifact for {} on {platform};
  run `mpm-shadow update` on a machine
  that resolves it".
- `package/mpm-shadow/cli/src/toolchain/agree.rs:364`,
  `:374`,
  `:407` and `:411`,
  the four refusals the issue names:
  a plan tool the lock lacks,
  a plan field that moves a version,
  a lock that does not match the plan,
  and a lock that needs a resolve.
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
and one of them is the first class of this defect that was fixed:

- `package/mpm-shadow/cli/src/toolchain/cargo_installs/the_older_lock_sentence.rs:139` takes a `ScopeKind`,
  and its global arm prints the sentence quoted above.
- `package/mpm-shadow/cli/src/toolchain/launcher_current_link.rs:248` builds
  `repair_command(scope: ScopeKind, lock_file: &Path)`,
  whose global arm prints the sentence quoted above.

The package's own record has decided the principle twice,
in `package/mpm-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
sections "L1:
the remedy names the repair that works there" and "L1:
the remedy names commands that work where it is printed":
in both,
a remedy that named a command which refused where it was printed was the finding,
and the repair was a command a person can run where they stand.
Read both sections whole.

The test harness the new controls belong in is `package/mpm-shadow/cli/tests/printed_remedy/`,
whose `the_global_remedy_runs_as_printed_and_clears_the_warning.rs` runs a printed sentence in a fresh shell,
and whose `a_machine_with_both_scopes_installed.rs` builds the disposable home with both scopes installed.
Read `tests/printed_remedy.rs` and all four files under `tests/printed_remedy/`
before your first change.

## Your task

One thing:
every remedy `mpm-shadow` prints names the scope the run that printed it works in,
so the command a person pastes does what that run was doing.

1. Each site,
   against `main` as you find it.
   The list above is the issue's,
   with today's line numbers;
   check every line yourself,
   and search for sites it does not name,
   because the issue's list is from 2026-11-23 and the trees have moved since.
   The words a near-miss already prints,
   in the sentences quoted above,
   are the model to hold every site to.
   Give the search you ran and what it found in your report.
2. How each site learns the scope.
   Two of them already take a `ScopeKind`.
   Others sit in functions
   that are handed a plan,
   a lock,
   a disagreement or nothing at all,
   and never a `Scope`
   (`agree.rs`'s `project` and `refusal`,
   `segment.rs`'s `PLAN_REMEDY` constant,
   `load.rs`'s `load_agreeing`,
   `lock_cmd.rs`'s `run_lock`,
   `binstall_no_archive.rs`'s advice,
   `old_copy_remove.rs`'s sentence,
   `update_select.rs`'s line).
   How each of those learns the scope is yours to design.
   A suggestion of mine,
   and not the project's:
   pass a `ScopeKind` argument down,
   as the two existing sentences do,
   so a pure function still reads nothing from the process.
   Say in your report what you chose at each site and what made you choose it.
3. The words at each site,
   in each scope.
   The scope word follows the scope of the run,
   the sentence keeps naming the same repair it named before,
   and it stays a sentence a person can act on.
   Where one sentence is built in one place and printed from both scopes,
   one function taking a `ScopeKind` is likely the smallest change;
   that is my suggestion too,
   and where you find a better shape,
   take it and say why.
4. One control per site,
   red first,
   as the rule quoted above asks.
   The shape the harness already has:
   build the disposable home with `a_machine_with_both_scopes_installed::{Machine, Place}`,
   run the printed command exactly as printed in a fresh shell whose `PATH` holds only that scope's own directories,
   and assert it exits without the refusal the sentence was remedying.
   A site whose state is expensive to build (a lock with no artifact for this platform,
   a `cargo-binstall` with no archive,
   a lock that needs a resolve) may be held by a control that reads the printed words
   for both scopes plus one end-to-end control of that scope's own sentence;
   say for which site you did that and why the cheaper control is enough there.
5. Every passage of `package/mpm-shadow/cli/README.md` that quotes one of these sentences,
   and every test that asserts one exactly,
   changes with the sentences.
   Find them by searching the README and the crate's tests for the words of each sentence you change.

## What the build has to meet

- For each site,
  the control fails on the code as it stands,
  with the old sentence in its message,
  and passes after the change.
  Quote each red in your report.
- After the change,
  a global run that refuses prints a command which runs where it is pasted,
  and a repository run's sentence still names the tree's own lock and its own verb.
- Each sentence stays one line a person can act on,
  and the scope is a word in the command,
  not a second sentence explaining it.
- Once,
  after your last change,
  from your worktree's root:
  `mise run //package/mpm-shadow/cli:lint:clippy`
  and `mise run //package/mpm-shadow/cli:test`.
  For the red-green loop,
  `mise run //package/mpm-shadow/cli:test:filter -- <a test name or a filter>`.
- The crate's code and tests are written as `.agents/skills/dum-dum-non-ts/SKILL.md` says;
  read it whole before your first change.

## What the report must say

For each site:
its path and line,
the sentence before and after in each scope,
the control that holds it,
its red output and its green.
The search for sites beyond the issue's list,
and what it found.
How each pure function learned the scope,
and why that way.
Each README passage and each exact-sentence test you changed.
What you did not verify,
and why.
