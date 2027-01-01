/**
 The defaults of a run stand in one table in `run-settings-of-one-run.ts`: the words every start command hands on for a caller
 who names nothing are the ones it handed on before the table existed, and no source outside that file declares a second copy of
 a default.

 The recorded words were taken from the built package on 2026-12-23, before the defaults moved into the table.

 @module
 */

import {
  mkdtemp,
  readdir,
  readFile,
  rm,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  LAUNCH_UNIT_CPU_PERCENT,
  LAUNCH_UNIT_IO_WEIGHT,
  LAUNCH_UNIT_MEMORY,
  LAUNCH_UNIT_TASK_COUNT,
  lastStretchSecondsForWallClock,
  reportReserveSecondsForWallClock,
  RUN_DEFAULTS,
  RUN_UNIT_CPU_PERCENT,
  RUN_UNIT_MEMORY,
  RUN_UNIT_TASK_COUNT,
  RUN_WALL_SECONDS,
  SEND_BACK_MODEL,
  SEND_BACK_PROVIDER,
  entryOfARound,
  launcherArgumentsOf,
  parseBatchOptions,
  parseDriverOptions,
  parseFixBriefOptions,
  parsePoolGateOptions,
  parseRetryStartOptions,
  parseStartReviewsOptions,
  parseWorktreeLauncherOptions,
  retryWordsOf,
  retryWordsOfAReview,
  sendBackLaunchCommandOf,
  turnCapOfASendBack,
} from '../dist/final/node/index.mjs';

/**
 The package's source folder, whose files are searched for second copies of a default.
 */
const SOURCE_FOLDER = import.meta.dirname;

/**
 The file that owns the one defaults table: a default anywhere else is caught as a second copy.
 */
const TABLE_FILE = 'run-settings-of-one-run.ts';

/**
 The table's own parts, destructured once so every read below names one member.
 */
const {
  review,
  runsFolderInHome,
  sendBack,
  writer,
} = RUN_DEFAULTS;

/**
 The parts below the home directory where the runs of this package live, as recorded before the table.
 */
const RECORDED_RUNS_FOLDER = join(
  homedir(),
  'temp',
  'agent',
  'pi-runs',
);

/**
 The parts below the home directory where reviews live, as recorded before the table.
 */
const RECORDED_REVIEWS_FOLDER = join(
  homedir(),
  'temp',
  'agent',
  'change-reviews',
);

/**
 One default whose value no source outside the table may declare.
 */
type DefaultGuard = {
  /**
   The default's name in a failure.
   */
  readonly name: string;

  /**
   Identifier names that declare this default.
   */
  readonly identifiers: readonly string[];

  /**
   Literal values the declaration may assign, as the source writes them.
   */
  readonly values: readonly string[];

  /**
   Whether the values are searched for anywhere in the code, not only after an identifier.
   */
  readonly anywhere: boolean;
};

/**
 Says whether a character can be part of an identifier.

 @param character - the character, or empty text past the end

 @returns whether it is a letter, digit, `_` or `$`

 @example
 ```ts
 const part = isIdentifierCharacter('a');
 ```
 */
function isIdentifierCharacter(character: string,): boolean {
  return (('a' <= character) && (character <= 'z'))
    || (('A' <= character) && (character <= 'Z'))
    || (('0' <= character) && (character <= '9'))
    || (character === '_')
    || (character === '$');
}

/**
 Renders a whole number with digit separators every three digits.

 @param value - the whole number

 @returns its digits with `_` separators

 @example
 ```ts
 const shown = withDigitSeparators(3_600);
 ```
 */
function withDigitSeparators(value: number,): string {
  return (function group() {
    const digits = String(value,)
      .split('',);
    const parts: string[] = [];
    let end = digits.length;
    while (end > 0) {
      parts.unshift(digits.slice(
        Math.max(
          end - 3,
          0,
        ),
        end,
      )
        .join('',),);
      end -= 3;
    }
    return parts.join('_',);
  })();
}

/**
 Renders the text forms a whole number may take in source, with or without digit separators.

 @param value - the whole number

 @returns each form it may be written in

 @example
 ```ts
 const forms = numericForms(3_600);
 ```
 */
function numericForms(value: number,): readonly string[] {
  return [...new Set([String(value,), withDigitSeparators(value,),],),];
}

