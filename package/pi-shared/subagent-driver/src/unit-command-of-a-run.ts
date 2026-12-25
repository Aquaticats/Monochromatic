/**
 The unit one run is started as: the driver's own options, the caps the unit holds, and the environment that gives Pi its `PATH`.

 The unit is what bounds the driver itself. `--wall-seconds` bounds the run, and the unit's own `RuntimeMaxSec` bounds the driver
 with it, so a file system call or a named pipe that cannot be cancelled is ended by systemd rather than left hanging.

 A unit inherits nothing from the shell that started it: every variable the driver reads arrives as one `--setenv` word here.

 @module
 */

import {
  isAboveTheTaskTimeLimit,
} from './the-time-limit-of-one-task.ts';
import {
  DRIVER_OPTION_NAMES,
  optionWordsOf,
} from './run-settings-of-one-run.ts';
import { AGENT_WORK_SLICE, } from './agent-work-slice.ts';
import {
  MILLISECONDS_PER_SECOND,
  TEARDOWN_MILLISECONDS,
} from './driver-constants.ts';
import {
  type FileSystemOfARun,
  fileSystemPropertiesOf,
} from './file-system-of-a-run.ts';
import { OOM_POLICY_OF_A_UNIT, } from './oom-policy-of-a-unit.ts';
import { POOL_LIMITS_VARIABLE, } from './pool-limits.ts';
import { unitNameOfGiven, } from './running-pi-units.ts';
import { runtimeDirectoryTheManagerKeepsItsSocketIn, } from './the-user-manager-this-machine-has.ts';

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
 One option of a systemd user unit that belongs before the unit's properties, written in the order a recorded unit carries it.
 */
export type UnitLeadingOption = 'slice' | 'quiet' | 'wait' | 'unit' | 'collect' | 'expand';

/**
 The caps one systemd user unit carries.
 */
export type UnitLimits = {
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
   The weight the unit's input and output get against other units', when the unit carries one.
   */
  readonly ioWeight?: number;
};

/**
 Where one stream of a unit goes.
 */
export type UnitOutput = {
  /**
   How the unit opens the file: appended to or truncated.
   */
  readonly mode: 'append' | 'truncate';

  /**
   The file the stream goes to.
   */
  readonly file: string;
};

/**
 What one systemd user unit's words are built from.
 */
export type UnitWordsRequest = {
  /**
   The unit's name, as `systemd-run --unit=` takes it.
   */
  readonly unitName: string;

  /**
   Whether the unit is waited for by its caller, which adds `--wait`.
   */
  readonly wait?: boolean;

  /**
   The order the leading options are written in, for a unit whose recorded words are compared whole.
   */
  readonly optionOrder?: readonly UnitLeadingOption[];

  /**
   How long the unit may outlive its program, in seconds, when the unit bounds itself.
   */
  readonly runtimeMaxSeconds?: number;

  /**
   The caps the unit carries.
   */
  readonly limits: UnitLimits;

  /**
   Extra `--property=` words written after the caps, for a unit whose own properties its caller builds.
   */
  readonly extraProperties?: readonly string[];

  /**
   The OOM policy of the unit, when the unit carries one.
   */
  readonly oomPolicy?: string;

  /**
   What the unit may and may not write, which adds the run's mount properties.
   */
  readonly fileSystem?: FileSystemOfARun;

  /**
   The folder the unit works in, as a property or as systemd-run's own option.
   */
  readonly workingDirectory?: {
    readonly path: string;
    readonly style: 'property' | 'option';
  };

  /**
   Where the unit's standard output goes, when a file takes it.
   */
  readonly standardOutput?: UnitOutput;

  /**
   Where the unit's standard error goes: inherited, or to a file.
   */
  readonly standardError?: UnitOutput | 'inherit';

  /**
   Option words written after the unit's properties and before its environment, such as a wait and a pipe.
   */
  readonly optionsAfterProperties?: readonly string[];

  /**
   The `--setenv` words of a unit whose caller fixes them, replacing the `PATH`, `HOME`, pool limits and runtime directory words.
   */
  readonly setenvWords?: readonly string[];

  /**
   The `PATH` the unit's program gets.
   */
  readonly pathOfSession: string;

  /**
   The home folder the unit runs with.
   */
  readonly home: string;

  /**
   The pool limits the unit carries, when its caller set them.
   */
  readonly poolLimits?: string;

  /**
   The runtime directory the unit carries, when the manager's socket is in it.
   */
  readonly runtimeDirectory?: string;

  /**
   The node that runs the unit's program.
   */
  readonly node: string;

  /**
   The program's entry, when the program takes one.
   */
  readonly entry?: string;

  /**
   The words the program is given, after its entry.
   */
  readonly arguments: readonly string[];
};

