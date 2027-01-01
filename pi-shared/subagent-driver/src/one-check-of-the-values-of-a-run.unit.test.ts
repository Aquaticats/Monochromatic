/**
 Every command that starts a Pi run checks its values through `checkRunSettings`, so every setting and every refusal reads the
 same wherever it is met, and no start command checks a value a second time.

 @module
 */

import {
  readFile,
  readdir,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  MINIMUM_CPU_PERCENT_OF_A_RUN,
  TASK_TIME_LIMIT_NOT_ENFORCED_WORD,
  TASK_TIME_LIMIT_SECONDS,
  batchEntriesIn,
  checkRunSettings,
  parseBatchOptions,
  parseDriverOptions,
  parsePoolGateOptions,
  parseRetryStartOptions,
  parseSendBackOptions,
  parseStartReviewsOptions,
  parseWorktreeLauncherOptions,
  retryWordsOfAReview,
  sendBackLaunchCommandOf,
} from '../dist/final/node/index.mjs';

/**
 The package's source folder, whose start commands are searched for a second check of a value.
 */
const SOURCE_FOLDER = import.meta.dirname;

/**
 Settings and their valid values, covering every key the one check knows.

 `sessionOf` is read under the runs folder, and the folders are absolute because a unit's path properties take only absolute paths.
 */
const VALID = {
  name: 'a',
  branch: 'feat/a',
  base: 'main',
  promptFile: '/prompt.md',
  briefFile: '/brief.md',
  stateFolder: '/state',
  batchFile: '/batch.json',
  cpuPercent: MINIMUM_CPU_PERCENT_OF_A_RUN,
  memory: '1G',
  taskCount: 1,
  wallSeconds: 60,
  runNumber: 1,
  session: '/session.jsonl',
  sessionOf: 'a-1',
  provider: 'p',
  model: 'm',
  turnCap: 8,
  idleSeconds: 0,
  runsFolder: '/runs',
  checkoutFolder: '/checkout',
  scratchFolder: '/scratch',
  retryCap: 0,
  retryBaseSeconds: 1,
  startPauseSeconds: 1,
  deadlineSeconds: 60,
  periodSeconds: 1,
  runFolder: '/run',
  workingFolder: '/work',
} as const;

/**
 Every setting name, in the order `VALID` declares them.
 */
const SETTING_KEYS = Object.keys(VALID,) as readonly (keyof typeof VALID)[];

/**
 The text settings, whose empty value is refused.
 */
const TEXT_KEYS = [
  'name',
  'branch',
  'base',
  'promptFile',
  'briefFile',
  'stateFolder',
  'batchFile',
  'memory',
  'session',
  'provider',
  'model',
  'runsFolder',
  'checkoutFolder',
  'scratchFolder',
  'runFolder',
  'workingFolder',
] as const;

/**
 The numeric settings that must be above zero.
 */
const POSITIVE_NUMBER_KEYS = [
  'cpuPercent',
  'taskCount',
  'wallSeconds',
  'runNumber',
  'turnCap',
  'retryBaseSeconds',
  'startPauseSeconds',
  'deadlineSeconds',
  'periodSeconds',
] as const;

/**
 The invalid value used for each setting in the command adapters.
 */
const INVALID: Readonly<Record<keyof typeof VALID, string | number>> = {
  name: '',
  branch: '',
  base: '',
  promptFile: '',
  briefFile: '',
  stateFolder: '',
  batchFile: '',
  cpuPercent: 2,
  memory: '',
  taskCount: 0,
  wallSeconds: 0,
  runNumber: 0,
  session: '',
  sessionOf: 'elsewhere/a-1',
  provider: '',
  model: '',
  turnCap: 0,
  idleSeconds: -1,
  runsFolder: 'relative/runs',
  checkoutFolder: 'relative/checkout',
  scratchFolder: 'relative/scratch',
  retryCap: -1,
  retryBaseSeconds: 0,
  startPauseSeconds: 0,
  deadlineSeconds: 0,
  periodSeconds: 0,
  runFolder: '',
  workingFolder: '',
};

