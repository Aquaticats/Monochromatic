/**
 The unit one run is started as: the driver's own options, the caps the unit holds, and the environment that gives Pi its `PATH`.

 The unit is what bounds the driver itself. `--wall-seconds` bounds the run, and the unit's own `RuntimeMaxSec` bounds the driver
 with it, so a file system call or a named pipe that cannot be cancelled is ended by systemd rather than left hanging.

 A unit inherits nothing from the shell that started it: every variable the driver reads arrives as one `--setenv` word here.

 @module
 */

import { AGENT_WORK_SLICE, } from './agent-work-slice.ts';
import {
  MILLISECONDS_PER_SECOND,
  TEARDOWN_MILLISECONDS,
} from './driver-constants.ts';
import { OOM_POLICY_OF_A_UNIT, } from './oom-policy-of-a-unit.ts';
import { POOL_LIMITS_VARIABLE, } from './pool-limits.ts';
import { unitNameOfGiven, } from './running-pi-units.ts';

/**
 How long the unit may outlive the run's own wall clock, in seconds: the driver's own teardown after the wall clock, which
 `TEARDOWN_MILLISECONDS` bounds at 35 seconds, plus the same 35 seconds again for a loaded host.

 This is what ends a driver that cannot get past a file system call or a named pipe after it has written its summary, so it is
 the one bound nothing inside the driver reaches. The scratch launcher wrote 300 seconds here without saying where it came from;
 every stage the driver itself waits for is bounded, so its teardown cannot run past what it was given.
 */
export const UNIT_GRACE_SECONDS: number = 2 * Math.ceil(TEARDOWN_MILLISECONDS / MILLISECONDS_PER_SECOND);

/**
 The weight the unit's input and output get against other units', which is what the scratch launcher gave every run it started.
 */
export const UNIT_IO_WEIGHT = 10;

/**
 The swap the unit may hold, in the same words as the memory value it was given.

 A memory cap with no swap cap is no cap: what a runaway child takes above `MemoryMax` goes to swap, and on 2026-12-08 at 13:39
 two rounds' units capped at 8 GiB were killed whole by `systemd-oomd`. What each held is its own line: the user manager's closing
 line prints `8G memory peak, 90G memory swap peak` for one unit and `8G memory peak, 77.4G memory swap peak` for the other
 (`journalctl --user --output=cat --since "2026-12-08 13:30" --until "2026-12-08 13:45"`), and the daemon's lines name the
 machine's totals as 66,219,859,968 bytes of memory, which is 61.7 GiB, and 203,658,616,832 bytes of swap, which is 189.7 GiB
 (`oomd.conf(5)`, `SwapUsedLimit=`; every line is quoted in
 `doc/troubleshooting/systemd-oomd-kills-a-whole-unit-that-swaps-past-its-memory-cap.md`). The same moment's fifteen healthy
 rounds' units held 0.0 to 0.3 GiB of swap each, and one unit at its 8 GiB memory cap held 2.9 GiB.

 So the cap is the unit's own memory value, and the unit's whole allowance is twice the value its request already carries: no second
 number exists for a caller to keep in step, and a run given more memory gets more swap with it. A cap of zero is wrong on this
 machine: every one of those healthy units held some swap, so the kernel's own reclaim of an idle round's pages would charge a page a
 cap of zero refuses and kill a round that did nothing.

 @param memory - the memory the unit may hold, as systemd writes a size

 @returns the swap the unit may hold, in the same words

 @example
 ```ts
 const swap = swapCapOf({ memory: '8G', },);
 ```
 */
export function swapCapOf({ memory, }: { readonly memory: string },): string {
  return memory;
}

/**
 What starting one run's unit needs.
 */
