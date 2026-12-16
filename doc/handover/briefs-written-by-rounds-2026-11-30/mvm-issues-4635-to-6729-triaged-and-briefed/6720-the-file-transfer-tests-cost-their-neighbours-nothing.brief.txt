```text
NAME: mvm-cli-the-file-transfer-tests-cost-a-neighbouring-process-its-process-start-no-more
KIND: fix
ISSUES: 6720
TITLE: The measured cause of the neighbour cost beside `cli-file-transfer.unit.test.ts` is named, and the cost that is this repository's goes.
 CPU: 400
MEMORY: 16G
QUOTE: doc/troubleshooting/testing.md :: So `cli-file-transfer.unit.test.ts` alone made every spawn of that child six to eleven times dearer.
QUOTE: doc/troubleshooting/testing.md :: That file is the longest of the fanout at 16.6 s, and it dispatches all seventeen of its cases at once.
QUOTE: doc/troubleshooting/testing.md :: Which of those the spawn cost follows is not measured here.
QUOTE: doc/troubleshooting/testing.md :: What is measured is that the cost follows this file's work and no other's.
QUOTE: package/mvm/cli/src/cli-file-transfer.unit.test.ts :: Each test has its own sandbox, so the tests run side by side.
QUOTE: AGENTS.md :: Comparing noisy measurements (timings, benchmarks, model or provider outcomes): measure run-to-run spread on unchanged input first; smaller differences are noise.
QUOTE: AGENTS.md :: Report a timing only as a ratio to a control arm run interleaved in the same round, with its range; an absolute time is context, never a finding.
QUOTE: AGENTS.md :: Before trusting a null or count, validate scope, cache, harness, generator reach
REPORT: the measured cause with the probe that showed it, each candidate cost ruled out and what ruled it out, the cost before and after as an interleaved ratio with its range, the coverage the file keeps, the tasks run, and what you did not verify
```

BODY:

## What this is

`package/mvm/cli` builds `mvm`,
the tool this repository uses to make virtual machines and move files into them.
It has a stand-in `virsh` (`package/mvm/cli/src/fixture.fake-virsh.ts`) and a simulated guest,
so its own tests drive the real code paths over child processes without a real machine.

`package/mvm/cli/src/cli-file-transfer.unit.test.ts` is the test file that covers moving files into a guest:
the virtiofs shared directory and the guest-agent route.
It is 49 cases in one file,
the longest of the package's fanout,
and it dispatches its cases at once because,
as its own header says,
each case has its own sandbox.

`doc/troubleshooting/testing.md`,
written by the round that measured the suite's contention for issue 6708,
holds the numbers:
five spawns of a small `node` child took 44 to 50 ms with nothing beside them and 290 to 506 ms with `cli-file-transfer.unit.test.ts` running beside them,
while three other test files of the same package left the spawn at 48 to 78 ms. The record says which of the file's properties the cost follows was not measured;
the file dispatches seventeen cases at once,
is the longest of the fanout at 16.6 s,
and its guest-agent calls are `virsh` children whose arguments carry a file as base64,
of up to about 5.5 MiB in one case.

Why this matters beyond speed:
a case in this package that counts work inside a wall-clock deadline was made to fail by exactly this crowding until it stopped depending on the host's speed (issue 6708),
and a test that passes alone but fails in its suite is,
by rule `SUF` of `AGENTS.md`,
a contention or ordering defect until measured otherwise.

What the issue asks for,
in its own words:

> Asked for:
> the runner's fanout bounded by the processors the run is allowed,
> with a control that fails when it is not;
> and the measured cause of the spawn cost beside the file-transfer file,
> with the cost removed where it is ours.

The first clause is a different round's brief,
which sits beside this one.
Yours is the second:
the cause,
and the cost that is this repository's.

## Your task

One thing:
what in this file makes a neighbouring process start six to eleven times slower,
and the part of that which is this repository's,
gone.

1. **Reproduce the cost,
   and prove your harness can see it.**
   Take a neighbour that is five spawns of a small `node` child,
   timed from the shell that started it,
   and run it three ways:
   with nothing beside it,
   with this file running beside it,
   and with a third file of the same package beside it.
   The third arm is the positive control:
   it must show the same numbers as the quiet arm,
   or your harness cannot tell a cost from noise (rule `QPC` of `AGENTS.md`).
   Alternate the arms in the same round rather than running all of one and then all of another,
   because other rounds load this machine (rule `NQH` of `AGENTS.md`).
   Report each arm as a ratio to the quiet arm,
   with its range,
   and measure run-to-run spread on unchanged input first,
   so a difference smaller than the spread is not read as a finding.
