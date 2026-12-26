/**
 Controls for renewing the measured-time lists: reading the time lines each push-check runner prints from a recorded log,
 taking the middle of up to three newest passed measurements, keeping a number inside the spread between runs, and
 leaving every red package's time out.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ANDROID_APP_TIMES_PATH,
  farLongerThanListedWarning,
  MEASURED_TIME_WARNING_EXCESS_MILLISECONDS,
  MEASURED_TIME_WARNING_RATIO,
  medianMeasurementOf,
  MEASUREMENTS_KEPT,
  measurementsOfRunLog,
  renewedMeasuredTimeFiles,
  renewedMeasurementOf,
  RUST_TESTS_TIMES_PATH,
  spreadOfMeasurements,
  TESTED_PACKAGE_TIMES_PATH,
  type RunMeasurements,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

//region The recorded job log

/**
 The job names the workflow gives each job, as `gh run view --log` prefixes its lines.
 */
const JOB_NAMES = {
  packageTests: 'TypeScript package type checks and tests (1/1)',
  browserTests: 'browser tests (1/1)',
  rustTests: 'Rust crate tests (1/2)',
  rustLint: 'Rust Clippy and rustfmt (1/2)',
  containerTests: 'container tests (1/1)',
  fuzz: 'fuzz runs (1/1)',
  android: 'Android music player and Kotlin linter checks (1/2)',
  closure: 'closure rule check (1/1)',
};

/**
 One log line as `gh run view --log` prints it.
 */
function logLine({
  job,
  at = '2026-12-26T05:00:00.0000000Z',
  message,
}: {
  readonly job: string;
  readonly at?: string;
  readonly message: string;
}): string {
  return `${job}\tUNKNOWN STEP\t${at} ${message}`;
}

/**
 A recorded job log covering every runner whose measured-time lines the renewal reads.

 Built from the lines the producers print: the package/browser/container/fuzz runners
 (`ci-push-checks-package-tests-run-packages.ts`, `ci-push-checks-browser-tests-run.ts`,
 `ci-push-checks-container-tests-run.ts`, `ci-push-checks-fuzz-run.ts`), the Rust runners
 (`ci-push-checks-rust-tests-run.ts`, `ci-push-checks-rust-tests-window.ts`,
 `ci-push-checks-rust-lint-job-run.ts`), the Android job (`ci-push-checks-android-app-run.ts`,
 `ci-push-checks-linter-kotlin-logic.ts`) and the closure job (`ci-push-checks-closure-packages.ts`).
 */
