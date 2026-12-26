/**
 What the browser tests check brings to the shared per-package decision: the packages that hold browser tests, chosen by
 dependency as the package tests check chooses its own, with the harness server among the paths every suite reads.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import {
  jobFilesOfRange,
  sharedPatternsWithJobFiles,
  type JobFilesReader,
} from './ci-push-checks-job-files-as-shared-inputs.ts';
import { PLAYWRIGHT_TEST_KINDS, } from './ci-push-checks-browser-tests-kinds.ts';
import { browserSuiteMillisecondsOf, } from './ci-push-checks-browser-tests-shards.ts';
import {
  sampleTestRunWaysOf,
  selectionWithSampleOf,
} from './ci-push-checks-package-tests-sample.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import {
  selectTestedPackages,
  type CommitTextReader,
} from './ci-push-checks-package-tests-check.ts';
import { keptRedPackagesOf, } from './ci-push-checks-package-tests-readers.ts';
import { PACKAGE_TESTS_SHARED_INPUT_PATTERNS, } from './ci-push-checks-package-tests-shared-inputs.ts';
import type { TestablePackages, } from './ci-push-checks-package-tests-targets.ts';
import {
  decidePackageCheck,
  type PackageDecision,
} from './ci-push-checks-per-package-decision.ts';
import {
  orderedFoldersOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import type {
  ChangedPaths,
  RecordState,
} from './ci-push-checks-types.ts';
import {
  rootBuildOfRange,
  type RootBuildImpactReader,
} from './ci-push-checks-what-a-root-build-change-reaches.ts';

//region Constants

/**
 The id of the browser tests check in the catalogue.
 */
export const BROWSER_TESTS_CHECK_ID = 'browser-tests';

/**
 The paths that select every suite: what selects every package's unit tests, and what the browser runs alone read. That
 is the programs of the job, the image's file, the suites' configurations, the harness server with its page and the
 suites' discovery, and the two files the root tasks `//:test.browser` and `//:test.e2e` load beside them to start their
 container. They are named here even where the package tests' list holds them, so that narrowing that list narrows no
 suite's selection.
 */
export const BROWSER_TESTS_SHARED_INPUT_PATTERNS: readonly string[] = [
  ...PACKAGE_TESTS_SHARED_INPUT_PATTERNS,
  'package/monorepo-task/',
  'playwright.Dockerfile',
  'playwright.browser.config.ts',
  'playwright.e2e.config.ts',
  'playwright/',
  'package/container-limit/core/src/',
  'package/test-harness/core-matrix/src/pnpm-store-mount.ts',
];

//endregion Constants

//region The plan's decision

/**
 The plan's decision for the browser tests check on one run.

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param graph - the dependency graph of the commit under test

 @param suites - the packages that hold browser tests, with what each loads

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns the check's decision, with its package list when it runs

 @example
 ```ts
 await decideBrowserTestsCheck({ record, kind: 'push-main', requestChanged, changedPathsFrom, graph, suites, headCommit, textAt });
 ```
 */
export async function decideBrowserTestsCheck({
  record,
  kind,
  requestChanged,
  changedPathsFrom,
  graph,
  suites,
  headCommit,
  textAt,
  rootImpactFrom,
  jobFilesFrom,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
  readonly suites: TestablePackages;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly rootImpactFrom?: RootBuildImpactReader;
  readonly jobFilesFrom?: JobFilesReader;
},): Promise<PackageDecision> {
  return await decidePackageCheck({
    check: {
      id: BROWSER_TESTS_CHECK_ID,
      words: {
        does: 'browser tests',
        reads: 'browser tests read',
        subjects: 'packages with browser tests',
      },
      everyPackage: function everySuite(redPackages: readonly string[],): string {
        return orderedFoldersOf([
          ...suites.tested
            .keys(),
          ...keptRedPackagesOf({
            redPackages,
            testable: suites,
            graph,
          },),
        ],)
          .join(' ',);
      },
      // The check is heavy, so a record store that cannot be read fails it without running anything.
      unreadableStore: 'fails',
      select: async function selectSuites({
        changed,
        redPackages,
      }: {
        readonly changed: ChangedPaths;
        readonly redPackages: readonly string[];
      },): Promise<PackageSelection> {
        /**
         The job's files, which select the sample rather than every suite.
         */
        const { jobFiles, } = await jobFilesOfRange({
          changed,
          ...(jobFilesFrom === undefined ? {} : { jobFilesFrom, }),
        },);
        return await selectTestedPackages({
          changed,
          redPackages,
          graph,
          testable: suites,
          headCommit,
          textAt,
          sharedInputPatterns: sharedPatternsWithJobFiles({
            patterns: BROWSER_TESTS_SHARED_INPUT_PATTERNS,
            ...(jobFiles === undefined ? {} : { jobFiles, }),
          },)
            .filter(function isNotOnlyAJobFile(pattern: string,): boolean {
              return (jobFiles === undefined) || (!jobFiles.includes(pattern,));
            },),
          ...(jobFiles === undefined ? {} : { jobFiles, }),
          sampleSelectionOf: function sampleSuitesOf({
            reachedPackages,
            changedJobFiles,
          },) {
            return selectionWithSampleOf({
              reachedPackages,
              changedJobFiles,
              sample: sampleTestRunWaysOf({
                profile: {
                  candidates: new Set(suites.tested.keys(),),
                  allWays: PLAYWRIGHT_TEST_KINDS.map(function taskOf(kind,): string {
                    return kind.task;
                  },),
                  waysOf: function waysOfSuite(folder: string,): readonly string[] {
                    return suites.suiteKinds?.get(folder,) ?? PLAYWRIGHT_TEST_KINDS.map(function taskOf(kind,): string {
                      return kind.task;
                    },);
                  },
                  costOf: browserSuiteMillisecondsOf,
                },
              },),
              candidates: new Set(suites.tested.keys(),),
              runs: 'browser tests',
            },);
          },
          rootInputsShared: true,
          everyPackageAction: 'runs every package\'s browser tests',
          ...(await rootBuildOfRange({
            changed,
            ...(rootImpactFrom === undefined ? {} : { impactFrom: rootImpactFrom, }),
          },)),
        },);
      },
    },
    record,
    kind,
    requestChanged,
    changedPathsFrom,
  },);
}

//endregion The plan's decision
