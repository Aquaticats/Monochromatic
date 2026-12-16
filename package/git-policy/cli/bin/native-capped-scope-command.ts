/**
 One command under its own capped systemd user scope, with a deadline that really ends it.

 This is what the package's check runner needs and what the coordinator's scratch script did with a bare `systemd-run
 --user --scope`: the work of a check is heavy, so the control group bounds its threads, memory, tasks and disk weight
 (`AGENTS.md`, rules `RXI` and `RXS`), and nothing here may wait forever, so a command still running at its deadline is
 killed rather than waited on.

 A scope started with `--scope` runs the command as a child of `systemd-run`, so killing that client leaves the command
 running under systemd. The scope therefore carries a name of its own and the deadline ends it by that name, which was
 measured on this host on 2026-11-11: `systemctl --user kill --signal=SIGKILL --kill-whom=all <name>.scope` turned an
 active `sleep 40` scope inactive, and `stop` on an unloaded scope answered "Unit ... not loaded." with status 5.
 */
import { randomUUID } from 'node:crypto';

import { systemdRunProgram } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/constants.ts';

import {
  SCOPE_NOT_READ,
  type ScopeAccountingRead,
  checkScopeCgroupPath,
  checkScopeSlice,
  readScopeAccounting,
} from './native-check-scope-accounting.ts';
import {
  type ScopeLeftoverProcess,
  leftoverProcessesOf,
  waitForLeftoversGone,
} from './native-check-scope-leftover-processes.ts';
import {
  checkScopePollMilliseconds,
  watchScopeAccounting,
} from './native-check-scope-watch-accounting.ts';
import {
  maximumUnitIoWeight,
  textCapProblem,
  wholeCapProblem,
} from './native-gate-caps.ts';
import { NativeGateError } from './native-gate-error.ts';
import { runGateCommand } from './native-gate-run.ts';
import { startScopeClient } from './native-check-scope-program-exit.ts';

/**
 Prefix of every scope name a check carries, so `systemctl --user list-units 'gpc-check-*'` finds what is left of a run.
 */
export const checkScopeNamePrefix = 'gpc-check';

/**
 The program that ends a scope by name, which killing the client alone does not do.
 */
export const systemctlProgram = 'systemctl';

/**
 Milliseconds a stop of one scope is given, which was milliseconds on this host and is bounded so a busy manager cannot
 hold the runner.
 */
const scopeStopDeadlineMilliseconds = 60_000;

/**
 The caps of one check's scope: what its control group may use.

 The container's process limit is absent on purpose: a check starts no container, so its own `TasksMax` is the bound.
 */
export type ScopeCaps = {
  /**
   `CPUQuota` of the scope, as systemd reads it.
   */
  readonly unitCpuQuota: string;
  /**
   `MemoryMax` of the scope, as systemd reads it.
   */
  readonly unitMemoryMax: string;
  /**
   `TasksMax` of the scope, in tasks, which a control group counts as threads and processes together.
   */
  readonly unitTasksMax: number;
  /**
   `IOWeight` of the scope, from one to ten.
   */
  readonly unitIoWeight: number;
};