/**
 What one unit's property words are built from.
 */
export type UnitPropertyRequest = Pick<
  UnitWordsRequest,
  | 'runtimeMaxSeconds'
    | 'limits'
    | 'extraProperties'
    | 'oomPolicy'
    | 'workingDirectory'
    | 'fileSystem'
    | 'standardOutput'
    | 'standardError'
  >;

/**
 Writes the property words of one systemd user unit: its bound, its caps and the properties its caller adds.

 @param request - the unit's bound, caps, mounts, streams and extra properties

 @returns one `--property=` word per property

 @example
 ```ts
 const words = unitPropertyWordsOf({ limits: { cpuPercent: 800, memory: '12G', taskCount: 3_000 }, },);
 ```
 */
export function unitPropertyWordsOf(request: UnitPropertyRequest,): readonly string[] {
  /**
   The caps the unit carries.
   */
  const { limits, } = request;
  /**
   The folder the unit works in, when it names one.
   */
  const { workingDirectory, } = request;
  /**
   Where standard output goes, when a file takes it.
   */
  const { standardOutput, } = request;
  /**
   Where standard error goes, when it is not inherited.
   */
  const { standardError, } = request;
  /**
   The standard error word, which inherits unless a file takes it.
   */
  const standardErrorWord = (standardError === undefined)
    ? undefined
    : ((standardError === 'inherit') ? 'inherit' : `${standardError.mode}:${standardError.file}`);
  return [
    ...((request.runtimeMaxSeconds === undefined) ? [] : [`--property=RuntimeMaxSec=${String(request.runtimeMaxSeconds,)}`,]),
    `--property=MemoryMax=${limits.memory}`,
    `--property=MemorySwapMax=${swapCapOf({ memory: limits.memory, },)}`,
    `--property=CPUQuota=${String(limits.cpuPercent,)}%`,
    `--property=TasksMax=${String(limits.taskCount,)}`,
    ...((limits.ioWeight === undefined) ? [] : [`--property=IOWeight=${String(limits.ioWeight,)}`,]),
    ...request.extraProperties ?? [],
    ...((request.oomPolicy === undefined) ? [] : [`--property=OOMPolicy=${request.oomPolicy}`,]),
    ...((workingDirectory?.style === 'property') ? [`--property=WorkingDirectory=${workingDirectory.path}`,] : []),
    ...((request.fileSystem === undefined) ? [] : fileSystemPropertiesOf(request.fileSystem,)),
    ...((standardOutput === undefined) ? [] : [`--property=StandardOutput=${standardOutput.mode}:${standardOutput.file}`,]),
    ...((standardErrorWord === undefined) ? [] : [`--property=StandardError=${standardErrorWord}`,]),
  ];
}

/**
 The leading options every unit of this package carries, in the order the launcher's and batch's units carry them.
 */
const DEFAULT_UNIT_OPTION_ORDER: readonly UnitLeadingOption[] = [
  'slice',
  'wait',
  'unit',
  'collect',
  'expand',
];

/**
 Writes the words of one systemd user unit: its common options, its caps, its stream and environment properties, and its program.

 @param request - the unit's name, order, caps, output, environment and program

 @returns the words after `systemd-run`

 @example
 ```ts
 const words = unitWordsOf({ unitName: 'pi-a.service', limits: { cpuPercent: 800, memory: '12G', taskCount: 3_000, ioWeight: 10 }, pathOfSession: '/bin', home: '~', node: '/bin/node', entry: '/pkg/src/drive-pi-subagent.ts', arguments: [], },);
 ```
 */
