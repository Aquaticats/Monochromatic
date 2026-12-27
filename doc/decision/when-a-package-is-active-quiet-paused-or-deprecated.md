# When a package is active, quiet, paused or deprecated

Decided by the owner on 2026-12-26
([the owner's answers](owner-answers-of-2026-12-26-which-packages-pause-and-which-two-retire.md)).
The proposal and the prior art were **Written by Claude**.

A package has one of four states.
Two questions decide which:
when somebody will probably work on it again,
and whether it is still in use.
Only the owner sets or changes the state.

## Active

Work may start on it within 30 days.
It lives in `package/`,
and its README carries no note about a state.

## Quiet

Nobody will probably work on it within 30 days,
but probably within 360.
It stays in `package/`,
and a note in its own README says that it is quiet.

- It is still built,
  linted and tested.
- What a shared change breaks in it is repaired.
- Nobody starts work on it unasked:
  no search for bugs,
  no style pass,
  no work on its open issues.

A package that is still in use is never set lower than quiet,
unless the owner says so,
because it could not be repaired quickly on the day it breaks.

To end the state,
remove the note.

## Paused

Nobody will probably work on it within 360 days,
but somebody means to come back.
It moves to `package-paused/`,
out of the workspace:
not installed,
built,
linted or tested,
and it gets no work.
Nothing active may depend on it.
[`package-paused/README.md`](../../package-paused/README.md) has the steps both ways.

It misses every shared change until it returns,
and has to catch up then.

## Deprecated

Nobody expects to come back,
and nobody should build on it.
It moves to `package-deprecated/` with the reason in its README.
[The guide](../howto/deprecate-package.md) has the steps.

A deprecation can be undone.
That takes a stated reason,
such as a change at the vendor.

## What does not decide the state

The cost of a package's checks.
The owner chose "Treat all the same" over pausing packages with costly checks.

## Why there is a quiet state

Until 2026-12-26 a package was active or paused.
Three apps the owner did not plan to work on soon,
`done/app`,
`rss/app` and `doodle-widget/app`,
each took about 40 commits of their own in the 90 days before,
mostly corrections,
tests and style.
Each also took 31 to 48 wider commits,
such as the move from Mise to Pants,
which a paused package would have missed.
Quiet stops the first kind and keeps the second.

The note stands in each package's README and not in one list,
by the owner's word:
"Mark it quiet in its own README."

## Why a deprecation can be undone

The owner's first impression was that deprecations are permanent,
and the owner then asked for reasons,
prior art and disagreement.
Deprecation is advice about what to expect.
Taking a thing away is the permanent part,
and that is a separate step.

- npm has [a command that removes the warning](https://docs.npmjs.com/cli/v11/commands/npm-undeprecate).
- GitHub can [unarchive a repository](https://docs.github.com/en/repositories/archiving-a-github-repository/archiving-repositories#unarchiving-a-repository).
- Rust had `std::env::home_dir` [deprecated for years](https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/#updates-to-std-env-home-dir),
  corrected it,
  and [removed the deprecation in 1.87](https://doc.rust-lang.org/stable/releases.html#version-1870-2025-05-15).
- Python 3.13 [no longer considers `optparse` soft deprecated](https://docs.python.org/3/whatsnew/3.13.html#optparse).

Other projects do use deprecation as the notice before a removal:
Python's ordinary deprecation [lasts at least two years](https://peps.python.org/pep-0387/#basic-policy-for-backwards-compatibility) before one,
and Java separates [ordinary from terminal deprecation](https://openjdk.org/jeps/277#Description).
A permanent meaning would leave every "probably never" in `package-paused/`,
which then would no longer say that somebody means to return.