/**
 The caps every check's scope carries: what its control group may use, sized from the checks' own readings.

 Measured twice on this host, one scope per run with a task bound and a memory bound no run met, reading that scope's
 `pids.peak`, `memory.peak` and `cpu.stat` while it ran. The readings of 2026-11-27 (a 8192 task bound and 16G, host load
 average 12.7 to 25.5, other sessions building): `//package/git-policy/cli:test:unit` peaked at 434 to 463 tasks and
 1,820.6 to 2,218.8 MiB, using 70.4 to 76.9 s of CPU time; `lint:types` at 33 to 39 tasks and 401.4 to 416.7 MiB;
 `lint:oxlint` at 62 to 89 tasks and 810.3 to 1,016.0 MiB.

 The readings of 2026-11-30, taken again because the package had grown from 63 to 101 unit test files, in the same shape
 (a 8192 task bound and 16G, host load average 13.7 to 19.3, `nproc` 4, two rounds with the arms' order reversed and the
 run's own log kept): `test:unit` peaked at 506 to 541 tasks and 2,393.8 to 2,519.3 MiB, using 99.3 to 110.3 s of CPU
 time in 125.8 to 145.0 s; `lint:types` at 33 to 54 tasks and 402.7 to 465.7 MiB; `lint:oxlint` at 62 to 90 tasks and
 872.6 to 1,117.7 MiB. So the suite's peak memory rose 13.5 per cent and its peak tasks 16.8 per cent in three days,
 while the type check and the lint stayed where they were.

 `TasksMax` 1024 is 1.89 times the highest task peak measured (541) and 483 tasks above it. The value every earlier run
 carried was 400, below the peak the suite reaches, so a loaded host turned the bound into six test failures (issue 6605).

 `MemoryMax` 5G is 5,120 MiB, 2.03 times the highest peak charged (2,519.3 MiB on 2026-11-30) and 2,601 MiB above it. It
 was 4G, 1.85 times the 2,218.8 MiB the suite charged on 2026-11-27, which left 1.58 GiB of room once the package grew by
 38 test files; the margin is kept above twice the measured peak because a bound met turns a legitimate peak into a
 memory kill that reads like a failing test.

 `CPUQuota` 800% is the quota at which these checks finish in the time their work takes. At the 200% every earlier run
 carried, the round of 2026-11-27 measured the unit suite at 2.66 to 2.79 times the wall time of its 800% runs (37.81,
 39.06 and 38.27 s against 14.23, 14.46 and 13.72 s), the type check at 2.6 to 3.4 times (3.46 to 4.42 s against 1.31 to
 1.35 s) and the lint at 1.4 to 2.4 times; the suite's tasks waited 8.77 to 9.19 times as long for the 200% quota as they
 ran, against 1.35 to 1.59 at 800%. The round of 2026-11-30 measured the same two arms on a host whose load average was
 13.7 to 19.3: the suite 126.1 and 125.8 s at 800% against 145.0 and 143.2 s at 200% (1.14 to 1.15 times), the type check
 3.53 and 1.72 s against 6.01 and 5.35 s (1.70 to 3.11 times), and the lint 23.32 and 9.99 s against 17.93 and 14.23 s,
 which is the 200% arm faster than the 800% one. The same quota's two rounds differed by 2.3 times for the lint, so the
 spread inside one arm is larger than the difference between the arms on that host: those timings size nothing, and the
 value stays the one the 2026-11-27 readings sized. The gate these checks run beside caps its own unit at 1000% and its
 suite container at four CPUs, and 800% is a ceiling these checks reach in bursts rather than a reservation: their measured
 average use at 800% was 4.98 to 5.13 threads on 2026-11-27 and 6.8 threads on 2026-11-30.

 `IOWeight` 1 is the lowest disk weight every other capped unit of the repository uses (rule `RXS`); the scratch script's
 30 is above what a per-command control group may carry.
 */
export const defaultCheckScopeCaps: ScopeCaps = {
  unitCpuQuota: '800%',
  unitMemoryMax: '5G',
  unitTasksMax: 1_024,
  unitIoWeight: 1,
};

/**
 Why one scope's caps cannot be used, one line each, empty when they can.

 Checked before anything starts, because a cap systemd cannot read fails the start with a message about a property rather
 than about the check.

 @param caps - the caps to check

 @returns one line per refusal, in the order the options are listed

 @example
 ```ts
 scopeCapsProblems({ caps: defaultCheckScopeCaps });
 ```
 */
export function scopeCapsProblems({ caps }: { readonly caps: ScopeCaps; }): readonly string[] {
  return [
    ...textCapProblem({
      value: caps.unitCpuQuota,
      name: '--unit-cpu-quota',
    }),
    ...textCapProblem({
      value: caps.unitMemoryMax,
      name: '--unit-memory-max',
    }),
    ...wholeCapProblem({
      value: caps.unitTasksMax,
      name: '--unit-tasks-max',
    }),
    ...(caps.unitIoWeight > maximumUnitIoWeight
      ? [`--unit-io-weight ${String(caps.unitIoWeight)} is above ${String(maximumUnitIoWeight)}, the highest disk weight a per-command control group may carry (rule RXS).`]
      : wholeCapProblem({
        value: caps.unitIoWeight,
        name: '--unit-io-weight',
      })),
  ];
}

/**
 Refuse caps systemd could not read, before anything starts.

 @param caps - the caps the caller asked for

 @returns the caps, unchanged

 @throws NativeGateError when a cap is not a value systemd reads, naming every unusable one

 @example
 ```ts
 const caps = checkedScopeCaps({ caps: defaultCheckScopeCaps });
 ```
 */
