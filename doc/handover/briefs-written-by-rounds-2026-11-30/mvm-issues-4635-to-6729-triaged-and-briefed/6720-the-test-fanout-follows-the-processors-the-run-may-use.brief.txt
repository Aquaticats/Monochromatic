```text
NAME: monorepo-task-cli-the-test-fanout-follows-the-processors-the-run-is-allowed
KIND: fix
ISSUES: 6720
TITLE: The unit-test runner starts no more files at once than the processors the run may use, and a control fails when it does.
 CPU: 400
MEMORY: 16G
QUOTE: task.ts :: Runs test files as node subprocesses bounded to availableParallelism, each from its nearest package root, with a per-run `MONOCHROMATIC_LOG_DIRECTORY` scratch under `${HOME}/temp/agent` (issue 576).
QUOTE: doc/troubleshooting/testing.md :: It starts one test file per `availableParallelism()` worker, which reported 32 in the same scope where `nproc` printed 5, so the first seconds of a whole-suite run had 32 of this package's unit test files on the host at once.
QUOTE: doc/troubleshooting/testing.md :: So what the case can rely on is nothing about the host, and the control below relies on nothing.
QUOTE: AGENTS.md :: A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise;
QUOTE: package/monorepo-task/cli/src/task-script-prelude.ts :: Shared JavaScript prelude prepended to `node --input-type=module-typescript` bodies, exposing the helpers the old mise vars interpolated.
REPORT: the allowance each candidate reads and what each does when it is unreadable, the ranking with the reason for every adjacent pair, the fanout before and after in one measured scope, each control red and then green, the tasks run and their results, and what you did not verify
```

BODY:

## What this is

This repository has no Jest or Vitest:
a `*.unit.test.ts` file is a program run by `node`,
and the tasks that run them start many at once.
Two places hold that fanout:

- the root `task.ts`,
  whose `runTestFiles` starts each test file as a `node` child and decides how many children run at once;
- `package/monorepo-task/cli/src/task-script-prelude.ts`,
  which prepends the same helpers to every task body written as `shell = "node --input-type=module-typescript -e"`,
  and holds the same fanout for those;
- `package/monorepo-task/cli/src/task-dispatch.ts`,
  which bounds the fanout of package tasks the same way.

All three bound the fanout with `availableParallelism()` from `node:os`.
Under a `systemd-run` scope that caps the processor time,
that call answered 32 where `nproc` answered 5 in the same scope,
as `doc/troubleshooting/testing.md` records for the round that measured it:
32 of `mvm`'s unit test files ran at once on five processors' worth of time.
On this machine,
in the shell this triage ran (`node -e 'console.log(require("node:os").availableParallelism())'` answered `32`,
`nproc` answered `3`),
the same disagreement is on show:
two answers,
one about the machine's processors and one about what the calling process may use.

The cost is not only slowness.
A `mvm` case that counts work inside a wall-clock deadline failed in whole-suite runs for exactly this reason until it stopped depending on the host's speed (issue 6708,
and the seventh cause in `doc/troubleshooting/testing.md`).
Any other case in any package that counts work inside a deadline is exposed the same way,
and rule `SUF` of `AGENTS.md` says such a failure is a contention or ordering defect until measured otherwise,
never host load.

What the issue asks for,
in its own words:

> Asked for:
> the runner's fanout bounded by the processors the run is allowed,
> with a control that fails when it is not;

and what it says it does not know:

> Not known:
> whether the runner should size its fanout from the cgroup's quota,
> from `nproc`,
> or from an option.

That second sentence is yours to answer,
in the report and in the code.

## Your task

One thing:
the fanout,
in all three places,
bounded by the processors the run may actually use.

1. **Find what each interface answers,
   before you design.**
   On this machine,
   in a scope with a stated `CPUQuota`,
   what does each of these give,
   and what does each mean?
   - `availableParallelism()` from `node:os`;
   - `nproc`,
     and the CPU affinity mask behind it (`sched_getaffinity(2)`,
     or `taskset --print-affinity` for the shell you are in);
   - the cgroup's own quota:
     `/sys/fs/cgroup/cpu.max` (the two numbers of quota and period) for the scope the command runs in,
     and the quota of the slice that encloses it;
   - the `/proc/self/status` line `Cpus_allowed_list`,
     as the kernel's own word for the mask.
     Say in the report what each gave in a scope capped at 200 percent and in one uncapped,
     and why the answers differ.
     Nothing in this repository decides which one the runner should read;
     the decision is yours to make,
     to write down beside the value,
     and to defend with those measurements.
