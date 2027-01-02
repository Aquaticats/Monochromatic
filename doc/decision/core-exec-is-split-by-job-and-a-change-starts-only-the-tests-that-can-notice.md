# core-exec is split by job, and a change starts only the tests that can notice it

Decided by the owner on 2027-01-01,
after asking why `package/monorepo-task/core-exec` is still there now that the tasks run on Pants.
Of four ways offered,
the owner chose "Split it,
and run only tests that can notice".

Since 2027-01-02 the second half is done by Pants and for whole packages:
[the later decision](pants-decides-which-checks-run-and-remembers-what-passed.md).
The split goes on.
Step 4 below describes the programs that go when Pants takes over.

## What was found

The package was named for a task runner that Pants replaced.
It stayed and became the place for everything that looks after the repository:
1,283 TypeScript files on 2027-01-01,
about 520 of them for the checks at GitHub,
139 for the daily update,
122 for the music player's releases and 70 for other releases.
Of the old runner four programs were left,
which nothing calls:
`task-command`,
`task-append`,
`task-depends` and `task-pnpm`.

A change to any of these files starts the tests of all of them,
4.6 minutes on a machine of GitHub.
In the 14 days before,
257 landings on `main` did so,
besides the branches.
Replaying them showed that on average about half of the test time
was in test files from which the changed file can be reached.
In `package/mvm/cli` it was 78%,
in `package/pi-shared/subagent-driver` 72%.

## What happens, in this order

1.  The four programs of the old runner go.
2.  The helpers that several parts use become packages of their own,
    each named for what it does.
    Without this step a split saves nothing:
    every part uses another one,
    so a change anywhere would still start everything.
3.  One part at a time becomes a package named for its job:
    the daily update,
    the music player's releases,
    the other releases,
    the container image for the browser tests.
    What remains are the checks at GitHub,
    and the package gets that name.
4.  In every TypeScript package a change starts only the test files that can reach the changed file,
    by imports and by the file names a test mentions.
    A change outside the source folder starts all of them,
    except a new version number alone,
    and except a page of documentation (a `.md` file):
    it starts only the tests that name it or read pages,
    because most landings of a package change a page too.
    The exception for pages is **Written by Claude** on 2027-01-01,
    and the owner has not accepted or rejected it.

The daily run goes on testing everything,
because a connection the program does not see shows only there.

## How a part uses a helper from another package

**Written by Claude** on 2027-01-01,
from a trial the same day.
The owner has neither accepted nor changed this way of importing yet.

Many of these programs run in a job before `pnpm install`:
of 87 jobs that start one,
44 start at least one before an install.
A package name resolves to nothing there.
Until now `src/load-download-retry.ts` loads the one shared package it needs at run time,
with more than a hundred lines and a check by hand of what it got.

An import by path needs none of that:

- The part has one file per package it takes helpers from.
  That file only passes them on,
  `export { runStep, } from '../../../<category>/<package>/src/index.ts';`,
  and every other file of the part imports from it.
- The part's `tsconfig.json` names `package/` as its `rootDir`
  and lists the helper's sources in `include`.
  Without both,
  `tsrs` refuses the import with TS6059 and TS6307.
- The type check then sees the real types,
  Node runs the file without an install,
  and a bundle holds the helper's code.

Everywhere else the rule stays that a package is imported by its name and `/ts`.

## Why the helpers become several packages

The owner chose this on 2027-01-01,
asked between several packages named for what they do
and one package for all helpers.

In one package a change to any helper would start the tests of every part,
which is what the split is there to end.
The first is the support for programs that run as a step of a GitHub job:
273 of 916 source files use it,
in every part.

## What was not chosen

- To follow single names through a file that only hands on names of others,
  so that a test which takes one function out of a package's index reaches only what stands behind it.
  Measured on 2027-01-01 before building anything,
  over the landings of the 14 days before:
  it would save 4.7% of the test seconds the rules still start,
  15% in `package/monorepo-task/core-exec`,
  21% in `package/pi-shared/subagent-driver` and 0.4% in `package/mvm/cli`,
  which has two thirds of all test time.
  Only 121 of 223 index files do nothing but hand names on.
  **Written by Claude**,
  and the owner has not accepted or rejected it.
  The replay behind these numbers judges every landing by the files of that day,
  so a changed file that is gone since counts as starting everything,
  and what the rules really save is more than the 16% it shows.

- Only the choice of test files:
  the package with the wrong name would stay and go on growing.
- Only the split:
  it does nothing for `mvm` and the agent driver.
- Only removing the old runner:
  it saves 15 seconds of tests.
