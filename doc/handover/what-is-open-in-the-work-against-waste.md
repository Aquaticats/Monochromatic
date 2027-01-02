# What is open in the work against waste

Written by Claude,
state of 2027-01-02T07:50:00-05:00.
What was decided stands in the records linked here,
what was found and proposed on [the plan page](../planning/waste-plan-2026-12-28.html).
This page holds only what is not finished.
The owner has not read it yet.

Two worktrees belong to this work:

- `.claude/worktrees/a-cancelled-run-ends-the-machines-it-rented`,
  branch `fix/monorepo-task-core-exec-a-cancelled-run-ends-the-machines-it-rented`,
  from which changes land
- `.claude/worktrees/checks-run-through-pants-test`,
  branch `feat/pants-build-checks-run-through-pants-test`,
  for the checks through Pants

## Every check through Pants

Why and in which order:
[the decision](../decision/pants-decides-which-checks-run-and-remembers-what-passed.md).

The branch has the one-line checks of 365 packages,
the checks of the root,
and a workflow that rents one machine for all of them
(`.github/workflows/checks-through-pants-test.yml`).
The programs that write the check lines are on the branch,
in `doc/handover/programs-that-write-the-checks-for-pants/`.

Since 2027-01-02T07:36-05:00 a rented machine can have the desktop packages and the pinned tools together.
`main` of that morning is merged,
and the check lines are written anew
(1,721 checks).
A small machine with all needs of the checks is tried first,
the Android tools among them.
Then:

1.  Look at what the small machine has.
2.  Run everything once on a machine with 64 processors,
    and a second time unchanged:
    the second run may start no check again.
3.  Explain or repair each red check.
    Try the ones that never ran there:
    browser,
    end-to-end,
    fuzz,
    smoke and native checks.
4.  Land it beside today's checks.
5.  List today's jobs again and compare them with the checks,
    so that nothing is lost.
6.  Only when both have given the same answers,
    delete the programs that choose,
    divide and remember.
7.  Once a night everything runs without the store.

252 tests of the Git wrapper that need Btrfs say "ok" at GitHub without running.
The Git session repairs that on `ci/git-policy-cli-the-tests-that-need-btrfs-run-at-github`.
A check must not take such a test over as it is.

## Away from Namespace by 2027-01-26

What each job does on that day by itself:
[CI provider](../decision/ci-provider.md#what-the-end-of-the-plan-still-changes).
Who moves what:

- this work:
  `push-checks.yml`,
  the switch `PUSH_CHECKS_ON_GITHUB_MACHINES` and `namespace-machine-setup-cache.ts`
- the Git session:
  `ide-release.yml`.
  Its two x64 jobs go to GitHub's machines for good:
  a rented machine would need more code and one more right at Google for a rare release.
- the session of the music player and this work together:
  the player's tests and release

After the day:
remove the program and the timer that stop Namespace at the plan's limit,
the cache steps and the variables that exist only for it.

How a job of GitHub reaches the owner's Mac and Windows computer is open.
Each way was tried on 2027-01-01
([the plan and its trials](../planning/github-jobs-on-the-mac-through-mvm.md)),
and the owner has not been asked again since.
Until then such a job takes a machine of GitHub's.

## The music player's release

[The decision](../decision/a-release-of-the-music-player-builds-tests-and-publishes.md)
and [the steps](core-exec-is-split-by-job.md#the-music-players-part-does-not-move-most-of-it-goes).
It begins when the alpha planned for 2027-01-02 is out.
On 2027-01-02T07:43-05:00 it was not.

## The night run of the ZFS tests

On 2027-01-02 two of its parts got no machine,
because their names were too long for Google.
They are numbered since 08:03 of that day.
The run of the next night has to show both:
`underlay_entry_immutable_guest_tests` and `zfs_removal_force_guest_lock_and_changes`.

## To remove when their time has come

- `~/.pants.rc` on the owner's computer.
  It raises the limit of the Pants store for worktrees whose `pants.toml` is older than 2027-01-02.
  It goes when no such worktree is left.
- The copies of two settings files that end in `.before-the-hook-service-2027-01-02`,
  when the repaired service has held for a few days.
- The loader in `playwright-image-start-check.ts`,
  when the browser image leaves `core-exec`.

## Waits until the owner takes it up

- Which waits of main agents were avoidable
- Which open issues are no longer true

## A rule to propose

`RT1` in `AGENTS.md` keeps searches away from the top of the repository.
It does not name the folders of the home that hold package stores
(`~/.local/share`,
`~/.cache`,
`~/.cargo`).
A `find` over the first of them read 82 GB on 2027-01-02 and kept the disk busy for 14 minutes.
