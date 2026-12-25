/**
 What one run of the Kotlin linter's tests came to, read from the lines Gradle printed.

 `package/linter/kotlin/build.gradle.kts` prints one line per test (`testLogging`), as
 `RequireKDocTest > skipsExcludedKinds() PASSED`. The step reads those lines, because a task that ran no test, or only some
 test classes, ends green too.

 @module
 */

import {
  librarySiteNoticesOf,
  REFUSED_DOWNLOAD_RECORD,
  refusedDownloadsOf,
  switchedOffLineOf,
  unverifiedLineOf,
} from './ci-push-checks-android-app-refusal.ts';
import {
  failingLinesOf,
  type WatchedRun,
} from './ci-push-checks-android-app-run.ts';
import {
  type Absence,
  NOTHING_FOUND,
  present,
} from './ci-push-checks-types.ts';
import { annotationDataOf, } from './github-actions-step-support.ts';

/**
 The task that runs the linter's tests.
 */
export const LINTER_KOTLIN_TASK = '//package/linter/kotlin:test';

/**
 The folder of the linter's test sources, relative to the checkout.
 */
export const LINTER_KOTLIN_TEST_FOLDER = 'package/linter/kotlin/src/test';

//region Gradle's test lines

/**
 How Gradle ends a test's line.
 */
const OUTCOMES = [
  'FAILED',
  'PASSED',
  'SKIPPED',
] as const;

/**
 What Gradle puts between a test class and a test.
 */
const NAME_SEPARATOR = ' > ';

/**
 One test as Gradle reported it.
 */
export type GradleTest = {
  /**
   The test class, without its package.
   */
  readonly className: string;
  /**
   The test's name, with any suite between the class and it.
   */
  readonly testName: string;
  /**
   What Gradle said of it.
   */
  readonly outcome: (typeof OUTCOMES)[number];
};

/**
 The test one line of output reports, when it reports one.

 Gradle's own task lines, such as `> Task :test FAILED`, end the same way and start with `>`. Pants puts its time and log
 level before the first line of an output, so a class never starts with a bracket.

 @param line - one line of output

 @returns the test, or nothing for any other line

 @example
 ```ts
 gradleTestOf('RequireKDocTest > skipsExcludedKinds() PASSED').present; // true
 ```
 */
function gradleTestOf(line: string,): Absence<GradleTest> {
  /**
   Where the last word of the line starts, after its space.
   */
  const outcomeAt = line.lastIndexOf(' ',);
  /**
   The outcome the line ends with, when it ends with one.
   */
  const outcome = OUTCOMES.find(function isLastWord(word: string,): boolean {
    return word === line.slice(outcomeAt + 1,);
  },);
  if (outcome === undefined) return NOTHING_FOUND;
  /**
   Where the class ends.
   */
  const separatorAt = line.indexOf(NAME_SEPARATOR,);
  if ((separatorAt === (-1)) || (separatorAt >= outcomeAt)) return NOTHING_FOUND;
  /**
   Everything before the separator.
   */
  const lead = line.slice(
    0,
    separatorAt,
  );
  /**
   The class, which is the last word before the separator.
   */
  const className = lead.slice(lead.lastIndexOf(' ',) + 1,);
  if ((className === '') || className.startsWith('[',)) return NOTHING_FOUND;
  return present({
    className,
    testName: line.slice(
      separatorAt + NAME_SEPARATOR.length,
      outcomeAt,
    ),
    outcome,
  },);
}

/**
 Every test the output reports, once each. Pants prints a failed task's output twice, and a test reported failed stays
 failed.

 @param lines - what the task printed

 @returns each test, in the order it was first reported

 @example
 ```ts
 gradleTestsOf(['ATest > a() PASSED', 'ATest > a() PASSED']).length; // 1
 ```
 */
export function gradleTestsOf(lines: readonly string[],): readonly GradleTest[] {
  /**
   Each test by its class and name.
   */
  const tests = new Map<string, GradleTest>();
  for (const line of lines) {
    /**
     The test this line reports.
     */
    const test = gradleTestOf(line,);
    if (!test.present) continue;
    /**
     What tells this test from every other.
     */
    const key = `${test.value
      .className}${NAME_SEPARATOR}${test.value
        .testName}`;
    if (tests.get(key,)
      ?.outcome
      === 'FAILED') continue;
    tests.set(
      key,
      test.value,
    );
  }
  return [...tests.values(),];
}

//endregion Gradle's test lines

//region The report

/**
 What the step prints and how it ends.
 */
export type LinterKotlinReport = {
  /**
   Whether the task passed and every test class ran.
   */
  readonly passed: boolean;
  /**
   The closing summary.
   */
  readonly lines: readonly string[];
  /**
   The GitHub error annotations, one for each failed test, or one that says why the run is red without one.
   */
  readonly errors: readonly string[];
  /**
   The GitHub notice annotations for downloads one library site did not serve.
   */
  readonly notices: readonly string[];
};

/**
 The class a test source file declares, which carries the file's name.

 @param file - a path below the test folder

 @returns the file's name without its ending

 @example
 ```ts
 classNameOfTestFile('kotlin/a/RequireKDocTest.kt'); // 'RequireKDocTest'
 ```
 */
function classNameOfTestFile(file: string,): string {
  return file.slice(
    file.lastIndexOf('/',) + 1,
    file.lastIndexOf('.',),
  );
}

