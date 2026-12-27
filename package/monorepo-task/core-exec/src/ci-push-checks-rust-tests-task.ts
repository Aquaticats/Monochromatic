/**
 One crate's tests: running its `test` target through Pants and judging what it left.

 A run is green only when its target ended well and printed at least one nextest summary that ran a test, so a target that
 ran nothing, a filter that matches nothing and a suite with no test are all red.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import { targetsIn, } from './ci-push-checks-build-targets.ts';
import { cargoHomeOf, } from './ci-push-checks-cargo-runner-settings.ts';
import {
  failingLinesOf,
  redReasonOf,
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import { crateTestTargetNameOf, } from './ci-push-checks-rust-tests-other-checks.ts';
import { crateTestTaskOf, } from './ci-push-checks-rust-tests-targets.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

//region Constants

/**
 The folder holding the `cargo-nextest` link the Rust tests job puts first on `PATH`, relative to the checkout root.
 */
export const CARGO_NEXTEST_FOLDER = 'package/monorepo-task/core-exec/src/on-search-path-before-the-real-cargo-nextest';

/**
 The word a nextest summary line starts with, after its indentation.
 */
const SUMMARY_WORD = 'Summary [';

/**
 The word that follows the number of tests a summary names, in either number.
 */
const TESTS_WORD = 'test';

/**
 The character an escape sequence of a terminal's colors starts with.
 */
const ESCAPE = '\u001B';

/**
 The answer Pants 2.34.0 gives when a process input digest is absent from the local store and no process node
 produced it. A task that ends with this answer before the crate's own program starts is not a red crate:
 `ByteStore::store` in Pants 2.34.0 discards the error from storing a file changed after Pants hashed it
 (doc/troubleshooting/pants-loses-a-digest-when-a-file-changes-while-a-task-starts.md).
 */
export const PANTS_LOST_DIGEST_ANSWER = 'Could not identify a process to backtrack to for: Missing digest:';

/**
 The part of the same answer that says the digest was absent locally.
 */
const PANTS_DIGEST_NOT_IN_LOCAL_STORE = 'Was not present in the local store';

/**
 The line this check prints when it starts a crate's test task once more after Pants lost a digest before its program
 began.
 */
export const CRATE_TEST_RESTARTED_AFTER_LOST_DIGEST = 'Pants lost a digest before the crate\'s program began; starting this crate\'s test task once more (workaround for Pants 2.34.0)';

/**
 The width of the Pants log line's time field, `HH:MM:SS.ss`.
 */
const PANTS_LOG_TIME_WIDTH = 11;

/**
 The width of the hours field in a Pants log line's time.
 */
const PANTS_LOG_HOURS_WIDTH = 2;

/**
 The width of the minutes field in a Pants log line's time.
 */
const PANTS_LOG_MINUTES_WIDTH = 2;

/**
 The width of the seconds and fraction fields in a Pants log line's time.
 */
const PANTS_LOG_SECONDS_WIDTH = 5;

/**
 How many colon-separated parts a Pants log line's time has.
 */
const PANTS_LOG_CLOCK_PARTS = 3;

/**
 The place of the decimal point in a Pants log line's seconds field.
 */
const PANTS_LOG_DECIMAL_PLACE = 2;

/**
 The character a Pants log line's level starts with.
 */
const PANTS_LOG_LEVEL_OPEN = '[';

/**
 The decimal point in a Pants log line's time.
 */
const PANTS_LOG_DECIMAL_POINT = '.';

/**
 The separator between a Pants log line's time fields.
 */
const PANTS_LOG_CLOCK_SEPARATOR = ':';

/**
 The character Pants log lines separate their time from their level with.
 */
const PANTS_LOG_FIELD_SEPARATOR = ' ';

/**
 Whether one character is an ASCII digit.

 @param character - one character

 @returns whether it lies between `0` and `9`

 @example
 ```ts
 isAsciiDigit('7'); // true
 ```
 */
function isAsciiDigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 The line starts Pants writes that belong to Pants itself rather than to the crate's program.
 */
const PANTS_OWN_LINE_STARTS: readonly string[] = [
  '    ..',
  '  in ',
  'Engine traceback:',
  'IntrinsicError:',
  'ProcessExecutionFailure:',
  'Traceback (most recent call last):',
];

/**
 The words that mark a line of a Rust test run as saying what failed, the surest first.
 */
