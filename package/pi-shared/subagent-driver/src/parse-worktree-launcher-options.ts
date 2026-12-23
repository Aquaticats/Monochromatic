/**
 Reads the command line of the worktree launcher: what makes a run, where it works, and the caps its unit gets.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  TASK_TIME_LIMIT_NOT_ENFORCED_OPTION,
  secondsWithinTheTaskTimeLimit,
} from './the-time-limit-of-one-task.ts';
import { IDLE_SECONDS_OF_A_RUN, } from './driver-constants.ts';
import { parseCommandLine, } from './parse-command-line-options.ts';
import {
  MODEL_OF_A_RUN_NAMING_NONE,
  PROVIDER_OF_A_RUN_NAMING_NONE,
} from './pool-limits.ts';
import {
  cpuPercentIsTooSmall,
  cpuPercentTooSmallOf,
  oldCpuOptionRefusalOf,
} from './minimum-cpu-percent-of-a-run.ts';
import { oldCpuOptionIn, } from './old-cpu-option-words.ts';
import {
  type RequiredOption,
  requiredNonNegativeSeconds,
  requiredPositiveNumber,
  requiredSeconds,
  requiredText,
} from './required-option-values.ts';

import {
  BASE_OF_A_RUN_NAMING_NONE,
} from './worktree-of-a-run.ts';

/**
 The launcher's command line, for the error message.
 */
export const WORKTREE_LAUNCHER_USAGE: string =
  'start-pi-run-in-a-worktree --name=<run name> --branch=<branch> --prompt=<file> --cpu-percent=<percent> --memory=<size> --tasks=<count> --wall=<seconds> '
    + '[--base=<commit or branch>] [--run=<number>] [--session=<file>] [--provider=<name>] [--model=<name>] [--turn-cap=<n>] '
    + '[--no-enforce-task-time-limit] [--idle-seconds=<n>] [--runs-folder=<folder>] [--checkout-folder=<folder>] [--wait-for-the-git-wrapper]';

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
 The parts of the coordinator's runs folder below the home directory of whoever runs this.
 */
const DEFAULT_RUNS_FOLDER_IN_HOME: readonly string[] = [
  'temp',
  'agent',
  'pi-runs',
];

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
 Describes one option for the readers that refuse it.

 @param value - the option's value as the command line parser read it

 @param name - the option's name, without the leading dashes

 @returns what a reader of an option needs to refuse it

 @example
 ```ts
 const option = optionOf({ value: values.name, name: 'name', },);
 ```
 */
function optionOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): RequiredOption {
  return {
    value,
    name,
    usage: WORKTREE_LAUNCHER_USAGE,
    errorOf: worktreeLauncherOptionsErrorOf,
  };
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
};

/**
 Reads the CPU share and refuses a value too small for a start to finish inside the driver's start-up waits.

 @param option - the `--cpu-percent` option as the command line wrote it

 @returns the accepted percentage of one processor

 @throws WorktreeLauncherOptionsError when the value is missing, not a positive number, or below the smallest accepted value
 */
function startableCpuPercentOf(option: RequiredOption,): number {
  /**
   The CPU share as a number of percent.
   */
  const percent = requiredPositiveNumber(option,);
  if (cpuPercentIsTooSmall({ value: percent, },)) {
    throw option.errorOf(`${cpuPercentTooSmallOf({ value: percent, },)}\nUsage: ${option.usage}`);
  }
  return percent;
}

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
  return {
    name: requiredText(optionOf({
      value: parsed.name,
      name: 'name',
    },),),
    branch: requiredText(optionOf({
      value: parsed.branch,
      name: 'branch',
    },),),
    base: parsed.base ?? BASE_OF_A_RUN_NAMING_NONE,
    promptFile: requiredText(optionOf({
      value: parsed.prompt,
      name: 'prompt',
    },),),
    cpuPercent: startableCpuPercentOf(optionOf({
      value: parsed['cpu-percent'],
      name: 'cpu-percent',
    },),),
    memory: requiredText(optionOf({
      value: parsed.memory,
      name: 'memory',
    },),),
    taskCount: requiredPositiveNumber(optionOf({
      value: parsed.tasks,
      name: 'tasks',
    },),),
    wallSeconds: secondsWithinTheTaskTimeLimit({
      option: optionOf({
        value: parsed.wall,
        name: 'wall',
      },),
      notEnforced: parsed[TASK_TIME_LIMIT_NOT_ENFORCED_OPTION] === true,
    },),
    ...(parsed.run === undefined ? {} : { runNumber: requiredPositiveNumber(optionOf({
      value: parsed.run,
      name: 'run',
    },),), }),
    ...(parsed.session === undefined ? {} : { session: parsed.session, }),
    provider: parsed.provider ?? PROVIDER_OF_A_RUN_NAMING_NONE,
    model: parsed.model ?? MODEL_OF_A_RUN_NAMING_NONE,
    namedByTheCommandLine: {
      provider: parsed.provider !== undefined,
      model: parsed.model !== undefined,
    },
    ...(parsed['turn-cap'] === undefined ? {} : { turnCap: requiredPositiveNumber(optionOf({
      value: parsed['turn-cap'],
      name: 'turn-cap',
    },),), }),
    idleSeconds: (parsed['idle-seconds'] === undefined)
      ? IDLE_SECONDS_OF_A_RUN
      : requiredNonNegativeSeconds(optionOf({
        value: parsed['idle-seconds'],
        name: 'idle-seconds',
      },),),
    runsFolder: parsed['runs-folder'] ?? join(
      homedir(),
      ...DEFAULT_RUNS_FOLDER_IN_HOME,
    ),
    checkoutFolder: parsed['checkout-folder'] ?? checkoutFolder,
    waitForTheGitWrapper: parsed['wait-for-the-git-wrapper'] === true,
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
      options: {
        name: { type: 'string', },
        branch: { type: 'string', },
        base: { type: 'string', },
        prompt: { type: 'string', },
        'cpu-percent': { type: 'string', },
        memory: { type: 'string', },
        tasks: { type: 'string', },
        wall: { type: 'string', },
        [TASK_TIME_LIMIT_NOT_ENFORCED_OPTION]: { type: 'boolean', },
        run: { type: 'string', },
        session: { type: 'string', },
        provider: { type: 'string', },
        model: { type: 'string', },
        'turn-cap': { type: 'string', },
        'idle-seconds': { type: 'string', },
        'runs-folder': { type: 'string', },
        'checkout-folder': { type: 'string', },
        'wait-for-the-git-wrapper': { type: 'boolean', },
      },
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
