/**
 Reads the command line of the worktree launcher: what makes a run, where it works, and the caps its unit gets.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  checkRunSettings,
} from './checking-the-values-of-a-run.ts';
import {
  type OptionSpecs,
  parseCommandLine,
} from './parse-command-line-options.ts';
import {
  BASE_OF_A_RUN_NAMING_NONE,
  DEFAULT_RUNS_FOLDER_IN_HOME,
  IDLE_SECONDS_OF_A_RUN,
  MODEL_OF_A_RUN_NAMING_NONE,
  PROVIDER_OF_A_RUN_NAMING_NONE,
  SHARED_START_OPTION_SPECS,
  TASK_TIME_LIMIT_NOT_ENFORCED_OPTION,
} from './run-settings-of-one-run.ts';
import {
  oldCpuOptionRefusalOf,
} from './minimum-cpu-percent-of-a-run.ts';
import { oldCpuOptionIn, } from './old-cpu-option-words.ts';

/**
 The launcher's command line, for the error message.
 */
export const WORKTREE_LAUNCHER_USAGE: string =
  'start-pi-run-in-a-worktree --name=<run name> --branch=<branch> --prompt=<file> --cpu-percent=<percent> --memory=<size> --tasks=<count> --wall=<seconds> '
    + '[--base=<commit or branch>] [--run=<number>] [--session=<file>] [--provider=<name>] [--model=<name>] [--turn-cap=<n>] '
    + '[--no-enforce-task-time-limit] [--idle-seconds=<n>] [--runs-folder=<folder>] [--checkout-folder=<folder>] [--wait-for-the-git-wrapper]';

/**
 The options the worktree launcher takes: the shared start options and no option of its own.
 */
export const WORKTREE_LAUNCHER_OPTION_SPECS: OptionSpecs = {
  ...SHARED_START_OPTION_SPECS,
};

/**
 The branch name that tells the launcher to run in the checkout itself, without making a worktree.
 */
export const NO_WORKTREE_BRANCH = 'none';

/**
 The folder every worktree of this repository is made under.
 */
const WORKTREE_FOLDER_IN_CHECKOUT: readonly string[] = [
  '.claude',
  'worktrees',
];

/**
 The prefix every worktree of a Pi run carries, so the folder says which run works there.
 */
export const WORKTREE_PREFIX = 'pi-';

/**
 A command line the launcher cannot use.
 */
export class WorktreeLauncherOptionsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'WorktreeLauncherOptionsError';
}

/**
 Builds the error this command answers a refused option with.

 @param message - what is wrong with the command line

 @returns the error the command exits with

 @example
 ```ts
 throw worktreeLauncherOptionsErrorOf('--name is required.',);
 ```
 */
function worktreeLauncherOptionsErrorOf(message: string,): Error {
  return new WorktreeLauncherOptionsError(message,);
}

/**
 What one run was asked for.
 */
export type WorktreeLauncherOptions = {
  /**
   The run's name, which names its unit, its branch's worktree and its run folder.
   */
  readonly name: string;

  /**
   The branch the run's work goes on, or {@link NO_WORKTREE_BRANCH} to work in the checkout itself.
   */
  readonly branch: string;

  /**
   The commit or branch a branch this run creates starts at, which an existing branch of that name keeps its own commits over.
   */
  readonly base: string;

  /**
   The first prompt.
   */
  readonly promptFile: string;

  /**
   The processor share the run's unit gets, in percent.
   */
  readonly cpuPercent: number;

  /**
   The memory the run's unit may hold, as systemd writes a size.
   */
  readonly memory: string;

  /**
   The number of tasks the run's unit may hold.
   */
  readonly taskCount: number;

  /**
   How long the run may last, in seconds.
   */
  readonly wallSeconds: number;

  /**
   The number of the run's folder, or nothing for the next number after every folder of that name.
   */
  readonly runNumber?: number;

  /**
   A session file to resume.
   */
  readonly session?: string;

  /**
   The provider the run asks for.
   */
  readonly provider: string;

  /**
   The model the run asks for.
   */
  readonly model: string;

  /**
   Whether the command line named the provider and the model, or this launcher's own defaults were read in their place. A command
   line may name one and not the other, and the one it named is kept.
   */
  readonly namedByTheCommandLine: {
    readonly provider: boolean;
    readonly model: boolean;
  };

  /**
   How many model turns the run may start, or nothing to size the cap from finished runs.
   */
  readonly turnCap?: number;

  /**
   Seconds the driver stays up for a steering message after Pi comes to rest.
   */
  readonly idleSeconds: number;

  /**
   Folder the runs live in.
   */
  readonly runsFolder: string;

  /**
   The checkout the run's worktree is made in, and whose `main` its branch starts from.
   */
  readonly checkoutFolder: string;

  /**
   Whether a preflight that finds the wrapper still silent asks again instead of ending the start. A busy machine is what makes a
   wrapper slow, and a launcher that refuses such a start spends a provider slot on a round that would have worked.
   */
  readonly waitForTheGitWrapper: boolean;

  /**
   Whether the command line named the exception that lets one run last longer than its task's time limit, which a slower pool's
   wall clock may need when it stretches the caller's own.
   */
  readonly noEnforceTaskTimeLimit: boolean;
};

