# CI on 2026-12-24: which packages had tests, and how long jobs took

A record of 2026-12-24,
measured by the Claude Code session "CI setup coverage and rule enforcement" before it changed anything.
The numbers are in [the evidence file](ci-package-and-job-counts-of-2026-12-24.evidence.json);
[the CI defect register](../handover/ci-defects-and-the-work-that-fixes-them.md) cites them.

## Packages

One entry for each package folder,
counted at about 16:52 -05:00 by a script that compared the package's `BUILD` file
with the tasks that the workflows and `ci-push-checks-catalogue.data.ts` named.

- `testTasks` and `testFiles`:
  how many the package had.
- `testTasksRunInCi`:
  how many of those tasks a workflow or the push checks named.
- `kindsOfTestsFound` and `kindsOfTestsNotFound`:
  a first guess from file names and text,
  so a kind listed as not found may exist under another name.
  [The review of missing tests](ci-review-of-2026-12-24-which-missing-tests-are-real.md)
  checked the ones other than speed at the source.
  `null` means that the script put no such question to the package.

## Jobs

The longest time of each job over the newest 25 successful runs of its workflow,
in minutes,
read from GitHub's API at about 16:56 -05:00.
`runs` is how many of those runs held the job.
A job seen in one or two runs says little about its longest time.
The time limits in the workflows were sized from these numbers.
