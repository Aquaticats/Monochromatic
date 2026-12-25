/**
 Running the Android app's checks: every task runs, each gets a verdict from its exit status and its evidence, and a
 download a repository refused is told apart from a failing test.

 The refusal lines are the ones Gradle printed in run 51676724288 (job 159742706218) on 2026-12-24, when Maven Central
 answered 429 to `package/linter/kotlin`; the plugin line is the one
 `doc/troubleshooting/gradle-compose-plugin-rate-limit.md` records, and the Kotlin error is the one this package's
 device tests failed to compile with on 2026-12-24, its path cut.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  ANDROID_APP_TASKS,
  checkAndroidApp,
  checkTask,
  FAILING_LINE_LIMIT,
  failingLinesOf,
  refusalLineOf,
  REFUSED_DOWNLOAD_RECORD,
  refusedDownloadsOf,
  summaryLinesOf,
  watchedRun,
  type AndroidAppTask,
  type CapturedRun,
  type WatchedRun,
} from '../dist/final/node/ci-push-checks-android-app-testing.mjs';

/**
 What Gradle printed when Maven Central refused a download.
 */
const REFUSED_LINES: readonly string[] = [
  '* What went wrong:',
  "                     > Could not get resource 'https://plugins.gradle.org/m2/org/jetbrains/kotlin/kotlin-gradle-plugins-bom/2.4.21/kotlin-gradle-plugins-bom-2.4.21.pom'.",
  "                        > Could not GET 'https://repo.maven.apache.org/maven2/org/jetbrains/kotlin/kotlin-gradle-plugins-bom/2.4.21/kotlin-gradle-plugins-bom-2.4.21.pom'.",
  '                           > Received status code 429 from server: Too Many Requests',
  'BUILD FAILED in 19s',
];

/**
 The address Maven Central refused.
 */
const REFUSED_ADDRESS = 'https://repo.maven.apache.org/maven2/org/jetbrains/kotlin/kotlin-gradle-plugins-bom/2.4.21/kotlin-gradle-plugins-bom-2.4.21.pom';

/**
 A Kotlin compile error.
 */
const KOTLIN_ERROR = "e: file:///checkout/app/src/androidTest/kotlin/PeakSweepWorkerTest.kt:271:49 Return type mismatch: expected 'List<Track>', actual 'FolderWalkResult'.";

/**
 A program run that no case here reaches.

 @returns a failed run with no output

 @example
 ```ts
 await noRun({ file: 'git', args: [] });
 ```
 */
async function noRun(): Promise<Awaited<ReturnType<CapturedRun>>> {
  return {
    status: 1,
    stdout: '',
  };
}

/**
 A task whose evidence is given rather than read.

 @param found - whether its work shows

 @param testsFailed - whether a test failed

 @returns the task

 @example
 ```ts
 standInTask({ found: true, testsFailed: false });
 ```
 */
function standInTask({
  found,
  testsFailed,
}: {
  readonly found: boolean;
  readonly testsFailed: boolean;
},): AndroidAppTask {
  return {
    task: '//package/a:test',
    title: 'a stand-in task',
    clears: [],
    async evidenceOf() {
      return {
        found,
        testsFailed,
        lines: ['class a.BTest: 1 tests', 'the evidence',],
      };
    },
  };
}

/**
 The verdict of a stand-in task.

 @param status - what the task's program exits with

 @param lines - what it prints

 @param found - whether its work shows

 @param testsFailed - whether a test failed

 @returns the result

 @example
 ```ts
 await resultOf({ status: 0, lines: [], found: true, testsFailed: false });
 ```
 */
