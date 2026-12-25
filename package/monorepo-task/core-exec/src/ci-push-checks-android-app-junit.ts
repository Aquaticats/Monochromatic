/**
 What the app's own suite did, read from the JUnit reports Gradle writes, and held against the test files the app has.

 A Gradle test task that ran nothing, or a few classes, still ends green: `test.heading` and `test.file-details` run
 seven classes through `--tests` filters. So the Android checks count the reports and fail when fewer test classes ran
 than the app's source holds files named `*Test.kt` with a test in them. Gradle writes one `TEST-<class>.xml` per class,
 with the class's counts on its `testsuite` element and a `failure` element under each test that failed.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { xmlTagsOf, } from './ci-push-checks-android-app-xml.ts';

//region Where the suite's sources and reports sit

/**
 The folder of the app's host tests, relative to the checkout.
 */
export const ANDROID_APP_TEST_FOLDER = 'package/music-player/android-app/app/src/test';

/**
 The folder Gradle writes the host tests' JUnit reports to, relative to the checkout.
 */
export const ANDROID_APP_JUNIT_FOLDER = 'package/music-player/android-app/app/build/test-results/testDebugUnitTest';

/**
 What the name of a test source file ends with.
 */
const TEST_FILE_ENDING = 'Test.kt';
/**
 What marks a method as a test, which a file of helpers that happens to end like a test file lacks.
 */
const TEST_MARK = '@Test';
/**
 What the name of a report file ends with.
 */
const REPORT_ENDING = '.xml';
/**
 What the name of a report file starts with, before the class it reports.
 */
const REPORT_LEAD = 'TEST-';

//endregion Where the suite's sources and reports sit

//region One report

/**
 One test that failed.
 */
export type JunitFailure = {
  /**
   The class the test belongs to.
   */
  readonly className: string;
  /**
   The test's name.
   */
  readonly testName: string;
  /**
   The first line of what the failure said.
   */
  readonly message: string;
};

/**
 One test class's report.
 */
export type JunitSuite = {
  /**
   The class's full name.
   */
  readonly name: string;
  /**
   How many tests the class holds.
   */
  readonly tests: number;
  /**
   How many were skipped.
   */
  readonly skipped: number;
  /**
   Each test that failed or ended with an error.
   */
  readonly failed: readonly JunitFailure[];
};

/**
 One count of a `testsuite` element.

 @param attributes - the element's attributes

 @param name - which count

 @returns the count

 @throws {@link Error} When the element names no whole number there

 @example
 ```ts
 countOf({ attributes: new Map([['tests', '3']]), name: 'tests' }); // 3
 ```
 */
function countOf({
  attributes,
  name,
}: {
  readonly attributes: ReadonlyMap<string, string>;
  readonly name: string;
},): number {
  /**
   The count as the report writes it.
   */
  const written = attributes.get(name,) ?? '';
  /**
   The count as a number.
   */
  const count = Number(written,);
  if ((written === '') || (!Number.isInteger(count,))) {
    throw new Error(`a JUnit report names no whole number as ${name} on its testsuite element: ${JSON.stringify(written,)}`,);
  }
  return count;
}

/**
 What one JUnit report says.

 @param xml - the report's text

 @returns the class, its counts and its failed tests

 @throws {@link Error} When the text holds no `testsuite` element with its counts

 @example
 ```ts
 junitSuiteOf('<testsuite name="a.B" tests="1" skipped="0"><testcase name="c" classname="a.B"/></testsuite>');
 ```
 */
export function junitSuiteOf(xml: string,): JunitSuite {
  /**
   Every tag of the report.
   */
  const tags = xmlTagsOf(xml,);
  /**
   The element that names the class and its counts.
   */
  const suite = tags.find(function isSuite(tag,): boolean {
    return (tag.name === 'testsuite') && (tag.kind !== 'closing');
  },);
  if (suite === undefined) throw new Error('a JUnit report holds no testsuite element',);
  /**
   The test the walk stands in.
   */
  const inside = {
    className: '',
    testName: '',
  };
  /**
   Each failed test, in the report's order.
   */
  const failed: JunitFailure[] = [];
  for (const tag of tags) {
    if (tag.name === 'testcase') {
      inside.className = tag.kind === 'closing' ? '' : tag.attributes
        .get('classname',)
        ?? '';
      inside.testName = tag.kind === 'closing' ? '' : tag.attributes
        .get('name',)
        ?? '';
      continue;
    }
    if (((tag.name !== 'failure') && (tag.name !== 'error')) || (tag.kind === 'closing')
      || (inside.testName === '')) continue;
    failed.push({
      className: inside.className,
      testName: inside.testName,
      message: (tag.attributes
        .get('message',)
        ?? '').split(
        '\n',
        1,
        )[0] ?? '',
    },);
  }
  return {
    name: suite.attributes
      .get('name',)
      ?? '',
    tests: countOf({
      attributes: suite.attributes,
      name: 'tests',
    },),
    skipped: countOf({
      attributes: suite.attributes,
      name: 'skipped',
    },),
    failed,
  };
}

//endregion One report

//region The folders

/**
 Every file under a folder, at any depth, or none when the folder is not there.

 @param folder - the folder to read

 @returns each file's path below the folder

 @example
 ```ts
 await filesUnder('/repo/package/music-player/android-app/app/src/test');
 ```
 */