const RECORDED_LOG = [
  // Package tests: a whole passed package, a split package whose second part was red, and a red package.
  logLine({
    job: JOB_NAMES.packageTests,
    message: '##[group]package/a/core (1 of 1)',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: 'unit test file passed: src/a.unit.test.ts after 12 s',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: '##[endgroup]',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: 'package-time package/a/core 50000',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: 'Passed package/a/core in 50.0 s',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: '##[group]package/b/core part 1/2 (1 of 2)',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: 'unit test file passed: package/b/core/src/b.unit.test.ts after 7 s',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: '##[endgroup]',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: 'package-time package/b/core 20000 part=1/2 longest-file=src/b.unit.test.ts longest-file-milliseconds=7000',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: 'Passed package/b/core part 1/2 in 20.0 s',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: '##[group]package/b/core part 2/2 (2 of 2)',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: 'unit test file passed: package/b/core/src/c.unit.test.ts after 8 s',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: '##[endgroup]',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: 'package-time package/b/core 21000 part=2/2 longest-file=src/c.unit.test.ts longest-file-milliseconds=8000',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: '##[error]package/b/core part 2/2 is red: its part was stopped after running for 21 s',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: '##[group]package/red/core (1 of 1)',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: 'unit test file passed: src/red.unit.test.ts after 4 s',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: '##[endgroup]',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: '##[error]package/red/core is red: its test task ended with exit status 1 (after 9.0 s)',
  }),
  logLine({
    job: JOB_NAMES.packageTests,
    message: 'package-time package/red/core 9000',
  }),
  // Browser tests.
  logLine({
    job: JOB_NAMES.browserTests,
    message: 'package-time package/wc/app 14095',
  }),
  logLine({
    job: JOB_NAMES.browserTests,
    message: 'Passed package/wc/app in 14.1 s',
  }),
  logLine({
    job: JOB_NAMES.browserTests,
    message: 'package-time package/red/browser 5000',
  }),
  logLine({
    job: JOB_NAMES.browserTests,
    message: '##[error]package/red/browser is red: its browser tests failed (after 5.0 s)',
  }),
  // Rust tests: one crate with a passed window test, one red crate and one crate whose window test was red.
  logLine({
    job: JOB_NAMES.rustTests,
    message: 'rust-test-time package/file-manager/app 145817',
  }),
  logLine({
    job: JOB_NAMES.rustTests,
    message: 'Passed package/file-manager/app in 145.8 s',
  }),
  logLine({
    job: JOB_NAMES.rustTests,
    message: 'rust-window-test-time package/file-manager/app 18482',
  }),
  logLine({
    job: JOB_NAMES.rustTests,
    message: 'Passed //package/file-manager/app:test.wayland in 18.5 s',
  }),
  logLine({
    job: JOB_NAMES.rustTests,
    message: 'rust-test-time package/red/crate 10000',
  }),
  logLine({
    job: JOB_NAMES.rustTests,
    message: '##[error]package/red/crate is red: its test task ended with exit status 1 (after 10.0 s)',
  }),
  logLine({
    job: JOB_NAMES.rustTests,
    message: 'rust-test-time package/bad/window 20000',
  }),
  logLine({
    job: JOB_NAMES.rustTests,
    message: 'Passed package/bad/window in 20.0 s',
  }),
  logLine({
    job: JOB_NAMES.rustTests,
    message: 'rust-window-test-time package/bad/window 5000',
  }),
  logLine({
    job: JOB_NAMES.rustTests,
    message: '##[error]package/bad/window is red: its window test failed (after 5.0 s)',
  }),
  // Rust lint.
  logLine({
    job: JOB_NAMES.rustLint,
    message: 'Seconds each crate took:',
  }),
  logLine({
    job: JOB_NAMES.rustLint,
    message: '  package/ide/app 1212',
  }),
  logLine({
    job: JOB_NAMES.rustLint,
    message: '  package/red/crate 50',
  }),
  logLine({
    job: JOB_NAMES.rustLint,
    message: '1 of 2 crate(s) are red:',
  }),
  logLine({
    job: JOB_NAMES.rustLint,
    message: '  package/red/crate: its Clippy failed',
  }),
  // Container tests.
  logLine({
    job: JOB_NAMES.containerTests,
    message: 'container-test-time //package/git-policy/cli:test.container 1999',
  }),
  logLine({
    job: JOB_NAMES.containerTests,
    message: 'Passed //package/git-policy/cli:test.container in 2.0 s',
  }),
  logLine({
    job: JOB_NAMES.containerTests,
    message: 'container-test-time //package/red/container:test.container 5000',
  }),
  logLine({
    job: JOB_NAMES.containerTests,
    message: '##[error]//package/red/container:test.container is red: its test task ended with exit status 1 (after 5.0 s)',
  }),
  // Fuzz tasks.
  logLine({
    job: JOB_NAMES.fuzz,
    message: 'fuzz-task-time //package/css/core-edit.fuzz:fuzz 4876',
  }),
  logLine({
    job: JOB_NAMES.fuzz,
    message: 'Passed //package/css/core-edit.fuzz:fuzz in 4.9 s',
  }),
  // Android app and Kotlin linter.
  logLine({
    job: JOB_NAMES.android,
    message: '06:26:19.53 [INFO] Completed: Running the `adhoc_tool` at package/music-player/android-app:test.native (1m 29.8s)',
  }),
  logLine({
    job: JOB_NAMES.android,
    message: 'PASSED: //package/music-player/android-app:test:native in 90 s',
  }),
  logLine({
    job: JOB_NAMES.android,
    message: '06:26:19.53 [INFO] Completed: Running the `adhoc_tool` at package/music-player/android-app:test.unit.app (9m 36.6s)',
  }),
  logLine({
    job: JOB_NAMES.android,
    message: 'FAILED: //package/music-player/android-app:test:unit:app in 579 s',
  }),
  logLine({
    job: JOB_NAMES.android,
    message: '06:26:19.53 [INFO] Completed: Running the `adhoc_tool` at package/music-player/android-app:build.native (2m 50.1s)',
  }),
  logLine({
    job: JOB_NAMES.android,
    message: '06:26:19.53 [INFO] Completed: Running the `adhoc_tool` at package/music-player/android-app:test.instrumented.build (1m 32.1s)',
  }),
  logLine({
    job: JOB_NAMES.android,
    message: 'PASSED: //package/music-player/android-app:test:instrumented:build in 265 s',
  }),
  logLine({
    job: JOB_NAMES.android,
    message: '06:26:19.53 [INFO] Completed: Running the `adhoc_tool` at package/linter/kotlin:test (1m 3.8s)',
  }),
  logLine({
    job: JOB_NAMES.android,
    message: 'PASSED: //package/linter/kotlin:test: 21 tests ran, 0 failed, 0 skipped, in 7 test files',
  }),
  // Closure rule check: one passed, one red, and a later passed package whose interval starts at the red one's line.
  logLine({
    job: JOB_NAMES.closure,
    at: '2026-12-26T05:00:00.0000000Z',
    message: 'Checking 3 Rust package(s) with the closure rule: package/a/core package/b/core package/c/core',
  }),
  logLine({
    job: JOB_NAMES.closure,
    at: '2026-12-26T05:01:17.0000000Z',
    message: 'Passed package/a/core: the closure rule reported 0 warning(s) and no error',
  }),
  logLine({
    job: JOB_NAMES.closure,
    at: '2026-12-26T05:02:00.0000000Z',
    message: '##[error]package/b/core failed the closure rule check: its finding',
  }),
  logLine({
    job: JOB_NAMES.closure,
    at: '2026-12-26T05:02:31.0000000Z',
    message: 'Passed package/c/core: the closure rule reported 0 warning(s) and no error',
  }),
].join('\n',);