/**
 Reads the command line.

 @param commandLine - arguments after the program name

 @param checkoutFolder - the checkout the command was run from, which is where a worktree is made unless the caller names another

 @returns what the run was asked for

 @throws WorktreeLauncherOptionsError when an option is unknown, missing or unusable

 @example
 ```ts
 const options = parseWorktreeLauncherOptions({ commandLine: ['--name=a', '--branch=b', '--prompt=p', '--cpu-percent=800', '--memory=12G', '--tasks=3000', '--wall=7200',], checkoutFolder: '/repo', },);
 ```
 */
export function parseWorktreeLauncherOptions({
  commandLine,
  checkoutFolder,
}: {
  readonly commandLine: readonly string[];
  readonly checkoutFolder: string;
},): WorktreeLauncherOptions {
  /**
   The options as written.
   */
  const parsed = writtenValuesIn(commandLine,);
  /**
   Every value this run is started with, checked in one place.
   */
  const checked = checkRunSettings({
    values: {
      name: parsed.name,
      branch: parsed.branch,
      base: parsed.base ?? BASE_OF_A_RUN_NAMING_NONE,
      promptFile: parsed.prompt,
      cpuPercent: parsed['cpu-percent'],
      memory: parsed.memory,
      taskCount: parsed.tasks,
      wallSeconds: parsed.wall,
      noEnforceTaskTimeLimit: parsed[TASK_TIME_LIMIT_NOT_ENFORCED_OPTION],
      ...((parsed.run === undefined) ? {} : { runNumber: parsed.run, }),
      ...((parsed.session === undefined) ? {} : { session: parsed.session, }),
      provider: parsed.provider ?? PROVIDER_OF_A_RUN_NAMING_NONE,
      model: parsed.model ?? MODEL_OF_A_RUN_NAMING_NONE,
      ...((parsed['turn-cap'] === undefined) ? {} : { turnCap: parsed['turn-cap'], }),
      idleSeconds: parsed['idle-seconds'] ?? IDLE_SECONDS_OF_A_RUN,
      runsFolder: parsed['runs-folder'] ?? join(
        homedir(),
        ...DEFAULT_RUNS_FOLDER_IN_HOME,
      ),
      ...((parsed['checkout-folder'] ?? checkoutFolder) === ''
        ? {}
        : { checkoutFolder: parsed['checkout-folder'] ?? checkoutFolder, }),
    },
    required: [
      'name',
      'branch',
      'base',
      'promptFile',
      'cpuPercent',
      'memory',
      'taskCount',
      'wallSeconds',
      'provider',
      'model',
      'idleSeconds',
      'runsFolder',
    ],
    errorOf: worktreeLauncherOptionsErrorOf,
    usage: WORKTREE_LAUNCHER_USAGE,
  },);
  return {
    name: checked.name,
    branch: checked.branch,
    base: checked.base,
    promptFile: checked.promptFile,
    cpuPercent: checked.cpuPercent,
    memory: checked.memory,
    taskCount: checked.taskCount,
    wallSeconds: checked.wallSeconds,
    ...((checked.runNumber === undefined) ? {} : { runNumber: checked.runNumber, }),
    ...((checked.session === undefined) ? {} : { session: checked.session, }),
    provider: checked.provider,
    model: checked.model,
    namedByTheCommandLine: {
      provider: parsed.provider !== undefined,
      model: parsed.model !== undefined,
    },
    ...((checked.turnCap === undefined) ? {} : { turnCap: checked.turnCap, }),
    idleSeconds: checked.idleSeconds,
    runsFolder: checked.runsFolder,
    checkoutFolder: checked.checkoutFolder ?? checkoutFolder,
    waitForTheGitWrapper: parsed['wait-for-the-git-wrapper'] === true,
    noEnforceTaskTimeLimit: parsed[TASK_TIME_LIMIT_NOT_ENFORCED_OPTION] === true,
  };
}

