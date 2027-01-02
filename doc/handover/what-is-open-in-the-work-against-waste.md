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

On 2027-01-02 every check ran on one machine with 64 processors,
on the commit abc432ff851 of the branch.
Of 1,702 checks that were through after 47 minutes 190 were red,
and nearly all for a few causes:

- The rule on closures needs a program of Dylint's that is built for each day's compiler,
  and nobody had built it:
  about 110 checks.
  The branch has a task for it now (`driver` in `package/linter/monochromatic-lint-closure`).
- The machine lacked what the jobs of today install for each package.
  `src/give-the-machine-what-the-checks-need.ts` installs the sum of it in 31 seconds.
- The checks saw the variable `CI`,
  which changes what our own tools do.
  Only the tasks that ask for it see it now.
- Fuzz runs,
  container tests and the tests of our safeguards took part,
  which run only at night today.
  They are marked `at_night`,
  and a push leaves them out.
- Two causes lie in the machine,
  and the Git session repairs them:
  `rustup` forgets the name it is called by,
  and the npm packages lie in the home of the administrator.

Then:

1.  Merge `main` once both are there,
    write the check lines anew (`reapply18` in the folder of the programs) and run a push's checks twice:
    the second run may start no check again.
2.  Explain or repair what is still red.
    Known so far:
    `package/game/gold-inside-out` needs a desktop with a graphics card for `test.graphics`,
    the two device tests of the player need a phone,
    and the tests of the player in a container (`//package/music-player/desktop-app:test`) do not find `folder-rail`.
3.  Run everything once as at night.
4.  Land it beside today's checks,
    but not before the player's alpha of 2027-01-02 is out.
5.  List today's jobs again and compare them with the checks,
    so that nothing is lost.
6.  Only when both have given the same answers,
    delete the programs that choose,
    divide and remember.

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