async function resultOf({
  status,
  lines,
  found,
  testsFailed,
}: {
  readonly status: number;
  readonly lines: readonly string[];
  readonly found: boolean;
  readonly testsFailed: boolean;
},) {
  return await checkTask({
    task: standInTask({
      found,
      testsFailed,
    },),
    checkout: '/no-such-checkout',
    aapt2: 'aapt2',
    run: noRun,
    async runTask(): Promise<WatchedRun> {
      return {
        status,
        lines,
      };
    },
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: refusedDownloadsOf.name,
      children: [
        it({
          name: 'names the refused address and the status the repository answered',
          fn: async () => {
            expect(refusedDownloadsOf(REFUSED_LINES,),).toStrictEqual([`${REFUSED_ADDRESS} (429 from server: Too Many Requests)`,],);
          },
        },),
        it({
          name: 'names a plugin Gradle could not fetch',
          fn: async () => {
            expect(refusedDownloadsOf(["- Plugin Repositories (could not resolve plugin artifact 'org.jetbrains.kotlin.plugin.compose:org.jetbrains.kotlin.plugin.compose.gradle.plugin:2.5.0')",],),)
              .toStrictEqual(['plugin org.jetbrains.kotlin.plugin.compose:org.jetbrains.kotlin.plugin.compose.gradle.plugin:2.5.0',],);
          },
        },),
        it({
          name: 'finds none in the output of a failing compile',
          fn: async () => {
            expect(refusedDownloadsOf([KOTLIN_ERROR, 'BUILD FAILED in 1m 27s',],),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: checkTask.name,
      children: [
        it({
          name: 'passes a task that exits 0 and shows its work',
          fn: async () => {
            expect((await resultOf({ status: 0, lines: [], found: true, testsFailed: false, },)).verdict,).toBe('passed',);
          },
        },),
        it({
          name: 'fails a task that exits 0 without showing that it did its work',
          fn: async () => {
            /**
             The green run that shows nothing.
             */
            const result = await resultOf({ status: 0, lines: [], found: false, testsFailed: false, },);
            expect(result.verdict,).toBe('failed',);
            expect(result.evidence,).toContain('the task ended green without showing it did its work',);
          },
        },),
        it({
          name: 'calls a task that ended on a refused download refused, not failed, and names the record',
          fn: async () => {
            /**
             The refused run.
             */
            const result = await resultOf({ status: 1, lines: REFUSED_LINES, found: false, testsFailed: false, },);
            expect(result.verdict,).toBe('download refused',);
            expect(refusalLineOf(result,),).toContain('This is no failing test',);
            expect(refusalLineOf(result,),).toContain(REFUSED_DOWNLOAD_RECORD,);
            expect(refusalLineOf(result,),).toContain('429',);
            expect(summaryLinesOf([result,],)[0],).toContain('DOWNLOAD REFUSED',);
          },
        },),
        it({
          name: 'keeps a task with a failed test failed, whatever its output says of downloads',
          fn: async () => {
            expect((await resultOf({ status: 1, lines: REFUSED_LINES, found: true, testsFailed: true, },)).verdict,).toBe('failed',);
          },
        },),
        it({
          name: 'fails a compile error and keeps its line, without the class lines in the summary',
          fn: async () => {
            /**
             The failed run.
             */
            const result = await resultOf({ status: 1, lines: ['noise', KOTLIN_ERROR, KOTLIN_ERROR,], found: false, testsFailed: false, },);
            expect(result.verdict,).toBe('failed',);
            expect(result.failing,).toStrictEqual([KOTLIN_ERROR,],);
            expect(summaryLinesOf([result,],),).toStrictEqual([
              'FAILED: //package/a:test (a stand-in task)',
              '  the evidence',
              `  failing line: ${KOTLIN_ERROR}`,
            ],);
          },
        },),
      ],
    },),
    describe({
      name: failingLinesOf.name,
      children: [
        it({
          name: 'takes a Kotlin error with or without the task runner\'s time before it, and no warning whose words end in e',
          fn: async () => {
            /**
             A warning of the instrumented build of run 51681402680, which holds `e: ` inside a word.
             */
            const warning = 'Unable to strip the following libraries, packaging them as they are: libandroidx.graphics.path.so, libmusicplayer_native.so. Run with --info option to learn more.';
            expect(failingLinesOf([
              KOTLIN_ERROR,
              `23:13:48.64 [WARN] ${KOTLIN_ERROR}`,
              warning,
            ],),).toStrictEqual([
              KOTLIN_ERROR,
              `23:13:48.64 [WARN] ${KOTLIN_ERROR}`,
            ],);
          },
        },),
        it({
          name: `keeps no more than the limit of failing lines`,
          fn: async () => {
            expect(failingLinesOf(Array.from(
              { length: FAILING_LINE_LIMIT * 2, },
              function errorLine(
                _value: unknown,
                index: number,
              ): string {
                return `e: line ${String(index,)}`;
              },
            ),).length,).toBe(FAILING_LINE_LIMIT,);
          },
        },),
      ],
    },),
    describe({
      name: checkAndroidApp.name,
      children: [
        it({
          name: 'runs every task in order, each whatever the ones before it came to',
          fn: async () => {
            /**
             An empty checkout, in which no task finds its evidence.
             */
            await using checkout = await usingTempDirectory({ prefix: 'android-app-run-', },);
            /**
             The tasks the run was asked for.
             */
            const asked: string[] = [];
            /**
             Every task's result.
             */
            const results = await checkAndroidApp({
              checkout: checkout.path,
              aapt2: 'aapt2',
              run: noRun,
              async runTask(task: string,): Promise<WatchedRun> {
                asked.push(task,);
                return {
                  status: 1,
                  lines: [],
                };
              },
              say() {
                // The case reads the results, not the printed lines.
              },
            },);
            expect(asked,).toStrictEqual(ANDROID_APP_TASKS.map(function taskOf({ task, },): string {
              return task;
            },),);
            expect(results.map(function verdictOf({ verdict, },): string {
              return verdict;
            },),).toStrictEqual(ANDROID_APP_TASKS.map(function failed(): string {
              return 'failed';
            },),);
          },
        },),
      ],
    },),
    describe({
      name: watchedRun.name,
      children: [
        it({
          name: 'keeps the lines of both streams and the exit status, a line split over two writes in one piece',
          fn: async () => {
            /**
             A program that writes a line in two pieces to one stream and a line to the other.
             */
            const left = await watchedRun({
              file: process.execPath,
              args: [
                '-e',
                String.raw`process.stdout.write('one '); setTimeout(() => { process.stdout.write('line\n'); process.stderr.write('other\n'); process.exitCode = 3; }, 20);`,
              ],
              cwd: import.meta.dirname,
            },);
            expect(left.status,).toBe(3,);
            expect(left.lines
              .toSorted(),).toStrictEqual(['one line', 'other',],);
          },
        },),
      ],
    },),
  ],
},);