const CRATE_FAILING_LINE_MARK_TIERS: readonly (readonly string[])[] = [
  [
    'error[E',
    'FAIL [',
    'SIGSEGV [',
    'SIGABRT [',
    'TIMEOUT [',
  ],
  [
    'panicked at',
  ],
  [
    'error:',
    'Error:',
    '[ERROR]',
  ],
];

//endregion Constants

//region Reading a run's output

/**
 One line without the color codes a terminal program writes.

 @param line - one line of output

 @returns the line's own characters

 @example
 ```ts
 withoutColorCodes('\u001B[32mok\u001B[0m'); // 'ok'
 ```
 */
export function withoutColorCodes(line: string,): string {
  /**
   The text between the codes, in order.
   */
  const parts = line.split(ESCAPE,);
  return parts
    .map(function afterCode(
      part: string,
      at: number,
    ): string {
      if (at === 0) return part;
      /**
       Where the code ends: every color code ends at its first `m`.
       */
      const endAt = part.indexOf('m',);
      return endAt === (-1) ? part : part.slice(endAt + 1,);
    },)
    .join('',);
}

/**
 How many tests one line says a nextest run ran, or nothing for a line that is no summary. A summary reads
 `Summary [   0.012s] 1 test run: 1 passed, 0 skipped`, and a run cut short reads `5/10 tests run`.

 @param line - one line without color codes

 @returns the number of tests run, or nothing

 @example
 ```ts
 testsRunOfLine('     Summary [  51.803s] 372 tests run: 372 passed, 0 skipped'); // [372]
 ```
 */
function testsRunOfLine(line: string,): readonly number[] {
  /**
   The line without its indentation.
   */
  const text = line.trimStart();
  if (!text.startsWith(SUMMARY_WORD,)) return [];
  /**
   Where the elapsed time closes.
   */
  const closesAt = text.indexOf(']',);
  if (closesAt === (-1)) return [];
  /**
   What follows the elapsed time, with its leading space.
   */
  const afterTime = text.slice(closesAt + 1,);
  /**
   The same without it.
   */
  const rest = afterTime.trim();
  /**
   The count and the word after it.
   */
  const [count, word,] = rest.split(' ',);
  if ((count === undefined) || (word === undefined)) return [];
  if (!word.startsWith(TESTS_WORD,)) return [];
  /**
   The count's parts, of which a cut-short run writes the number run before the number it planned.
   */
  const [ranText,] = count.split('/',);
  /**
   The number of tests run.
   */
  const ran = Number(ranText,);
  return Number.isSafeInteger(ran,) ? [ran,] : [];
}

/**
 The number of tests each nextest run of an output ran.

 @param output - everything a task printed

 @returns one number for each summary line, in order

 @example
 ```ts
 testsRunOf({ output: '     Summary [   0.000s] 0 tests run: 0 passed, 1 skipped' }); // [0]
 ```
 */
export function testsRunOf({ output, }: { readonly output: string; },): readonly number[] {
  return output.split('\n',)
    .flatMap(function countsOfLine(line: string,): readonly number[] {
      return testsRunOfLine(withoutColorCodes(line,),);
    },);
}

/**
 Why one crate's test run is red, or an empty string when it passed.

 @param run - the task's status and output

 @returns the reason, or an empty string

 @example
 ```ts
 crateRedReasonOf({ run: { status: 0, output: '' } }); // 'its test task printed no nextest summary, ...'
 ```
 */
export function crateRedReasonOf({ run, }: { readonly run: PackageTestRun; },): string {
  /**
   What the task's status and Pants say.
   */
  const reason = redReasonOf({ run, },);
  if (reason !== '') return reason;
  /**
   What each nextest run of it ran.
   */
  const counts = testsRunOf({ output: run.output, },);
  if (counts.length === 0) return 'its test task printed no nextest summary, so no test is known to have run';
  if (counts.includes(0,)) return 'a nextest run of its test task ran no test';
  return '';
}

/**
 Whether one line of a task's output has the timestamp prefix Pants writes to every log line.

 @param line - one line without color codes

 @returns whether it starts with `HH:MM:SS.ss [`

 @example
 ```ts
 hasPantsLogPrefix('11:19:44.69 [INFO] Waiting'); // true
 ```
 */
