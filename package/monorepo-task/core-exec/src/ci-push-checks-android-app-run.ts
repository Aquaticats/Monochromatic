/**
 Running the Android app's host checks: each task runs, whatever the ones before it did, and gets a verdict from its exit
 status and from what it left behind.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { createInterface, } from 'node:readline';
import type {
  Readable,
  Writable,
} from 'node:stream';

import type { CapturedRun, } from './ci-push-checks-android-app-file-evidence.ts';
import {
  librarySiteNoticesOf,
  REFUSED_DOWNLOAD_RECORD,
  refusedDownloadsOf,
  switchedOffLineOf,
  unverifiedLineOf,
} from './ci-push-checks-android-app-refusal.ts';
import {
  clearBefore,
  type AndroidAppTask,
} from './ci-push-checks-android-app-tasks.ts';
import { androidAppMillisecondsOf, } from './ci-push-checks-android-app-shards.ts';
import { farLongerThanListedWarning, } from './ci-push-checks-measured-time-warning.ts';

//region Running one task

/**
 What a task's run left: its exit status and every line it printed.
 */
export type WatchedRun = {
  /**
   The exit status, or 1 when a signal ended the program.
   */
  readonly status: number;
  /**
   Both streams' lines.
   */
  readonly lines: readonly string[];
};

/**
 Copies one stream on to the step's own and keeps its lines.

 @param source - what the program writes

 @param destination - the step's own stream

 @param lines - where the lines are kept

 @example
 ```ts
 await watch({ source: child.stdout, destination: process.stdout, lines: [] });
 ```
 */
async function watch({
  source,
  destination,
  lines,
}: {
  readonly source: Readable;
  readonly destination: Writable;
  readonly lines: string[];
},): Promise<void> {
  /**
   The stream a line at a time, so a line split over two writes is one line here.
   */
  const reader = createInterface({
    input: source,
    crlfDelay: Number.POSITIVE_INFINITY,
  },);
  source.pipe(
    destination,
    { end: false, },
  );
  for await (const line of reader) lines.push(line,);
}

/**
 Runs a program, showing what it prints as it prints it, and keeps the lines.

 @param file - the program

 @param args - its arguments

 @param cwd - where it runs

 @returns its exit status and lines

 @example
 ```ts
 await watchedRun({ file: 'pants', args: ['--no-pantsd', 'export-codegen', '//package/music-player/android-app:test.unit'], cwd: process.cwd() });
 ```
 */
