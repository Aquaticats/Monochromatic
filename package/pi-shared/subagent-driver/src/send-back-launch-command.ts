/**
 The launch unit a send-back asks the service manager for: the names and caps `send-back.py` gave its `launch-<name>-<number>`
 unit, and the words that run this package's worktree launcher under them.

 @module
 */

import { join, } from 'node:path';
import {
  checkRunSettings,
} from './checking-the-values-of-a-run.ts';
import {
  LAUNCHER_OPTION_NAMES,
  RUN_UNIT_CPU_PERCENT,
  RUN_UNIT_MEMORY,
  RUN_UNIT_TASK_COUNT,
  RUN_WALL_SECONDS,
  SEND_BACK_MODEL,
  SEND_BACK_PROVIDER,
  optionWordsOf,
} from './run-settings-of-one-run.ts';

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

 @param checkoutFolder - the checkout the agent's branch belongs to

 @param runsFolder - the folder the runs live in

 @param name - the run's full name

 @param newRunNumber - the new attempt's number

 @param branch - the branch the agent goes back to

 @param promptFile - the whole brief the new attempt reads

 @param sessionFile - the session file the new attempt resumes

 @param turnCap - the cap the new attempt gets

 @param sessionPath - the `PATH` the session's own processes get

 @param home - the account's home folder

 @param node - the node that runs the launcher

 @param launcherEntry - this package's worktree launcher entry

 @returns the program and its words

 @example
 ```ts
 const command = sendBackLaunchCommandOf({ checkoutFolder: '/repo', runsFolder: '/runs', name: 'a', newRunNumber: 2, branch: 'feat/a', promptFile: '/state/a.whole.md', sessionFile: '/sessions/a.jsonl', turnCap: 500, sessionPath: '/bin', home: '~', node: '/bin/node', launcherEntry: '/pkg/src/start-pi-run-in-a-worktree.ts' },);
 ```
 */
export function sendBackLaunchCommandOf({
  checkoutFolder,
  runsFolder,
  name,
  newRunNumber,
  branch,
  promptFile,
  sessionFile,
  turnCap,
  sessionPath,
  home,
  node,
  launcherEntry,
}: {
  readonly checkoutFolder: string;
  readonly runsFolder: string;
  readonly name: string;
  readonly newRunNumber: number;
  readonly branch: string;
  readonly promptFile: string;
  readonly sessionFile: string;
  readonly turnCap: number;
  readonly sessionPath: string;
  readonly home: string;
  readonly node: string;
  readonly launcherEntry: string;
},): {
  readonly command: string;
  readonly words: readonly string[]
} {
  /**
   The folder of this package inside the checkout, which the launch unit works in.
   */
  const packageFolder = join(
    checkoutFolder,
    ...PACKAGE_FOLDER_IN_CHECKOUT,
  );
  checkRunSettings({
    values: {
      name,
      branch,
      promptFile,
      session: sessionFile,
      runNumber: newRunNumber,
      cpuPercent: RUN_UNIT_CPU_PERCENT,
      memory: RUN_UNIT_MEMORY,
      taskCount: RUN_UNIT_TASK_COUNT,
      wallSeconds: RUN_WALL_SECONDS,
      provider: SEND_BACK_PROVIDER,
      model: SEND_BACK_MODEL,
      turnCap,
      runsFolder,
      checkoutFolder,
    },
    errorOf: Error,
  },);
  return {
    command: 'systemd-run',
    words: [
      '--user',
      `--unit=${sendBackLaunchUnitNameOf({
        name,
        newRunNumber,
      },)}`,
      '--collect',
      '--slice=agent-work.slice',
      '--expand-environment=no',
      `--property=MemoryMax=${LAUNCH_UNIT_MEMORY}`,
      `--property=MemorySwapMax=${LAUNCH_UNIT_MEMORY}`,
      `--property=CPUQuota=${String(LAUNCH_UNIT_CPU_PERCENT,)}%`,
      `--property=TasksMax=${String(LAUNCH_UNIT_TASK_COUNT,)}`,
      `--property=IOWeight=${String(LAUNCH_UNIT_IO_WEIGHT,)}`,
      `--property=WorkingDirectory=${packageFolder}`,
      `--property=StandardOutput=truncate:${promptFile}.out`,
      '--property=StandardError=inherit',
      `--setenv=PATH=${sessionPath}`,
      `--setenv=HOME=${home}`,
      node,
      launcherEntry,
      ...optionWordsOf({
        names: LAUNCHER_OPTION_NAMES,
        values: {
          name,
          branch,
          promptFile,
          session: sessionFile,
          runNumber: newRunNumber,
          cpuPercent: RUN_UNIT_CPU_PERCENT,
          memory: RUN_UNIT_MEMORY,
          taskCount: RUN_UNIT_TASK_COUNT,
          wallSeconds: RUN_WALL_SECONDS,
          provider: SEND_BACK_PROVIDER,
          model: SEND_BACK_MODEL,
          turnCap,
          runsFolder,
          checkoutFolder,
        },
      },),
    ],
  };
}
