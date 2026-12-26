/**
 The option words and the defaults one run gets when its caller names none: one list of options and one table of defaults, so an
 option added to the list is accepted by every start command and a default has one place to be read, changed and checked.

 Options and defaults a command alone takes stay beside that command's own parser, and a difference a command makes on purpose
 stands in the table beside the shared value with its reason.

 @module
 */

import {
  NEURALWATT_DEEPSEEK_STANDARD_MODEL,
  VIRTUAL_REVIEWER_ID,
  VIRTUAL_SELECTION_PROVIDER,
  VIRTUAL_WRITER_ID,
} from '@monochromatic-dev/pi-shared-model-pool/ts';
import type {
  OptionSpecs,
} from './parse-command-line-options.ts';
import {
  DEFAULT_OPTION_NAMES,
} from './run-settings-to-check.ts';

/**
 The option that lets one run last longer, without its leading dashes.
 */
export const TASK_TIME_LIMIT_NOT_ENFORCED_OPTION = 'no-enforce-task-time-limit';

/**
 The option as a command line carries it.
 */
export const TASK_TIME_LIMIT_NOT_ENFORCED_WORD: string = `--${TASK_TIME_LIMIT_NOT_ENFORCED_OPTION}`;

/**
 The shape of the defaults table: the values shared by every command, and the differences one command makes on purpose.
 */
export type RunDefaults = {
  readonly wallSeconds: number;
  readonly cpuPercent: number;
  readonly memory: string;
  readonly taskCount: number;
  readonly idleSeconds: number;
  readonly provider: string;
  readonly model: string;
  readonly base: string;
  readonly runsFolderInHome: readonly string[];
  readonly turnCapMargin: number;
  readonly runsOfOneKindToTrust: number;
  readonly review: {
    readonly provider: string;
    readonly model: string;
    readonly longestMeasuredTurns: number;
  };
  readonly sendBack: {
    readonly cpuPercent: number;
    readonly memory: string;
    readonly taskCount: number;
    readonly turnCapWindowDays: number;
    readonly turnCapFallback: number;
  };
  readonly writer: {
    readonly provider: string;
    readonly model: string;
  };
};

/**
 The values one run gets when its caller names none: one table, so every default has one place to be read and changed. The time
 limit is also the longest one task may last, which the refusal of `the-time-limit-of-one-task.ts` names.

 Every entry cites the decision or measurement behind its value, or says plainly which earlier program gave it. A difference a
 command makes on purpose stands inside the command's own group, beside the shared values it leaves unchanged.
 */