export type UnitCommandRequest = {
  /**
   The run's name, which names the unit.
   */
  readonly runName: string;

  /**
   The processor share the unit gets, in percent.
   */
  readonly cpuPercent: number;

  /**
   The memory the unit may hold, as systemd writes a size.
   */
  readonly memory: string;

  /**
   The number of tasks the unit may hold.
   */
  readonly taskCount: number;

  /**
   How long the run may last, in seconds.
   */
  readonly wallSeconds: number;

  /**
   The `PATH` Pi's environment holds, which a unit does not inherit from the shell that started it.
   */
  readonly pathOfMiseEnvironment: string;

  /**
   The home folder Pi's environment names.
   */
  readonly home: string;

  /**
   The pool limits `PI_RUNS_POOL_LIMITS` holds, when the caller set it, so a pool this command reopened for one run is open for
   the driver inside the unit too. The driver reads the variable again when it makes its own pool decision, and a unit that did
   not carry it would refuse the run this command just let through.
   */
  readonly poolLimits?: string;

  /**
   The node that runs the driver.
   */
  readonly node: string;

  /**
   The driver's entry.
   */
  readonly driverEntry: string;

  /**
   Where the driver writes this run.
   */
  readonly runFolder: string;

  /**
   Where Pi works.
   */
  readonly workingFolder: string;

  /**
   The first prompt.
   */
  readonly promptFile: string;

  /**
   The run's scratch folder, which the launcher made and whose path the driver puts above the first prompt's own text.

   Every run a launcher starts is given one, so it is required here rather than carried as an option a caller may leave out: a unit
   that named no folder would start a run whose work lands where its launcher's clearing never looks.
   */
  readonly scratchFolder: string;

  /**
   The provider the run asks for.
   */
  readonly provider: string;

  /**
   The model the run asks for.
   */
  readonly model: string;

  /**
   Seconds the driver stays up for a steering message after Pi comes to rest.
   */
  readonly idleSeconds: number;

  /**
   How many model turns the run may start.
   */
  readonly turnCap: number;

  /**
   The session file the run resumes, when it resumes one.
   */
  readonly session?: string;
};

/**
 Says how long a run's unit may last: its own wall clock, plus what the driver needs to put the run away after it.

 @param wallSeconds - how long the run may last, in seconds

 @returns how long the unit may last, in seconds

 @example
 ```ts
 const runtimeMax = runtimeMaxSecondsOf({ wallSeconds: 7_200, },);
 ```
 */
export function runtimeMaxSecondsOf({ wallSeconds, }: { readonly wallSeconds: number },): number {
  return wallSeconds + UNIT_GRACE_SECONDS;
}

/**
 Builds the command that starts one run's unit.

 `--expand-environment=no` keeps the manager from reading a `${NAME}`, a whole `$NAME` or a `$$` in a run folder,
 a session path or any other value, so the driver receives the paths it was given (`doc/troubleshooting/systemd-run-expands-dollar-brace-in-the-command-it-is-given.md`).

 @param request - what the unit holds and runs

 @returns the program and its arguments, each kept whole

 @example
 ```ts
 const command = unitCommandOf({ runName: 'copy-route', cpuPercent: 800, memory: '12G', taskCount: 3_000, wallSeconds: 7_200, pathOfMiseEnvironment: '/bin', home: '/home/a', node: '/bin/node', driverEntry: '/pkg/src/drive-pi-subagent.ts', runFolder: '/runs/copy-route-4', workingFolder: '/repo/.claude/worktrees/pi-copy-route', promptFile: '/runs/copy-route-prompt.md', scratchFolder: '/home/a/temp/agent/copy-route-scratch', provider: 'neuralwatt', model: 'deepseek-v4.1-flash', idleSeconds: 120, turnCap: 400, },);
 ```
 */
export function unitCommandOf(request: UnitCommandRequest,): {
  readonly command: string;
  readonly words: readonly string[];
} {
  return {
    command: 'systemd-run',
    words: [
      '--user',
      `--slice=${AGENT_WORK_SLICE}`,
      '--wait',
      `--unit=${unitNameOfGiven({ name: request.runName, },)}`,
      '--collect',
      '--expand-environment=no',
      `--property=RuntimeMaxSec=${String(runtimeMaxSecondsOf({ wallSeconds: request.wallSeconds, },),)}`,
      `--property=MemoryMax=${request.memory}`,
      `--property=MemorySwapMax=${swapCapOf({ memory: request.memory, },)}`,
      `--property=CPUQuota=${String(request.cpuPercent,)}%`,
      `--property=TasksMax=${String(request.taskCount,)}`,
      `--property=IOWeight=${String(UNIT_IO_WEIGHT,)}`,
      `--property=OOMPolicy=${OOM_POLICY_OF_A_UNIT}`,
      `--setenv=PATH=${request.pathOfMiseEnvironment}`,
      `--setenv=HOME=${request.home}`,
      ...((request.poolLimits === undefined) ? [] : [`--setenv=${POOL_LIMITS_VARIABLE}=${request.poolLimits}`,]),
      request.node,
      request.driverEntry,
      `--run-folder=${request.runFolder}`,
      `--working-folder=${request.workingFolder}`,
      `--prompt-file=${request.promptFile}`,
      `--scratch-folder=${request.scratchFolder}`,
      `--provider=${request.provider}`,
      `--model=${request.model}`,
      `--wall-seconds=${String(request.wallSeconds,)}`,
      `--idle-seconds=${String(request.idleSeconds,)}`,
      `--turn-cap=${String(request.turnCap,)}`,
      ...((request.session === undefined) ? [] : [`--session=${request.session}`,]),
    ],
  };
}
