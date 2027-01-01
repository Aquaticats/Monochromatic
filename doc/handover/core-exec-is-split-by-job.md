# core-exec is split by job: where it stands

Why and in which order:
[the decision](../decision/core-exec-is-split-by-job-and-a-change-starts-only-the-tests-that-can-notice.md).

## Helpers that several parts use

Out of `package/monorepo-task/core-exec` already:

- `package/github-actions-step/core`,
  the support for programs that run as a step of a GitHub job
- `package/download-retry/core`,
  taken by path instead of through a loader

Being moved by writers:

- `pants-task-invocation.ts` to `package/pants-task-invocation/core`,
  branch `refactor/pants-task-invocation-core-leaves-core-exec`
- the disposable runner for tests of step programs to `package/github-actions-step/test-fixture`,
  branch `refactor/github-actions-step-test-fixture-leaves-core-exec`

`playwright-image-start-check.ts` still loads `package/container-limit/core` with a loader of its own.
It takes it by path when the browser image leaves.

## The music player's part

It becomes `package/music-player/ci-and-release`.
The session that works on the player agreed to the name and to this order on 2027-01-01:

1.  On the branch `refactor/music-player-ci-and-release-leaves-core-exec`,
    files that other parts use as well lose the name `music-player-…` and stay in core-exec.
    Otherwise each package would need the other.
2.  On the same branch the player's files move.
3.  The player's session starts the dry run of the alpha release from that branch,
    with all platforms.
    `main` keeps the old files and the old calls until it was green.
4.  The branch lands,
    never while a run of `music-player-release.yml` is going,
    and not once the player's session has said that it starts the alpha.
    Then it waits until the alpha is out.
5.  A dry run on `main` shows what a branch cannot:
    the release key,
    the Flatpak key and the saved caches.
    When it is red because of the move,
    a revert takes the landing back at once.

## After that

The daily update,
the other releases and the image for the browser tests,
one at a time.
Before files named `quick-checks-*`,
`land-a-branch-*` or `package-test-kinds*` move,
the session that works on the Git wrapper and `mvm` is told.