export const RUN_DEFAULTS: RunDefaults = {
  //region Values shared by the commands that start a run

  /**
   The time one agent's task has to fit in, in seconds: the owner's decision of one hour, which rule `1HR` of
   `.agents/skills/pi-as-subagent/SKILL.md` carries, and the time limit of every start this package makes by itself. No name, flag
   or message repeats the number.
   */
  wallSeconds: 3_600,

  /**
   The processor share a run's unit gets, when its caller names none, as a percentage of one processor. No measurement or owner
   decision behind this number is recorded.
   */
  cpuPercent: 800,

  /**
   The memory a run's unit may hold, when its caller names none. No measurement or owner decision behind this value is recorded.
   */
  memory: '12G',

  /**
   The number of tasks a run's unit may hold, when its caller names none. No measurement or owner decision behind this number is
   recorded.
   */
  taskCount: 3_000,

  /**
   Seconds the driver stays up for a steering message after Pi comes to rest, when its caller names none: zero adds no wait for a
   new steering message after Pi settles, as decided on 2026-11-18.
   */
  idleSeconds: 0,

  /**
   The provider a run gets when its command line names none, which is what the launcher the coordinator used wrote into every run
   it started itself.
   */
  provider: NEURALWATT_DEEPSEEK_STANDARD_MODEL.provider,

  /**
   The model a run gets when its command line names none. Standard Neuralwatt's model still reads as a default run although that
   pool is closed, so a run naming nothing lands on the first pool with room.
   */
  model: NEURALWATT_DEEPSEEK_STANDARD_MODEL.id,

  /**
   The commit or branch a run's new branch starts at, when the caller names none; an existing branch of that name keeps its own
   commits over it, so this is not used then.
   */
  base: 'main',

  /**
   The parts below the home directory of whoever runs a command where the Pi runs live, which is the same folder every command of
   this package writes runs into.
   */
  runsFolderInHome: [
    'temp',
    'agent',
    'pi-runs',
  ],

  /**
   The share above the longest finished run of a kind that a turn cap allows, so a run as long as the longest that finished still
   has room. The owner, 2026-11-09: "Always Size turn limits to the task based on past data." A cap exists to end a run that
   stopped getting anywhere; one that fires on a working run costs a resume and leaves its work uncommitted.
   */
  turnCapMargin: 1.25,

  /**
   How many finished runs of one kind a sample needs before it speaks for that kind alone. Fewer, and every kind is read together,
   because a kind with two finished runs says nothing about the next one.
   */
  runsOfOneKindToTrust: 10,

  //endregion

  //region Differences a command makes on purpose, each with its reason

  /**
   The differences a review makes: it reads a change on its own provider and model and gets a turn cap sized from measured review
   runs. Its wall, processor share, memory and task count are the shared values above.
   */
  review: {
    /**
     The provider a review started through this driver runs on: the router, which asks DeepSeek's members in turn.

     Reviews run on Claude Sonnet, outside this driver, since the owner's words of 2026-12-25: "Swap back now"
     (`doc/decision/deepseek-writes-and-sonnet-reviews.md`).
     */
    provider: VIRTUAL_SELECTION_PROVIDER,

    /**
     The model a review started through this driver runs on: the router's reviewer, whose members the shared model record names.
     */
    model: VIRTUAL_REVIEWER_ID,

    /**
     The longest a review of a finished branch has used, in turns, read on 2026-11-11 from the `turns` of every review run's
     `summary.json` under the coordinator's runs folder: 226 review runs held one, 172 of them ended on their own terms, and those
     used 3 to 156 turns with a median of 51 and 147, 153 and 156 at the top. The 28 reviews measured earlier that day ended at 16 to
     37 turns, which is why a cap of 47 cut two reviews off mid-reading: they were not the long ones.
     */
    longestMeasuredTurns: 156,
  },

  /**
   The differences a send-back makes: `send-back.py` gave the run's own unit its own caps, and sized its turn cap over a
   seven-day window with a fallback. Its wall is the shared value above. No measurement or owner decision behind these numbers is
   recorded; only that `send-back.py` gave them.
   */
  sendBack: {
    /**
     The processor share the run's own unit gets, as `send-back.py` gave it.
     */
    cpuPercent: 400,

    /**
     The memory the run's own unit may hold, as `send-back.py` gave it.
     */
    memory: '6G',

    /**
     The number of tasks the run's own unit may hold, as `send-back.py` gave it.
     */
    taskCount: 2_048,

    /**
     The days of finished runs a send-back reads its turn cap from, which is `send-back.py`'s own rule.
     */
    turnCapWindowDays: 7,

    /**
     The cap a send-back gives a run when no finished run in the window names a length, as `send-back.py` did.
     */
    turnCapFallback: 400,
  },

  /**
   The writer pair a sent-back run and an entry this package writes for a round ask for when their caller names none: the virtual
   writer, so the request goes through the writer's router. `send-back.py` gave its launch this pair too.
   */
  writer: {
    provider: VIRTUAL_SELECTION_PROVIDER,
    model: VIRTUAL_WRITER_ID,
  },

  //endregion
};

/**
 The table's own parts, destructured once so every read below names one member.
 */
const {
  review,
  sendBack,
  writer,
} = RUN_DEFAULTS;

/**
 The time one agent's task has to fit in, in seconds, from the defaults table.
 */