/**
 Keeps the code of a TypeScript source and drops its comments, so an example naming a default is not read as a second copy of it.

 @param source - the source text

 @returns the same text with line and block comments replaced by a space

 @example
 ```ts
 const code = codeWithoutComments('const a = 1; // one\n');
 ```
 */
function codeWithoutComments(source: string,): string {
  return (function read() {
    /**
     The code kept so far.
     */
    const kept: string[] = [];
    /**
     The quote that opened the string currently being read, or empty text outside a string.
     */
    let quote = '';
    /**
     Where the reader stands in the source.
     */
    let index = 0;
    while (index < source.length) {
      const character = source.charAt(index,);
      if (quote !== '') {
        kept.push(character,);
        if (character === '\\') {
          kept.push(source.charAt(index + 1,),);
          index += 2;
          continue;
        }
        if (character === quote) {
          quote = '';
        }
        index += 1;
        continue;
      }
      if ((character === '\'') || (character === '"') || (character === '`')) {
        quote = character;
        kept.push(character,);
        index += 1;
        continue;
      }
      if ((character === '/') && (source.charAt(index + 1,) === '/')) {
        const end = source.indexOf('\n', index,);
        index = (end === (-1)) ? source.length : end;
        continue;
      }
      if ((character === '/') && (source.charAt(index + 1,) === '*')) {
        const end = source.indexOf('*/', index + 2,);
        index = (end === (-1)) ? source.length : end + 2;
        kept.push(' ',);
        continue;
      }
      kept.push(character,);
      index += 1;
    }
    return kept.join('',);
  })();
}

/**
 Collapses every run of whitespace into one space, so a declaration split across lines reads as one.

 @param text - the text to collapse

 @returns the text with one space between words

 @example
 ```ts
 const oneLine = collapsesWhitespace('const a = 1;\n');
 ```
 */
function collapsesWhitespace(text: string,): string {
  return (function read() {
    const kept: string[] = [];
    let pendingSpace = false;
    for (const character of text) {
      if ((character === ' ') || (character === '\t') || (character === '\n') || (character === '\r')) {
        pendingSpace = kept.length > 0;
        continue;
      }
      if (pendingSpace) {
        kept.push(' ',);
        pendingSpace = false;
      }
      kept.push(character,);
    }
    return kept.join('',);
  })();
}

/**
 Reads the identifier that starts at one place of collapsed code.

 @param text - the collapsed code

 @param start - where the identifier starts

 @returns the identifier and where it ends

 @example
 ```ts
 const read = readIdentifierAt('const a = 1;', 6);
 ```
 */
function readIdentifierAt(text: string, start: number,): {
  readonly name: string;
  readonly end: number
} {
  return (function read() {
    let end = start;
    while ((end < text.length) && isIdentifierCharacter(text.charAt(end,),)) {
      end += 1;
    }
    return {
      name: text.slice(
        start,
        end,
      ),
      end,
    };
  })();
}

/**
 Reads the token that starts at one place of collapsed code, ending at whitespace or at punctuation that closes a value.

 @param text - the collapsed code

 @param start - where the token starts

 @returns the token and where it ends

 @example
 ```ts
 const read = readTokenAt('wallSeconds = 3_600;', 14);
 ```
 */
function readTokenAt(text: string, start: number,): {
  readonly token: string;
  readonly end: number
} {
  return (function read() {
    let end = start;
    while (end < text.length) {
      const character = text.charAt(end,);
      if ((character === ' ') || (character === ';') || (character === ',') || (character === ')') || (character === '}')) {
        break;
      }
      end += 1;
    }
    return {
      token: text.slice(
        start,
        end,
      ),
      end,
    };
  })();
}

/**
 Says whether collapsed code holds one value anywhere, whole and apart from larger identifiers or numbers.

 @param text - the collapsed code

 @param value - the value as the source writes it

 @returns whether the value stands alone in the code

 @example
 ```ts
 const found = containsValue('const a = 800;', '800');
 ```
 */
