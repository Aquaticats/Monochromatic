# Why the push checks test again what had passed

**Written by Claude** on 2026-12-28.
Status:
the causes are proven,
a fix is not agreed.
The owner has seen the causes in the plan against waste and has not been asked about the fix yet.

## What was measured

Every `push-checks` run from 2026-12-27T09:00Z to 2026-12-28T08:38Z:
13,384 machine minutes in 217 runs that did something.
An agent read all 217 plans and 671 job logs.

- 28% tested what had passed and had not changed.
- 15% tested what depends on a change.
- 28% tested the change itself.
- 25% went into checking out,
  installing and waiting,
  and not into tests.
- 2% ran only because a package was still red.

Of the minutes on branches,
1,774 were spent once more on `main` after the branch landed,
for the same changes.

The split inside one job is weighted by the measured time of each package.
Compared with the jobs that print those times,
it was right to a tenth of a percent over all of them together.

## The causes, largest first

All paths are below `package/monorepo-task/core-exec/src/`.

- A result is remembered by commit,
  and a branch neither reads nor writes one
  (`ci-push-checks-decision.ts`,
  `recordInstructionOf`;
  `ci-push-checks-run-records.ts`,
  `recordsOfRun`).
  That has a reason,
  given at the top of `ci-push-checks-changed-branch.ts`:
  a record made on `main` says nothing about the changes of a branch.
  988 minutes on branches,
  and the 1,774 after landing.
- Some files count as read by every package
  (`SHARED_INPUT_PATTERNS` in `ci-push-checks-catalogue.data.ts`,
  and the list in `ci-push-checks-package-tests-inputs.data.ts`).
  A README below `package/pnpm-override/` started every package.
  1,405 minutes.
  How many of them were needed is not known,
  because nobody knows what such a file changes for each package.
- The daily run takes the whole tree.
  775 minutes.
- A list whose entry holds a star is given up on,
  and then every package runs
  (`changedFoldersOfListTexts` in `ci-push-checks-package-list-texts.ts`).
  Two of our lists have such entries:
  `ci-push-checks-test-tasks-no-job-runs-groups.data.ts` and `ci-push-checks-rust-tests-runner-needs.data.ts`.
  412 minutes.
- Quick checks run whole at every push.
  281 minutes,
  190 of them for `forbidden-strings`.
- A sample of packages runs when the test runner changed.
  214 minutes,
  on purpose.

## A shared Pants cache does not help

Pants can keep results in a cache that several machines share,
and nobody here had tried it.
A trial on 2026-12-28 with Pants 2.34.0 and two separate stores says no:

- The same folder at another commit got its result from the cache.
- A fresh clone of the same commit ran the test again.
  Pants puts the times at which each file of `workspace_invalidation_sources` was created and changed into the key
  (`compute_workspace_invalidation_hash` in `pants/core/util_rules/adhoc_process_support.py`),
  and a fresh machine has other times.
- Most of our tasks are never kept at all:
  all Rust tests,
  Clippy,
  the containers and the fuzz runs have `cache_scope="session"` or are `run_shell_command`,
  and Oxlint is started without Pants.

Without the times,
TypeScript tests could save at most 1,386 of the 3,517 minutes.

## A suggestion, not agreed

Remember a result by what was tested:
the check,
its program,
and the Git object names of everything the plan already counts as read by that package.
Git has those names for every commit,
so no file has to be read for them,
and they are the same on a branch,
on `main` and on every machine.

What has to be settled first:

- Who may leave a result.
  A result from a branch counts on `main` only if nobody but us can write one.
- What a test reads without the plan knowing it.
  The lists `package-test-kinds-foreign-reads.ts` and `package-test-kinds-wide-repository-reads.ts` name what is known.
  Today such a gap hides a failure until the package changes;
  with results that count longer,
  it would hide it longer.
- Tests that depend on the clock or the machine.

The stars in the two lists and the READMEs among the shared files can be mended without any of this.