export const TASK_TIME_LIMIT_SECONDS: number = RUN_DEFAULTS.wallSeconds;

/**
 The provider a run gets when its command line names none, from the defaults table.
 */
export const PROVIDER_OF_A_RUN_NAMING_NONE: string = RUN_DEFAULTS.provider;

/**
 The model a run gets when its command line names none, from the defaults table.
 */
export const MODEL_OF_A_RUN_NAMING_NONE: string = RUN_DEFAULTS.model;

/**
 The commit or branch a run's new branch starts at, from the defaults table.
 */
export const BASE_OF_A_RUN_NAMING_NONE: string = RUN_DEFAULTS.base;

/**
 The parts below the home directory of whoever runs a command where the Pi runs live, from the defaults table.
 */
export const DEFAULT_RUNS_FOLDER_IN_HOME: readonly string[] = RUN_DEFAULTS.runsFolderInHome;

/**
 Seconds the driver stays up for a steering message after Pi comes to rest, from the defaults table.
 */
export const IDLE_SECONDS_OF_A_RUN: number = RUN_DEFAULTS.idleSeconds;

/**
 The share above the longest finished run of a kind that a turn cap allows, from the defaults table.
 */
export const TURN_CAP_MARGIN: number = RUN_DEFAULTS.turnCapMargin;

/**
 How many finished runs of one kind a sample needs before it speaks for that kind alone, from the defaults table.
 */
export const RUNS_OF_ONE_KIND_TO_TRUST: number = RUN_DEFAULTS.runsOfOneKindToTrust;

/**
 Sizes a turn cap above the longest finished run of its kind, which is the table's own margin.

 @param longestTurns - the turns the longest finished run of the sample used

 @returns the cap in turns, a quarter above that longest run

 @example
 ```ts
 const cap = turnCapSizedAbove({ longestTurns: 156, });
 ```
 */
export function turnCapSizedAbove({ longestTurns, }: { readonly longestTurns: number }): number {
  return Math.ceil(longestTurns * TURN_CAP_MARGIN,);
}

/**
 Seconds a batch run may last when its entry names none, from the defaults table.
 */
export const BATCH_DEFAULT_WALL_SECONDS: number = RUN_DEFAULTS.wallSeconds;

/**
 The processor share a batch run's unit gets when its entry names none, from the defaults table.
 */
export const BATCH_DEFAULT_CPU_PERCENT: number = RUN_DEFAULTS.cpuPercent;

/**
 The memory a batch run's unit may hold when its entry names none, from the defaults table.
 */
export const BATCH_DEFAULT_MEMORY: string = RUN_DEFAULTS.memory;

/**
 The number of tasks a batch run's unit may hold when its entry names none, from the defaults table.
 */
export const BATCH_DEFAULT_TASK_COUNT: number = RUN_DEFAULTS.taskCount;

/**
 Seconds a review may last, from the defaults table.
 */
export const REVIEW_WALL_SECONDS: number = RUN_DEFAULTS.wallSeconds;

/**
 The provider every review of a change runs on, from the defaults table.
 */
export const REVIEWING_PROVIDER: string = review.provider;

/**
 The model every review of a change runs on, from the defaults table.
 */
export const REVIEWING_MODEL: string = review.model;

/**
 The longest a review of a finished branch has used, in turns, from the defaults table.
 */
export const LONGEST_MEASURED_REVIEW_TURNS: number = review.longestMeasuredTurns;

/**
 How many model turns a review may start, from the defaults table.
 */
export const REVIEW_TURN_CAP: number = turnCapSizedAbove({ longestTurns: LONGEST_MEASURED_REVIEW_TURNS, });

/**
 Seconds a fix agent's run may last, from the defaults table.
 */
export const FIX_BRIEF_WALL_SECONDS: number = RUN_DEFAULTS.wallSeconds;

/**
 The processor share the run's own unit gets in a send-back, from the defaults table.
 */
