/**
 What the package tests check brings to the shared per-package decision: which paths every package's type check and tests
 read, how a change of a lock file reaches only some packages, and which packages can be checked at all.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { TestablePackages, } from './ci-push-checks-package-tests-targets.ts';
import {
  decidePackageCheck,
  type PackageDecision,
} from './ci-push-checks-per-package-decision.ts';
import {
  orderedFoldersOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import {
  selectTestedPackages,
  type CommitTextReader,
  type CommitTextsReader,
} from './ci-push-checks-package-tests-selection-of-a-range.ts';
import {
  type ChangedPaths,
  type RecordState,
} from './ci-push-checks-types.ts';
import {
  rootBuildOfRange,
  type RootBuildImpactReader,
} from './ci-push-checks-what-a-root-build-change-reaches.ts';

import {
  keptRedPackagesOf,
} from './ci-push-checks-package-tests-readers.ts';

export {
  keptRedPackagesOf,
  readersOf,
} from './ci-push-checks-package-tests-readers.ts';

export { graphWithTaskEdges, } from './ci-push-checks-package-tests-task-edges.ts';

export {
  selectTestedPackages,
  type CommitTextReader,
  type CommitTextsReader,
} from './ci-push-checks-package-tests-selection-of-a-range.ts';

//region Constants

/**
 The id of the package tests check in the catalogue.
 */
export const PACKAGE_TESTS_CHECK_ID = 'package-tests';

/**
 The marker the package tests check's record step carries.
 */
export const PACKAGE_TESTS_MARKER = 'ci-push-checks-package-tests-v2';

//endregion Constants

//region The plan's decision for this check

/**
 The plan's decision for the package tests check on one run.

 The check is heavy, so a record store that cannot be read fails it without running anything.

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param graph - the dependency graph of the commit under test

 @param testable - what can be tested

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param textsAt - reads many files at one commit at once, or nothing to read a manifest one file at a time

 @param rootImpactFrom - reads what the root `BUILD`'s change reaches from one commit, or nothing to keep that file a
   shared input

 @returns the check's decision, with its package list when it runs

 @example
 ```ts
 await decidePackageTestsCheck({ record, kind: 'push-main', requestChanged, changedPathsFrom, graph, testable, headCommit, textAt });
 ```
 */
export async function decidePackageTestsCheck({
  record,
  kind,
  requestChanged,
  changedPathsFrom,
  graph,
  testable,
  headCommit,
  textAt,
  textsAt,
  rootImpactFrom,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
  readonly testable: TestablePackages;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly textsAt?: CommitTextsReader;
  readonly rootImpactFrom?: RootBuildImpactReader;
},): Promise<PackageDecision> {
  return await decidePackageCheck({
    check: {
      id: PACKAGE_TESTS_CHECK_ID,
      words: {
        does: 'type checks and tests',
        reads: 'type checks and tests read',
      },
      everyPackage: function everyTestedPackage(redPackages: readonly string[],): string {
        return orderedFoldersOf([
          ...testable.tested
            .keys(),
          ...keptRedPackagesOf({
            redPackages,
            testable,
            graph,
          },),
        ],)
          .join(' ',);
      },
      unreadableStore: 'fails',
      select: async function selectForTests({
        changed,
        redPackages,
      }: {
        readonly changed: ChangedPaths;
        readonly redPackages: readonly string[];
      },): Promise<ReturnType<typeof selectTestedPackages> extends Promise<infer T> ? T : never> {
        /**
         The file import graph of the commit, when the plan supplies one.
         */
        const importGraph = testable.importGraphAt === undefined
          ? undefined
          : await testable.importGraphAt(headCommit,);
        return await selectTestedPackages({
          changed,
          redPackages,
          graph,
          testable,
          headCommit,
          textAt,
          ...(textsAt === undefined ? {} : { textsAt, }),
          ...(importGraph === undefined ? {} : { importGraph, }),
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

//endregion The plan's decision for this check
