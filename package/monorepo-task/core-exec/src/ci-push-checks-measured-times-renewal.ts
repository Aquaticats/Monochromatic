/**
 Renewing every measured-time data file from the newest finished whole runs of `main`.

 One call reads the run list, one log read for each of at most three newest finished scheduled runs measures every list,
 and the data files are rewritten only where a number moved by more than the spread among those runs.

 @module
 */

import {
  ANDROID_APP_TIMES_PATH,
  BROWSER_TESTS_TIMES_PATH,
  CLOSURE_PACKAGE_TIMES_PATH,
  CONTAINER_TESTS_TIMES_PATH,
  FUZZ_TASK_TIMES_PATH,
  type MeasuredTimeChange,
  type RenewedMeasuredTimeFile,
  RUST_LINT_TIMES_PATH,
  RUST_TESTS_TIMES_PATH,
  TESTED_PACKAGE_FILE_TIMES_PATH,
  TESTED_PACKAGE_TIMES_PATH,
} from './ci-push-checks-measured-times-change.ts';
import { renewedMeasuredTimeFiles, } from './ci-push-checks-measured-times-files-renewal.ts';
import {
  jobLogTextOfRun,
  type MeasuredTimesGhRunner,
  newestWholeRuns,
  type WholeRun,
} from './ci-push-checks-measured-times-github.ts';
import { measurementsOfRunLog, } from './ci-push-checks-measured-times-from-run-log.ts';

/**
 Every data file the renewal reads and may write.
 */
const DATA_FILE_PATHS: readonly string[] = [
  ANDROID_APP_TIMES_PATH,
  BROWSER_TESTS_TIMES_PATH,
  CLOSURE_PACKAGE_TIMES_PATH,
  CONTAINER_TESTS_TIMES_PATH,
  FUZZ_TASK_TIMES_PATH,
  RUST_LINT_TIMES_PATH,
  RUST_TESTS_TIMES_PATH,
  TESTED_PACKAGE_FILE_TIMES_PATH,
  TESTED_PACKAGE_TIMES_PATH,
];

/**
 One run and its measurements.
 */
type MeasuredRun = {
  /**
   The run.
   */
  readonly run: WholeRun;
  /**
   What its log measured.
   */
  readonly measurements: ReturnType<typeof measurementsOfRunLog>;
};

/**
 One changed number as a journal line.

 @param change - the changed number

 @returns the line

 @example
 ```ts
 measuredTimeChangeLineOf({ path: 'a', key: 'package/a/core', newMilliseconds: 2, measurements: [2], spreadMilliseconds: 0 });
 ```
 */
export function measuredTimeChangeLineOf(change: MeasuredTimeChange,): string {
  /**
   The item, with its file when the nested file-times list changed.
   */
  const item = change.file === undefined ? change.key : `${change.key}/${change.file}`;
  /**
   The committed value, or `new` for a key the file did not hold.
   */
  const before = change.oldMilliseconds === undefined ? 'new' : `${String(change.oldMilliseconds,)} ms`;
  return `measured times: ${change.path} ${item}: ${before} -> ${String(change.newMilliseconds,)} ms (measurements ${
    change.measurements.join(', ',)
  } ms, spread ${String(change.spreadMilliseconds,)} ms)`;
}

/**
 Renews every measured-time data file from the newest finished whole runs of main.

 @param readText - reads one data file's current text by repository-relative path

 @param runGh - asks GitHub

 @returns the runs read, the changed files and the journal lines

 @throws Error when GitHub cannot be read or a data file is missing or malformed

 @example
 ```ts
 await renewMeasuredTimes({ readText, runGh });
 ```
 */
export async function renewMeasuredTimes({
  readText,
  runGh,
}: {
  readonly readText: (path: string,) => Promise<string>;
  readonly runGh: MeasuredTimesGhRunner;
},): Promise<{
  readonly runs: readonly WholeRun[];
  readonly files: readonly RenewedMeasuredTimeFile[];
  readonly logLines: readonly string[];
}> {
  /**
   The newest finished whole runs.
   */
  const runs = await newestWholeRuns({ runGh, },);
  if (runs.length === 0) return {
    runs,
    files: [],
    logLines: ['measured times: no finished whole run of main was found, so every number stayed as it was'],
  };
  /**
   Each run's full log and measurements, or the reason its log could not be read.
   */
  const answers = await Promise.all(runs.map(async function measuredRunOf(run: WholeRun,): Promise<MeasuredRun | {
    readonly skippedRun: WholeRun;
    readonly reason: string;
  }> {
    try {
      return {
        run,
        measurements: measurementsOfRunLog({ text: await jobLogTextOfRun({
          runGh,
          runId: run.id,
        },), },),
      };
    }
    catch (error) {
      return {
        skippedRun: run,
        reason: String(error,),
      };
    }
  },),);
  /**
   The runs whose logs were read.
   */
  const measuredRuns: readonly MeasuredRun[] = answers.filter(function isMeasured(answer: MeasuredRun | {
    readonly skippedRun: WholeRun;
    readonly reason: string;
  },): answer is MeasuredRun {
    return 'measurements' in answer;
  },);
  /**
   The warnings for runs whose logs could not be read.
   */
  const skippedLines: string[] = answers.filter(function isSkipped(answer: MeasuredRun | {
    readonly skippedRun: WholeRun;
    readonly reason: string;
  },): answer is {
    readonly skippedRun: WholeRun;
    readonly reason: string;
  } {
    return 'skippedRun' in answer;
  },)
    .map(function skippedLineOf(answer: {
      readonly skippedRun: WholeRun;
      readonly reason: string;
    },): string {
      return `measured times: run ${String(answer.skippedRun.id,)} log skipped: ${answer.reason}`;
    },);
  if (measuredRuns.length === 0) {
    throw new Error(`no finished whole run log of main could be read: ${skippedLines.join('; ',)}`,);
  }
  /**
   Every data file's committed text.
   */
  const currentTexts = new Map<string, string>();
  await Promise.all(DATA_FILE_PATHS.map(async function readOne(path: string,): Promise<void> {
    currentTexts.set(
      path,
      await readText(path,),
    );
  },),);
  /**
   The files whose text changed.
   */
  const files = renewedMeasuredTimeFiles({
    currentTexts,
    runMeasurements: measuredRuns.map(function measurementsOf(run: MeasuredRun,) {
      return run.measurements;
    },),
  },);
  /**
   The journal lines.
   */
  const logLines: string[] = [
    `measured times: read ${String(measuredRuns.length,)} finished whole run(s) of main: ${measuredRuns.map(function idOf(run: MeasuredRun,): string {
      return String(run.run.id,);
    },)
      .join(', ',)}`,
    ...skippedLines,
  ];
  if (files.length === 0) logLines.push('measured times: no number moved more than the spread between runs');
  for (const file of files) {
    for (const change of file.changes) logLines.push(measuredTimeChangeLineOf(change,),);
  }
  return {
    runs,
    files,
    logLines,
  };
}