export const RUN_UNIT_CPU_PERCENT: number = sendBack.cpuPercent;

/**
 The memory the run's own unit may hold in a send-back, from the defaults table.
 */
export const RUN_UNIT_MEMORY: string = sendBack.memory;

/**
 The number of tasks the run's own unit may hold in a send-back, from the defaults table.
 */
export const RUN_UNIT_TASK_COUNT: number = sendBack.taskCount;

/**
 How long a sent-back run may last, in seconds, from the defaults table.
 */
export const RUN_WALL_SECONDS: number = RUN_DEFAULTS.wallSeconds;

/**
 The pool a sent-back run asks for, from the defaults table.
 */
export const SEND_BACK_PROVIDER: string = writer.provider;

/**
 The model a sent-back run asks for, from the defaults table.
 */
export const SEND_BACK_MODEL: string = writer.model;

/**
 The days of finished runs a send-back reads its turn cap from, from the defaults table.
 */
export const TURN_CAP_WINDOW_DAYS: number = sendBack.turnCapWindowDays;

/**
 The cap a send-back gives a run when no finished run in the window names a length, from the defaults table.
 */
export const SEND_BACK_TURN_CAP_FALLBACK: number = sendBack.turnCapFallback;

/**
 The option specs shared by `start-pi-run-in-a-worktree`, `start-pi-run-when-a-pool-has-room` and
 `retry-pi-run-start-until-a-pool-has-room`.

 Each command composes its accepted options from this list and keeps only the options it alone reads beside its parser. The
 worktree launcher accepts every option of this list and none outside it; the pool gate adds `--counts-only`, `--session-of` and
 the old `--cpu` it forwards; the retrying start adds the gate's options and its own two durations.
 */
export const SHARED_START_OPTION_SPECS: OptionSpecs = {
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
  'last-stretch-seconds': { type: 'string', },
  'report-reserve-seconds': { type: 'string', },
  'runs-folder': { type: 'string', },
  'checkout-folder': { type: 'string', },
  'wait-for-the-git-wrapper': { type: 'boolean', },
};

/**
 Builds one command's option specs with its own options inserted after one shared option, so a refusal names every option in the
 order that command has always named them.

 @param options - the option specs in their declared order

 @param after - the option the inserted options follow

 @param inserted - the command's own options, in their order

 @returns the specs with the inserted options after the named one

 @throws Error when the option named by `after` is not among the given specs

 @example
 ```ts
 const specs = optionSpecsWithOptionsInsertedAfter({
   options: SHARED_START_OPTION_SPECS,
   after: 'prompt',
   inserted: { cpu: { type: 'string' }, },
 },);
 ```
 */
export function optionSpecsWithOptionsInsertedAfter({
  options,
  after,
  inserted,
}: {
  readonly options: OptionSpecs;
  readonly after: string;
  readonly inserted: OptionSpecs;
},): OptionSpecs {
  /**
   The option entries in their declared order.
   */
  const entries = Object.entries(options,);
  /**
   Where the named option stands in that order.
   */
  const at = Object.keys(options,)
    .indexOf(after,);
  if (at === (-1)) {
    throw new Error(`no option named --${after} to insert options after`,);
  }
  return Object.fromEntries([
    ...entries.slice(
      0,
      at + 1,
    ),
    ...Object.entries(inserted,),
    ...entries.slice(at + 1,),
  ],);
}

/**
 The values one run's option words are written from, each optional because a command writes only the settings its run names. The
 order the object lists them in is the order the words are written.
 */
