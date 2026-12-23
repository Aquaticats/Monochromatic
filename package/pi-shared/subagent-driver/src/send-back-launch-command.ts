/**
 The launch unit a send-back asks the service manager for: the names and caps `send-back.py` gave its `launch-<name>-<number>`
 unit, and the words that run this package's worktree launcher under them.

 The request carries the unit's name, its caps and the run's settings, so this module writes no words and reads no defaults: the
 shared unit helper writes the unit and `optionWordsOf` writes the launcher's options.

 @module
 */

import { join, } from 'node:path';
import {
  checkRunSettings,
} from './checking-the-values-of-a-run.ts';
import {
  LAUNCHER_OPTION_NAMES,
  optionWordsOf,
} from './run-settings-of-one-run.ts';
import { unitWordsOf, } from './unit-command-of-a-run.ts';

/**
 The folder of this package inside a checkout, which the launch unit's working directory is.
 */
const PACKAGE_FOLDER_IN_CHECKOUT: readonly string[] = [
  'package',
  'pi-shared',
  'subagent-driver',
];

/**
 The memory the launch unit may hold, as `send-back.py` gave it.
 */
export const LAUNCH_UNIT_MEMORY = '1G';

/**
 The processor share the launch unit gets, as `send-back.py` gave it.
 */
export const LAUNCH_UNIT_CPU_PERCENT = 100;

/**
 The number of tasks the launch unit may hold, as `send-back.py` gave it.
 */
export const LAUNCH_UNIT_TASK_COUNT = 256;

/**
 The weight the launch unit's input and output get, as `send-back.py` gave it.
 */
export const LAUNCH_UNIT_IO_WEIGHT = 1;

export {
  RUN_UNIT_CPU_PERCENT,
  RUN_UNIT_MEMORY,
  RUN_UNIT_TASK_COUNT,
  RUN_WALL_SECONDS,
  SEND_BACK_MODEL,
  SEND_BACK_PROVIDER,
} from './run-settings-of-one-run.ts';

/**
 The run settings one send-back launch unit starts its launcher with.
 */
export type SendBackLaunchRun = {
  /**
   The checkout the agent's branch belongs to.
   */
  readonly checkoutFolder: string;

  /**
   The folder the runs live in.
   */
  readonly runsFolder: string;

  /**
   The run's full name.
   */
  readonly name: string;

  /**
   The new attempt's number.
   */
  readonly newRunNumber: number;

  /**
   The branch the agent goes back to.
   */
  readonly branch: string;

  /**
   The whole brief the new attempt reads.
   */
  readonly promptFile: string;

  /**
   The session file the new attempt resumes.
   */
  readonly sessionFile: string;

  /**
   The cap the new attempt gets.
   */
  readonly turnCap: number;

  /**
   The processor share the run's own unit gets.
   */
  readonly cpuPercent: number;

  /**
   The memory the run's own unit may hold.
   */
  readonly memory: string;

  /**
   The number of tasks the run's own unit may hold.
   */
  readonly taskCount: number;

  /**
   How long the run may last, in seconds.
   */
  readonly wallSeconds: number;

  /**
   The provider the run asks for.
   */
  readonly provider: string;

  /**
   The model the run asks for.
   */
  readonly model: string;
};

/**
 The launch unit's own name and caps, as request values.
 */
export type SendBackLaunchUnit = {
  /**
   The unit's name.
   */
  readonly name: string;

  /**
   The processor share the launch unit gets, in percent.
   */
  readonly cpuPercent: number;

  /**
   The memory the launch unit may hold.
   */
  readonly memory: string;

  /**
   The number of tasks the launch unit may hold.
   */
  readonly taskCount: number;

  /**
   The weight the launch unit's input and output get.
   */
  readonly ioWeight: number;
};

/**
 The typed request one send-back launch command is built from.
 */