function hasPantsLogPrefix(line: string,): boolean {
  /**
   The time and level fields Pants writes at the start of a log line.
   */
  const [time, level,] = line.split(PANTS_LOG_FIELD_SEPARATOR,);
  if (time === undefined) return false;
  if (level === undefined) return false;
  /**
   Whether the level field starts its bracket.
   */
  const hasLevel = level.startsWith(PANTS_LOG_LEVEL_OPEN,);
  if (!hasLevel) return false;
  if (time.length !== PANTS_LOG_TIME_WIDTH) return false;
  /**
   The time's colon-separated fields.
   */
  const parts = time.split(PANTS_LOG_CLOCK_SEPARATOR,);
  if (parts.length !== PANTS_LOG_CLOCK_PARTS) return false;
  /**
   The time's hours, minutes and seconds fields.
   */
  const [hours, minutes, seconds,] = parts;
  if (hours === undefined) return false;
  if (minutes === undefined) return false;
  if (seconds === undefined) return false;
  if (hours.length !== PANTS_LOG_HOURS_WIDTH) return false;
  if (minutes.length !== PANTS_LOG_MINUTES_WIDTH) return false;
  if (seconds.length !== PANTS_LOG_SECONDS_WIDTH) return false;
  if (seconds.charAt(PANTS_LOG_DECIMAL_PLACE,) !== PANTS_LOG_DECIMAL_POINT) return false;
  /**
   The seconds before their decimal point.
   */
  const wholeSeconds = seconds.slice(
    0,
    PANTS_LOG_DECIMAL_PLACE,
  );
  /**
   The seconds after their decimal point.
   */
  const fractionalSeconds = seconds.slice(PANTS_LOG_DECIMAL_PLACE + 1,);
  /**
   The time's digits without its separators.
   */
  const digits = `${hours}${minutes}${wholeSeconds}${fractionalSeconds}`;
  for (const character of digits) {
    if (!isAsciiDigit(character,)) return false;
  }
  return true;
}

/**
 Whether one line of a task's output belongs to Pants rather than to the crate's own program.

 @param line - one line of output

 @returns whether the line is Pants's own log or exception text

 @example
 ```ts
 isPantsOwnOutputLine('11:19:44.69 [INFO] Waiting'); // true
 ```
 */
function isPantsOwnOutputLine(line: string,): boolean {
  /**
   The line without color codes.
   */
  const plain = withoutColorCodes(line,);
  /**
   The line without color codes and trailing spaces.
   */
  const text = plain.trimEnd();
  if (text.trim() === '') return true;
  if (hasPantsLogPrefix(text,)) return true;
  return PANTS_OWN_LINE_STARTS.some(function startsLikePants(start: string,): boolean {
    return text.startsWith(start,);
  },);
}

/**
 Whether the crate's own program printed anything in one task run.

 @param output - everything the task printed

 @returns whether any line does not belong to Pants

 @example
 ```ts
 crateProgramBeganIn({ output: '    Finished `test` profile' }); // true
 ```
 */
function crateProgramBeganIn({ output, }: { readonly output: string; },): boolean {
  return output.split('\n',)
    .some(function notPants(line: string,): boolean {
      return !isPantsOwnOutputLine(line,);
    },);
}

/**
 Whether a task run ended with Pants's lost-digest answer before the crate's own program had printed anything.

 @param run - the task's status and output

 @returns whether the task should be started once more

 @example
 ```ts
 pantsLostADigestBeforeProgramBegan({ run: { status: 1, output: PANTS_LOST_DIGEST_ANSWER } });
 ```
 */
export function pantsLostADigestBeforeProgramBegan({ run, }: { readonly run: PackageTestRun; },): boolean {
  /**
   The task's output.
   */
  const { output } = run;
  /**
   Whether the output names the process Pants could not find to backtrack to.
   */
  const namesLostProcess = output.includes(PANTS_LOST_DIGEST_ANSWER,);
  if (!namesLostProcess) return false;
  /**
   Whether the output says the digest was missing from the local store.
   */
  const namesLocalStore = output.includes(PANTS_DIGEST_NOT_IN_LOCAL_STORE,);
  if (!namesLocalStore) return false;
  return !crateProgramBeganIn({ output, },);
}

/**
 The lines of one crate's run that say what failed.

 @param output - everything the run printed

 @returns the lines, the surest first

 @example
 ```ts
 crateFailingLinesOf({ output: '        FAIL [   0.015s] (1/1) a tests::holds' });
 ```
 */