//endregion The recorded job log

//region Fixtures for the data files

/**
 An empty measured-time data file's text for a TypeScript object constant.

 @param tableName - the constant's name

 @returns the text

 @example
 ```ts
 emptyTsTable('A');
 ```
 */
function emptyTsTable(tableName: string,): string {
  return `/**\n Empty fixture table.\n */\n\nexport const ${tableName}: Readonly<Record<string, number>> = {\n};\n`;
}

/**
 How many digits one grouped part of a number holds.
 */
const DIGITS_PER_GROUP = 3;

/**
 A whole number with an underscore every three digits, as a TypeScript data file writes it.

 @param value - the whole number

 @returns its text

 @example
 ```ts
 groupedDigitsOf(1_212_000); // '1_212_000'
 ```
 */
function groupedDigitsOf(value: number,): string {
  const digits = String(value,);
  const groups: string[] = [];
  for (let end = digits.length; end > 0; end -= DIGITS_PER_GROUP) {
    groups.push(digits.slice(
      Math.max(
        0,
        end - DIGITS_PER_GROUP,
      ),
      end,
    ),);
  }
  return groups.reverse()
    .join('_',);
}

/**
 One TypeScript object constant holding the given values.

 @param tableName - the constant's name

 @param entries - each key and value

 @returns the text

 @example
 ```ts
 tsTableOf('A', [['a', 1,]]);
 ```
 */
function tsTableOf(
  tableName: string,
  entries: readonly (readonly [string, number])[],
): string {
  return [
    '/**',
    ' Fixture table.',
    ' */',
    '',
    `export const ${tableName}: Readonly<Record<string, number>> = {`,
    ...entries.map(([key, value,]) => `  '${key}': ${groupedDigitsOf(value,)},`),
    '};',
    '',
  ].join('\n',);
}