export function checkedScopeCaps({ caps }: { readonly caps: ScopeCaps; }): ScopeCaps {
  /**
   Every reason the caps are unusable.
   */
  const problems = scopeCapsProblems({ caps, });
  if (problems.length > 0)
    throw new NativeGateError(`the check scope's caps cannot be used: ${problems.join('\n')}`);
  return caps;
}

/**
 The identity one run gives its scope names, which keeps them apart from another run's.

 A stamp alone is second-precise, so two runs of one check started in the same second asked the manager for the same unit
 name; while the first scope was active the manager refused the second run's start, which ended that check with status 2
 without running it. This token is a UUID without hyphens, 122 random bits: two runs drawing the same token is not a
 realistic event, which is the same reason the planted-controls launcher names its units by a launch token
 (`native-planted-parallel.ts`).

 @returns the token a run puts in every scope name it makes

 @example
 ```ts
 runTokenOfScopes();
 ```
 */
export function runTokenOfScopes(): string {
  return randomUUID()
    .replaceAll(
    '-',
    '',
    );
}

/**
 The name of one check's scope.

 @param label - what the check covers, in lowercase letters, digits and hyphens

 @param stamp - the moment the run started, from `localStamp`

 @param runToken - the identity of the run the scope belongs to, from {@link runTokenOfScopes}

 @returns the scope's name, without the `.scope` suffix

 @example
 ```ts
 checkScopeName({ label: 'git-policy-cli-test-unit', stamp: '20261111T133700-0500', runToken: 'a1b2c3d4' });
 ```
 */
export function checkScopeName({
  label,
  stamp,
  runToken,
}: {
  readonly label: string;
  readonly stamp: string;
  readonly runToken: string;
}): string {
  return `${checkScopeNamePrefix}-${label}-${stamp}-${runToken}`;
}

/**
 The arguments after the `systemd-run` program name that start one capped scope.

 `--quiet` keeps systemd's own "Running scope as unit" line out of the check's output, which a person reads as the check's
 own answer. The slice is named rather than left to systemd's default, so the path this runner reads the scope's
 counters from (`bin/native-check-scope-accounting.ts`) is the path the scope is put in; measured on this host on
 2026-11-27, a scope that named no slice landed in `app.slice`, which is what {@link checkScopeSlice} states.

 `--expand-environment=no` keeps the manager from reading a `${NAME}`, a whole `$NAME` or a `$$` in the program or in
 any of its arguments, so a check that is given one of them runs the text it was given (`doc/troubleshooting/systemd-run-expands-dollar-brace-in-the-command-it-is-given.md`).

 @param name - the scope's name

 @param caps - its caps

 @param program - the command to run

 @param args - its arguments, each kept whole so no shell reads one

 @returns the complete argument array

 @example
 ```ts
 scopeArguments({ name: 'gpc-check-a-20261111T133700-0500', caps: defaultCheckScopeCaps, program: 'mise', args: ['run', 'x'] });
 ```
 */
export function scopeArguments({
  name,
  caps,
  program,
  args,
}: {
  readonly name: string;
  readonly caps: ScopeCaps;
  readonly program: string;
  readonly args: readonly string[];
}): readonly string[] {
  return [
    '--user',
    '--scope',
    '--quiet',
    '--expand-environment=no',
    `--slice=${checkScopeSlice}`,
    `--unit=${name}`,
    `--property=CPUQuota=${caps.unitCpuQuota}`,
    `--property=MemoryMax=${caps.unitMemoryMax}`,
    `--property=TasksMax=${String(caps.unitTasksMax)}`,
    `--property=IOWeight=${String(caps.unitIoWeight)}`,
    '--',
    program,
    ...args,
  ];
}

/**
 How one command in its own scope ended, and what that scope counted while it ran.
 */
export type ScopeOutcome = {
  /**
   Status the command exited with, or minus one when it never ran to an exit.
   */
  readonly status: number;
  /**
   What it printed on standard output.
   */
  readonly stdout: string;
  /**
   What it printed on standard error.
   */
  readonly stderr: string;
  /**
   Whether its deadline ended it instead of it ending by itself.
   */
  readonly timedOut: boolean;
  /**
   How long the scope ran the command, from the moment `systemd-run` was started to the moment it answered.
   */
  readonly elapsedMilliseconds: number;
  /**
   The last figures read from the scope while it ran, or {@link SCOPE_NOT_READ} when its control group was never there to
   read.
   */
  readonly accounting: ScopeAccountingRead;
  /**
   What the check left in its scope once its command ended, which the runner ended by the scope's name: empty when it
   left nothing.
   */
  readonly leftoverProcesses: readonly ScopeLeftoverProcess[];
};