export function unitWordsOf(request: UnitWordsRequest,): readonly string[] {
  /**
   The leading options, in the order the unit's recorded words carry them.
   */
  const leading = request.optionOrder ?? DEFAULT_UNIT_OPTION_ORDER;
  /**
   Whether the unit is waited for, which is false for a unit that outlives its caller.
   */
  const wait = request.wait === true;
  /**
   The folder the unit works in, when it names one.
   */
  const { workingDirectory, } = request;
  /**
   The environment words of the unit: its caller's, or the run's PATH, HOME, pool limits and runtime directory.
   */
  const setenvWords = request.setenvWords ?? [
    `--setenv=PATH=${request.pathOfSession}`,
    `--setenv=HOME=${request.home}`,
    ...((request.poolLimits === undefined) ? [] : [`--setenv=${POOL_LIMITS_VARIABLE}=${request.poolLimits}`,]),
    ...((request.runtimeDirectory === undefined) ? [] : [`--setenv=XDG_RUNTIME_DIR=${request.runtimeDirectory}`,]),
  ];
  return [
    '--user',
    ...leading.flatMap(function optionWords(option,) {
      if (option === 'slice') {
        return [`--slice=${AGENT_WORK_SLICE}`,];
      }
      if (option === 'quiet') {
        return ['--quiet',];
      }
      if (option === 'wait') {
        return wait ? ['--wait',] : [];
      }
      if (option === 'unit') {
        return [`--unit=${request.unitName}`,];
      }
      if (option === 'collect') {
        return ['--collect',];
      }
      return ['--expand-environment=no',];
    },),
    ...unitPropertyWordsOf(request,),
    ...request.optionsAfterProperties ?? [],
    ...setenvWords,
    ...((workingDirectory?.style === 'option') ? [`--working-directory=${workingDirectory.path}`,] : []),
    request.node,
    ...((request.entry === undefined) ? [] : [request.entry]),
    ...request.arguments,
  ];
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
   The folder this machine's user manager keeps its own socket in, which a run's scopes need to reach that manager.

   A run started by this unit puts every command of its brief into a `systemd-run --user --scope` of its own, and a scope reaches
   the manager through this folder. Inheriting it from the manager's own environment works on a machine whose manager was started
   with it, and says nothing on a machine whose manager was not; named here, the unit carries the folder the launcher itself
   reached the manager through.
   */
  readonly runtimeDirectory?: string;

  /**
   How long the run may last, in seconds.
   */
  readonly wallSeconds: number;

  /**
   The `PATH` Pi's environment holds, which a unit does not inherit from the shell that started it.
   */
  readonly pathOfSession: string;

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
   Seconds before the wall clock ends that the driver's last-stretch steering message goes, when the caller named one.
   */
  readonly lastStretchSeconds?: number;

  /**
   Seconds before the wall clock ends that the driver keeps for the report, when the caller named one.
   */
  readonly reportReserveSeconds?: number;

  /**
   How many model turns the run may start.
   */
  readonly turnCap: number;

  /**
   The session file the run resumes, when it resumes one.
   */
  readonly session?: string;

  /**
   Whether the task time limit's exception was given for this run: a wall clock above the limit reaches the driver only with it.
   When absent the exception is read from the wall clock alone, as every call that does not name it did before.
   */
  readonly noEnforceTaskTimeLimit?: boolean;

  /**
   What the unit may and may not write: the checkout the launcher works in, kept read-only around the folders the run must
   write.
   */
  readonly fileSystem: FileSystemOfARun;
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
 const command = unitCommandOf({ runName: 'copy-route', cpuPercent: 800, memory: '12G', taskCount: 3_000, wallSeconds: 7_200, pathOfSession: '/bin', home: '~', node: '/bin/node', driverEntry: '/pkg/src/drive-pi-subagent.ts', runFolder: '/runs/copy-route-4', workingFolder: '/repo/.claude/worktrees/pi-copy-route', promptFile: '/runs/copy-route-prompt.md', scratchFolder: '~/temp/agent/copy-route-scratch', provider: 'neuralwatt', model: 'deepseek-v4.1-flash', idleSeconds: 120, turnCap: 400, fileSystem: { foldersAUnitCannotWrite: ['/repo'], foldersAUnitMustWrite: ['/repo/.claude/worktrees/pi-copy-route', '-/repo/.cache'], }, },);
 ```
 */
export function unitCommandOf(request: UnitCommandRequest,): {
  readonly command: string;
  readonly words: readonly string[];
} {
  return {
    command: 'systemd-run',
    words: unitWordsOf({
      unitName: unitNameOfGiven({ name: request.runName, },),
      wait: true,
      runtimeMaxSeconds: runtimeMaxSecondsOf({ wallSeconds: request.wallSeconds, },),
      limits: {
        cpuPercent: request.cpuPercent,
        memory: request.memory,
        taskCount: request.taskCount,
        ioWeight: UNIT_IO_WEIGHT,
      },
      oomPolicy: OOM_POLICY_OF_A_UNIT,
      fileSystem: request.fileSystem,
      pathOfSession: request.pathOfSession,
      home: request.home,
      ...((request.poolLimits === undefined) ? {} : { poolLimits: request.poolLimits, }),
      ...((request.runtimeDirectory === undefined) ? {} : { runtimeDirectory: request.runtimeDirectory, }),
      node: request.node,
      entry: request.driverEntry,
      arguments: optionWordsOf({
        names: DRIVER_OPTION_NAMES,
        values: {
          runFolder: request.runFolder,
          workingFolder: request.workingFolder,
          promptFile: request.promptFile,
          scratchFolder: request.scratchFolder,
          provider: request.provider,
          model: request.model,
          wallSeconds: request.wallSeconds,
          // The launcher has checked the caller's own limit. What passes the task's limit here is the time a slower pool was given for
          // the same task, or a run whose caller named the exception.
          noEnforceTaskTimeLimit: isAboveTheTaskTimeLimit(request.wallSeconds,)
            && (request.noEnforceTaskTimeLimit ?? true),
          idleSeconds: request.idleSeconds,
          ...((request.lastStretchSeconds === undefined) ? {} : { lastStretchSeconds: request.lastStretchSeconds, }),
          ...((request.reportReserveSeconds === undefined) ? {} : { reportReserveSeconds: request.reportReserveSeconds, }),
          turnCap: request.turnCap,
          ...((request.session === undefined) ? {} : { session: request.session, }),
        },
      },),
    },),
  };
}
/**
 The request to ask about a runtime directory with, which names one only when the launcher was given one.

 @param launcherRuntimeDirectory - the runtime directory the launcher itself was given

 @returns the request, with that folder when the launcher has one

 @example
 ```ts
 const request = withTheLaunchersRuntimeDirectory({ launcherRuntimeDirectory: '/run/user/1000', });
 ```
 */
function withTheLaunchersRuntimeDirectory({
  launcherRuntimeDirectory,
}: {
  /**
   The runtime directory the launcher itself was given.
   */
  readonly launcherRuntimeDirectory?: string;
},): { readonly runtimeDirectory?: string } {
  return ((launcherRuntimeDirectory === undefined) ? {} : { runtimeDirectory: launcherRuntimeDirectory, });
}

/**
 Builds the command that starts one run's unit, naming the launcher's runtime directory only when the manager's socket is in it.

 Why the question is asked here: a unit whose `XDG_RUNTIME_DIR` is not the manager's cannot start the scopes every brief on this
 machine asks a run for, so a launcher that was itself given a disposable runtime directory would break every run it starts. Where
 the socket is not in that folder the unit is given no runtime directory at all and inherits the manager's own, which is what a start
 did before this question existed.

 @param request - what the unit holds and runs, and the runtime directory the launcher itself was given

 @returns the program and its arguments, each kept whole

 @example
 ```ts
 const unit = await runUnitOf({ runName: 'copy-route', cpuPercent: 800, memory: '12G', taskCount: 3_000, wallSeconds: 7_200, pathOfSession: '/bin', home: '~', node: '/bin/node', driverEntry: '/pkg/src/drive-pi-subagent.ts', runFolder: '/runs/copy-route-4', workingFolder: '/repo/.claude/worktrees/pi-copy-route', promptFile: '/runs/copy-route-prompt.md', provider: 'neuralwatt', model: 'deepseek-v4.1-flash', idleSeconds: 120, turnCap: 400, fileSystem: { foldersAUnitCannotWrite: ['/repo'], foldersAUnitMustWrite: ['/repo/.claude/worktrees/pi-copy-route', '-/repo/.cache'], }, launcherRuntimeDirectory: '/run/user/1000', });
 ```
 */
export async function runUnitOf(request: UnitCommandRequest & {
  /**
   The runtime directory the launcher itself was given, which is named in the unit only when the manager's socket is in it.
   */
  readonly launcherRuntimeDirectory?: string;
},): Promise<{
  readonly command: string;
  readonly words: readonly string[];
}> {
  /**
   What this machine's manager keeps its socket in, as far as this launcher can see.
   */
  const runtime: { readonly runtimeDirectory?: string } = await runtimeDirectoryTheManagerKeepsItsSocketIn(withTheLaunchersRuntimeDirectory(request,),);
  return unitCommandOf({
    ...request,
    ...runtime,
  },);
}