/**
 Every measured-time data file with the given Rust tests table and Android file.

 @param rustTestsTable - the Rust tests table's text

 @param androidFile - the Android file's text

 @returns the data file texts by repository-relative path

 * @example
 ```ts
 dataFilesOf({ rustTestsTable, androidFile });
 ```
 */
function dataFilesOf({
  rustTestsTable,
  androidFile,
}: {
  readonly rustTestsTable: string;
  readonly androidFile: string;
}): ReadonlyMap<string, string> {
  return new Map([
    [TESTED_PACKAGE_TIMES_PATH, '{}\n',],
    ['package/monorepo-task/core-exec/src/ci-push-checks-tested-package-file-times.data.json', '{}\n',],
    [RUST_TESTS_TIMES_PATH, rustTestsTable,],
    ['package/monorepo-task/core-exec/src/ci-push-checks-rust-lint-times.data.ts', emptyTsTable('RUST_LINT_MILLISECONDS',),],
    ['package/monorepo-task/core-exec/src/ci-push-checks-browser-tests-times.data.json', '{}\n',],
    ['package/monorepo-task/core-exec/src/ci-push-checks-container-tests-times.data.ts', emptyTsTable('CONTAINER_TEST_MILLISECONDS',),],
    ['package/monorepo-task/core-exec/src/ci-push-checks-fuzz-task-times.data.ts', emptyTsTable('FUZZ_TASK_MILLISECONDS',),],
    [ANDROID_APP_TIMES_PATH, androidFile,],
    ['package/monorepo-task/core-exec/src/ci-push-checks-closure-package-times.ts', emptyTsTable('CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER',),],
  ],);
}

/**
 An empty run measurement object with the overrides given.

 @param overrides - lists replaced by a run's measurements

 @returns the run measurements

 * @example
 ```ts
 runOf({ rustCrateTestMilliseconds: new Map(), });
 ```
 */
function runOf(overrides: Partial<RunMeasurements>,): RunMeasurements {
  return {
    testedPackageMilliseconds: new Map(),
    testedPackageFileMilliseconds: new Map(),
    rustCrateTestMilliseconds: new Map(),
    rustLintMilliseconds: new Map(),
    browserSuiteMilliseconds: new Map(),
    containerTestMilliseconds: new Map(),
    fuzzTaskMilliseconds: new Map(),
    androidAppMilliseconds: new Map(),
    androidLinterKotlinMilliseconds: new Map(),
    closurePackageMilliseconds: new Map(),
    ...overrides,
  };
}

//endregion Fixtures for the data files