2. **Find the cause,
   with probes that can each come out either way.**
   The record names the candidates and measured none of them.
   Design a probe for each,
   and say for each what it answered:
   - the seventeen cases at once:
     run the same cases with the file's own concurrency limited to one,
     two and four,
     and see whether the neighbour's spawn cost falls with it;
   - the argument size:
     run the cases with a small payload and with the 5.5 MiB one,
     and see whether the cost follows the bytes;
   - the child's own work:
     replace the stand-in `virsh` the file uses with a program that sleeps and prints nothing,
     and see whether the cost is in the child's work or in the parent's;
   - the process's memory:
     measure the peak resident size of the test file's own process with all cases at once and with one at a time (`/proc/<pid>/status` of the process you started,
     or `/usr/bin/time`),
     and say whether the neighbour's cost tracks it;
   - anything else the measurements point at,
     named where you name it.
     A cause you cannot show is not the cause:
     say what you tried and what it answered,
     and go on.
3. **Remove the cost that is this repository's.**
   The tests' own shape is this repository's:
   the concurrency,
   the payload sizes,
   how a file travels as a child's argument,
   and how long a child lives.
   A cost that is the host's (page-cache pressure from other rounds,
   the container's quota) is not yours to remove;
   say so with the measurement that shows it.
   What you change must keep every case's coverage:
   the awkward names,
   the large payload,
   both routes,
   and the failures each case asserts.
4. **Measure again,
   the same way.**
   After the change,
   the same three arms,
   interleaved,
   with the ratios and their ranges.
   If the cost is gone,
   the ratio to the quiet arm is inside the run-to-run spread;
   state the spread so a reader can see that the null is one your harness could have broken (rule `QIV` of `AGENTS.md`).
5. **Write the measurement where it lasts.**
   The record that holds the numbers is `doc/troubleshooting/testing.md`;
   add a part of your own there,
   headed by what it covers and the clock's time (`date --iso-8601=seconds`),
   holding the arms,
   the probes,
   what each answered,
   what you changed and the measurement after it.
   Other rounds add their own parts to that file at the same time,
   each under its own heading;
   when your merge of `origin/main` meets theirs,
   keep every part.
   Quote your own raw numbers into that part rather than into a file under `~/temp`,
   which expires.

## What the work has to meet

- **A positive control that shows the harness can see a cost**:
  the third file beside the neighbour,
  or the old shape of the file beside it,
  before your change.
  Without it,
  "the cost is gone" is a null nobody has shown this harness able to refuse.
- **The cause named with the probe that showed it**,
  not with a reading of the code:
  the record says the three properties were never separated,
  and this round is where they are.
- **The coverage kept**:
  the count of cases before and after,
  and the names of any case whose shape you changed,
  with the assertion it still makes.
  A run that passes because cases were dropped or made smaller proves nothing.
- **A person's experience**:
  the file's own wall-clock,
  reported as a ratio to its own before-arm in the same round,
  and the peak child count.

Run once after your last change,
from your worktree's root,
in a scope of its own as your rules require:

```sh
# run in the worktree root
mise run //package/mvm/cli:test:unit -- src/cli-file-transfer.unit.test.ts
mise run //package/mvm/cli:lint
```

The first builds the package (the file imports the built `dist/final/node/index.mjs`) and then runs that file alone;
the second runs the type check and the oxlint run after the build both read.
Do not run the repository's whole test aggregate,
and do not run a loop that repeats this file dozens of times to make a rare cost common:
the ban in your rules is about exactly that.
A run shape that makes the cost common is the right answer where the cost is rare:
the record's own arms are the shape to borrow.

## How this package's code and tests are written

`.agents/skills/testing-practices/SKILL.md` holds how a test file in this repository is written,
and `package/mvm/cli/README.md` is the package's own account of the tool,
with the file-transfer section ("File transfer") describing both routes.
Read both before your first edit.
The stand-in `virsh` and the sandbox are `package/mvm/cli/src/fixture.fake-virsh.ts` and `package/mvm/cli/src/fixture.cli-harness.ts`;
a change to either is a change to every case that uses it,
so a change there names the cases it re-ran.

## What your report must say

- the three arms,
  each as a ratio to the quiet one,
  with its range,
  and the run-to-run spread of an unchanged input;
- each candidate cause,
  the probe for it,
  and what the probe answered,
  including those ruled out;
- the cause you settled on,
  and where in the file or the sandbox the cost came from;
- what you changed,
  the coverage kept (case counts and any changed case's assertion),
  and the measurement after the change,
  in the same shape as before it;
- the part you added to `doc/troubleshooting/testing.md`,
  and the file's wall-clock and peak child count before and after as a ratio;
- what you did not verify,
  and why.
