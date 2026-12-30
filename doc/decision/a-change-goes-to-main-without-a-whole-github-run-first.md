# A change goes to `main` without a whole GitHub run first

Status:
decided by the owner on 2026-12-28.
What each step means and what follows from it is **written by Claude**.

## What the owner said

A session had written "If GitHub is green,
I'll put this version on main."
The owner asked whether that condition should not always be true,
and later answered:

> I believe I said main is not sacred long ago but I also know changes have to go through some kind of scuncity before
> going on main.

The session then described three looks a change got before `main`:

1.  The session reads every changed line.
2.  Quick checks and the tests for that change.
3.  The whole run of the push checks at GitHub.

The owner decided:

> Eliminate step 3.

The earlier words the owner meant are of 2026-11-01,
in [releases run in CI](releases-run-in-ci.md):

> main is not sacred,
> so as the private registry.

## Decision

A change goes to `main` once its changed lines are read,
its quick checks are green
and the tests for what it changes are green.
Nobody starts a whole run of the push checks for a branch just to be allowed to land it,
and nobody waits for one.

- The quick checks are the repository linter over the changed files,
  Clippy and formatting for changed Rust,
  the type check for changed TypeScript,
  and the short rule checks of the package.
  For changed Markdown under `doc/` they include
  `package/monorepo-task/core-exec/src/repository-document-claims.unit.test.ts`:
  the linter does not see what that test refuses,
  such as a code span broken across two lines.
  For a file that names `podman` or `docker`,
  also one that was split or moved,
  they include `package/container-limit/core/src/container-start-sites.unit.test.ts`,
  which lists every place that starts a container.
  For a file under `.github/workflows/` or `.github/actions/` they include every unit test of
  `package/monorepo-task/core-exec` that names one of these folders:
  several of them know each job by name and refuse one they were not told of
  (seen on 2026-12-29,
  run [52646662920](https://github.com/Aquaticats/Monochromatic/actions/runs/52646662920)).
- The run that a push to `main` starts by itself is the whole test.
  The session that landed the change watches it.
- A newer push can replace the waiting run of a commit before any job starts,
  so the session waits for the run covering its commit with
  `node package/pi-shared/subagent-driver/src/wait-for-a-github-run.ts --commit=<hash> --deadline-seconds=<n>`.
- A commit wait passes over a cancelled covering run and names the run that replaced it,
  waits while no covering run is listed yet,
  and ends at its deadline naming the last cancelled run when no later run covers the commit.
- When that run is red over the change,
  the session mends it at once and lands the mend the same way.
- A release keeps its own tests before anything is published
  ([a product release runs its own tests](a-product-release-runs-its-own-tests.md)),
  so a red `main` reaches nobody's installed program.

## Why

The whole run stood twice,
once for the branch and once more on `main`,
and each branch waited for the first one.
No rule had asked for it:
the session had made it up that afternoon,
after it had almost landed a version whose checks were red.

Of the eight whole runs of its branches that ended between 16:36 and 18:44 that day,
four were red.
Clippy,
the linter or a short rule check would have named the cause in two of them,
so the second look has to be complete:
the linter had already listed five errors when the last of those runs was started.

## What it costs

`main` is red more often for a while,
and a session that merges it then sees failures that are not its own.
The command that waits for a GitHub run names each failed test and finding,
which tells the two apart.