function containsValue(text: string, value: string,): boolean {
  return (function scan() {
    let from = 0;
    while (from <= text.length) {
      const found = text.indexOf(
        value,
        from,
      );
      if (found === (-1)) {
        return false;
      }
      const before = text.charAt(found - 1,);
      const after = text.charAt(found + value.length,);
      if (value.startsWith('\'',)
        || ((!isIdentifierCharacter(before,)) && (before !== '.') && (!isIdentifierCharacter(after,)) && (after !== '.'))) {
        return true;
      }
      from = found + 1;
    }
    return false;
  })();
}

/**
 Says whether code outside the table declares one default, either by assigning one of its literal values anywhere or by assigning
 one of them to an identifier that names the setting.

 @param code - the file's code without comments

 @param guard - the default searched for

 @returns whether the file holds a second copy of that default

 @example
 ```ts
 const copied = declaresDefault("const BATCH_DEFAULT_MEMORY = '12G';", guard);
 ```
 */
function declaresDefault(code: string, guard: DefaultGuard,): boolean {
  return (function scan() {
    const collapsed = collapsesWhitespace(code,);
    for (const value of guard.values) {
      if (guard.anywhere && containsValue(collapsed, value,)) {
        return true;
      }
    }
    let at = 0;
    while (at < collapsed.length) {
      const character = collapsed.charAt(at,);
      if ((!isIdentifierCharacter(character,)) || (('0' <= character) && (character <= '9'))) {
        at += 1;
        continue;
      }
      const found = readIdentifierAt(collapsed, at,);
      if (!guard.identifiers.includes(found.name,)) {
        at = found.end;
        continue;
      }
      let cursor = found.end;
      while (collapsed.charAt(cursor,) === ' ') {
        cursor += 1;
      }
      const after = collapsed.charAt(cursor,);
      if ((after === '=') && (collapsed.charAt(cursor + 1,) !== '=')) {
        cursor += 2;
        while (collapsed.charAt(cursor,) === ' ') {
          cursor += 1;
        }
        const value = readTokenAt(
          collapsed,
          cursor,
        );
        if (guard.values.includes(value.token,)) {
          return true;
        }
      }
      if (after === ':') {
        cursor += 1;
        while (collapsed.charAt(cursor,) === ' ') {
          cursor += 1;
        }
        const first = readTokenAt(
          collapsed,
          cursor,
        );
        if ((first.token === 'string') || (first.token === 'number') || (first.token === 'boolean')) {
          cursor = first.end;
          while (collapsed.charAt(cursor,) === ' ') {
            cursor += 1;
          }
          if (collapsed.charAt(cursor,) === '=') {
            cursor += 1;
            while (collapsed.charAt(cursor,) === ' ') {
              cursor += 1;
            }
            const value = readTokenAt(
              collapsed,
              cursor,
            );
            if (guard.values.includes(value.token,)) {
              return true;
            }
          }
        }
        else if (guard.values.includes(first.token,)) {
          return true;
        }
      }
      at = found.end;
    }
    return false;
  })();
}

/**
 The provider and model pairs a start or a round entry names when its caller names none.
 */
const PROVIDER_AND_MODEL_DEFAULTS: readonly string[] = [
  RUN_DEFAULTS.provider,
  RUN_DEFAULTS.model,
  review.provider,
  review.model,
  writer.provider,
  writer.model,
];

/**
 The provider and model defaults whose text is unlike any other provider or model name in the package, so an occurrence anywhere is
 a copy. Neuralwatt is a pool's name too, so a second copy of that default is caught by the name it is declared under.
 */
const UNIQUE_PROVIDER_AND_MODEL_DEFAULTS: readonly string[] = [
  RUN_DEFAULTS.model,
  review.provider,
  review.model,
  writer.provider,
  writer.model,
];

/**
 Every default no file outside the table may declare again.
 */