/**
 Reads one setting's option name as a command line spells it.

 @param key - the setting

 @returns the name without leading dashes

 @example
 ```ts
 const name = optionNameOf('promptFile');
 ```
 */
function optionNameOf(key: keyof typeof VALID,): string {
  const names: Readonly<Record<keyof typeof VALID, string>> = {
    name: 'name',
    branch: 'branch',
    base: 'base',
    promptFile: 'prompt',
    briefFile: 'brief',
    stateFolder: 'state-folder',
    batchFile: 'batch-file',
    cpuPercent: 'cpu-percent',
    memory: 'memory',
    taskCount: 'tasks',
    wallSeconds: 'wall',
    runNumber: 'run',
    session: 'session',
    sessionOf: 'session-of',
    provider: 'provider',
    model: 'model',
    turnCap: 'turn-cap',
    idleSeconds: 'idle-seconds',
    runsFolder: 'runs-folder',
    checkoutFolder: 'checkout-folder',
    scratchFolder: 'scratch-folder',
    retryCap: 'retry-cap',
    retryBaseSeconds: 'retry-base-seconds',
    startPauseSeconds: 'start-pause-seconds',
    deadlineSeconds: 'deadline-seconds',
    periodSeconds: 'period-seconds',
    runFolder: 'run-folder',
    workingFolder: 'working-folder',
  };
  return names[key];
}

/**
 Reads one setting's option name as the driver writes it.

 @param key - the setting

 @returns the name without leading dashes

 @example
 ```ts
 const name = optionNameOfDriver('promptFile');
 ```
 */
function optionNameOfDriver(key: keyof typeof VALID,): string {
  if (key === 'promptFile') {
    return 'prompt-file';
  }
  if (key === 'wallSeconds') {
    return 'wall-seconds';
  }
  return optionNameOf(key,);
}

/**
 Says the shared words a refused setting must be refused with.

 @param key - the setting

 @param option - the option name the command wrote

 @param value - the refused value

 @returns the words the refusal must carry

 @example
 ```ts
 const words = sharedRefusalOf({ key: 'name', option: 'name', value: '', });
 ```
 */
function sharedRefusalOf({
  key,
  option,
  value,
}: {
  readonly key: keyof typeof VALID;
  readonly option: string;
  readonly value: string | number;
}): string {
  if (key === 'runsFolder') {
    return `the runs folder '${String(value)}' is not an absolute path`;
  }
  if (key === 'checkoutFolder') {
    return `the checkout folder '${String(value)}' is not an absolute path`;
  }
  if (key === 'scratchFolder') {
    return `--${option} must be an absolute path`;
  }
  if (key === 'sessionOf') {
    return `--${option}=${JSON.stringify(String(value,),)} names no run folder`;
  }
  if (key === 'cpuPercent') {
    return `--${option}=${String(value)} is too small to start a Pi run`;
  }
  if (key === 'idleSeconds') {
    return `--${option} must be zero or more seconds`;
  }
  if (key === 'retryCap') {
    return `--${option} must be a whole number of attempts`;
  }
  if ((POSITIVE_NUMBER_KEYS as readonly string[]).includes(key,)) {
    return `--${option} must be a number above zero`;
  }
  return `--${option} is required`;
}

/**
 Reads the message of an error a refusal threw.

 @param refused - the call that must throw

 @returns the error's message

 @example
 ```ts
 const message = messageOf(() => checkRunSettings({ values: {}, required: ['name'], errorOf: Error, }));
 ```
 */
function messageOf(refused: () => unknown,): string {
  try {
    refused();
  }
  catch (error) {
    return (error as Error).message;
  }
  throw new Error('the call was accepted',);
}

/**
 Builds a command line from option words, replacing one option's value when a case names one.

 @param base - the option words and their valid values

 @param changed - the option name to replace and its value

 @returns the words, each whole

 @example
 ```ts
 const words = wordsOf({ base: { '--name': 'a', }, changed: { option: '--name', value: 'b', }, });
 ```
 */