export function crateFailingLinesOf({ output, }: { readonly output: string; },): readonly string[] {
  return failingLinesOf({
    output: output.split('\n',)
      .map(withoutColorCodes,)
      .join('\n',),
    tiers: CRATE_FAILING_LINE_MARK_TIERS,
  },);
}

//endregion Reading a run's output

//region Running a crate's tests

/**
 The search path one crate's test task gets: this package's `cargo-nextest` link folder first, and the `bin` folder of
 `CARGO_HOME` after it, which Cargo otherwise puts ahead of `PATH`.

 @param cwd - the checkout root

 @param pathValue - the job's `PATH`

 @param cargoHome - the job's `CARGO_HOME`, empty when unset

 @param home - the job's `HOME`, empty when unset

 @returns the search path for the task

 @example
 ```ts
 cargoNextestSearchPathOf({ cwd: '/repo', pathValue: '/usr/bin', cargoHome: '', home: '/home/runner' });
 ```
 */
export function cargoNextestSearchPathOf({
  cwd,
  pathValue,
  cargoHome,
  home,
}: {
  readonly cwd: string;
  readonly pathValue: string;
  readonly cargoHome: string;
  readonly home: string;
},): string {
  /**
   The folders the job's `PATH` holds, in its order.
   */
  const folders = pathValue === '' ? [] : pathValue.split(delimiter,);
  /**
   The `bin` folder of Cargo's home, which Cargo compares to each `PATH` entry without normalizing it.
   */
  const homeBin = join(
    cargoHomeOf({
      cargoHome,
      home,
    },),
    'bin',
  );
  return [
    join(
      cwd,
      CARGO_NEXTEST_FOLDER,
    ),
    ...(folders.includes(homeBin,) ? [] : [homeBin,]),
    ...folders,
  ].join(delimiter,);
}

/**
 What a task that runs nextest gets beside the job's own environment: the search path with this package's link first.

 @param cwd - the checkout root

 @returns the variables to set

 @example
 ```ts
 crateTestEnvironmentOf({ cwd: process.cwd() }).PATH;
 ```
 */
export function crateTestEnvironmentOf({ cwd, }: { readonly cwd: string; },): { readonly PATH: string; } {
  /**
   The job's `PATH`, `CARGO_HOME` and `HOME`, empty when unset.
   */
  const {
    PATH: pathValue = '',
    CARGO_HOME: cargoHome = '',
    HOME: home = '',
  } = process.env;
  return {
    PATH: cargoNextestSearchPathOf({
      cwd,
      pathValue,
      cargoHome,
      home,
    },),
  };
}

/**
 The task that tests one crate of this checkout.

 @param folder - the crate folder

 @param cwd - the checkout root

 @returns the task reference

 @example
 ```ts
 await crateTestTaskIn({ folder: 'package/wg/cli-quicker-exempt', cwd: process.cwd() });
 ```
 */
export async function crateTestTaskIn({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<string> {
  /**
   The target that tests the crate, as its `BUILD` file declares it.
   */
  const name = crateTestTargetNameOf({ targets: targetsIn(await readFile(
    join(
      cwd,
      folder,
      'BUILD',
    ),
    'utf8',
  ),), },);
  // A folder with neither target gets the usual name, which Pants then reports as unknown.
  return crateTestTaskOf({
    folder,
    ...(name.present ? { name: name.value, } : {}),
  },);
}

/**
 Runs one crate's test target.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param limitMilliseconds - how long it may run, where the usual limit of a task is too short

 @param write - where the task's output goes, or the step's streams when left out

 @returns the task's status and output

 @example
 ```ts
 await runCrateTest({ folder: 'package/jsonc-edit/core-rust', cwd: process.cwd() });
 ```
 */
export async function runCrateTest({
  folder,
  cwd,
  limitMilliseconds,
  write,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly limitMilliseconds?: number;
  readonly write?: (text: string,) => void;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: await crateTestTaskIn({
      folder,
      cwd,
    },), },),
    cwd,
    environment: crateTestEnvironmentOf({ cwd, },),
    ...(limitMilliseconds === undefined ? {} : { limitMilliseconds, }),
    ...(write === undefined ? {} : { write, }),
  },);
}

//endregion Running a crate's tests
