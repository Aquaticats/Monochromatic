/**
 The plan's decision for the Oxlint package check: whether a run lints packages, and which ones.

 The selection itself is `ci-push-checks-oxlint-package-selection.ts` beside this file; this module turns one record and
 one range into the check's decision, so the package selection and the decision each stay under the file's budget.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type {
  CommitTextReader,
  CommitTextsReader,
} from './ci-push-checks-package-tests-check.ts';
import { OXLINT_PACKAGES_CHECK_ID, } from './ci-push-checks-oxlint-record-state.ts';
import { isOxlintRecordedFolder, } from './ci-push-checks-oxlint-root-files.ts';
import {
  oxlintLockImpactOfRange,
  oxlintToolLockChangeOfRange,
} from './ci-push-checks-oxlint-shared-inputs.ts';
import {
  jobFilesOfRange,
  type JobFilesReader,
} from './ci-push-checks-job-files-as-shared-inputs.ts';
import {
  decidePackageCheck,
  type PackageDecision,
} from './ci-push-checks-per-package-decision.ts';
import {
  everyLintedPackage,
  type LintableFolders,
} from './ci-push-checks-oxlint-lintable-packages.ts';
import type {
  ChangedPaths,
  RecordState,
} from './ci-push-checks-types.ts';
import { workflowJobChangeOfRange, } from './ci-push-checks-what-a-workflow-change-reaches.ts';
import { versionOnlyPackageManifestPathsOfRange, } from './ci-push-checks-package-manifests-version-only.ts';
import {
  rootBuildOfRange,
  type RootBuildImpactReader,
} from './ci-push-checks-what-a-root-build-change-reaches.ts';
import {
  selectOxlintPackages,
  type OxlintSelection,
} from './ci-push-checks-oxlint-package-selection.ts';

/**
 The plan's decision for the Oxlint package check on one run.

 The linter reads every package when its record cannot be read, because a commit that was not linted would otherwise
 stay unlinted until it changes again.

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param graph - the dependency graph of the commit under test

 @param lintable - what can be linted, or nothing to select by folders alone

 @param rootImpactFrom - reads what the root `BUILD`'s change reaches from one commit, or nothing to keep that file a
   shared input

 @param jobFilesFrom - reads the files the job runs, or nothing to keep all of the task folder a shared input

 @param headCommit - the commit under test, for reading the lock files' and manifests' changes

 @param textAt - reads one file at one commit, for reading the lock files' and manifests' changes

 @returns the check's decision, with its package list when it runs

 @example
 ```ts
 await decideOxlintCheck({ record, kind: 'push-main', requestChanged, changedPathsFrom, graph });
 ```
 */
export async function decideOxlintCheck({
  record,
  kind,
  requestChanged,
  changedPathsFrom,
  graph,
  lintable,
  rootImpactFrom,
  jobFilesFrom,
  headCommit,
  textAt,
  textsAt,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
  readonly lintable?: LintableFolders;
  readonly rootImpactFrom?: RootBuildImpactReader;
  readonly jobFilesFrom?: JobFilesReader;
  readonly headCommit?: string;
  readonly textAt?: CommitTextReader;
  readonly textsAt?: CommitTextsReader;
},): Promise<PackageDecision> {
  return await decidePackageCheck({
    check: {
      id: OXLINT_PACKAGES_CHECK_ID,
      words: {
        does: 'lints',
        reads: 'lint reads',
      },
      everyPackage: function everyPackageOfLint(redPackages: readonly string[],): string {
        return everyLintedPackage({
          redPackages,
          ...(lintable === undefined ? {} : { lintable, }),
        },);
      },
      unreadableStore: 'runs-every-package',
      isRecordedFolder: isOxlintRecordedFolder,
      select: async function selectForLint({
        changed,
        redPackages,
      }: {
        readonly changed: ChangedPaths;
        readonly redPackages: readonly string[];
      },): Promise<OxlintSelection> {
        /**
         What the workspace lock's change reaches, read only when the range has both ends.
         */
        const lockImpact = (headCommit === undefined) || (textAt === undefined)
          ? undefined
          : await oxlintLockImpactOfRange({
            changed,
            headCommit,
            textAt,
          },);
        /**
         What the tool lock change did to the rows that run the lint, read only when the range has both ends.
         */
        const toolLockChange = (headCommit === undefined) || (textAt === undefined)
          ? undefined
          : await oxlintToolLockChangeOfRange({
            changed,
            headCommit,
            textAt,
          },);
        /**
         The workflow's part, read only when the range has both ends.
         */
        const workflowJob = ((headCommit === undefined) || (textAt === undefined))
          ? {}
          : await workflowJobChangeOfRange({
            changed,
            checkId: OXLINT_PACKAGES_CHECK_ID,
            headCommit,
            textAt,
          },);
        /**
         The changed manifests whose two texts differ only in `version`, read only when the range has both ends.
         */
        const versionOnlyManifestPaths = (headCommit === undefined) || (textAt === undefined)
          ? undefined
          : await versionOnlyPackageManifestPathsOfRange({
            changed,
            headCommit,
            textAt,
            ...(textsAt === undefined ? {} : { textsAt, }),
          },);
        return selectOxlintPackages({
          changed,
          graph,
          redPackages,
          ...(lintable === undefined ? {} : { lintable, }),
          ...(await rootBuildOfRange({
            changed,
            ...(rootImpactFrom === undefined ? {} : { impactFrom: rootImpactFrom, }),
          },)),
          ...(await jobFilesOfRange({
            changed,
            ...(jobFilesFrom === undefined ? {} : { jobFilesFrom, }),
          },)),
          ...workflowJob,
          ...(lockImpact === undefined ? {} : { lockImpact, }),
          ...(toolLockChange === undefined ? {} : { toolLockChange, }),
          ...(versionOnlyManifestPaths === undefined ? {} : { versionOnlyManifestPaths, }),
        },);
      },
    },
    record,
    kind,
    requestChanged,
    changedPathsFrom,
  },);
}