function wordsOf({
  base,
  changed,
}: {
  readonly base: Readonly<Record<string, string>>;
  readonly changed?: { readonly option: string; readonly value: string };
}): readonly string[] {
  const entries = { ...base, };
  if (changed !== undefined) {
    entries[changed.option] = changed.value;
  }
  return Object.entries(entries,)
    .map(([option, value,],) => `${option}=${value}`,);
}

/**
 One command that starts or hands on a run's settings, with how its own words name each setting.

 The command's `parse` takes one setting and one value and reads a complete command with that setting set to that value.
 */
type CommandUnderTest = {
  /**
   The command's name in a failure.
   */
  readonly name: string;

  /**
   The settings the command takes.
   */
  readonly keys: readonly (keyof typeof VALID)[];

  /**
   How this command names one setting, without leading dashes.
   */
  readonly optionOf: (key: keyof typeof VALID) => string;

  /**
   Reads a complete command with one setting set to a value.
   */
  readonly parse: (key: keyof typeof VALID, value: string | number) => unknown;

  /**
   Settings whose invalid value this command deliberately treats as absent or leaves for a later command.
   */
  readonly skipInvalid?: readonly (keyof typeof VALID)[];
};

/**
 The commands that start a run or hand its settings to one that does.
 */
const COMMANDS: readonly CommandUnderTest[] = [
  {
    name: 'drive-pi-subagent',
    keys: [
      'runFolder',
      'workingFolder',
      'promptFile',
      'scratchFolder',
      'provider',
      'model',
      'session',
      'wallSeconds',
      'idleSeconds',
      'turnCap',
      'retryCap',
      'retryBaseSeconds',
      'startPauseSeconds',
    ],
    optionOf: optionNameOfDriver,
    parse: function parseDriver(key, value) {
      return parseDriverOptions(wordsOf({
        base: {
          '--run-folder': '/run',
          '--working-folder': '/work',
          '--prompt-file': '/prompt',
          '--provider': 'p',
          '--model': 'm',
          '--wall-seconds': '60',
          '--turn-cap': '8',
        },
        changed: {
          option: `--${optionNameOfDriver(key,)}`,
          value: String(value,),
        },
      },),);
    },
  },
  {
    name: 'start-pi-run-in-a-worktree',
    keys: [
      'name',
      'branch',
      'base',
      'promptFile',
      'cpuPercent',
      'memory',
      'taskCount',
      'wallSeconds',
      'runNumber',
      'session',
      'provider',
      'model',
      'turnCap',
      'idleSeconds',
      'runsFolder',
      'checkoutFolder',
    ],
    optionOf: optionNameOf,
    parse: function parseLauncher(key, value) {
      return parseWorktreeLauncherOptions({
        commandLine: wordsOf({
          base: {
            '--name': 'a',
            '--branch': 'feat/a',
            '--prompt': '/prompt',
            '--cpu-percent': String(MINIMUM_CPU_PERCENT_OF_A_RUN,),
            '--memory': '1G',
            '--tasks': '1',
            '--wall': '60',
            '--runs-folder': '/runs',
            '--checkout-folder': '/repo',
          },
          changed: {
            option: `--${optionNameOf(key,)}`,
            value: String(value,),
          },
        },),
        checkoutFolder: '/repo',
      },);
    },
  },
  {
    name: 'start-pi-run-when-a-pool-has-room',
    keys: [
      'name',
      'runsFolder',
      'sessionOf',
      'branch',
      'base',
      'promptFile',
      'cpuPercent',
      'memory',
      'taskCount',
      'wallSeconds',
      'runNumber',
      'session',
      'provider',
      'model',
      'turnCap',
      'idleSeconds',
      'checkoutFolder',
    ],
    optionOf: optionNameOf,
    parse: function parseGate(key, value) {
      return parsePoolGateOptions(wordsOf({
        base: {
          '--name': 'a',
          '--runs-folder': '/runs',
        },
        changed: {
          option: `--${optionNameOf(key,)}`,
          value: String(value,),
        },
      },),);
    },
  },
  {
    name: 'retry-pi-run-start-until-a-pool-has-room',
    keys: [
      'deadlineSeconds',
      'periodSeconds',
      'runsFolder',
      'name',
      'sessionOf',
      'branch',
      'base',
      'promptFile',
      'cpuPercent',
      'memory',
      'taskCount',
      'wallSeconds',
      'runNumber',
      'session',
      'provider',
      'model',
      'turnCap',
      'idleSeconds',
      'checkoutFolder',
    ],
    optionOf: optionNameOf,
    parse: function parseRetry(key, value) {
      return parseRetryStartOptions(wordsOf({
        base: {
          '--deadline-seconds': '60',
          '--period-seconds': '1',
          '--runs-folder': '/runs',
          '--name': 'a',
        },
        changed: {
          option: `--${optionNameOf(key,)}`,
          value: String(value,),
        },
      },),);
    },
  },
  {
    name: 'start-pi-runs-from-a-batch-list options',
    keys: [
      'batchFile',
      'runsFolder',
      'deadlineSeconds',
    ],
    optionOf: optionNameOf,
    parse: function parseBatch(key, value) {
      return parseBatchOptions(wordsOf({
        base: {
          '--batch-file': '/batch.json',
          '--runs-folder': '/runs',
          '--deadline-seconds': '60',
        },
        changed: {
          option: `--${optionNameOf(key,)}`,
          value: String(value,),
        },
      },),);
    },
  },
  {
    name: 'entries of a batch list',
    keys: [
      'name',
      'branch',
      'base',
      'promptFile',
      'cpuPercent',
      'memory',
      'taskCount',
      'wallSeconds',
      'runNumber',
      'session',
      'sessionOf',
      'provider',
      'model',
    ],
    optionOf: optionNameOf,
    parse: function parseEntry(key, value) {
      const fieldOf: Readonly<Record<string, string>> = {
        promptFile: 'prompt',
        taskCount: 'tasks',
        wallSeconds: 'wall',
        runNumber: 'run',
      };
      const entry = {
        name: 'a',
        branch: 'feat/a',
        [fieldOf[key] ?? key]: value,
      };
      return batchEntriesIn({
        shown: JSON.stringify([entry,],),
        listFile: 'batch.json',
      },);
    },
    skipInvalid: ['sessionOf',],
  },
  {
    name: 'send-back-an-ended-agent',
    keys: [
      'name',
      'runNumber',
      'briefFile',
      'stateFolder',
      'branch',
      'runsFolder',
      'checkoutFolder',
      'turnCap',
    ],
    optionOf: optionNameOf,
    parse: function parseSendBack(key, value) {
      const entries: Record<string, string> = {
        '--name': 'a',
        '--run': '1',
        ...((key === 'briefFile') ? {} : { '--turn-cap-continue': '', }),
        [`--${optionNameOf(key,)}`]: String(value,),
      };
      return parseSendBackOptions(Object.entries(entries,)
        .map(function wordOf([option, optionValue,],) {
          return (option === '--turn-cap-continue') ? option : `${option}=${optionValue}`;
        },),);
    },
  },
  {
    name: 'send-back launch unit',
    keys: [
      'name',
      'branch',
      'promptFile',
      'session',
      'runNumber',
      'turnCap',
      'runsFolder',
      'checkoutFolder',
      'cpuPercent',
      'memory',
      'taskCount',
      'wallSeconds',
      'provider',
      'model',
    ],
    optionOf: optionNameOf,
    parse: function parseSendBackLaunch(key, value) {
      const argumentOf: Readonly<Record<string, string>> = {
        runNumber: 'newRunNumber',
        session: 'sessionFile',
      };
      const base = {
        checkoutFolder: '/repo',
        runsFolder: '/runs',
        name: 'a',
        newRunNumber: 1,
        branch: 'feat/a',
        promptFile: '/prompt',
        sessionFile: '/session',
        turnCap: 1,
        cpuPercent: MINIMUM_CPU_PERCENT_OF_A_RUN,
        memory: '1G',
        taskCount: 1,
        wallSeconds: 60,
        provider: 'p',
        model: 'm',
      };
      return sendBackLaunchCommandOf({
        run: {
          ...base,
          [argumentOf[key] ?? key]: value,
        },
        unit: {
          name: 'launch-a-1',
          cpuPercent: 100,
          memory: '1G',
          taskCount: 256,
          ioWeight: 1,
        },
        sessionPath: '/bin',
        home: '/home/a',
        node: '/bin/node',
        launcherEntry: '/launcher',
      },);
    },
  },
  {
    name: 'start-reviews-of-finished-branches',
    keys: [
      'name',
      'promptFile',
      'branch',
      'runsFolder',
      'checkoutFolder',
    ],
    optionOf: function optionOfStartReviews(key,) {
      if (key === 'name') {
        return 'integration';
      }
      if (key === 'promptFile') {
        return 'source';
      }
      return optionNameOf(key,);
    },
    parse: function parseReviews(key, value) {
      return parseStartReviewsOptions({
        commandLine: wordsOf({
          base: {
            '--branch': 'feat/a',
            '--integration': 'main',
            '--source': '/src',
            '--runs-folder': '/runs',
          },
          ...((key === 'checkoutFolder')
            ? {}
            : { changed: {
              option: `--${(key === 'name') ? 'integration' : ((key === 'promptFile') ? 'source' : optionNameOf(key,))}`,
              value: String(value,),
            }, }),
        },),
        checkoutFolder: (key === 'checkoutFolder') ? String(value,) : '/repo',
      },);
    },
  },
  {
    name: 'retry words of a review',
    keys: [
      'base',
      'promptFile',
      'runsFolder',
      'checkoutFolder',
    ],
    optionOf: optionNameOf,
    parse: function parseReviewWords(key, value) {
      return retryWordsOfAReview({
        review: 'a',
        commit: (key === 'base') ? String(value,) : 'abc123',
        briefFile: (key === 'promptFile') ? String(value,) : '/brief.md',
        runsFolder: (key === 'runsFolder') ? String(value,) : '/runs',
        checkoutFolder: (key === 'checkoutFolder') ? String(value,) : '/repo',
      },);
    },
  },
];

