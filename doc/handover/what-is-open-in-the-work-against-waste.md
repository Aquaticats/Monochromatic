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

## The hook service answers before Claude Code stops waiting

Why:
[what happened on the first morning](../decision/one-standing-program-answers-the-hooks-of-claude-code.md#the-first-morning).

A writer builds the repair
(run `a-question-never-waits-for-a-busy-hook-worker`,
branch `fix/claude-code-plugin-hooks-service-a-question-never-waits-for-a-busy-worker`).
It has to bring:

- an answer at the latest two seconds before the `timeout` of the settings,
  counted from the arrival of a question
- another worker when a question waits,
  and four that are always ready
- more threads for files (`UV_THREADPOOL_SIZE`),
  and limits of the unit measured for that

Its base,
`fix/agent-harness-shared-shell-command-analyzer-guards-read-only-regular-files`,
is finished and not on `main`:
the guards open no named pipe any more,
and a runbook says how to show that renamed Rust code still does the same.

Then:

1.  Read the change,
    build the bundles of `guardrail` and `hooks-answered-by-one-service` again,
    land both together.
2.  Install the unit with the install program,
    because its text changes,
    and ask the live service once.
3.  Run the check the Git session wrote for it,
    `the_hooks_service_takes_a_new_hook_in_every_state`
    in `package/test-harness/a-server-always-takes-connections-rust`.
    It is marked `#[ignore]` because of one state:
    with no free file Node itself takes a client and closes it without a word.
    Decide then whether more is needed than the unit's limit for open files.

## Every check through Pants

Why and in which order:
[the decision](../decision/pants-decides-which-checks-run-and-remembers-what-passed.md).

The branch has the one-line checks of 365 packages,
the checks of the root,
and a workflow that rents one machine for all of them
(`.github/workflows/checks-through-pants-test.yml`).
`main` has moved on by some 800 commits since its last merge.
The programs that write the check lines are on the branch,
in `doc/handover/programs-that-write-the-checks-for-pants/`.

It waits for a machine image that has the desktop packages,
the pinned tools and the Android tools together.
The session that works on the Git wrapper and `mvm` writes when it has seen one;
no big machine is rented before.
Then:

1.  Merge `main`,
    write the check lines anew and run their guard test.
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
  `ide-release.yml`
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

## Copied functions are named at the commit

The owner chose on 2027-01-02 to say it at the commit and to stop nothing.
The Git session builds it.
When it is installed:
run it over a day of commits and read whether what it says is right.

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
