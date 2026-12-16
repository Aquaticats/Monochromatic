# The Git calls before a command end only for a hang

Unapproved and non-final.
Written by an agent in the Pi harness,
which named its model `writer`,
at 2026-12-15T22:47:09-05:00.
The owner declares completion.
This record cites no owner acceptance,
rejection or requested edits of this change.

## Issue 6555 on `main`

The issue was read whole with `gh issue view 6555 --comments`;
it had no comments.
Two places it named had moved or had already been mended:

- `GIT_CALL_SECONDS` was still 60 seconds,
  at `src/git_refs_environment.rs` line 127 of this worktree rather than the issue's line 103.
  Its comment carried the 2026-11-04 and 2026-11-29 measurements,
  and the bound page's 2026-11-27 under-load readings were not beside the number.
- The base read (`git cat-file --batch-check`) is off the path of every command in this repository:
  `c32b2b41d7` made the file reader follow `extensions.worktreeConfig` and read the worktree's own `config.worktree`.
  A probe of `resolve_trust_base_with` on this worktree answered
  `TrustBase { spelling: "origin/main", commit: Ok("7887d1cea1ed6f2c0e430b477cf381d211542230"), git_starts: 0 }`,
  with a warm system-configuration cache,
  in the run's kept log `probe-base-resolution-on-this-worktree.log`.
- The lockfile read (`git show <base>:<crate>/Cargo.lock`) is still started on a fresh pass,
  one read per crate root.
  Its timeout answer was mended before this change as the owner decided on 2026-12-11
  (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
  "Read the base lockfile only when Git can answer"):
  a stop leaves `LockBaseRead::Unreadable`,
  an ordinary cargo command warns and runs with `--locked`,
  and `cargo-shadow install --frozen-lockfile` or `cargo-shadow update` ends `1`.
  That decision left the time limit alone.
- A stop said which call it was and the limit it was given,
  and nothing about what the call was doing;
  the issue asks for what it waited for and for how long.

The issue's acceptance evidence,
a run of cargo commands under the load of 2026-11-26,
was not run:
synthetic host load is banned,
and no real heavy day occurred in this run.
The two 2026-11-27 under-load readings on the bound page
are 130.6 s for the base read and 1.2 s to 22.7 s for `git show`,
at load average 103 to 232;
these are the measurements this change rests on.

## What the change does

Git calls use the progress meter with a ceiling that the bound page ranks first as its Question 2 answer
(`doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md`,
"The meter,
with a ceiling"):

- `src/bounded_run_progress.rs` samples the process tree every 500 ms
  (or half the quiet window,
  whichever is shorter,
  never below 10 ms),
  and reads the signs the repository's program-watching library reads:
  `rchar` plus `wchar` of `/proc/<pid>/io`,
  `utime` plus `stime` of `/proc/<pid>/stat`,
  and the state of every task,
  where `R` and `D` count as work.
  It walks the tree through `/proc/<pid>/task/*/children`,
  so the repository's Git wrapper and the real Git it starts are both measured.
- `GIT_CALL_SECONDS` stays 60 seconds and is now the quiet window:
  a call ends early only after its tree shows no sign of work for that window.
- `GIT_CALL_CEILING_SECONDS` is 660 seconds,
  eleven minutes,
  from the rule the wrapper uses for its copy ceiling:
  five times the longest 2026-11-26/27 under-load reading (130.6 s),
  rounded up to a whole minute.
  The call still ends at its ceiling even while working;
  the ceiling is also the scope's deadline.
- A stop now says what it waited for and for how long:
  after how long it stopped,
  the quiet window or ceiling it reached,
  the bytes moved,
  the processor time used and the state its task was last seen in.
  This applies to the base read,
  the lockfile `git show` and `git ls-tree`,
  the grouped `git cat-file --batch` and `git ls-tree`,
  `git var GIT_CONFIG_SYSTEM`,
  and `git check-ignore`.
- Where `/proc/<pid>/io` cannot be read nothing is measured,
  and the ceiling is the whole bound as before.

It also updates the bound comment and the package `README.md`
with the 2026-11-27 under-load readings beside the numbers.

## Controls

Three controls failed before the change
(kept red log `red-three-new-controls-before-the-mend.log`):

- a lockfile `git show` that writes to standard error for three seconds and then answers,
  under a two-second quiet window,
  was answered `Unreadable` by the old wall clock and is answered `Text("lockfile\n")` now;
- a base `git cat-file --batch-check` that writes for three seconds and then answers,
  under a two-second quiet window,
  was stopped at two seconds by the old wall clock and now returns the commit;
- a silent `git cat-file --batch-check` under a 300 ms quiet window did not say what it waited for;
  it now names the quiet window,
  the moved bytes,
  the processor time and the task state.

Three more controls cover the ceiling and the other calls:
a working child outlives its quiet window and answers,
a working child stops at its one-second ceiling and says it was still working,
and a `git check-ignore` that keeps working past 300 ms is waited for.

The whole `mise run //package/cargo-shadow/cli:test` ended status 0 and printed:
`1651 tests run: 1651 passed, 30 skipped`
(kept log `tests-whole-suite-after-the-mend.log`),
and the refactor that moved the two entries beside the watcher passed it again
with `1651 tests run: 1651 passed, 30 skipped`
(kept log `tests-whole-suite-after-refactor.log`).
`lint`,
`lint:clippy` and `format:rust -- --check` passed.

## The decision and what it gives up

The owner had not answered Question 1 (whether the repository wrapper's work belongs inside this bound)
or Question 2 (what ends a call) on the bound page.
This run chose Question 2's top-ranked option,
the meter with a ceiling:
it amends no recorded decision,
keeps the owner's rule that nothing waits forever,
and follows the wrapper's recorded derivation for the ceiling.
Question 1 stays as it was:
the wrapper's own work is counted when it moves bytes,
uses processor time or holds a task in `R` or `D`,
while a wait on work done by another process than the wrapper's tree is invisible to the meter and only its quiet window ends it.
The base lockfile is still read once on a fresh pass;
a local object-file reader for blobs and a cache of base lockfiles were both larger than this fault needs,
and the bound page ranks no cache first for that reason.