const DEFAULT_GUARDS: readonly DefaultGuard[] = [
  {
    name: 'the batch memory default',
    identifiers: [],
    values: [`'${RUN_DEFAULTS.memory}'`,],
    anywhere: true,
  },
  {
    name: 'the send-back memory default',
    identifiers: [],
    values: [`'${sendBack.memory}'`,],
    anywhere: true,
  },
  {
    name: 'the runs folder default',
    identifiers: [],
    values: [`'${runsFolderInHome.at(-1,) ?? ''}'`,],
    anywhere: true,
  },
  {
    name: 'the batch task count default',
    identifiers: [],
    values: numericForms(RUN_DEFAULTS.taskCount,),
    anywhere: true,
  },
  {
    name: 'the send-back task count default',
    identifiers: [],
    values: numericForms(sendBack.taskCount,),
    anywhere: true,
  },
  {
    name: 'the turn cap margin',
    identifiers: [],
    values: [String(RUN_DEFAULTS.turnCapMargin,),],
    anywhere: true,
  },
  {
    name: 'the review measured turns',
    identifiers: [],
    values: [String(review.longestMeasuredTurns,),],
    anywhere: true,
  },
  {
    name: 'the batch processor share default',
    identifiers: [],
    values: numericForms(RUN_DEFAULTS.cpuPercent,),
    anywhere: true,
  },
  ...UNIQUE_PROVIDER_AND_MODEL_DEFAULTS.map(function providerGuard(value,) {
    return {
      name: `the provider or model default ${value}`,
      identifiers: [],
      values: [`'${value}'`,],
      anywhere: true,
    };
  },),
  {
    name: 'a wall or task time limit default',
    identifiers: [
      'TASK_TIME_LIMIT_SECONDS',
      'BATCH_DEFAULT_WALL_SECONDS',
      'REVIEW_WALL_SECONDS',
      'RUN_WALL_SECONDS',
      'FIX_BRIEF_WALL_SECONDS',
      'wallSeconds',
    ],
    values: numericForms(RUN_DEFAULTS.wallSeconds,),
    anywhere: false,
  },
  {
    name: 'a processor share default',
    identifiers: [
      'RUN_UNIT_CPU_PERCENT',
      'BATCH_DEFAULT_CPU_PERCENT',
      'cpuPercent',
    ],
    values: [
      ...numericForms(RUN_DEFAULTS.cpuPercent,),
      ...numericForms(sendBack.cpuPercent,),
    ],
    anywhere: false,
  },
  {
    name: 'a memory default',
    identifiers: [
      'RUN_UNIT_MEMORY',
      'BATCH_DEFAULT_MEMORY',
      'memory',
    ],
    values: [
      `'${RUN_DEFAULTS.memory}'`,
      `'${sendBack.memory}'`,
    ],
    anywhere: false,
  },
  {
    name: 'a task count default',
    identifiers: [
      'RUN_UNIT_TASK_COUNT',
      'BATCH_DEFAULT_TASK_COUNT',
      'taskCount',
      'tasks',
    ],
    values: [
      ...numericForms(RUN_DEFAULTS.taskCount,),
      ...numericForms(sendBack.taskCount,),
    ],
    anywhere: false,
  },
  {
    name: 'the idle window default',
    identifiers: [
      'IDLE_SECONDS_OF_A_RUN',
      'idleSeconds',
    ],
    values: [String(RUN_DEFAULTS.idleSeconds,),],
    anywhere: false,
  },
  {
    name: 'the branch base default',
    identifiers: [
      'BASE_OF_A_RUN_NAMING_NONE',
      'base',
    ],
    values: [`'${RUN_DEFAULTS.base}'`,],
    anywhere: false,
  },
  {
    name: 'the turn cap margin by name',
    identifiers: [
      'TURN_CAP_MARGIN',
      'turnCapMargin',
    ],
    values: [String(RUN_DEFAULTS.turnCapMargin,),],
    anywhere: false,
  },
  {
    name: 'the kind sample threshold',
    identifiers: [
      'RUNS_OF_ONE_KIND_TO_TRUST',
      'runsOfOneKindToTrust',
    ],
    values: numericForms(RUN_DEFAULTS.runsOfOneKindToTrust,),
    anywhere: false,
  },
  {
    name: 'the send-back turn cap window',
    identifiers: [
      'TURN_CAP_WINDOW_DAYS',
      'turnCapWindowDays',
    ],
    values: numericForms(sendBack.turnCapWindowDays,),
    anywhere: false,
  },
  {
    name: 'the send-back turn cap fallback',
    identifiers: [
      'SEND_BACK_TURN_CAP_FALLBACK',
      'turnCapFallback',
    ],
    values: numericForms(sendBack.turnCapFallback,),
    anywhere: false,
  },
  {
    name: 'a provider or model default constant',
    identifiers: [
      'PROVIDER_OF_A_RUN_NAMING_NONE',
      'MODEL_OF_A_RUN_NAMING_NONE',
      'REVIEWING_PROVIDER',
      'REVIEWING_MODEL',
      'SEND_BACK_PROVIDER',
      'SEND_BACK_MODEL',
    ],
    values: [
      ...PROVIDER_AND_MODEL_DEFAULTS.map(function quoted(value,) {
        return `'${value}'`;
      },),
      'NEURALWATT_DEEPSEEK_STANDARD_MODEL.provider',
      'NEURALWATT_DEEPSEEK_STANDARD_MODEL.id',
      'QWEN_PLAN_QWEN4_MAX_MODEL.provider',
      'QWEN_PLAN_QWEN4_MAX_MODEL.id',
      'VIRTUAL_SELECTION_PROVIDER',
      'VIRTUAL_WRITER_ID',
    ],
    anywhere: false,
  },
  {
    name: 'a provider or model literal default',
    identifiers: [
      'provider',
      'model',
    ],
    values: PROVIDER_AND_MODEL_DEFAULTS.map(function quoted(value,) {
      return `'${value}'`;
    },),
    anywhere: false,
  },
];