/**
 What one attempt to end a scope found.
 */
export type ScopeStop = {
  /**
   Whether nothing of the scope is left: the manager ended it, or it knew no such unit, which is a scope already over.
   */
  readonly ended: boolean;
  /**
   What the manager answered, which a stop that did nothing carries into the refusal.
   */
  readonly detail: string;
};

/**
 The exit status `systemctl` uses for a unit it does not know, which is a scope that is already over and not a failure.
 */
const unitNotLoadedStatus = 5;

/**
 Ends one scope and everything in it by the name it was started with.

 A scope the manager no longer knows is already over, which is not a failure: the client is asked about and nothing waits
 on the answer.

 @param name - the scope's name, without its `.scope` suffix

 @param program - the `systemctl` to run, which a test replaces with a stand-in

 @param environment - its environment, which defaults to this process's

 @returns whether nothing of the scope is left, and what the manager answered

 @example
 ```ts
 await endCappedScope({ name: 'gpc-check-a-20261111T133700-0500' });
 ```
 */
export async function endCappedScope({
  name,
  program = systemctlProgram,
  environment = process.env,
}: {
  readonly name: string;
  readonly program?: string;
  readonly environment?: NodeJS.ProcessEnv;
}): Promise<ScopeStop> {
  /**
   What the manager answered.
   */
  const ended = await runGateCommand({
    program,
    args: [
      '--user',
      'kill',
      '--signal=SIGKILL',
      '--kill-whom=all',
      `${name}.scope`,
    ],
    deadlineMilliseconds: scopeStopDeadlineMilliseconds,
    environment,
  });
  /**
   What the manager printed, which a stop that did nothing carries.
   */
  const printed = `${ended.stderr}\n${ended.stdout}`.trim();
  return {
    ended: (ended.status === 0) || (ended.status === unitNotLoadedStatus),
    detail: ended.timedOut
      ? `${program} --user kill did not answer within ${String(scopeStopDeadlineMilliseconds)} ms`
      : printed,
  };
}

/**
 Runs one command in its own capped scope and reports how it ended and what that scope counted, ending whatever the check
 left in its scope when its command ends and ending the scope when its deadline passes.

 The scope's counters are read while it runs (`bin/native-check-scope-accounting.ts`), because a scope takes its control
 group with it: what a caller reads after the command ended is the last sample taken before that. A check refused a fork
 or killed for memory therefore answers with the reading that names it, and `bin/native-ts-checks.ts` says so beside the
 check's own result. A check's command ending is the client's own exit, not its streams closing, so a child the check
 left cannot hold the runner until the deadline; the processes left in the scope are read before the scope is ended, so
 the check's result can name them.

 @param name - the scope's name

 @param caps - its caps

 @param program - the command to run

 @param args - its arguments

 @param deadlineMilliseconds - how long it may run before its scope is ended

 @param workingDirectory - where it runs, which defaults to this process's directory

 @param environment - its environment, which defaults to this process's

 @param scopeProgram - the `systemd-run` to start, which a test replaces with a stand-in

 @param stopProgram - the `systemctl` that ends the scope, which a test replaces with a stand-in

 @param scopeRoot - the cgroup hierarchy's root, which a test points at a fixture tree

 @param pollMilliseconds - how long between two reads of the scope, which a test shortens

 @returns its status, its output, whether the deadline ended it, how long it ran, what its scope counted and what it
   left in its scope

 @example
 ```ts
 await runInCappedScope({ name, caps: defaultCheckScopeCaps, program: 'mise', args: ['run', 'x'], deadlineMilliseconds: 60_000 });
 ```
 */
