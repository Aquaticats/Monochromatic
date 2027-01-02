# Pants decides which checks run, by package, and remembers what passed

Decided by the owner on 2027-01-02.
Of three ways offered,
"Pants decides,
by package",
"Pants decides,
and big packages keep choosing test files" and "Keep today's programs",
the owner chose the first,
and wrote:

> 1,
> and 2 is invalid because large packages who wants to run fewer tests should be split apart anyway.

It replaces one part of
[the decision of the day before](core-exec-is-split-by-job-and-a-change-starts-only-the-tests-that-can-notice.md):
a change no longer starts single test files,
but the checks of every package it reaches.

## What changes

Our checks are tasks that Pants runs with `export-codegen`,
a command that is there to generate files.
Around it stand our own programs.
They read `BUILD` files,
manifests,
lock files and imports to choose what runs,
divide the work over machines,
and store what passed.

Pants has a command for checks,
`pants test`,
and a kind of task for it,
`test_shell_command`.
It does all of this itself:

- It starts a check again only when the contents of something it reads have changed.
- It takes results from a shared store,
  so what passed on a branch does not run again on `main` or for another session.
- It goes on after a red check,
  and ends with one line for each.
- `--changed-since` with `--changed-dependents=transitive` names what a change reaches,
  and `--shard` divides over machines.

## What was measured

### The push of 2027-01-01 22:31 UTC on one machine

The push reached 13 packages with 44 checks.
A rented machine with 32 processors ran them as `pants test`
(Pants 2.34.0,
a throwaway converter had written the new tasks beside the old ones):

- From nothing:
  591 seconds,
  213 processor minutes,
  40 green and 4 red.
- In a second checkout,
  with an empty store of its own and the shared one of the first run:
  all 40 green checks came from the shared store,
  the 4 red ones ran again.
- After one more line in `package/pi-shared/subagent-driver`:
  the three checks of that package ran,
  and the other red ones.
  Everything else came from the store.
- The shared store held 1.3 MB.
- The machine cost 6.7 cents for all three.
  The same push took 17 jobs and 66 machine minutes at GitHub.

### The programs

On 2027-01-01 the programs for the push checks had 51,463 lines of code:

- 21,229 choose what runs,
  in 136 files,
  with 368 commits since 2026-12-06
- 3,593 divide the work over machines
- 2,705 store what passed and learn how long things take

At least 15,000 lines of tests belong to these three groups.

### What the coarser choice costs

Over 46 runs of `main` on 2027-01-01,
"the packages that changed and all that depend on them" comes to 105 minutes of tests per push on average,
measured by the times the programs had learned.
At the price of the trial,
about 8 cents for 1,000 rented processor minutes,
the difference to today's choice is a few cents per push.

## What went wrong on the way

- The first trial started all checks of the repository in one `export-codegen` on 96 processors.
  It took 67 minutes and 53 cents,
  filled a disk of 200 GB,
  and ended with 364 red tasks.
  Some of that was the trial's own fault:
  it took `lint.types` and `test.unit`,
  which expect a finished build,
  and not `buildAndLint.types` and `buildAndTest`.
- The second never ended.
  Tests write files into the checkout,
  Pants sees the change and starts every running task again:
  408 tasks were cancelled and 66 finished in 48 minutes.
  `--no-watch-filesystem` ends that,
  and is right on a machine where nobody edits files.
- In `export-codegen` one red task ends the whole call.

## What it gives up

- A change in a big package runs all its checks.
  `package/mvm/cli` takes six minutes on that machine.
  Where that is too much,
  we split the package itself:
  its code goes into several packages,
  each with its own tests and pages.
  Pants splits nothing,
  and no program of ours picks test files.
- A build that fails still ends the whole call.
- A check that reads a file nobody declared stays green when only that file changes.
  So every night all checks run once without the store.

## How it is built

**Written by Claude** on 2027-01-02.
The owner has not accepted or rejected this order.

1.  Every check in the `BUILD` files becomes a `test_shell_command`,
    which names everything it reads,
    and a check of the `BUILD` files refuses one that is not.
2.  The shared store gets a place.
    Only machines that run our checks may write to it.
3.  One short workflow rents one machine for a push and calls `pants test`.
4.  It runs beside today's checks until both gave the same answers.
5.  Then the programs go.

The checks that need Windows,
a Mac,
an Android device or containers keep their own jobs,
and ask Pants whether a change reaches them.

## Why nobody saw it before

The move to Pants in December turned each old task into the kind of entry that can run any command.
What was missing then,
choosing,
dividing and remembering,
had to be written,
and was written well enough that nobody asked again.
Two notes said why Pants could not do it,
and both hold only for `adhoc_tool`:
a result counts nowhere else because the times of files are part of its name,
and a red task ends the call.
