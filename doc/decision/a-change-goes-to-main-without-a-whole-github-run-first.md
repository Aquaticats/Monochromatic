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

- The quick checks are the checks that `node package/monorepo-task/core-exec/src/quick-checks-before-main.ts` runs,
  chosen by the files the change touches;
  the heading "The command that runs the quick checks" names the command and says why each check is there.
  Clippy,
  type checks and each package's own tests stay out of the command:
  they are the tests for the change and belong to whoever changed it.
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

## The command that runs the quick checks

`node package/monorepo-task/core-exec/src/quick-checks-before-main.ts` runs them,
prints one line per check with its result and its seconds,
names a check no changed file calls for as not needed,
prints the lines that say why and the path holding the whole output under a red check,
and exits 1 when one is red.
It compares the head with the merge base of `origin/main` and `HEAD` read from the checkout's own history,
and it fetches nothing;
`--base <commit>` compares with another commit instead.
Its table is `package/monorepo-task/core-exec/src/quick-checks-table.data.ts`,
one row per check:
a name,
what in a change calls for it,
and the command lines it runs as plain lists of words.
A row names path patterns or a small function of the change,
and the three rows the push-checks catalogue already describes read its paths and shared inputs;
a red `main` adds one row there.
The `node` command lines run at once,
and the `pants` command lines run one after another in one chain beside them.

- The repository linter over the changed static files and the workflow security check:
  the linter refuses what its rules refuse,
  and the workflow security check refuses a workflow its rules refuse.
- The tests every package needs,
  the test tasks a job runs,
  foreign reads and Pants reading BUILD files:
  a new package,
  a test task no job runs,
  a test naming an undeclared file or a BUILD file Pants cannot read
  is what that check refuses.
- Every committed plugin bundle against its source:
  a bundle that was not rebuilt from its changed source is what that check refuses.
- The claims repository Markdown makes about the current tree:
  the linter does not see what that test refuses,
  such as a code span broken across two lines,
  so changed Markdown calls for it.
- Every unit test of `package/monorepo-task/core-exec` that names `.github/workflows/` or `.github/actions/`:
  several of them know each job by name and refuse one they were not told of
  (seen on 2026-12-29,
  run [52646662920](https://github.com/Aquaticats/Monochromatic/actions/runs/52646662920));
  they read the built core-exec package,
  so the command builds it first.
- The Dylint toolchain file against the Rust version in `chromapm.lock.json`:
  a changed Rust version whose toolchain file fell behind is what that test refuses.
- The ledger of files that name `podman` or `docker`:
  a changed file that names one,
  one that was split or moved,
  a start without limits or a ledger entry that no file matches is what that test refuses.
- The site-publish sparse checkouts:
  a workspace package the site reaches through `workspace:` dependencies that
  `.github/workflows/site-publish.yml` does not check out is what that test refuses.
- `sandbox-deps.json` against the manifest built from `pnpm-lock.yaml`:
  a manifest that did not follow a changed lock is what
  `pants --no-pantsd run //package/monorepo-task/pants-build:check.builds` refuses.
- The sandboxed tasks that load `package/test-harness/core` sources:
  a source file that loads a package its sandbox does not have is what
  `pants --no-pantsd export-codegen //package/toml-edit/core.fuzz:test.scope` and
  `//package/pi-plugin/openai-fast:verify.extension` refuse.

Clippy,
type checks and each package's own tests stay out of the command:
they are the tests for the change and belong to whoever changed it.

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
