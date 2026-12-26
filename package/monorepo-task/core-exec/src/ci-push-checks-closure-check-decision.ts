/**
 The plan's decision for the closure rule check: whether a run checks Rust packages, and which ones.

 The selection itself is `ci-push-checks-closure-package-selection.ts` beside this file; this module turns one record and
 one range into the check's decision, so the package selection and the decision each stay under the file's budget.

 @module
 */

import {
  CLOSURE_RUST_CHECK_ID,
  decodeClosureRecordState,
} from './ci-push-checks-closure-record-state.ts';
import { CLOSURE_RULE_CODE, } from './ci-push-checks-closure-packages.ts';
import { closureToolLockRowsChangeOfRange, } from './ci-push-checks-closure-tool-lock.ts';
import { ignoredPathsOfRange, } from './ci-push-checks-ignored-range-changes.ts';
import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  allClosurePackages,
  CLOSURE_SHARED_READ_PATTERNS,
  selectClosurePackages,
} from './ci-push-checks-closure-package-selection.ts';
import {
  jobFilesOfRange,
  sharedPatternsWithJobFiles,
  type JobFilesReader,
} from './ci-push-checks-job-files-as-shared-inputs.ts';
import {
  packageListChangesAmongShared,
  type PackageListChanges,
} from './ci-push-checks-package-list-changes.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import {
  NOTHING_FOUND,
  present,
  type ChangedPaths,
  type RecordState,
} from './ci-push-checks-types.ts';
import { preparedClosureCratesOf, } from './ci-push-checks-rust-sample.ts';
import { workflowJobChangeOfRange, } from './ci-push-checks-what-a-workflow-change-reaches.ts';
import {
  rootBuildOfRange,
  type RootBuildImpactReader,
} from './ci-push-checks-what-a-root-build-change-reaches.ts';

//region The plan's decision for this check

/**
 How many characters of a commit a reason line names.
 */
const SHORT_COMMIT_LENGTH = 7;

/**
 The answer one decision writes for the closure rule check.
 */
export type ClosureDecision = {
  /**
   The check this answer is for.
   */
  readonly id: string;
  /**
   Whether the workflow must run the check at this head.
   */
  readonly run: boolean;
  /**
   The commit the check's range starts at, or `whole-tree`.
   */
  readonly start: string;
  /**
   One line saying why.
   */
  readonly reason: string;
  /**
   What the record step must do at this head.
   */
  readonly record: 'never' | 'on-success' | 'always';
  /**
   The selected Rust package folders, space-separated.
   */
  readonly packages: string;
  /**
   The closure rule check never fails without running.
   */
  readonly fail: false;
};

/**
 The every-package decision for a run that checks the whole tree.

 @param reason - why this run checks every Rust package

 @param runRecord - what its record step must do

 @param everyPackage - every Rust package folder, ordered

 @returns the decision

 @example
 ```ts
 wholeTreeDecision({ reason: 'a manual dispatch runs every check over the whole tree', runRecord: 'never', everyPackage });
 ```
 */
function wholeTreeDecision({
  reason,
  runRecord,
  everyPackage,
}: {
  readonly reason: string;
  readonly runRecord: 'never' | 'on-success' | 'always';
  readonly everyPackage: readonly string[];
},): ClosureDecision {
  return {
    id: CLOSURE_RUST_CHECK_ID,
    run: true,
    start: 'whole-tree',
    reason,
    record: runRecord,
    packages: everyPackage
      .join(' ',),
    fail: false,
  };
}

/**
 The plan's decision for the closure rule check on one run.

 The check runs when it has packages to check or every Rust package is selected. A push to main reads the state its own
 record carries; a run with no usable record, or one whose read failed, checks every Rust package, which is the
 coverage-safe answer.

 @param record - what the record store answered for this check

 @param kind - the kind of run being decided

 @param requestChanged - the request's cumulative range, or no range when it has none

 @param changedPathsFrom - reads the range from one commit to this head, at most once per commit

 @param graph - the dependency graph of the commit under test

 @param cargoFolders - every folder the commit's tree holds a `Cargo.toml` for

 @param rootImpactFrom - reads what the root `BUILD`'s change reaches from one commit, or nothing to keep that file a
   shared input

 @param jobFilesFrom - reads the files the job runs, or nothing to keep all of the task folder a shared input

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns the check's decision, with its package list when it runs

 @example
 ```ts
 await decideClosureRustCheck({ record, kind: 'push-main', requestChanged, changedPathsFrom, graph, cargoFolders, headCommit, textAt });
 ```
 */