/**
 The start command files that may only hand values to the one check, never check them again.

 `batch-list.ts` and `parse-batch-options.ts` read structured list fields and resolve one prompt's relative path, which is not a
 value check; they are searched for numeric and option checks rather than for `isAbsolute`.
 */
const START_COMMAND_FILES = [
  'absolute-folder-of-a-run.ts',
  'batch-list.ts',
  'checking-a-batch-entry.ts',
  'checking-a-time-limit.ts',
  'checking-the-values-of-a-run.ts',
  'parse-batch-options.ts',
  'parse-driver-options.ts',
  'parse-pool-gate-options.ts',
  'parse-retry-start-options.ts',
  'parse-send-back-options.ts',
  'parse-start-reviews-options.ts',
  'parse-worktree-launcher-options.ts',
  'reviews-of-finished-branches.ts',
  'send-back-launch-command.ts',
  'the-time-limit-of-one-task.ts',
] as const;

/**
 Drops line and block comments from a source file, so an example in a doc comment is not searched as code.

 @param source - the source text

 @returns its code lines without comments

 @example
 ```ts
 const code = codeWithoutComments('// example\nconst a = 1;\n');
 ```
 */
function codeWithoutComments(source: string,): string {
  const state: { inBlock: boolean; readonly kept: string[] } = {
    inBlock: false,
    kept: [],
  };
  for (const line of source.split('\n',)) {
    const trimmed = line.trim();
    if (state.inBlock) {
      if (trimmed.includes('*/',)) {
        state.inBlock = false;
      }
      continue;
    }
    if (trimmed.startsWith('/*',)) {
      if (!trimmed.includes('*/',)) {
        state.inBlock = true;
      }
      continue;
    }
    if (trimmed.startsWith('//',)) {
      continue;
    }
    const commentAt = line.indexOf('//',);
    state.kept.push((commentAt === (-1)) ? line : line.slice(0, commentAt,),);
  }
  return state.kept.join('\n',);
}