export async function runInCappedScope({
  name,
  caps,
  program,
  args,
  deadlineMilliseconds,
  workingDirectory = process.cwd(),
  environment = process.env,
  scopeProgram = systemdRunProgram,
  stopProgram = systemctlProgram,
  scopeRoot,
  pollMilliseconds = checkScopePollMilliseconds,
}: {
  readonly name: string;
  readonly caps: ScopeCaps;
  readonly program: string;
  readonly args: readonly string[];
  readonly deadlineMilliseconds: number;
  readonly workingDirectory?: string;
  readonly environment?: NodeJS.ProcessEnv;
  readonly scopeProgram?: string;
  readonly stopProgram?: string;
  readonly scopeRoot?: string;
  readonly pollMilliseconds?: number;
}): Promise<ScopeOutcome> {
  /**
   The control group this check's scope takes, which its counters are read from while it runs.
   */
  const cgroupPath = checkScopeCgroupPath({
    name,
    ...(scopeRoot === undefined ? {} : { root: scopeRoot, }),
  });
  /**
   The watch of this check's scope, which reads its counters once an interval while it runs.
   */
  await using watch = watchScopeAccounting({
    cgroupPath,
    intervalMilliseconds: pollMilliseconds,
  });
  /**
   When the scope was asked for, which is what the check's wall time is counted from.
   */
  const startedAt = performance.now();
  /**
   The scope's client, watched until the check's own command has ended or its deadline has stopped the client.
   */
  const exited = await startScopeClient({
    program: scopeProgram,
    args: scopeArguments({
      name,
      caps,
      program,
      args,
    }),
    deadlineMilliseconds,
    environment,
    workingDirectory,
  });
  /**
   How long the scope held the command, which a check held at its CPU quota is reported by.
   */
  const elapsedMilliseconds = performance.now() - startedAt;
  /**
   The processes the scope still holds once the check's command ended or its deadline passed.
   */
  const leftoverProcesses = await leftoverProcessesOf({ cgroupPath, },);
  if (exited.timedOut || (leftoverProcesses.length > 0)) {
    // A scope still holds processes after its check's command ended, or its deadline stopped the client while the check
    // runs on: the scope is ended by the name it carries, and nothing outside it is signalled.
    /**
     What ending the scope found.
     */
    const stop = await endCappedScope({
      name,
      program: stopProgram,
      environment,
    });
    if (!stop.ended) {
      /**
       What the manager printed, or that it printed nothing.
       */
      const detail = stop.detail === '' ? 'the manager printed nothing' : stop.detail;
      throw new NativeGateError(exited.timedOut
        ? `the check ${name} ran past its deadline and its scope could not be ended, so what it started may still run: ${detail}`
        : `the check ${name} left a process in its scope and that scope could not be ended, so what it started may still run: ${detail}`);
    }
    // A stop asks the manager to signal every process in the scope, and the kernel may not have removed them all by the
    // time the manager answers, so the runner waits until the scope lists none before it answers for the check.
    /**
     What the scope still held when the wait for it to empty passed.
     */
    const stillThere = await waitForLeftoversGone({
      cgroupPath,
      deadlineMilliseconds: scopeStopDeadlineMilliseconds,
    },);
    if (stillThere.length > 0)
      throw new NativeGateError(`the check ${name} had ended and its scope was ended, but ${String(stillThere.length)} process${stillThere.length === 1 ? '' : 'es'} of the scope were still there ${String(scopeStopDeadlineMilliseconds)} ms later: ${stillThere.map(function labelOf(process) {
        return process.program;
      },)
        .join(', ')}`);
  }
  // The check's descendants are gone by now, so its streams reach their end; a process outside the scope holding them
  // cannot hold the runner past the grace its own stopped commands carry.
  /**
   What the scope's command printed, once its streams closed.
   */
  const output = await exited.output();
  await watch.stop();
  // A scope still exists for a moment after its command ends, so this last look keeps the final counters when it is
  // there and leaves the last sample taken while it ran when it is not. The kernel removes the group a file at a time as
  // it goes, so this look answers a part of the group as readily as the whole of it: what it answers replaces the last
  // reading only when it answers every part of that one.
  /**
   What the scope's control group answered once its command had ended.
   */
  const lastLook = await readScopeAccounting({
    cgroupPath,
    replaces: watch.lastRead(),
  },);
  /**
   The reading this outcome carries: the last look when the scope was still there, and the last sample taken while it
   ran otherwise.
   */
  const accounting = lastLook === SCOPE_NOT_READ ? watch.lastRead() : lastLook;
  return {
    status: exited.status,
    stdout: output.stdout,
    stderr: output.stderr,
    timedOut: exited.timedOut,
    elapsedMilliseconds,
    accounting,
    leftoverProcesses,
  };
}

/**
 Exit status of a run whose checks did not all pass, kept apart from the exit status of a refusal so a coordinator tells a
 failing check from a command line it typed wrongly.
 */
export const checkFailedExitCode = 2;