2. **Design each candidate until its disqualifying problem shows**,
   and rank them by what each gets right for this repository's workload (many agent rounds,
   each running tests in its own scope,
   on a machine that is busy with other rounds),
   with the reason for every adjacent pair:
   - the cgroup's quota,
     divided by one processor's worth,
     with the affinity mask as a floor;
   - `nproc`,
     which reads the affinity mask and not the quota;
   - `availableParallelism()` kept,
     with a cap read from the cgroup;
   - an option the caller sets,
     with the cgroup read as the default.
     For each,
     say what it does when the allowance cannot be read at all (no cgroup,
     a nested container,
     a machine without `/sys/fs/cgroup`),
     and build the best that needs no decision the project has not made.
3. **Change all three places,
   or say why one is left.**
   A bound that only the root `task.ts` follows leaves the prelude and the package fanout starting as many children as before,
   and the same suite would be just as crowded through them.
   One function decides the number,
   in one place,
   and the other two call it.
4. **A control that fails when the bound is not followed.**
   It must be able to go red:
   show it red against the code as it stands (or with the bound forced to the old answer) before it is green.
   It has to see the children,
   not the code:
   a run in a scope capped at a stated `CPUQuota`,
   whose test files each write a line while they run,
   with the peak number of children counted from those lines and compared with the allowance the bound was given.
   A second control covers the unreadable allowance:
   with the quota absent the bound answers a stated fallback and the run still finishes.
5. **A measurement,
   interleaved.**
   One small suite (for example three files of `package/mvm/cli` that each take a second or more) run under a scope capped at 200 percent,
   with the old bound and the new one,
   alternating arms in the same round,
   each arm more than once.
   Report the wall-clock of each arm as a ratio to the other arm's,
   with its range,
   and the peak child count of each,
   and treat a difference smaller than the run-to-run spread as no difference (rule `QNB` of `AGENTS.md`).
6. **Say what a person sees.**
   What a run prints when it starts 32 children and what it prints when it starts two:
   if the bound is worth saying out loud (for example one `--verbose` line naming the allowance and where it was read),
   add it;
   otherwise say why not.

Do not lower a test's own timeouts to make a run pass,
and do not change a test file:
this task is the runner's bound alone,
and the neighbour cost beside `package/mvm/cli/src/cli-file-transfer.unit.test.ts` is a different round's,
whose brief sits beside this one.

## What the work has to meet

- **The control shown red first.**
  Rule `GFP` of `AGENTS.md` holds:
  a control proves nothing until it is shown to fail.
  The red is the peak child count above the allowance in a capped scope,
  or the fallback not taken when the quota is unreadable.
  Quote the failing output in your report.
- **The bound is the same answer in all three places**,
  and one function returns it:
  `rg` for `availableParallelism` afterwards must find it in one module,
  not three.
- **The decision is written down beside the value**:
  which interface the allowance comes from,
  what was measured,
  and what the fallback is when it cannot be read.
  Rule `LQM` of `AGENTS.md` is about shipped limits;
  the same discipline applies here:
  a number with a measurement beside it,
  never a bare constant.
- **Nothing is slower for a person.**
  A run on an uncapped machine must not start fewer children than the machine's processors:
  compare the peak child count and the wall-clock on an uncapped scope as a control in the other direction,
  so the change cannot pass by cutting the fanout everywhere.

Run once after your last change,
from your worktree's root,
each in a scope of its own as your rules require:

```sh
# run in the worktree root
mise run //package/monorepo-task/cli:lint
mise run //package/monorepo-task/cli:test:unit
```

and one capped run that exercises the new bound through the task that uses it,
for example `mise run //package/mvm/cli:test:unit -- src/list.unit.test.ts src/meta.unit.test.ts src/sizes.unit.test.ts` inside a scope with `CPUQuota=200%`,
whose peak child count is what the control asserts.
Do not run the repository's whole test aggregate,
and do not run any loop that repeats a suite dozens of times to make a rare failure common:
the ban in your rules is about exactly that,
and one arm of each kind,
run a few times,
is what the interleaved measurement asks for.

## How this package's code and tests are written

`.agents/skills/testing-practices/SKILL.md` holds how a test file in this repository is written;
read it before your first edit.
The task runner's own tests are beside it in `package/monorepo-task/cli/src` (`task-graph.unit.test.ts`,
`task-invocation.unit.test.ts`,
`task-file-validation.unit.test.ts`),
and how the root `task.ts` tasks are declared is in its own header comment.
The code that reads the allowance belongs beside the rest of the runner's logic,
in `package/monorepo-task/cli/src`,
not in `task.ts`.

## What your report must say

- what each interface answered in a capped scope and an uncapped one,
  with the commands and the numbers;
- the candidates,
  what each does when the allowance is unreadable,
  the ranking and the reason for every adjacent pair;
- the function you built,
  where it lives,
  and how all three places reach it;
- each control,
  red and then green,
  with the output of each;
- the interleaved measurement:
  each arm's wall-clock as a ratio to the other's,
  with its range,
  and each arm's peak child count;
- what the uncapped control answered,
  so the change did not pass by making everyone slower;
- the tasks you ran and what they answered,
  and what you did not verify,
  and why.