/**
 The folder a run's worktree is made in.

 @param checkoutFolder - the checkout the worktree is made in

 @param runName - the run's name

 @returns the worktree's path

 @example
 ```ts
 const folder = worktreeFolderOf({ checkoutFolder: '/repo', runName: 'copy-route', },);
 ```
 */
export function worktreeFolderOf({
  checkoutFolder,
  runName,
}: {
  readonly checkoutFolder: string;
  readonly runName: string;
}): string {
  return join(
    checkoutFolder,
    ...WORKTREE_FOLDER_IN_CHECKOUT,
    `${WORKTREE_PREFIX}${runName}`,
  );
}

/**
 What the command line parser read, by option name, before any value is checked.
 */
type WrittenValues = {
  readonly name?: string;
  readonly branch?: string;
  readonly base?: string;
  readonly prompt?: string;
  readonly 'cpu-percent'?: string;
  readonly memory?: string;
  readonly tasks?: string;
  readonly wall?: string;
  readonly [TASK_TIME_LIMIT_NOT_ENFORCED_OPTION]?: boolean;
  readonly run?: string;
  readonly session?: string;
  readonly provider?: string;
  readonly model?: string;
  readonly 'turn-cap'?: string;
  readonly 'idle-seconds'?: string;
  readonly 'runs-folder'?: string;
  readonly 'checkout-folder'?: string;
  readonly 'wait-for-the-git-wrapper'?: boolean;
};

/**
 Reads the options as they were written, before any of them is checked.

 @param commandLine - arguments after the program name

 @returns the values the parser read, by their option names

 @throws WorktreeLauncherOptionsError when an option is unknown, or a value cannot be parsed

 @example
 ```ts
 const values = writtenValuesIn(['--name=a',],);
 ```
 */
function writtenValuesIn(commandLine: readonly string[],): WrittenValues {
  /**
   The value the old `--cpu` option was given, when the command line names it at all.
   */
  const old = oldCpuOptionIn({ commandLine, },);
  if (old.value !== undefined) {
    throw new WorktreeLauncherOptionsError(`${oldCpuOptionRefusalOf({ value: old.value, },)}\nUsage: ${WORKTREE_LAUNCHER_USAGE}`,);
  }
  try {
    /**
     What Node's own parser read.
     */
    const { values, } = parseCommandLine({
      commandLine,
      options: WORKTREE_LAUNCHER_OPTION_SPECS,
      usage: WORKTREE_LAUNCHER_USAGE,
      errorOf: worktreeLauncherOptionsErrorOf,
    },);
    return values as WrittenValues;
  }
  catch (error) {
    if (error instanceof WorktreeLauncherOptionsError) {
      throw error;
    }
    throw new WorktreeLauncherOptionsError(
      `${String(error,)}\nUsage: ${WORKTREE_LAUNCHER_USAGE}`,
      { cause: error, },
    );
  }
}

/**
 Reads the options a command line wrote as one word each, in the attached form this command's own parser reads.

 Node's parser reads an option as `--name=value` and as `--name value`, reads the last of a repeated one, and knows no other
 spelling of it, so a word built here says what that command line said. A caller that replaces an option leaves its name out, and
 no spelling of it reaches the words.

 @param commandLine - arguments after the program name

 @param leavingOut - the options the caller replaces, by their names without the leading dashes

 @returns one `--name=value` word per option the command line wrote, in the order the parser first met them

 @throws WorktreeLauncherOptionsError when an option is unknown, or a value cannot be parsed

 @example
 ```ts
 const words = writtenWordsIn({ commandLine: ['--name', 'a', '--run=5',], leavingOut: ['run',], },);
 ```
 */
export function writtenWordsIn({
  commandLine,
  leavingOut = [],
}: {
  readonly commandLine: readonly string[];
  readonly leavingOut?: readonly string[];
},): readonly string[] {
  /**
   The names the caller replaces, which no spelling of theirs may reach the words.
   */
  const replaced: ReadonlySet<string> = new Set(leavingOut,);
  /**
   One word per option the command line wrote and the caller keeps, in the order the parser first met them.
   */
  const words: string[] = [];
  for (const [name, value,] of Object.entries(writtenValuesIn(commandLine,),)) {
    if ((value === undefined) || replaced.has(name,)) {
      continue;
    }
    words.push(`--${name}=${value}`,);
  }
  return words;
}
