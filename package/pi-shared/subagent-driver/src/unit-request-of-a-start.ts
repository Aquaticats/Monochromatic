/**
 The request one run's unit is built from: the caps and the model, the folders the run reads and writes, the node and the driver's
 own entry point a mise environment gives this package, and what the environment holds that the unit inherits only as a word.

 Split out of `start-pi-run-in-a-worktree.ts` so that file stays one screen long, and because the questions the launcher asks the
 mise environment and this package's own built entries are the whole of what this module does.

 @module
 */

import { env, } from 'node:process';
import { POOL_LIMITS_VARIABLE, } from './pool-limits.ts';
import { requiredOutputOf, } from './required-output-of-a-command.ts';
import type { RunCommand, } from './run-command.ts';
import { siblingCommandEntry, } from './sibling-command-entry.ts';
import type { UnitCommandRequest, } from './unit-command-of-a-run.ts';

/**
 What building one start's unit request needs.
 */
export type RequestOfAStart = {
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
   The `PATH` every unit of this run gets, with the run's own `podman` first.
   */
  readonly pathOfMiseEnvironment: string;

  /**
   The checkout the launcher works in, whose mise environment answers which node runs the driver.
   */
  readonly checkoutFolder: string;

  /**
   Where the driver writes this run.
   */
  readonly runFolder: string;

  /**
   Where Pi works.
   */
  readonly workingFolder: string;

  /**
   The run's first prompt.
   */
  readonly promptFile: string;

  /**
   The run's scratch folder under `${HOME}/temp/agent`.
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
   What the unit may and may not write: the checkout kept read-only around the folders the run must write.
   */
  readonly fileSystem: UnitCommandRequest['fileSystem'];

  /**
   The session file the run resumes, when it resumes one.
   */
  readonly session?: string;

  /**
   How one command is run, which the questions about the mise environment are asked through.
   */
  readonly run: RunCommand;
};

/**
 Builds the request one run's unit is started with, asking the mise environment for the node and this package's own built entries
 for the driver.

 @param request - the run's caps, model, folders, what the unit may write and the environment it is built in

 @returns the request `runUnitOf` turns into one unit's command

 @throws the error the mise question or the entry lookup gives, such as a missing node

 @example
 ```ts
 const request = await unitRequestOfAStart({ runName: 'copy-route', cpuPercent: 800, memory: '12G', taskCount: 3_000, wallSeconds: 7_200, pathOfMiseEnvironment: '/bin', checkoutFolder: '/repo', runFolder: '/runs/copy-route-4', workingFolder: '/repo/.claude/worktrees/pi-copy-route', promptFile: '/runs/copy-route-prompt.md', scratchFolder: '/home/a/temp/agent/copy-route-scratch', provider: 'neuralwatt', model: 'deepseek-v4.1-flash', idleSeconds: 120, turnCap: 400, fileSystem: { foldersAUnitCannotWrite: ['/repo',], foldersAUnitMustWrite: ['/repo/.claude/worktrees/pi-copy-route',], }, run: runCommandWithChildProcess, });
 ```
 */
export async function unitRequestOfAStart(request: RequestOfAStart,): Promise<UnitCommandRequest & {
  /**
   The runtime directory the launcher itself was given, which the unit carries only when the manager's socket is in it.
   */
  readonly launcherRuntimeDirectory?: string;
}> {
  /**
   The `PI_RUNS_POOL_LIMITS` the launcher itself was given, when it was given one.
   */
  const poolLimits = env[POOL_LIMITS_VARIABLE];
  /**
   The runtime directory the launcher itself was given, when it has one.
   */
  const launcherRuntimeDirectory = env.XDG_RUNTIME_DIR;
  return {
    runName: request.runName,
    cpuPercent: request.cpuPercent,
    memory: request.memory,
    taskCount: request.taskCount,
    wallSeconds: request.wallSeconds,
    pathOfMiseEnvironment: request.pathOfMiseEnvironment,
    home: env.HOME ?? '',
    // The unit inherits nothing, so a pool this command reopened through the variable is reopened for the driver inside the unit
    // only by this word. Without it the driver reads the shipped table, finds the pool closed and refuses the run the launcher let
    // through, telling its reader to set the variable they already set.
    ...((poolLimits === undefined) ? {} : { poolLimits, }),
    node: await requiredOutputOf({
      run: request.run,
      command: 'mise',
      words: [
        'exec',
        '--',
        'bash',
        '--noprofile',
        '--norc',
        '-c',
        'command -v node',
      ],
      folder: request.checkoutFolder,
    },),
    driverEntry: await siblingCommandEntry({
      folder: import.meta.dirname,
      command: 'drive-pi-subagent',
    },),
    runFolder: request.runFolder,
    workingFolder: request.workingFolder,
    promptFile: request.promptFile,
    scratchFolder: request.scratchFolder,
    provider: request.provider,
    model: request.model,
    idleSeconds: request.idleSeconds,
    turnCap: request.turnCap,
    fileSystem: request.fileSystem,
    ...((launcherRuntimeDirectory === undefined) ? {} : { launcherRuntimeDirectory, }),
    ...(request.session === undefined ? {} : { session: request.session, }),
  };
}