/**
 Why a run that is not green reports no failed test, the likeliest cause first.

 @param status - the task's exit status

 @param refused - the downloads a repository did not serve

 @param ran - how many tests ran

 @param silent - the test classes the sources hold and no line shows a run of

 @returns the words of the run's annotation

 @example
 ```ts
 reasonWithoutFailedTest({ status: 0, refused: [], ran: 0, silent: [], switchedOff: '' });
 ```
 */
function reasonWithoutFailedTest({
  status,
  refused,
  ran,
  silent,
  switchedOff,
  unverified,
}: {
  readonly status: number;
  readonly refused: readonly string[];
  readonly ran: number;
  readonly silent: readonly string[];
  readonly switchedOff: string;
  readonly unverified: string;
},): string {
  if (switchedOff !== '') return switchedOff;
  if (unverified !== '') return unverified;
  if (refused.length > 0) {
    return `${LINTER_KOTLIN_TASK} did not run: a repository did not serve a download Gradle needs, ${
      refused.join(', ',)
    }. This is no failing test and says nothing about the linter. Record: ${REFUSED_DOWNLOAD_RECORD}. Rerun the failed job.`;
  }
  if (ran === 0) {
    return `${LINTER_KOTLIN_TASK} ended with status ${String(status,)} and printed no test line, so no test is known to have run.`;
  }
  if (silent.length > 0) {
    return `${LINTER_KOTLIN_TASK} ran no test of ${silent.join(', ',)}, which ${LINTER_KOTLIN_TEST_FOLDER} holds.`;
  }
  if (status !== 0) {
    return `${LINTER_KOTLIN_TASK} ended with status ${String(status,)} although no test line says FAILED.`;
  }
  return `${LINTER_KOTLIN_TEST_FOLDER} holds no *Test.kt file with a test, so no run can be held against it.`;
}

/**
 Judges one run of the linter's tests: green takes a task that ended green, at least one test line for each test source
 file, and no failed test.

 @param status - the task's exit status

 @param lines - what the task printed

 @param testFiles - each test source file that holds a test, below {@link LINTER_KOTLIN_TEST_FOLDER}

 @returns whether it passed, the summary and the annotations

 @example
 ```ts
 linterKotlinReportOf({ status: 0, lines: [], testFiles: ['ATest.kt'] }).passed; // false
 ```
 */
export function linterKotlinReportOf({
  status,
  lines,
  testFiles,
}: WatchedRun & { readonly testFiles: readonly string[]; },): LinterKotlinReport {
  /**
   Every test Gradle reported.
   */
  const tests = gradleTestsOf(lines,);
  /**
   The tests that failed.
   */
  const failed = tests.filter(function isFailed({ outcome, },): boolean {
    return outcome === 'FAILED';
  },);
  /**
   The tests that ran, which a skipped one did not.
   */
  const ran = tests.filter(function isRun({ outcome, },): boolean {
    return outcome !== 'SKIPPED';
  },);
  /**
   The test classes the sources hold and no line shows a run of.
   */
  const silent = testFiles.map(classNameOfTestFile,)
    .filter(function hasNoRun(className: string,): boolean {
      return !ran.some(function isOfClass(test: GradleTest,): boolean {
        return test.className === className;
      },);
    },);
  /**
   The line saying the switch between the two library sites was off, or nothing.
   */
  const switchedOff = switchedOffLineOf(lines,);
  /**
   The annotations for downloads one library site did not serve.
   */
  const notices = librarySiteNoticesOf({
    name: LINTER_KOTLIN_TASK,
    lines,
  },);
  /**
   Whether the whole suite ran and passed, with the switch between the two library sites on.
   */
  const passed = (status === 0) && (switchedOff === '')
    && (failed.length === 0)
    && (ran.length > 0)
    && (testFiles.length > 0)
    && (silent.length === 0);
  /**
   The downloads a repository did not serve, which only a run with no failed test is explained by.
   */
  const refused = (passed || (failed.length > 0)) ? [] : refusedDownloadsOf(lines,);
  /**
   One line for the whole run.
   */
  const total = `${passed ? 'PASSED' : 'FAILED'}: ${LINTER_KOTLIN_TASK}: ${String(ran.length,)} tests ran, ${
    String(failed.length,)
  } failed, ${String(tests.length - ran.length,)} skipped, in ${String(testFiles.length,)} test files`;
  if (passed) {
    return {
      passed,
      lines: [total,],
      errors: [],
      notices,
    };
  }
  if (failed.length > 0) {
    /**
     Each failed test by name.
     */
    const names = failed.map(function nameOf({
      className,
      testName,
    }: GradleTest,): string {
      return `${className}${NAME_SEPARATOR}${testName}`;
    },);
    return {
      passed,
      lines: [
        total,
        ...names.map(function lineOf(name: string,): string {
          return `  FAILED ${name}`;
        },),
      ],
      errors: names.map(function errorOf(name: string,): string {
        return `::error::${annotationDataOf({ text: `Kotlin linter test failed: ${name}`, },)}`;
      },),
      notices,
    };
  }
  /**
   Why the run is red although no test line says so.
   */
  const reason = reasonWithoutFailedTest({
    status,
    refused,
    ran: ran.length,
    silent,
    switchedOff,
    unverified: unverifiedLineOf(lines,),
  },);
  return {
    passed,
    lines: [
      total,
      `  ${reason}`,
      ...failingLinesOf(lines,)
        .map(function indented(line: string,): string {
          return `  failing line: ${line}`;
        },),
    ],
    errors: [`::error::${annotationDataOf({ text: reason, },)}`,],
    notices,
  };
}

//endregion The report
