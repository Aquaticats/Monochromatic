/**
 Whether the push checks passed each package at one commit of `main`, judged from the record steps of one run.

 A check is passed at the run's commit when the run holds its record step: the step the check itself wrote, or the quick
 job's carried pass when that names this commit, which it does for a check the push did not need. A carried pass that
 names an earlier commit means the check ran at this one and has not passed. The package tests record and the browser
 tests record name the packages that are red, so a package such a record does not name passed, at this push or an earlier
 one.

 Imports only `node:` modules and sibling files that do, because the publish job runs it with the runner's own Node.

 @module
 */

import { targetsIn, } from './ci-push-checks-build-targets.ts';
import { BROWSER_TESTS_CHECK_ID, } from './ci-push-checks-browser-tests-check.ts';
import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import { PACKAGE_TESTS_CHECK_ID, } from './ci-push-checks-package-tests-check.ts';
import {
  leftOutAddressesOf,
  packageTasksOf,
  type TestablePackages,
} from './ci-push-checks-package-tests-targets.ts';
import { decodePackageRecordState, } from './ci-push-checks-per-package-record-state.ts';
import { CHECK_OF_TYPE_CHECK_AMONG_OTHER_STEPS, } from './ci-push-checks-chooser-package-inputs.ts';
import type { RecordMark, } from './ci-push-checks-records-marks.ts';
import { RUST_TESTS_CHECK_ID, } from './ci-push-checks-rust-tests-check.ts';
import { PACKAGE_TEST_EXEMPTIONS, } from './ci-push-checks-tested-package-exemptions.data.ts';
import {
  NOTHING_FOUND,
  present,
} from './ci-push-checks-types.ts';
import { ownTestsExcuseOf, } from './package-test-kinds-excuses.ts';

//region What is said of one package

/**
 Whether the push checks passed one package at a commit.

 `red` is named by the package tests record or the browser tests record; `unproven` has no passed result there, because a check failed or has not
 finished.
 */
export type PushVerdict = 'passed' | 'red' | 'unproven';

/**
 What the push checks say of one package.
 */
export type PackagePushResult = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   Whether it passed.
   */
  readonly verdict: PushVerdict;
  /**
   Why it did not, or an empty string.
   */
  readonly reason: string;
  /**
   Why no unit test of it runs, or an empty string when some do.
   */
  readonly untested: string;
};

/**
 A declared task with the task the package tests check runs in its place, empty when it runs none.
 */
type DeclaredTask = {
  /**
   The task the package declares.
   */
  readonly task: string;
  /**
   What the package tests check runs of that kind.
   */
  readonly here: string;
};

/**
 A declared task with the check that runs it.
 */
type CheckedTask = {
  /**
   The task.
   */
  readonly task: string;
  /**
   The check's id, or an empty string when none runs it.
   */
  readonly checkId: string;
};

/**
 The checks whose record names the packages they found red, with what a failure of each means.
 */
const FAILURE_OF_CHECK: ReadonlyMap<string, string> = new Map([
  [
    PACKAGE_TESTS_CHECK_ID,
    'its type check, build or tests failed in the push checks',
  ],
  [
    BROWSER_TESTS_CHECK_ID,
    'its browser tests failed in the push checks',
  ],
  [
    RUST_TESTS_CHECK_ID,
    'its Rust tests failed in the push checks',
  ],
],);

/**
 How many characters of a commit a reason names.
 */
const SHORT_COMMIT_LENGTH = 11;

/**
 Why a package with neither task is untested.
 */
const NOTHING_RUNS = 'it declares no type check and no unit test, so the push checks run nothing of it';

/**
 Why a package with only a type check is untested.
 */
const ONLY_TYPE_CHECKED = 'it declares no unit test, so only its type check ran';

//endregion What is said of one package

//region Judging one check

/**
 What one check says of one package at the run's commit.

 @param checkId - the check

 @param folder - the package folder

 @param records - the run's records, by check id

 @param headCommit - the run's commit

 @returns the verdict with why

 @example
 ```ts
 verdictOfCheck({ checkId: 'unit-logger-core', folder: 'package/logger/core', records: new Map(), headCommit });
 ```
 */
export function verdictOfCheck({
  checkId,
  folder,
  records,
  headCommit,
}: {
  readonly checkId: string;
  readonly folder: string;
  readonly records: ReadonlyMap<string, RecordMark>;
  readonly headCommit: string;
},): {
  readonly verdict: PushVerdict;
  readonly reason: string;
} {
  /**
   The commit as a reason names it.
   */
  const short = headCommit.slice(
    0,
    SHORT_COMMIT_LENGTH,
  );
  /**
   The verdict of a check with nothing on record at this commit.
   */
  const unproven = {
    verdict: 'unproven',
    reason: `the push checks have no passed result of ${checkId} at ${short}: it failed or has not finished`,
  } as const;
  /**
   The record the run holds of the check.
   */
  const mark = records.get(checkId,);
  if ((mark === undefined) || ((mark.passed !== undefined) && (mark.passed !== headCommit)))
    return unproven;
  /**
   What a red package of this check means, or an empty string for a check whose record names no package.
   */
  const failure = FAILURE_OF_CHECK.get(checkId,) ?? '';
  if (failure === '')
    return {
      verdict: 'passed',
      reason: '',
    };
  /**
   The packages the record names red.
   */
  const red = decodePackageRecordState(mark.state === undefined ? NOTHING_FOUND : present(mark.state,),);
  if (!red.present)
    return unproven;
  return red.value
    .includes(folder,)
    ? {
      verdict: 'red',
      reason: `${failure} at ${short}`,
    }
    : {
      verdict: 'passed',
      reason: '',
    };
}

