/**
 The plan's decision for the Rust tests check: which crates a run tests and which ones are still red. The selection itself
 is in `ci-push-checks-rust-tests-check.ts`, so each file stays under the module's line budget.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import type {
  CommitTextReader,
} from './ci-push-checks-package-tests-check.ts';
import { keptRedPackagesOf, } from './ci-push-checks-package-tests-readers.ts';
import {
  decidePackageCheck,
  type PackageDecision,
} from './ci-push-checks-per-package-decision.ts';
import {
  orderedFoldersOf,
  type PackageSelection,
} from './ci-push-checks-per-package-selection.ts';
import {
  RUST_TESTS_CHECK_ID,
  selectTestedCrates,
} from './ci-push-checks-rust-tests-check.ts';
import type { TestableCrates, } from './ci-push-checks-rust-tests-targets.ts';
import {
  jobFilesOfRange,
  type JobFilesReader,
} from './ci-push-checks-job-files-as-shared-inputs.ts';
import { rustTestsSampleOf, } from './ci-push-checks-rust-sample.ts';
import { workflowJobChangeOfRange, } from './ci-push-checks-what-a-workflow-change-reaches.ts';
import type {
  ChangedPaths,
  RecordState,
} from './ci-push-checks-types.ts';

//region The plan's decision for this check

/**
 The plan's decision for the Rust tests check on one run.

 The check is heavy, so a record store that cannot be read fails it without running anything.

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param testable - what can be tested

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param jobFilesFrom - reads the files the job runs, or nothing to keep the task folder as a shared input

 @returns the check's decision, with its crate list when it runs

 @example
 ```ts
 await decideRustTestsCheck({ record, kind: 'push-main', requestChanged, changedPathsFrom, testable, headCommit, textAt });
 ```
 */
export async function decideRustTestsCheck({
  record,
  kind,
  requestChanged,
  changedPathsFrom,
  testable,
  headCommit,
  textAt,
  jobFilesFrom,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly testable: TestableCrates;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly jobFilesFrom?: JobFilesReader;
},): Promise<PackageDecision> {
  return await decidePackageCheck({
    check: {
      id: RUST_TESTS_CHECK_ID,
      words: {
        does: 'tests',
        reads: 'tests read',
        subjects: 'Rust crates',
      },
      everyPackage: function everyTestedCrate(redPackages: readonly string[],): string {
        return orderedFoldersOf([
          ...testable.tested
            .keys(),
          ...keptRedPackagesOf({
            redPackages,
            testable,
            graph: testable.cargoGraph,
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
      },): Promise<PackageSelection> {
        /**
         The files the job runs, when they were read.
         */
        const { jobFiles, } = await jobFilesOfRange({
          changed,
          ...(jobFilesFrom === undefined ? {} : { jobFilesFrom, }),
        },);
        /**
         Whether the workflow's part for this job changed, read only when the job files were read.
         */
        const workflowJob = jobFiles === undefined
          ? {}
          : await workflowJobChangeOfRange({
            changed,
            checkId: RUST_TESTS_CHECK_ID,
            headCommit,
            textAt,
          },);
        return await selectTestedCrates({
          changed,
          redPackages,
          testable,
          headCommit,
          textAt,
          ...(jobFiles === undefined ? {} : { jobFiles, }),
          ...workflowJob,
          sampleProfile: rustTestsSampleOf({ tested: testable.tested, },),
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
