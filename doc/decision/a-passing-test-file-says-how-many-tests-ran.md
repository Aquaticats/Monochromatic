# A passing test file says how many tests ran

**Written by Claude**,
from the owner's answer of 2026-12-24.

## What was decided

The owner was asked,
with the real output of a prototype,
and chose:

> Line,
> and the runner checks it (Recommended)

The option said that every passing test file ends with its line,
and that the program behind each `test.unit` task fails a file that ends without reporting its tests;
that this is one more line for each file;
and that a file run by hand which starts no test is only recognisable by its missing line.

The question also said:

- files whose suites have names print what they print today and then the line;
- skips are counted (`0 tests, 1 skipped`);
- a failing file prints its failure and no such line;
- browser tests do not get the line.

## What the question stood on

- A suite with an empty name prints nothing when it passes,
  so a test file whose top suite has no name said nothing about what it ran.
- The program behind `test.unit` judged a file by its exit status alone,
  so a file that ran nothing looked like one that passed.
- The CI work that runs every changed package's tests asked how to tell "passed" from "nothing ran".

## What was not chosen

The other options of that question are missing from this record:
the brief this was built from gave the chosen option alone,
and no record in the repository holds the others.

## Choices made while building, not asked of the owner

Each is open to the owner's veto.

- **The program that starts a file checks it with a preload of Node**,
  not with a report file that the file writes.
  One module then serves the unit test runner,
  the watch tasks,
  the tasks that start one named file,
  the fuzz tasks and the node cells of the test matrix,
  and nothing is left to clean up.
  What this gives up:
  a file that removed every listener of its process's exit,
  or replaced its own process image,
  would not be checked.
- **A file in which no test ran or was skipped fails**,
  as one whose suites have no children,
  while a file in which everything is skipped passes.
  The prototype the question showed did this.
- **A skipped suite is counted as a suite**,
  because the tests in it are never looked at.
- **A failure the file caught is named in the line**,
  so that a file which catches its suite's error does not read as clean.
- **A process that ends while a test is still running fails**,
  so `process.exit` inside a test no longer passes.
- **A test counts once however often it repeats**,
  and a descriptor a test body runs is not counted.
- **The Android app's TypeScript test says its own count**,
  because it runs under Node's test runner in a job that installs no packages.

## Where it is described

[The line a test file ends with](../../package/test-harness/core/README.md#the-line-a-test-file-ends-with).