await describe({
  name: '',
  children: [
    describe({
      name: checkRunSettings.name,
      children: [
        it({
          name: 'accepts and normalizes every setting in the one table',
          fn: async () => {
            const checked = checkRunSettings({
              values: VALID,
              required: SETTING_KEYS,
              errorOf: Error,
            },);
            for (const key of SETTING_KEYS) {
              expect(checked[key],).toBe(VALID[key],);
            }
            expect(checked.sessionOf,).toBe('a-1',);
          },
        },),
        it({
          name: 'requires every setting with the same sentence and the command\'s own option name',
          fn: async () => {
            for (const key of SETTING_KEYS) {
              expect(messageOf(() => checkRunSettings({
                values: {},
                required: [key,],
                errorOf: Error,
              },),),).toContain(`--${optionNameOf(key,)} is required.`,);
            }
            expect(messageOf(() => checkRunSettings({
              values: {},
              required: ['name',],
              optionNames: { name: 'integration', },
              errorOf: Error,
            },),),).toContain('--integration is required.',);
          },
        },),
        it({
          name: 'refuses an empty or non-text value for every text setting with the same words',
          fn: async () => {
            for (const key of TEXT_KEYS) {
              expect(messageOf(() => checkRunSettings({
                values: { [key]: '', },
                errorOf: Error,
              },),),).toContain(`--${optionNameOf(key,)} is required.`,);
              expect(messageOf(() => checkRunSettings({
                values: { [key]: 42, },
                errorOf: Error,
              },),),).toContain(`--${optionNameOf(key,)} is required.`,);
            }
            expect(messageOf(() => checkRunSettings({
              values: { sessionOf: 42, runsFolder: '/runs', },
              errorOf: Error,
            },),),).toContain('--session-of is required.',);
          },
        },),
        it({
          name: 'refuses every numeric setting\'s zero, negative, non-number and infinite values with the same words',
          fn: async () => {
            for (const key of POSITIVE_NUMBER_KEYS) {
              for (const value of ['0', '-1', 'soon', 'Infinity',]) {
                expect(messageOf(() => checkRunSettings({
                  values: { [key]: value, },
                  errorOf: Error,
                },),),).toContain(`--${optionNameOf(key,)} must be a number above zero`,);
              }
            }
            expect(messageOf(() => checkRunSettings({
              values: { idleSeconds: 'soon', },
              errorOf: Error,
            },),),).toContain('--idle-seconds must be a number of seconds',);
            expect(messageOf(() => checkRunSettings({
              values: { idleSeconds: -1, },
              errorOf: Error,
            },),),).toContain('--idle-seconds must be zero or more seconds',);
            expect(messageOf(() => checkRunSettings({
              values: { idleSeconds: 'Infinity', },
              errorOf: Error,
            },),),).toContain('--idle-seconds must be a number of seconds whose milliseconds stay finite',);
            for (const value of ['-1', '1.5', 'soon', 'Infinity',]) {
              expect(messageOf(() => checkRunSettings({
                values: { retryCap: value, },
                errorOf: Error,
              },),),).toContain('--retry-cap must be a whole number of attempts',);
            }
          },
        },),
        it({
          name: 'refuses whole-number settings that are not whole numbers with the same words',
          fn: async () => {
            for (const key of ['runNumber', 'turnCap',] as const) {
              expect(messageOf(() => checkRunSettings({
                values: { [key]: '1.5', },
                wholeNumbers: [key,],
                errorOf: Error,
              },),),).toContain(`--${optionNameOf(key,)} must be a whole number above zero`,);
              expect(() => checkRunSettings({
                values: { [key]: '1', },
                wholeNumbers: [key,],
                errorOf: Error,
              },),).not.toThrow();
            }
          },
        },),
        it({
          name: 'refuses every relative folder and every session-of value that names no run folder',
          fn: async () => {
            for (const key of ['runsFolder', 'checkoutFolder',] as const) {
              expect(messageOf(() => checkRunSettings({
                values: { [key]: 'relative/folder', },
                errorOf: Error,
              },),),).toContain(`the ${(key === 'runsFolder') ? 'runs' : 'checkout'} folder 'relative/folder' is not an absolute path`,);
            }
            expect(messageOf(() => checkRunSettings({
              values: { scratchFolder: 'relative/scratch', },
              errorOf: Error,
            },),),).toContain('--scratch-folder must be an absolute path',);
            expect(messageOf(() => checkRunSettings({
              values: { sessionOf: 'elsewhere/a-1', runsFolder: '/runs', },
              errorOf: Error,
            },),),).toContain('--session-of="elsewhere/a-1" names no run folder',);
            expect(() => checkRunSettings({
              values: { sessionOf: '/runs/a-1', runsFolder: '/runs', },
              errorOf: Error,
            },),).not.toThrow();
          },
        },),
        it({
          name: 'refuses a processor share too small for a start in the one sentence',
          fn: async () => {
            expect(messageOf(() => checkRunSettings({
              values: { cpuPercent: 2, },
              errorOf: Error,
            },),),).toContain('--cpu-percent=2 is too small to start a Pi run',);
          },
        },),
        it({
          name: 'refuses a time limit above a task\'s unless the exception is given, and gives each writer its own limit words',
          fn: async () => {
            const above = String(TASK_TIME_LIMIT_SECONDS + 1,);
            expect(messageOf(() => checkRunSettings({
              values: { wallSeconds: above, },
              errorOf: Error,
            },),),).toContain(`--wall=${above} lets this run last`,);
            expect(messageOf(() => checkRunSettings({
              values: { wallSeconds: above, },
              errorOf: Error,
            },),),).toContain(`add ${TASK_TIME_LIMIT_NOT_ENFORCED_WORD}`,);
            expect(() => checkRunSettings({
              values: { wallSeconds: above, noEnforceTaskTimeLimit: true, },
              errorOf: Error,
            },),).not.toThrow();
            expect(messageOf(() => checkRunSettings({
              values: { wallSeconds: above, },
              wallRule: 'limit-only',
              taskLimit: {
                limitOf: function limitOf(seconds,) {
                  return `"wall": ${String(seconds,)}`;
                },
                exception: '"noEnforceTaskTimeLimit": true to its entry',
              },
              errorOf: Error,
            },),),).toContain(`"wall": ${above} lets this run last`,);
            expect(() => checkRunSettings({
              values: { wallSeconds: above, noEnforceTaskTimeLimit: true, },
              wallRule: 'limit-only',
              taskLimit: { enforce: false, },
              errorOf: Error,
            },),).not.toThrow();
            expect(() => checkRunSettings({
              values: {},
              wallRule: 'limit-only',
              errorOf: Error,
            },),).not.toThrow();
          },
        },),
        it({
          name: 'appends the command\'s usage and uses its own error builder on every refusal',
          fn: async () => {
            const message = messageOf(() => checkRunSettings({
              values: {},
              required: ['name',],
              usage: 'a-command --name=<name>',
              errorOf: Error,
            },),);
            expect(message,).toBe('--name is required.\nUsage: a-command --name=<name>',);
          },
        },),
      ],
    },),
    describe({
      name: 'every start command',
      children: [
        ...COMMANDS.map((command,) => it({
          name: `${command.name} accepts every setting it takes through ${checkRunSettings.name}`,
          fn: async () => {
            for (const key of command.keys) {
              expect(() => command.parse(
                key,
                VALID[key],
              ),).not.toThrow();
            }
          },
        },),),
        ...COMMANDS.map((command,) => it({
          name: `${command.name} refuses each invalid setting in the shared words`,
          fn: async () => {
            for (const key of command.keys) {
              if (command.skipInvalid?.includes(key) === true) {
                continue;
              }
              const option = command.optionOf(key,);
              const value = INVALID[key];
              expect(messageOf(() => command.parse(
                key,
                value,
              ),),).toContain(sharedRefusalOf({
                key,
                option,
                value,
              },),);
            }
          },
        },),),
        it({
          name: 'send-back refuses a run number or turn cap that is not a whole number with the shared words',
          fn: async () => {
            for (const key of ['runNumber', 'turnCap',] as const) {
              const words = (key === 'runNumber')
                ? ['--name=a', '--run=1.5', '--turn-cap-continue',]
                : ['--name=a', '--run=1', '--turn-cap-continue', '--turn-cap=1.5',];
              expect(messageOf(() => parseSendBackOptions(words,),),).toContain(`--${optionNameOf(key,)} must be a whole number above zero`,);
            }
          },
        },),
      ],
    },),
    describe({
      name: 'no second check of the same value',
      children: [
        it({
          name: 'finds no direct value check in any start command file outside the shared helper and its refusals',
          fn: async () => {
            const entries = await readdir(
              SOURCE_FOLDER,
              { withFileTypes: true, },
            );
            const names = entries
              .filter(function isASource(entry,) {
                return entry.isFile() && entry.name.endsWith('.ts',) && (!entry.name.endsWith('.test.ts',));
              },)
              .map(function nameOf(entry,) {
                return entry.name;
              },);
            for (const file of START_COMMAND_FILES) {
              expect(names,).toContain(file,);
            }
            const forbidden = [
              'requiredText(',
              'requiredPositiveNumber(',
              'requiredSeconds(',
              'requiredNonNegativeSeconds(',
              'Number.isFinite(',
              'Number.isNaN(',
              'Number.isSafeInteger(',
              'Number.isInteger(',
              'Number(',
              'parseInt(',
              'cpuPercentIsTooSmall(',
              'isAboveTheTaskTimeLimit(',
              'must be a number above zero',
              'must be a whole number',
              'is too small to start a Pi run',
              'names no run folder',
            ];
            const sharedFiles = new Set([
              'checking-the-values-of-a-run.ts',
              'absolute-folder-of-a-run.ts',
              'checking-a-batch-entry.ts',
              'checking-a-time-limit.ts',
              'the-time-limit-of-one-task.ts',
            ],);
            const files = START_COMMAND_FILES.filter(function isAStartCommand(file,) {
              return !sharedFiles.has(file,);
            },);
            const codes = await Promise.all(files.map(async function codeOf(file,) {
              return [file, codeWithoutComments(await readFile(join(SOURCE_FOLDER, file,), 'utf8',),),] as const;
            },),);
            for (const [file, code,] of codes) {
              for (const needle of forbidden) {
                expect({
                  file,
                  needle,
                  found: code.includes(needle,),
                },).toEqual({
                  file,
                  needle,
                  found: false,
                },);
              }
            }
          },
        },),
        it({
          name: 'finds every start command parser calling the one check or its two setting helpers',
          fn: async () => {
            const parserFiles = [
              'parse-batch-options.ts',
              'parse-driver-options.ts',
              'parse-pool-gate-options.ts',
              'parse-retry-start-options.ts',
              'parse-send-back-options.ts',
              'parse-start-reviews-options.ts',
              'parse-worktree-launcher-options.ts',
              'send-back-launch-command.ts',
              'reviews-of-finished-branches.ts',
              'batch-list.ts',
            ];
            const codes = await Promise.all(parserFiles.map(async function codeOf(file,) {
              return [file, await readFile(join(SOURCE_FOLDER, file,), 'utf8',),] as const;
            },),);
            for (const [file, code,] of codes) {
              expect({
                file,
                calls: code.includes('checkRunSettings(',) || code.includes('checkABatchEntry(',)
                  || code.includes('secondsWithinTheTaskTimeLimit(',),
              },).toEqual({
                file,
                calls: true,
              },);
            }
          },
        },),
      ],
    },),
  ],
},);