/**
 Reads every non-test TypeScript source of the package except the defaults table, as code without comments.

 @returns each file's name with its code

 @example
 ```ts
 const sources = await sourcesOutsideTheTable();
 ```
 */
async function sourcesOutsideTheTable(): Promise<ReadonlyMap<string, string>> {
  const entries = await readdir(
    SOURCE_FOLDER,
    { withFileTypes: true, },
  );
  const names = entries
    .filter(function isASource(entry,) {
      return entry.isFile()
        && entry.name.endsWith('.ts',)
        && (!entry.name.endsWith('.test.ts',))
        && (entry.name !== TABLE_FILE);
    },)
    .map(function nameOf(entry,) {
      return entry.name;
    },);
  const pairs = await Promise.all(names.map(async function codeOf(name,) {
    return [
      name,
      codeWithoutComments(await readFile(
        join(SOURCE_FOLDER, name,),
        'utf8',
      ),),
    ] as const;
  },),);
  return new Map(pairs,);
}

/**
 A folder with no finished run in it, which a turn cap sized from an empty window rests on.

 @returns the folder's path and how to remove it

 @example
 ```ts
 await using folder = await makeEmptyRunsFolder();
 ```
 */
async function makeEmptyRunsFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  const path = await mkdtemp(join(scratchRoot(), 'pi-run-defaults-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the words every start command hands on for a caller who names nothing',
      children: [
        it({
          name: 'the worktree launcher reads its default provider, model, base, idle seconds and runs folder',
          fn: async () => {
            expect(parseWorktreeLauncherOptions({
              commandLine: [
                '--name=a-round',
                '--branch=feat/a-round',
                '--prompt=/runs/a-round-prompt.md',
                '--cpu-percent=800',
                '--memory=12G',
                '--tasks=3000',
                '--wall=3600',
              ],
              checkoutFolder: '/repo',
            },),).toEqual({
              name: 'a-round',
              branch: 'feat/a-round',
              base: 'main',
              promptFile: '/runs/a-round-prompt.md',
              cpuPercent: 800,
              memory: '12G',
              taskCount: 3_000,
              wallSeconds: 3_600,
              provider: 'neuralwatt',
              model: 'deepseek-v4.1-flash',
              namedByTheCommandLine: {
                provider: false,
                model: false,
              },
              idleSeconds: 0,
              runsFolder: RECORDED_RUNS_FOLDER,
              checkoutFolder: '/repo',
              waitForTheGitWrapper: false,
              noEnforceTaskTimeLimit: false,
            },);
          },
        },),
        it({
          name: 'the pool gate reads the default runs folder and hands the launcher its own words plus that folder',
          fn: async () => {
            expect(parsePoolGateOptions(['--name=a-round',],),).toEqual({
              name: 'a-round',
              runsFolder: RECORDED_RUNS_FOLDER,
              countsOnly: false,
              commandLine: ['--name=a-round',],
            },);
            expect(launcherArgumentsOf({
              commandLine: ['--name=a-round',],
              movesTheRun: false,
              runsFolder: '/runs',
            },),).toEqual({
              words: [
                '--name=a-round',
                '--runs-folder=/runs',
              ],
              addedOptions: '--runs-folder=/runs',
            },);
          },
        },),
        it({
          name: 'the batch list reads the default runs folder and deadline',
          fn: async () => {
            expect(parseBatchOptions(['--batch-file=/runs/batch.json',],),).toEqual({
              batchFile: '/runs/batch.json',
              runsFolder: RECORDED_RUNS_FOLDER,
              deadlineSeconds: 7_200,
            },);
          },
        },),
        it({
          name: 'the retrying start hands its own two durations and the gate words on unchanged',
          fn: async () => {
            expect(parseRetryStartOptions([
              '--deadline-seconds=7200',
              '--period-seconds=30',
              '--',
              '--name=a-round',
            ],),).toEqual({
              deadlineSeconds: 7_200,
              periodSeconds: 30,
              words: ['--name=a-round',],
            },);
          },
        },),
        it({
          name: 'the driver reads the default idle seconds and its retry bounds',
          fn: async () => {
            expect(parseDriverOptions([
              '--run-folder=/runs/a-round-1',
              '--working-folder=/repo/.claude/worktrees/pi-a-round',
              '--prompt-file=/runs/a-round-prompt.md',
              '--provider=rate-limit-fallback',
              '--model=writer',
              '--wall-seconds=3600',
              '--turn-cap=100',
            ],),).toEqual({
              runFolder: '/runs/a-round-1',
              workingFolder: '/repo/.claude/worktrees/pi-a-round',
              promptFile: '/runs/a-round-prompt.md',
              provider: 'rate-limit-fallback',
              model: 'writer',
              piArguments: [],
              wallSeconds: 3_600,
              idleSeconds: 0,
              lastStretchSeconds: lastStretchSecondsForWallClock({ wallSeconds: 3_600, }),
              reportReserveSeconds: reportReserveSecondsForWallClock({ wallSeconds: 3_600, }),
              turnCap: 100,
              retryCap: 3,
              retryBaseSeconds: 2,
              startPauseSeconds: 10,
            },);
          },
        },),
        it({
          name: 'the batch list gives an entry naming no limits the recorded words',
          fn: async () => {
            expect(retryWordsOf({
              entry: {
                name: 'a-round',
                branch: 'feat/a-round',
              },
              runsFolder: '/runs',
              deadlineSeconds: 7_200,
            },),).toEqual([
              '--deadline-seconds=7200',
              '--period-seconds=30',
              '--',
              '--runs-folder=/runs',
              '--name=a-round',
              '--branch=feat/a-round',
              '--prompt=/runs/a-round-prompt.md',
              '--cpu-percent=800',
              '--memory=12G',
              '--tasks=3000',
              '--wall=3600',
            ],);
          },
        },),
        it({
          name: 'the review starter reads the default runs folder and gives a review the recorded words',
          fn: async () => {
            expect(parseStartReviewsOptions({
              commandLine: [
                '--branch=fix/a',
                '--integration=main',
                '--source=package/a/src',
              ],
              checkoutFolder: '/repo',
            },),).toEqual({
              branches: ['fix/a',],
              integration: 'main',
              source: 'package/a/src',
              reviewsFolder: RECORDED_REVIEWS_FOLDER,
              runsFolder: RECORDED_RUNS_FOLDER,
              checkoutFolder: '/repo',
            },);
            expect(retryWordsOfAReview({
              review: 'a-change',
              commit: 'abc123',
              briefFile: '/reviews/a-change/brief.md',
              runsFolder: '/runs',
              checkoutFolder: '/repo',
            },),).toEqual([
              '--deadline-seconds=21600',
              '--period-seconds=30',
              '--',
              '--checkout-folder=/repo',
              '--runs-folder=/runs',
              '--name=review-a-change',
              '--branch=test/review-a-change',
              '--base=abc123',
              '--prompt=/reviews/a-change/brief.md',
              '--cpu-percent=800',
              '--memory=12G',
              '--tasks=3000',
              '--wall=3600',
              '--turn-cap=195',
              '--provider=rate-limit-fallback',
              '--model=reviewer',
            ],);
          },
        },),
        it({
          name: 'the fix brief writer reads the default runs folder and wall',
          fn: async () => {
            expect(parseFixBriefOptions({
              commandLine: [
                '--review=a-round-1',
                '--name=the-first-fix',
                '--branch-prefix=fix/',
                '--package=package/a',
              ],
              checkoutFolder: '/repo',
            },),).toEqual({
              reviews: ['a-round-1',],
              names: ['the-first-fix',],
              branchPrefix: 'fix/',
              packageFolder: 'package/a',
              reviewsFolder: RECORDED_REVIEWS_FOLDER,
              runsFolder: RECORDED_RUNS_FOLDER,
              wallSeconds: 3_600,
              checkoutFolder: '/repo',
            },);
          },
        },),
        it({
          name: 'a round entry naming no provider and no limits names the virtual writer alone',
          fn: async () => {
            expect(entryOfARound({
              name: 'a-round',
              branch: 'feat/a-round',
              prompt: 'a-round-prompt.md',
            },),).toEqual({
              name: 'a-round',
              branch: 'feat/a-round',
              prompt: 'a-round-prompt.md',
              provider: 'rate-limit-fallback',
              model: 'writer',
            },);
          },
        },),
        it({
          name: 'a send-back sizes its turn cap from an empty window and hands the launch unit the recorded words',
          fn: async () => {
            await using folder = await makeEmptyRunsFolder();
            const turnCap = await turnCapOfASendBack({
              runsFolder: folder.path,
              now: 0,
            },);
            expect(turnCap,).toBe(500,);
            expect(sendBackLaunchCommandOf({
              run: {
                checkoutFolder: '/repo',
                runsFolder: '/runs',
                name: 'a-round',
                newRunNumber: 2,
                branch: 'feat/a-round',
                promptFile: '/state/a-round.whole.md',
                sessionFile: '/sessions/a-round.jsonl',
                turnCap,
                cpuPercent: RUN_UNIT_CPU_PERCENT,
                memory: RUN_UNIT_MEMORY,
                taskCount: RUN_UNIT_TASK_COUNT,
                wallSeconds: RUN_WALL_SECONDS,
                provider: SEND_BACK_PROVIDER,
                model: SEND_BACK_MODEL,
              },
              unit: {
                name: 'launch-a-round-2',
                cpuPercent: LAUNCH_UNIT_CPU_PERCENT,
                memory: LAUNCH_UNIT_MEMORY,
                taskCount: LAUNCH_UNIT_TASK_COUNT,
                ioWeight: LAUNCH_UNIT_IO_WEIGHT,
              },
              sessionPath: '/bin',
              home: '/home',
              node: '/bin/node',
              launcherEntry: '/pkg/src/start-pi-run-in-a-worktree.ts',
            },),).toEqual({
              command: 'systemd-run',
              words: [
                '--user',
                '--unit=launch-a-round-2',
                '--collect',
                '--slice=agent-work.slice',
                '--expand-environment=no',
                '--property=MemoryMax=1G',
                '--property=MemorySwapMax=1G',
                '--property=CPUQuota=100%',
                '--property=TasksMax=256',
                '--property=IOWeight=1',
                '--property=WorkingDirectory=/repo/package/pi-shared/subagent-driver',
                '--property=StandardOutput=truncate:/state/a-round.whole.md.out',
                '--property=StandardError=inherit',
                '--setenv=PATH=/bin',
                '--setenv=HOME=/home',
                '/bin/node',
                '/pkg/src/start-pi-run-in-a-worktree.ts',
                '--name=a-round',
                '--branch=feat/a-round',
                '--prompt=/state/a-round.whole.md',
                '--session=/sessions/a-round.jsonl',
                '--run=2',
                '--cpu-percent=400',
                '--memory=6G',
                '--tasks=2048',
                '--wall=3600',
                '--provider=rate-limit-fallback',
                '--model=writer',
                '--turn-cap=500',
                '--runs-folder=/runs',
                '--checkout-folder=/repo',
              ],
            },);
          },
        },),
      ],
    },),
    describe({
      name: 'the one defaults table',
      children: [
        it({
          name: 'is the only non-test source that declares a default',
          fn: async () => {
            const sources = await sourcesOutsideTheTable();
            const copies: string[] = [];
            for (const guard of DEFAULT_GUARDS) {
              for (const [file, code,] of sources) {
                if (declaresDefault(code, guard,)) {
                  copies.push(`${file}: ${guard.name}`,);
                }
              }
            }
            expect(copies,).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
