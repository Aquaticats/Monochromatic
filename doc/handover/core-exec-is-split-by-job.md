# core-exec is split by job: where it stands

Why and in which order:
[the decision](../decision/core-exec-is-split-by-job-and-a-change-starts-only-the-tests-that-can-notice.md).

## Helpers that several parts use

Out of `package/monorepo-task/core-exec` are the ones that most parts share:

- `package/github-actions-step/core`,
  the support for programs that run as a step of a GitHub job
- `package/github-actions-step/test-fixture`,
  the disposable runner for tests of such programs
- `package/download-retry/core`,
  taken by path instead of through a loader
- `package/pants-task-invocation/core`,
  which starts a Pants task from a program

Some twenty smaller files are shared by two or three parts.
They leave with the parts that use them.
Until then a part that has left takes each through a file of its own in `src/taken-from-core-exec/`,
so that folder shows what still has to leave.

`playwright-image-start-check.ts` still loads `package/container-limit/core` with a loader of its own.
It takes it by path when the browser image leaves.

## The music player's part does not move, most of it goes

Decided by the owner on 2027-01-01:
[a release builds, tests and publishes](../decision/a-release-of-the-music-player-builds-tests-and-publishes.md).
Nothing of it changes before the alpha planned for 2027-01-02 is out.
Then:

1.  The branch `refactor/music-player-ci-and-release-leaves-core-exec` lands first.
    It takes what others use as well out of the files named `music-player-…`
    (`product-version.ts`,
    `gpg-key-fingerprints.ts`,
    `rustc-host.ts` and others),
    so that the rest can be deleted.
    Nothing was moved on it.
2.  Each release file becomes one task of `package/music-player/desktop-app` or `android-app`,
    and a short workflow calls them.
    The session that works on the player was asked on 2027-01-01 whether it does that itself.
3.  The player's session tries it with a dry run from the branch.
4.  The programs go in the same landing.

## The push checks do not move, most of them go

Decided by the owner on 2027-01-02:
[Pants decides which checks run and remembers what passed](../decision/pants-decides-which-checks-run-and-remembers-what-passed.md).
The order of work is on that page,
and what is built and what is next
[in the handover of the work against waste](what-is-open-in-the-work-against-waste.md#every-check-through-pants).
Until it has replaced them,
nobody builds on the programs that choose,
divide or remember;
they are only repaired when they are red.

## Before any other part moves

The same question comes first:
what does a user lose without it (rule `NDF` in `AGENTS.md`).

## After that

The daily update,
the other releases and the image for the browser tests,
one at a time.
Before files named `quick-checks-*`,
`land-a-branch-*` or `package-test-kinds*` move,
the session that works on the Git wrapper and `mvm` is told.