export type OptionWordValues = {
  readonly name?: string;
  readonly branch?: string;
  readonly base?: string;
  readonly promptFile?: string;
  readonly briefFile?: string;
  readonly stateFolder?: string;
  readonly batchFile?: string;
  readonly cpuPercent?: number;
  readonly memory?: string;
  readonly taskCount?: number;
  readonly wallSeconds?: number;
  readonly runNumber?: number;
  readonly session?: string;
  readonly sessionOf?: string;
  readonly provider?: string;
  readonly model?: string;
  readonly turnCap?: number;
  readonly idleSeconds?: number;
  readonly lastStretchSeconds?: number;
  readonly reportReserveSeconds?: number;
  readonly runsFolder?: string;
  readonly checkoutFolder?: string;
  readonly scratchFolder?: string;
  readonly retryCap?: number;
  readonly retryBaseSeconds?: number;
  readonly startPauseSeconds?: number;
  readonly deadlineSeconds?: number;
  readonly periodSeconds?: number;
  readonly runFolder?: string;
  readonly workingFolder?: string;
  readonly noEnforceTaskTimeLimit?: boolean;
};

/**
 A setting a run's option words can name: every checked setting, and the flag that lets one run last longer than its task.
 */
export type OptionWordKey = keyof OptionWordValues;

/**
 The option name each setting of a launcher run is written as, without its leading dashes.
 */
export const LAUNCHER_OPTION_NAMES: Readonly<Record<OptionWordKey, string>> = {
  ...DEFAULT_OPTION_NAMES,
  noEnforceTaskTimeLimit: TASK_TIME_LIMIT_NOT_ENFORCED_OPTION,
};

/**
 The option name each setting of the driver's own run is written as, without its leading dashes. The driver names the prompt file
 and the wall clock differently from the launcher, and the rest of its names match the launcher's.
 */
export const DRIVER_OPTION_NAMES: Readonly<Record<OptionWordKey, string>> = {
  ...LAUNCHER_OPTION_NAMES,
  promptFile: 'prompt-file',
  wallSeconds: 'wall-seconds',
};

/**
 Writes the option words of one run, under one name table, in the order the values object lists its settings.

 A value of `false` writes no word, so a flag that is off stays absent; `true` writes the flag alone; any other value writes
 `--name=value`.

 @param names - the option name table of the command the words are for

 @param values - each setting and its value, in the order that command writes them

 @returns the words, each kept whole

 @example
 ```ts
 const words = optionWordsOf({ names: LAUNCHER_OPTION_NAMES, values: { name: 'a', wallSeconds: 3_600, noEnforceTaskTimeLimit: true, }, },);
 ```
 */
export function optionWordsOf({
  names,
  values,
}: {
  readonly names: Readonly<Record<string, string>>;
  readonly values: OptionWordValues;
}): readonly string[] {
  /**
   The words written so far.
   */
  const words: string[] = [];
  for (const [key, value,] of Object.entries(values,)) {
    if (value === false) {
      continue;
    }
    /**
     The option's name, with the leading dashes the command line carries.
     */
    const flag = `--${names[key]}`;
    words.push((value === true) ? flag : `${flag}=${String(value,)}`,);
  }
  return words;
}

/**
 Writes the words of one retrying start: its own deadline and period, the separator, and the launcher's words for the run.

 @param deadlineSeconds - how long the retrying start keeps asking for a slot

 @param periodSeconds - how long the retrying start waits between asks

 @param launcher - the launcher values the run names

 @returns the retrying start's words, each kept whole

 @example
 ```ts
 const words = retryStartWordsOf({ deadlineSeconds: 7_200, periodSeconds: 30, launcher: { runsFolder: '/runs', name: 'a', branch: 'feat/a', }, },);
 ```
 */
export function retryStartWordsOf({
  deadlineSeconds,
  periodSeconds,
  launcher,
}: {
  readonly deadlineSeconds: number;
  readonly periodSeconds: number;
  readonly launcher: OptionWordValues;
}): readonly string[] {
  return [
    ...optionWordsOf({
      names: LAUNCHER_OPTION_NAMES,
      values: {
        deadlineSeconds,
        periodSeconds,
      },
    },),
    '--',
    ...optionWordsOf({
      names: LAUNCHER_OPTION_NAMES,
      values: launcher,
    },),
  ];
}