export async function decideClosureRustCheck({
  record,
  kind,
  requestChanged,
  changedPathsFrom,
  graph,
  cargoFolders,
  rootImpactFrom,
  jobFilesFrom,
  headCommit,
  textAt,
}: {
  readonly record: RecordState;
  readonly kind: 'push-main' | 'push-other' | 'request' | 'schedule' | 'dispatch';
  readonly requestChanged: ChangedPaths;
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  readonly graph: DependencyGraph;
  readonly cargoFolders: ReadonlySet<string>;
  readonly rootImpactFrom?: RootBuildImpactReader;
  readonly jobFilesFrom?: JobFilesReader;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<ClosureDecision> {
  /**
   The reader as the range helper takes it.
   */
  const reader = rootImpactFrom === undefined ? {} : { impactFrom: rootImpactFrom, };
  /**
   The job files' reader as their range helper takes it.
   */
  const jobReader = jobFilesFrom === undefined ? {} : { jobFilesFrom, };
  /**
   The record instruction a run that writes records gives a check it starts, or `never` on a run that writes none.
   */
  const whenRunning = kind === 'push-main' ? 'on-success' : 'never';
  /**
   What the changed list modules of one range reach, read from their two versions.

   @param changed - the range

   @returns the job files and list changes

   @example
   ```ts
   await listChangesOf(changed);
   ```
   */
  async function listChangesOf(changed: ChangedPaths,): Promise<{
    readonly jobFiles?: readonly string[];
    readonly listChanges: PackageListChanges;
  }> {
    /**
     The files the job runs, when it could read them.
     */
    const jobRange = await jobFilesOfRange({
      changed,
      ...jobReader,
    },);
    return {
      ...jobRange,
      listChanges: await packageListChangesAmongShared({
        paths: [...changed.paths,],
        sharedPatterns: sharedPatternsWithJobFiles({
          patterns: CLOSURE_SHARED_READ_PATTERNS,
          ...jobRange,
        },),
        start: changed.start,
        headCommit,
        textAt,
        linterConfigurationRule: CLOSURE_RULE_CODE,
      },),
    };
  }
  /**
   Every Rust package folder the tree holds, ordered.
   */
  const everyPackage = allClosurePackages({ cargoFolders, },);
  if (kind === 'dispatch') {
    return wholeTreeDecision({
      reason: 'a manual dispatch runs every check over the whole tree',
      runRecord: 'never',
      everyPackage,
    },);
  }
  if (kind === 'schedule') {
    return wholeTreeDecision({
      reason: 'the daily run starts the whole Linux profile over the whole tree',
      runRecord: 'never',
      everyPackage,
    },);
  }
  if (kind === 'request') {
    /**
     What the request's range changed of the tool lock rows the closure rule reads.
     */
    const requestToolLockChange = await closureToolLockRowsChangeOfRange({
      changed: requestChanged,
      headCommit,
      textAt,
    },);
    /**
     The job files and list changes of the request's range.
     */
    const perList = await listChangesOf(requestChanged,);
    /**
     The version-only manifests and changelogs of the request's range.
     */
    const ignoredPaths = await ignoredPathsOfRange({
      changed: requestChanged,
      headCommit,
      textAt,
    },);
    /**
     The crates prepared before the check, read only when job files were read.
     */
    const preparedFolders = perList.jobFiles === undefined
      ? undefined
      : await preparedClosureCratesOf({ folders: everyPackage, headCommit, textAt, },);
    /**
     The packages the request's cumulative range selects.
     */
    const selection = selectClosurePackages({
      changed: requestChanged,
      graph,
      cargoFolders,
      redPackages: [],
      ignoredPaths,
      ...(preparedFolders === undefined ? {} : { preparedFolders, }),
      ...(requestToolLockChange.present ? { toolLockChange: requestToolLockChange.value, } : {}),
      ...(await rootBuildOfRange({
        changed: requestChanged,
        ...reader,
      },)),
      ...perList,
      ...(await workflowJobChangeOfRange({
        changed: requestChanged,
        checkId: CLOSURE_RUST_CHECK_ID,
        headCommit,
        textAt,
      },)),
    },);
    /**
     The selected folders, space-separated.
     */
    const packageList = selection.packages
      .join(' ',);
    /**
     How many packages the request selected.
     */
    const packageCount = selection.packages
      .length;
    if (packageCount === 0) {
      return {
        id: CLOSURE_RUST_CHECK_ID,
        run: false,
        start: requestChanged.start,
        reason: 'nothing the Rust packages\' closure check reads changed in the request',
        record: 'never',
        packages: '',
        fail: false,
      };
    }
    return {
      id: CLOSURE_RUST_CHECK_ID,
      run: true,
      start: requestChanged.start,
      reason: selection.all
        ? selection.reason
          ?? 'the request changes what every Rust package\'s closure check reads'
        : `checks ${String(packageCount,)} Rust package(s) the request changed${selection.note === undefined ? '' : `: ${selection.note}`}`,
      record: 'never',
      packages: packageList,
      fail: false,
    };
  }
  if (kind === 'push-other') {
    return wholeTreeDecision({
      reason: 'a push to another branch reads the whole tree',
      runRecord: 'never',
      everyPackage,
    },);
  }
  if (record.kind !== 'found') {
    return wholeTreeDecision({
      reason: record.kind === 'unreadable'
        ? `its record could not be read, so it checks every Rust package: ${record.message}`
        : 'no record of a passed run, so it checks every Rust package',
      runRecord: whenRunning,
      everyPackage,
    },);
  }
  /**
   The state token the record step carried, or nothing when it carried none.
   */
  const recordState = record.state === undefined ? NOTHING_FOUND : present(record.state,);
  /**
   The red packages the record's state token holds, or why it cannot be read.
   */
  const decoded = decodeClosureRecordState(recordState,);
  if (!decoded.present) {
    return wholeTreeDecision({
      reason: `${decoded.reason}, so it checks every Rust package`,
      runRecord: whenRunning,
      everyPackage,
    },);
  }
  /**
   What changed since the commit the record names.
   */
  const changed = await changedPathsFrom(record.commit,);
  /**
   What this push's range changed of the tool lock rows the closure rule reads.
   */
  const toolLockChange = await closureToolLockRowsChangeOfRange({
    changed,
    headCommit,
    textAt,
  },);
  /**
   The job files and list changes of this push's range.
   */
  const perList = await listChangesOf(changed,);
  /**
   The version-only manifests and changelogs of this push's range.
   */
  const ignoredPaths = await ignoredPathsOfRange({
    changed,
    headCommit,
    textAt,
  },);
  /**
   The crates prepared before the check, read only when job files were read.
   */
  const preparedFolders = perList.jobFiles === undefined
    ? undefined
    : await preparedClosureCratesOf({ folders: everyPackage, headCommit, textAt, },);
  /**
   The packages this push checks.
   */
  const selection = selectClosurePackages({
    changed,
    graph,
    cargoFolders,
    redPackages: decoded.value,
    ignoredPaths,
    ...(preparedFolders === undefined ? {} : { preparedFolders, }),
    ...(toolLockChange.present ? { toolLockChange: toolLockChange.value, } : {}),
    ...(await rootBuildOfRange({
      changed,
      ...reader,
    },)),
    ...perList,
    ...(await workflowJobChangeOfRange({
      changed,
      checkId: CLOSURE_RUST_CHECK_ID,
      headCommit,
      textAt,
    },)),
  },);
  /**
   The commit in the short form a reason line names.
   */
  const shortCommit = record.commit
    .slice(
    0,
    SHORT_COMMIT_LENGTH,
    );
  /**
   How many packages this push selected.
   */
  const packageCount = selection.packages
    .length;
  if (packageCount === 0) {
    return {
      id: CLOSURE_RUST_CHECK_ID,
      run: false,
      start: record.commit,
      reason: `nothing the Rust packages' closure check reads changed since ${shortCommit} and no package is red`,
      record: 'always',
      packages: '',
      fail: false,
    };
  }
  /**
   The selected folders, space-separated.
   */
  const packageList = selection.packages
    .join(' ',);
  /**
   How many packages the record still carries as red.
   */
  const redCount = decoded.value
    .length;
  return {
    id: CLOSURE_RUST_CHECK_ID,
    run: true,
    start: record.commit,
    reason: selection.all
      ? selection.reason ?? 'shared inputs changed, so it checks every Rust package'
      : selection.note !== undefined
        ? `checks ${String(packageCount,)} Rust package(s) since ${shortCommit}: ${selection.note}${redCount > 0 ? `, and ${String(redCount,)} still red` : ''}`
        : redCount > 0
          ? `checks ${String(packageCount,)} Rust package(s) since ${shortCommit}: the changed ones and ${String(redCount,)} still red`
          : `checks ${String(packageCount,)} changed Rust package(s) since ${shortCommit}`,
    record: whenRunning,
    packages: packageList,
    fail: false,
  };
}

//endregion The plan's decision for this check