export async function watchedRun({
  file,
  args,
  cwd,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<WatchedRun> {
  /**
   The program, with both streams read here.
   */
  const child = spawn(
    file,
    [...args,],
    {
      cwd,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Both streams' lines in the order they arrived.
   */
  const lines: string[] = [];
  await Promise.all([
    once(
      child,
      'close',
    ),
    watch({
      source: child.stdout,
      destination: process.stdout,
      lines,
    },),
    watch({
      source: child.stderr,
      destination: process.stderr,
      lines,
    },),
  ],);
  return {
    status: child.exitCode ?? 1,
    lines,
  };
}

//endregion Running one task

//region The verdict

/**
 What one task came to. `download refused` is a task that ended because a repository did not serve a download, which
 says nothing about the app.
 */
export type AndroidAppVerdict = 'download refused' | 'failed' | 'passed';

/**
 One task and what it came to.
 */
export type AndroidAppResult = {
  /**
   The task.
   */
  readonly task: AndroidAppTask;
  /**
   What it came to.
   */
  readonly verdict: AndroidAppVerdict;
  /**
   What its evidence says.
   */
  readonly evidence: readonly string[];
  /**
   The lines of its output that name what went wrong.
   */
  readonly failing: readonly string[];
  /**
   The downloads a repository did not serve.
   */
  readonly refused: readonly string[];
  /**
   The annotations for downloads one library site did not serve, which a passing task has too.
   */
  readonly notices: readonly string[];
};

/**
 The words that mark a line of output as naming what went wrong: Kotlin's and Rust's errors, Gradle's failed tasks and
 failed tests, and nextest's failed tests.
 */
const FAILING_LINE_WORDS: readonly string[] = [
  // Kotlin's compiler marks an error with `e:`, which also ends words such as `are:`, so a blank comes before it.
  ' e: ',
  'error:',
  'error[',
  ' FAILED',
  'FAIL [',
];

/**
 How many failing lines a result keeps, so one broken build does not print twice over.
 */
export const FAILING_LINE_LIMIT = 30;

/**
 The lines of a task's output that name what went wrong.

 @param lines - what the task printed

 @returns each such line once, up to {@link FAILING_LINE_LIMIT}

 @example
 ```ts
 failingLinesOf(['> Task :app:compileDebugKotlin FAILED']); // ['> Task :app:compileDebugKotlin FAILED']
 ```
 */
export function failingLinesOf(lines: readonly string[],): readonly string[] {
  return [...new Set(lines.filter(function namesAFailure(line: string,): boolean {
    return line.startsWith('e: ',) || FAILING_LINE_WORDS.some(function isIn(words: string,): boolean {
      return line.includes(words,);
    },);
  },),),].slice(
    0,
    FAILING_LINE_LIMIT,
  );
}

/**
 Runs one task and judges it.

 @param task - the task

 @param checkout - the repository

 @param aapt2 - the SDK's `aapt2`

 @param run - how a program is run and read

 @param runTask - how a task is run

 @returns its result

 @example
 ```ts
 await checkTask({ task: ANDROID_APP_TASKS[0], checkout, aapt2, run, runTask });
 ```
 */
export async function checkTask({
  task,
  checkout,
  aapt2,
  run,
  runTask,
}: {
  readonly task: AndroidAppTask;
  readonly checkout: string;
  readonly aapt2: string;
  readonly run: CapturedRun;
  readonly runTask: (task: string,) => Promise<WatchedRun>;
},): Promise<AndroidAppResult> {
  await clearBefore({
    checkout,
    task,
  },);
  /**
   What the run left.
   */
  const {
    status,
    lines,
  } = await runTask(task.task,);
  /**
   What shows the work was done.
   */
  const evidence = await task.evidenceOf({
    checkout,
    lines,
    aapt2,
    run,
  },);
  /**
   The line saying the switch between the two library sites was off, or nothing.
   */
  const switchedOff = switchedOffLineOf(lines,);
  /**
   Whether the task passed: a green exit, the work shown, and the switch between the two library sites on.
   */
  const passed = (status === 0) && evidence.found
    && (switchedOff === '');
  /**
   The downloads a repository did not serve, which only a task that did not pass is judged by.
   */
  const refused = passed ? [] : refusedDownloadsOf(lines,);
  /**
   What to do about a library that does not match the build's checksum file, or nothing.
   */
  const unverified = passed ? '' : unverifiedLineOf(lines,);
  return {
    task,
    verdict: passed
      ? 'passed'
      : (((refused.length > 0) && (!evidence.testsFailed)) ? 'download refused' : 'failed'),
    evidence: ((status === 0) && (!evidence.found))
      ? [
        ...evidence.lines,
        `the task ended green without showing it did its work`,
      ]
      : evidence.lines,
    failing: passed
      ? []
      : [
        ...(switchedOff === '' ? [] : [switchedOff,]),
        ...(unverified === '' ? [] : [unverified,]),
        ...failingLinesOf(lines,),
      ],
    refused,
    notices: librarySiteNoticesOf({
      name: task.task,
      lines,
    },),
  };
}

//endregion The verdict

//region What the step prints

/**
 The annotation that tells a refused download apart from a failing test.

 @param result - a result whose verdict is `download refused`

 @returns the line, as a GitHub error annotation

 @example
 ```ts
 refusalLineOf(result);
 ```
 */
export function refusalLineOf(result: AndroidAppResult,): string {
  return `::error::${result.task
    .task} did not run: a repository did not serve a download Gradle needs, ${result.refused
      .join(', ',)}. This is no failing test and says nothing about the app. Record: ${REFUSED_DOWNLOAD_RECORD}. Rerun the failed job.`;
}

/**
 How many milliseconds a second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 One line per task with its verdict, then what each one showed.

 @param results - every task's result, in the order they ran

 @returns the lines of the step's closing summary

 @example
 ```ts
 summaryLinesOf(results);
 ```
 */
export function summaryLinesOf(results: readonly AndroidAppResult[],): readonly string[] {
  return results.flatMap(function linesOf(result: AndroidAppResult,): readonly string[] {
    return [
      `${result.verdict
        .toUpperCase()}: ${result.task
          .task} (${result.task
            .title})`,
      // The class lines of the suite are printed where the task ran; the summary keeps its totals.
      ...result.evidence
        .filter(function isNotAClass(line: string,): boolean {
          return !line.startsWith('class ',);
        },)
        .map(function indented(line: string,): string {
          return `  ${line}`;
        },),
      ...result.failing
        .map(function indented(line: string,): string {
          return `  failing line: ${line}`;
        },),
      ...result.refused
        .map(function indented(line: string,): string {
          return `  download not served: ${line} (${REFUSED_DOWNLOAD_RECORD})`;
        },),
    ];
  },);
}

/**
 Runs every host check of the app, one after another, whatever the ones before it came to.

 @param checkout - the repository

 @param aapt2 - the SDK's `aapt2`

 @param run - how a program is run and read

 @param runTask - how a task is run

 @param say - where the step prints

 @param tasks - the tasks this job's matrix leg runs

 @returns every task's result

 @example
 ```ts
 await checkAndroidApp({ checkout, aapt2, run, runTask, say, tasks });
 ```
 */
export async function checkAndroidApp({
  checkout,
  aapt2,
  run,
  runTask,
  say,
  tasks,
}: {
  readonly checkout: string;
  readonly aapt2: string;
  readonly run: CapturedRun;
  readonly runTask: (task: string,) => Promise<WatchedRun>;
  readonly say: (line: string,) => void;
  readonly tasks: readonly AndroidAppTask[];
},): Promise<readonly AndroidAppResult[]> {
  /**
   Each task's result, in the order they ran.
   */
  const results: AndroidAppResult[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the tasks share one Gradle and Cargo build folder, so they run one at a time. */
  for (const task of tasks) {
    say(`::group::${task.task}: ${task.title}`,);
    /**
     When this task started.
     */
    const startedAt = performance.now();
    /**
     What it came to.
     */
    const result = await checkTask({
      task,
      checkout,
      aapt2,
      run,
      runTask,
    },);
    say('::endgroup::',);
    for (const line of result.evidence) say(line,);
    /**
     How long it took.
     */
    const elapsedMilliseconds = performance.now() - startedAt;
    const seconds = Math.round(elapsedMilliseconds / MILLISECONDS_PER_SECOND,);
    /**
     The warning when the task took far longer than its list said.
     */
    const warning = farLongerThanListedWarning({
      item: task.task,
      listedMilliseconds: androidAppMillisecondsOf({ task: task.task, },),
      measuredMilliseconds: elapsedMilliseconds,
    },);
    if (warning !== '') say(warning,);
    say(`${result.verdict
      .toUpperCase()}: ${task.task} in ${String(seconds,)} s`,);
    for (const notice of result.notices) say(notice,);
    if (result.verdict === 'download refused') say(refusalLineOf(result,),);
    results.push(result,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return results;
}

//endregion What the step prints