export type SendBackLaunchRequest = {
  /**
   The run settings the launcher is given.
   */
  readonly run: SendBackLaunchRun;

  /**
   The launch unit's own name and caps.
   */
  readonly unit: SendBackLaunchUnit;

  /**
   The `PATH` the session's own processes get.
   */
  readonly sessionPath: string;

  /**
   The account's home folder.
   */
  readonly home: string;

  /**
   The node that runs the launcher.
   */
  readonly node: string;

  /**
   This package's worktree launcher entry.
   */
  readonly launcherEntry: string;
};

/**
 Reads the name of the launch unit a send-back starts.

 @param name - the run's full name

 @param newRunNumber - the new attempt's number

 @returns the unit's name

 @example
 ```ts
 const unit = sendBackLaunchUnitNameOf({ name: 'a', newRunNumber: 2 },);
 ```
 */
export function sendBackLaunchUnitNameOf({
  name,
  newRunNumber,
}: {
  readonly name: string;
  readonly newRunNumber: number;
},): string {
  return `launch-${name}-${String(newRunNumber,)}`;
}

/**
 Builds the command that starts a send-back's launch unit, which runs this package's worktree launcher with the run's caps.

 @param request - the unit's name and caps, the run's settings, the environment and the launcher program

 @returns the program and its words

 @example
 ```ts
 const command = sendBackLaunchCommandOf({ run: { checkoutFolder: '/repo', runsFolder: '/runs', name: 'a', newRunNumber: 2, branch: 'feat/a', promptFile: '/state/a.whole.md', sessionFile: '/sessions/a.jsonl', turnCap: 500, cpuPercent: 400, memory: '6G', taskCount: 2_048, wallSeconds: 3_600, provider: 'rate-limit-fallback', model: 'writer' }, unit: { name: 'launch-a-2', cpuPercent: 100, memory: '1G', taskCount: 256, ioWeight: 1 }, sessionPath: '/bin', home: '~', node: '/bin/node', launcherEntry: '/pkg/src/start-pi-run-in-a-worktree.ts' },);
 ```
 */
export function sendBackLaunchCommandOf(request: SendBackLaunchRequest,): {
  readonly command: string;
  readonly words: readonly string[]
} {
  checkRunSettings({
    values: {
      name: request.run.name,
      branch: request.run.branch,
      promptFile: request.run.promptFile,
      session: request.run.sessionFile,
      runNumber: request.run.newRunNumber,
      cpuPercent: request.run.cpuPercent,
      memory: request.run.memory,
      taskCount: request.run.taskCount,
      wallSeconds: request.run.wallSeconds,
      provider: request.run.provider,
      model: request.run.model,
      turnCap: request.run.turnCap,
      runsFolder: request.run.runsFolder,
      checkoutFolder: request.run.checkoutFolder,
    },
    errorOf: Error,
  },);
  return {
    command: 'systemd-run',
    words: unitWordsOf({
      unitName: request.unit.name,
      optionOrder: [
        'unit',
        'collect',
        'slice',
        'expand',
      ],
      limits: {
        cpuPercent: request.unit.cpuPercent,
        memory: request.unit.memory,
        taskCount: request.unit.taskCount,
        ioWeight: request.unit.ioWeight,
      },
      workingDirectory: {
        path: join(
          request.run.checkoutFolder,
          ...PACKAGE_FOLDER_IN_CHECKOUT,
        ),
        style: 'property',
      },
      standardOutput: {
        mode: 'truncate',
        file: `${request.run.promptFile}.out`,
      },
      standardError: 'inherit',
      pathOfSession: request.sessionPath,
      home: request.home,
      node: request.node,
      entry: request.launcherEntry,
      arguments: optionWordsOf({
        names: LAUNCHER_OPTION_NAMES,
        values: {
          name: request.run.name,
          branch: request.run.branch,
          promptFile: request.run.promptFile,
          session: request.run.sessionFile,
          runNumber: request.run.newRunNumber,
          cpuPercent: request.run.cpuPercent,
          memory: request.run.memory,
          taskCount: request.run.taskCount,
          wallSeconds: request.run.wallSeconds,
          provider: request.run.provider,
          model: request.run.model,
          turnCap: request.run.turnCap,
          runsFolder: request.run.runsFolder,
          checkoutFolder: request.run.checkoutFolder,
        },
      },),
    },),
  };
}