//endregion Judging one check

//region Judging one package

/**
 What the push checks say of one package at the run's commit: every check that runs its type check or its unit tests
 must have passed it.

 @param folder - the package folder

 @param buildText - its `BUILD` file's text, empty when it has none

 @param testable - what the package tests check can run at that commit

 @param browserSuites - the packages that hold browser tests at that commit

 @param records - the run's records, by check id

 @param headCommit - the run's commit

 @param excuseText - the repository's list of packages excused from a kind of test, as that commit holds it

 @returns the package's result

 @example
 ```ts
 packagePushResultOf({ folder, buildText, testable, browserSuites, records, headCommit, excuseText: '{}' });
 ```
 */
export function packagePushResultOf({
  folder,
  buildText,
  testable,
  browserSuites,
  records,
  headCommit,
  excuseText,
}: {
  readonly folder: string;
  readonly buildText: string;
  readonly testable: TestablePackages;
  readonly browserSuites: TestablePackages;
  readonly records: ReadonlyMap<string, RecordMark>;
  readonly headCommit: string;
  readonly excuseText: string;
},): PackagePushResult {
  /**
   Every type check and unit test task it declares, whichever check runs it.
   */
  const declared = packageTasksOf({
    folder,
    targets: targetsIn(buildText,),
    leftOutAddresses: leftOutAddressesOf({
      otherChecksTasks: [],
      exemptions: PACKAGE_TEST_EXEMPTIONS,
    },),
  },);
  /**
   The ones the package tests check runs.
   */
  const inPackageTests = testable.tested
    .get(folder,);
  /**
   Its tasks, each with the check that runs it, or an empty id when none does.
   */
  const needed = ([
    {
      task: declared.typeCheckTask,
      here: inPackageTests?.typeCheckTask ?? '',
    },
    {
      task: declared.unitTestTask,
      here: inPackageTests?.unitTestTask ?? '',
    },
  ] satisfies readonly DeclaredTask[]).filter(function isDeclared({ task, }: DeclaredTask,): boolean {
    return task !== '';
  },)
    .map(function checkOfTask({
      task,
      here,
    }: DeclaredTask,): CheckedTask {
      if (task === here)
        return {
          task,
          checkId: PACKAGE_TESTS_CHECK_ID,
        };
      return {
        task,
        checkId: CHECK_CATALOGUE.find(function runsTask(check,): boolean {
          return check.task === task;
        },)
          ?.id
          ?? CHECK_OF_TYPE_CHECK_AMONG_OTHER_STEPS.get(task,)
          ?? '',
      };
    },);
  /**
   Whether it holds browser tests, which their own check runs.
   */
  const inBrowsers = browserSuites.tested
    .has(folder,);
  if (inBrowsers)
    needed.push({
      task: '//:test.browser',
      checkId: BROWSER_TESTS_CHECK_ID,
    },);
  /**
   What each of those checks says.
   */
  const verdicts = needed.map(function judged({
    task,
    checkId,
  }: CheckedTask,) {
    return checkId === ''
      ? {
        verdict: 'unproven',
        reason: `no check of the push checks runs ${task}`,
      } as const
      : verdictOfCheck({
        checkId,
        folder,
        records,
        headCommit,
      },);
  },);
  /**
   The verdict that decides: a named failure before a missing result.
   */
  const deciding = verdicts.find(function isRed({ verdict, },): boolean {
    return verdict === 'red';
  },)
    ?? verdicts.find(function isUnproven({ verdict, },): boolean {
      return verdict === 'unproven';
    },);
  /**
   Why it is excused from unit tests of its own, or an empty string.
   */
  const excused = ownTestsExcuseOf({
    text: excuseText,
    folder,
  },);
  /**
   Why no unit test of a package that has some task runs, or an empty string.
   */
  const noUnitTest = excused === ''
    ? ((declared.unitTestTask === '') && (!inBrowsers) ? ONLY_TYPE_CHECKED : '')
    : `it is excused from unit tests in unit_test_exempt_packages.json: ${excused}`;
  return {
    folder,
    verdict: deciding?.verdict ?? 'passed',
    reason: deciding?.reason ?? '',
    untested: needed.length === 0 ? NOTHING_RUNS : noUnitTest,
  };
}

//endregion Judging one package
