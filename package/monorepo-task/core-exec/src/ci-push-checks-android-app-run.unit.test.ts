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
  librarySiteNoticesOf,
  refusalLineOf,
  REFUSED_DOWNLOAD_RECORD,
  refusedDownloadsOf,
  summaryLinesOf,
  switchedOffLineOf,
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
 What the script that switches between the two library sites printed for a download the other site served, captured from
 a run of its own test against stand-in sites on 2026-12-24 (`package/gradle/switch-library-sites`).
 */
const SERVED_ELSEWHERE = 'library sites: http://127.0.0.1:34217/ did not serve test/standin/settings-impl/1.0/settings-impl-1.0.pom (429 from server: Too Many Requests); http://127.0.0.1:46763/ served it';

/**
 What the same script printed for a file neither stand-in site had, captured in the same way.
 */
const NEITHER_HAS = 'library sites: neither site has test/standin/nothing/1.0/nothing-1.0.pom: http://127.0.0.1:37765/ does not have it; http://127.0.0.1:36357/ does not have it';

/**
 What it printed for a library the first site did not have and the second refused, captured in the same way.
 */
const NOT_SERVED = 'library sites: not served: test/standin/newer/1.0/newer-1.0.pom: http://127.0.0.1:37765/ does not have it; http://127.0.0.1:36357/ did not serve it (429 from server: Too Many Requests)';

/**
 What Gradle then said, captured in the same way.
 */
const NOT_FOUND = '   > Could not find test.standin:newer:1.0.';

/**
 What the script printed under Gradle 9.9.3 while it looked for Gradle's types with the wrong class loader, captured on
 2026-12-24.
 */
const SWITCHED_OFF = 'library sites: switching is off: Gradle 9.9.3 is not built the way this file expects (java.lang.ClassNotFoundException: org.gradle.api.internal.artifacts.repositories.transport.RepositoryTransportFactory). Downloads go to the repositories the build declares.';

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
      name: 'what the switch between two library sites printed',
      children: [
        it({
          name: 'is one notice naming the record, for a download another site served and for one nobody served',
          fn: async () => {
            /**
             The annotations of a run that printed both, the first line twice over as Pants prints it.
             */
            const notices = librarySiteNoticesOf({
              name: '//package/a:test',
              lines: [SERVED_ELSEWHERE, SERVED_ELSEWHERE, NOT_SERVED,],
            },);
            expect(notices,).toHaveLength(1,);
            for (const part of ['::notice ', '//package/a:test', 'served it', '(2 such line(s)', REFUSED_DOWNLOAD_RECORD,])
              expect(notices[0],).toContain(part,);
          },
        },),
        it({
          name: 'is no notice for a file neither site has, nor for output without the script',
          fn: async () => {
            expect(librarySiteNoticesOf({
              name: '//package/a:test',
              lines: [NEITHER_HAS, 'BUILD SUCCESSFUL in 1s',],
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'counts a download nobody served as refused only when Gradle ended for a library it did not get',
          fn: async () => {
            expect(refusedDownloadsOf([NOT_SERVED, KOTLIN_ERROR,],),).toStrictEqual([],);
            expect(refusedDownloadsOf([NOT_SERVED, NOT_FOUND,],),).toStrictEqual([NOT_SERVED.slice('library sites: not served: '.length,),],);
            expect(refusedDownloadsOf([SERVED_ELSEWHERE, NOT_FOUND,],),).toStrictEqual([],);
          },
        },),
        it({
          name: 'says when the switch is off, whatever a task runner printed before the words',
          fn: async () => {
            expect(switchedOffLineOf([`22:00:00.00 [INFO] ${SWITCHED_OFF}`,],),).toBe(SWITCHED_OFF,);
            expect(switchedOffLineOf([SERVED_ELSEWHERE, NOT_SERVED,],),).toBe('',);
          },
        },),
        it({
          name: 'leaves a task passing with a notice when a download was served elsewhere',
          fn: async () => {
            /**
             A task that worked and printed the switch's line.
             */
            const result = await resultOf({ status: 0, lines: [SERVED_ELSEWHERE,], found: true, testsFailed: false, },);
            expect(result.verdict,).toBe('passed',);
            expect(result.notices,).toHaveLength(1,);
          },
        },),
        it({
          name: 'fails a task that worked while the switch was off',
          fn: async () => {
            /**
             A task that worked and printed that nothing switches.
             */
            const result = await resultOf({ status: 0, lines: [SWITCHED_OFF,], found: true, testsFailed: false, },);
            expect(result.verdict,).toBe('failed',);
            expect(result.failing,).toContain(SWITCHED_OFF,);
          },
        },),
      ],
    },),
    describe({
      name: checkTask.name,
      children: [
        it({
          name: 'says how to write the checksum file when Gradle refused a library that does not match it',
          fn: async () => {
            /**
             What Gradle 9.8.1 printed on 2026-12-25 for a checksum file that recorded other content.
             */
            const printed = [
              'Execution failed for task \':resolve\' (registered in build file \'build.gradle.kts\').',
              '> Dependency verification failed for configuration \':standin\'',
              '  2 artifacts failed verification:',
              '    - lib-1.0.jar (test.standin:lib:1.0) from repository maven',
            ];
            /**
             A task that failed with it.
             */
            const result = await resultOf({ status: 1, lines: printed, found: false, testsFailed: false, },);
            expect(result.verdict,).toBe('failed',);
            expect(result.failing[0],).toContain('pants --no-pantsd export-codegen //package/gradle/write-library-checksums:write',);
          },
        },),
        it({
          name: 'keeps the Gradle build cache entry names the task logged as loaded or stored',
          fn: async () => {
            /**
             The entry names the task printed.
             */
            const result = await resultOf({
              status: 0,
              lines: [
                "Loaded cache entry for task ':app:generateUniffiKotlin' with cache key 0123456789abcdef0123456789abcdef",
                "Stored cache entry for task ':app:buildHeadingHost' with cache key fedcba9876543210fedcba9876543210",
              ],
              found: true,
              testsFailed: false,
            },);
            expect(result.gradleBuildCacheEntryNames,).toStrictEqual([
              '0123456789abcdef0123456789abcdef',
              'fedcba9876543210fedcba9876543210',
            ].toSorted(),);
          },
        },),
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
              tasks: ANDROID_APP_TASKS,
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