async function filesUnder(folder: string,): Promise<readonly string[]> {
  try {
    return (await readdir(
      folder,
      {
        recursive: true,
        withFileTypes: true,
      },
    ))
      .filter(function isFile(entry,): boolean {
        return entry.isFile();
      },)
      .map(function below(entry,): string {
        return join(
          entry.parentPath,
          entry.name,
        )
          .slice(folder.length + 1,);
      },)
      .toSorted();
  }
  catch (error) {
    // A folder that is not there holds no file, which the caller reports as a suite that found nothing.
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT')) return [];
    throw error;
  }
}

/**
 Every report of a results folder.

 @param folder - Gradle's results folder

 @returns each class's report, by class name; none when the folder is not there

 @example
 ```ts
 await junitSuitesIn('/repo/package/music-player/android-app/app/build/test-results/testDebugUnitTest');
 ```
 */
export async function junitSuitesIn(folder: string,): Promise<readonly JunitSuite[]> {
  /**
   The report files, which sit beside a folder of binary results.
   */
  const reports = (await filesUnder(folder,)).filter(function isReport(file: string,): boolean {
    return file.startsWith(REPORT_LEAD,) && file.endsWith(REPORT_ENDING,);
  },);
  return (await Promise.all(reports.map(async function read(file: string,): Promise<JunitSuite> {
    return junitSuiteOf(await readFile(
      join(
        folder,
        file,
      ),
      'utf8',
    ),);
  },),)).toSorted(function byName(
    left: JunitSuite,
    right: JunitSuite,
  ): number {
    return left.name
      .localeCompare(right.name,);
  },);
}

/**
 The test source files of a folder: each file named `*Test.kt` that holds a test.

 @param folder - the folder of the app's host tests

 @returns each file's path below the folder; none when the folder is not there

 @example
 ```ts
 await testFilesIn('/repo/package/music-player/android-app/app/src/test');
 ```
 */
export async function testFilesIn(folder: string,): Promise<readonly string[]> {
  /**
   The files named as test files.
   */
  const named = (await filesUnder(folder,)).filter(function isNamedAsTest(file: string,): boolean {
    return file.endsWith(TEST_FILE_ENDING,);
  },);
  /**
   Whether each of them holds a test.
   */
  const holds = await Promise.all(named.map(async function holdsTest(file: string,): Promise<boolean> {
    return (await readFile(
      join(
        folder,
        file,
      ),
      'utf8',
    )).includes(TEST_MARK,);
  },),);
  return named.filter(function isTestFile(
    _file: string,
    index: number,
  ): boolean {
    return holds[index] === true;
  },);
}

//endregion The folders

//region What the reports say together

/**
 What the app's suite did.
 */
export type SuiteEvidence = {
  /**
   Whether the whole suite ran: some tests, and no fewer classes than there are test files.
   */
  readonly found: boolean;
  /**
   Whether any test failed.
   */
  readonly testsFailed: boolean;
  /**
   One line per class, one per failed test, and the totals.
   */
  readonly lines: readonly string[];
};

/**
 What the reports say, held against the test files.

 @param suites - every class's report

 @param testFiles - every test source file that holds a test

 @returns whether the whole suite ran, and what to print about it

 @example
 ```ts
 suiteEvidenceOf({ suites: [], testFiles: ['FooTest.kt'] }).found; // false
 ```
 */
export function suiteEvidenceOf({
  suites,
  testFiles,
}: {
  readonly suites: readonly JunitSuite[];
  readonly testFiles: readonly string[];
},): SuiteEvidence {
  /**
   Every failed test of every class.
   */
  const failed = suites.flatMap(function failedOf(suite: JunitSuite,): readonly JunitFailure[] {
    return suite.failed;
  },);
  /**
   How many tests the reports hold.
   */
  const tests = suites.reduce(
    function addTests(
      sum: number,
      suite: JunitSuite,
    ): number {
      return sum + suite.tests;
    },
    0,
  );
  /**
   How many of them were skipped.
   */
  const skipped = suites.reduce(
    function addSkipped(
      sum: number,
      suite: JunitSuite,
    ): number {
      return sum + suite.skipped;
    },
    0,
  );
  /**
   Whether fewer classes ran than there are test files, which a filter or a moved folder causes.
   */
  const short = suites.length < testFiles.length;
  /**
   Whether the whole suite ran.
   */
  const found = (tests > 0) && (testFiles.length > 0)
    && (!short);
  return {
    found,
    testsFailed: failed.length > 0,
    lines: [
      ...suites.map(function lineOf(suite: JunitSuite,): string {
        return `class ${suite.name}: ${String(suite.tests,)} tests, ${String(suite.failed
          .length,)} failed, ${String(suite.skipped,)} skipped`;
      },),
      ...failed.map(function lineOf(failure: JunitFailure,): string {
        return `FAILED ${failure.className} > ${failure.testName}: ${failure.message}`;
      },),
      `${String(tests,)} tests found in ${String(suites.length,)} test classes: ${String(failed.length,)} failed, ${String(skipped,)} skipped. ${ANDROID_APP_TEST_FOLDER} holds ${String(testFiles.length,)} *Test.kt files with tests.`,
      ...(found
        ? []
        : [`The whole suite did not run: a run of the app's suite holds at least one test class per *Test.kt file with a test. Look for a --tests filter on the task, or a moved test or report folder (${ANDROID_APP_TEST_FOLDER}, ${ANDROID_APP_JUNIT_FOLDER}).`,]),
    ],
  };
}

//endregion What the reports say together