await describe({
  name: '',
  children: [
    describe({
      name: 'median and spread of the measurements',
      children: [
        it({
          name: 'takes the middle of three, the rounded mean of two, and the spread between the largest and smallest',
          fn: () => {
            expect(medianMeasurementOf([810_000, 830_000, 840_000,]),).toBe(830_000,);
            expect(medianMeasurementOf([100, 200,]),).toBe(150,);
            expect(medianMeasurementOf([]),).toBeUndefined();
            expect(spreadOfMeasurements([830_000, 810_000, 840_000,]),).toBe(30_000,);
            expect(spreadOfMeasurements([]),).toBeUndefined();
          },
        },),
        it({
          name: 'writes a move larger than the spread, keeps one inside it, adds a new key and keeps an unmeasured key',
          fn: () => {
            expect(renewedMeasurementOf({
              currentMilliseconds: 84_000,
              measurements: [810_000, 830_000, 840_000,],
            },),).toMatchObject({
              changed: true,
              value: 830_000,
              spreadMilliseconds: 30_000,
            },);
            expect(renewedMeasurementOf({
              currentMilliseconds: 1_080,
              measurements: [1_000, 1_100, 1_200,],
            },),).toMatchObject({
              changed: false,
              value: 1_080,
              spreadMilliseconds: 200,
            },);
            expect(renewedMeasurementOf({ measurements: [50_000,], },),).toMatchObject({
              changed: true,
              value: 50_000,
            },);
            expect(renewedMeasurementOf({ currentMilliseconds: 5_000, measurements: [], },),).toBeUndefined();
            expect(MEASUREMENTS_KEPT,).toBe(3,);
          },
        },),
      ],
    },),
    describe({
      name: measurementsOfRunLog.name,
      children: [
        it({
          name: 'reads every list\'s passed lines and never a red package, crate, task or file',
          fn: () => {
            const measured = measurementsOfRunLog({ text: RECORDED_LOG, },);
            expect([...measured.testedPackageMilliseconds,],).toStrictEqual([['package/a/core', 50_000,],],);
            expect([...measured.testedPackageFileMilliseconds,],).toStrictEqual([[
              'package/a/core',
              new Map([['src/a.unit.test.ts', 12_000,],],),
            ],],);
            expect([...measured.browserSuiteMilliseconds,],).toStrictEqual([['package/wc/app', 14_095,],],);
            expect([...measured.rustCrateTestMilliseconds,],).toStrictEqual([['package/file-manager/app', 164_299,],],);
            expect([...measured.rustLintMilliseconds,],).toStrictEqual([['package/ide/app', 1_212_000,],],);
            expect([...measured.containerTestMilliseconds,],).toStrictEqual([['//package/git-policy/cli:test.container', 1_999,],],);
            expect([...measured.fuzzTaskMilliseconds,],).toStrictEqual([['//package/css/core-edit.fuzz:fuzz', 4_876,],],);
            expect(measured.androidAppMilliseconds.has('//package/music-player/android-app:test:unit:app',),).toBe(false,);
            expect(measured.androidAppMilliseconds.get('//package/music-player/android-app:test:native',),).toBe(89_800,);
            expect(measured.androidAppMilliseconds.get('//package/music-player/android-app:build:native',),).toBe(170_100,);
            expect(measured.androidAppMilliseconds.get('//package/music-player/android-app:test:instrumented:build',),).toBe(92_100,);
            expect([...measured.androidLinterKotlinMilliseconds,],).toStrictEqual([['//package/linter/kotlin:test', 63_800,],],);
            expect([...measured.closurePackageMilliseconds,],).toStrictEqual([
              ['package/a/core', 77_000,],
              ['package/c/core', 31_000,],
            ],);
          },
        },),
      ],
    },),
    describe({
      name: renewedMeasuredTimeFiles.name,
      children: [
        it({
          name: 'writes only a number that moved beyond the spread, adds a new key and keeps an unmeasured one',
          fn: () => {
            const rustTestsTable = tsTableOf(
              'CRATE_TEST_MILLISECONDS',
              [
                ['package/a/core', 84_000,],
                ['package/b/core', 1_080,],
                ['package/stale/core', 5_000,],
              ],
            );
            const androidFile = [
              '/**',
              ' Fixture table.',
              ' */',
              '',
              'export const ANDROID_APP_MILLISECONDS: Readonly<Record<string, number>> = {',
              '};',
              '',
              'export const ANDROID_APP_LINTER_KOTLIN_MILLISECONDS: number = 96_000;',
              '',
            ].join('\n',);
            const currentTexts = dataFilesOf({
              rustTestsTable,
              androidFile,
            },);
            const run1 = runOf({
              rustCrateTestMilliseconds: new Map([
                ['package/a/core', 810_000,],
                ['package/b/core', 1_000,],
                ['package/new/core', 50_000,],
              ],),
              androidLinterKotlinMilliseconds: new Map([['//package/linter/kotlin:test', 100_000,],],),
            },);
            const run2 = runOf({
              rustCrateTestMilliseconds: new Map([
                ['package/a/core', 830_000,],
                ['package/b/core', 1_100,],
                ['package/new/core', 50_000,],
              ],),
              androidLinterKotlinMilliseconds: new Map([['//package/linter/kotlin:test', 102_000,],],),
            },);
            const run3 = runOf({
              rustCrateTestMilliseconds: new Map([
                ['package/a/core', 840_000,],
                ['package/b/core', 1_200,],
                ['package/new/core', 50_000,],
              ],),
              androidLinterKotlinMilliseconds: new Map([['//package/linter/kotlin:test', 101_000,],],),
            },);
            const files = renewedMeasuredTimeFiles({
              currentTexts,
              runMeasurements: [run1, run2, run3,],
            },);
            expect(files.map(function pathOf(file) {
              return file.path;
            },),).toStrictEqual([RUST_TESTS_TIMES_PATH, ANDROID_APP_TIMES_PATH,],);
            const rustFile = files[0];
            expect(rustFile?.changes,).toStrictEqual([
              {
                path: RUST_TESTS_TIMES_PATH,
                key: 'package/a/core',
                oldMilliseconds: 84_000,
                newMilliseconds: 830_000,
                measurements: [810_000, 830_000, 840_000,],
                spreadMilliseconds: 30_000,
              },
              {
                path: RUST_TESTS_TIMES_PATH,
                key: 'package/new/core',
                newMilliseconds: 50_000,
                measurements: [50_000, 50_000, 50_000,],
                spreadMilliseconds: 0,
              },
            ],);
            expect(rustFile?.newText,).toContain("'package/a/core': 830_000,",);
            expect(rustFile?.newText,).toContain("'package/b/core': 1_080,",);
            expect(rustFile?.newText,).toContain("'package/stale/core': 5_000,",);
            expect(rustFile?.newText,).toContain("'package/new/core': 50_000,",);
            const androidFileOut = files[1];
            expect(androidFileOut?.changes,).toStrictEqual([{
              path: ANDROID_APP_TIMES_PATH,
              key: '//package/linter/kotlin:test',
              oldMilliseconds: 96_000,
              newMilliseconds: 101_000,
              measurements: [100_000, 102_000, 101_000,],
              spreadMilliseconds: 2_000,
            },],);
            expect(androidFileOut?.newText,).toContain('ANDROID_APP_LINTER_KOTLIN_MILLISECONDS: number = 101_000;',);
          },
        },),
        it({
          name: 'writes no file when every measured number stayed inside its spread',
          fn: () => {
            const currentTexts = dataFilesOf({
              rustTestsTable: tsTableOf('CRATE_TEST_MILLISECONDS', [['package/b/core', 1_080,],],),
              androidFile: `${emptyTsTable('ANDROID_APP_MILLISECONDS',)}\nexport const ANDROID_APP_LINTER_KOTLIN_MILLISECONDS: number = 96_000;\n`,
            },);
            const files = renewedMeasuredTimeFiles({
              currentTexts,
              runMeasurements: [
                runOf({ rustCrateTestMilliseconds: new Map([['package/b/core', 1_000,],],), },),
                runOf({ rustCrateTestMilliseconds: new Map([['package/b/core', 1_100,],],), },),
                runOf({ rustCrateTestMilliseconds: new Map([['package/b/core', 1_200,],],), },),
              ],
            },);
            expect(files,).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: farLongerThanListedWarning.name,
      children: [
        it({
          name: 'prints the item, its listed time and its measured time only when the overrun passes both bounds',
          fn: () => {
            expect(farLongerThanListedWarning({
              item: 'package/a/core',
              listedMilliseconds: 84_000,
              measuredMilliseconds: 830_000,
            },),).toBe('::warning::package/a/core: listed 84.0 s, measured 830.0 s, far longer than its list said',);
            expect(farLongerThanListedWarning({
              item: 'package/a/core',
              listedMilliseconds: 1_000,
              measuredMilliseconds: 3_000,
            },),).toBe('',);
            expect(farLongerThanListedWarning({
              item: 'package/a/core',
              listedMilliseconds: 600_000,
              measuredMilliseconds: 600_000 * MEASURED_TIME_WARNING_RATIO,
            },),).toBe('',);
          },
        },),
      ],
    },),
  ],
},);
