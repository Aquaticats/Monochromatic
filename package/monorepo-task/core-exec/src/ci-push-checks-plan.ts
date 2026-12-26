/**
 The plan itself: every check's answer for one run of the push-checks workflow; `ci-push-checks-plan-lines.ts` writes
 those answers into `GITHUB_OUTPUT`.

 The plan is assembled from three answers: what kind of run this is, what the record store holds for each check, and what
 each check reads out of the range its record anchors. `decideCheck` turns one check and those answers into one decision,
 so this module holds no rule of its own beyond the kind of run and which range anchors which check.

 @module
 */

import { withAndroidAppShardMatrix, } from './ci-push-checks-android-app-shards.ts';
import type { CheckCoverage, } from './ci-push-checks-coverage.ts';
import { fixedCheckCoverageOf, } from './ci-push-checks-fixed-check-coverage.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import { carryTokenOf, } from './ci-push-checks-carry.ts';
import { changedPathsWithoutIgnored, } from './ci-push-checks-ignored-range-changes.ts';
import {
  ignoredChangesOfPlan,
  type PlanIgnoredChanges,
} from './ci-push-checks-plan-ignored-range-changes.ts';
import {
  decideCheck,
  type CheckEvidence,
  type RunKind,
} from './ci-push-checks-decision.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { TestableContainerTasks, } from './ci-push-checks-container-tests-targets.ts';
import type { TestableFuzzTasks, } from './ci-push-checks-fuzz-targets.ts';
import type {
  CommitTextReader,
  CommitTextsReader,
} from './ci-push-checks-package-tests-check.ts';
import type {
  SampleProfile,
  TestablePackages,
} from './ci-push-checks-package-tests-targets.ts';
import type { RootBuildImpactReader, } from './ci-push-checks-what-a-root-build-change-reaches.ts';
import { workflowJobChangeOfRange, } from './ci-push-checks-what-a-workflow-change-reaches.ts';
import type { JobFilesReader, } from './ci-push-checks-job-files-as-shared-inputs.ts';
import {
  noTestableCrates,
  type TestableCrates,
} from './ci-push-checks-rust-tests-targets.ts';
import {
  noContainerTasks,
  nothingTestable,
  nothingToRead,
} from './ci-push-checks-plan-defaults.ts';
import {
  packagePlannerOf,
  unnamedDecisionOf,
} from './ci-push-checks-plan-packages.ts';
import {
  nameablePackagesOf,
  namedPackagesDecisionOf,
  requireNameablePackages,
} from './ci-push-checks-plan-named-packages.ts';
import {
  type ChangedPaths,
  type CheckDecision,
  type PushCheck,
  type RecordState,
  WHOLE_TREE_START,
  type WorkflowEventName,
} from './ci-push-checks-types.ts';

//region The kind of run

/**
 The ref a push to `main` names.

 Only this ref writes a record: a pull-request head can sit in `main`'s ancestry after a merge while having been validated
 for its own diff alone (the watermark decision's own reading of the same hazard).
 */
export const MAIN_BRANCH_REF = 'refs/heads/main';

/**
 What the store says about a check no run of it was ever read for.
 */
const NO_RECORD: RecordState = { kind: 'absent', };

/**
 A comparison this run has no base for, which is how a request with no base is told from a request with an empty range.
 */
const NO_RANGE: ChangedPaths = {
  start: WHOLE_TREE_START,
  paths: new Set<string>(),
};

/**
 The kind of run one event and one ref name.

 @param event - the event that started the run

 @param ref - the ref the run was started for

 @returns the kind of run the plan decides in

 @example
 ```ts
 runKindOf({ event: 'push', ref: 'refs/heads/main' }); // 'push-main'
 ```
 */
export function runKindOf({
  event,
  ref,
}: {
  readonly event: WorkflowEventName;
  readonly ref: string;
},): RunKind {
  if (event === 'push') return ref === MAIN_BRANCH_REF ? 'push-main' : 'push-other';
  if ((event === 'pull_request') || (event === 'merge_group')) return 'request';
  if (event === 'schedule') return 'schedule';
  return 'dispatch';
}

//endregion The kind of run

//region Assembling the plan

/**
 Everything the plan needs, and nothing it could fetch for itself.

 The caller owns the reads: the git program, the record store, and the manifests are all given in, so the decision can be
 exercised without a repository, a network or an installed dependency.
 */
export type PlanInput = {
  /**
   The kind of run.
   */
  readonly kind: RunKind;
  /**
   The commit this run was started for.
   */
  readonly headCommit: string;
  /**
   The commit a pull request or merge group is compared against, or an empty string when the event names none.
   */
  readonly baseCommit: string;
  /**
   The commit the daily run compares against for its macOS and Windows checks, which is the head of the daily run before
   it, or an empty string when no earlier run gives one.
   */
  readonly dayStart: string;
  /**
   Every check the workflow runs.
   */
  readonly checks: readonly PushCheck[];
  /**
   The dependency graph each check's coverage closes over.
   */
  readonly graph: DependencyGraph;
  /**
   Every folder the commit's tree holds a `Cargo.toml` for.
   */
  readonly cargoFolders: ReadonlySet<string>;
  /**
   What the record store answered for one check, by id.
   */
  readonly recordOf: (id: string,) => RecordState;
  /**
   What changed between one commit and this head, read once per commit however many checks anchor there.
   */
  readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
  /**
   What the package tests check can test, nothing when left out.
   */
  readonly testablePackages?: TestablePackages;
  /**
   The packages that hold browser tests, with what each loads; nothing when left out.
   */
  readonly browserSuites?: TestablePackages;
  /**
   What the Rust tests check can test, nothing when left out.
   */
  readonly testableCrates?: TestableCrates;
  /**
   What the container tests check can run, nothing when left out.
   */
  readonly testableContainerTasks?: TestableContainerTasks;
  /**
   What the fuzz check can run, nothing when left out.
   */
  readonly testableFuzzTasks?: TestableFuzzTasks;
  /**
   Reads one file's text at one commit, which is how a lock file's change is read.
   */
  readonly textAt?: CommitTextReader;
  /**
   Reads many files' texts at one commit in one answer, when the plan already read many files.
   */
  readonly textsAt?: CommitTextsReader;
  /**
   The checks a manual run names, none when it names none, which runs every check.
   */
  readonly namedChecks?: readonly string[];
  /**
   The package folders a manual run names, none when it names none, which runs every package of the named checks.
   */
  readonly namedPackages?: readonly string[];
  /**
   The folders whose `BUILD` file declares an Oxlint task, which a manual run may name for the Oxlint check.
   */
  readonly lintedFolders?: ReadonlySet<string>;
  readonly oxlintSample?: SampleProfile;
  /**
   For each check that reads the root `BUILD` by its content, by its id, a reader of what a change of that file reaches;
   a check without one keeps the file as a shared input.
   */
  readonly rootImpactReaders?: ReadonlyMap<string, RootBuildImpactReader>;
  /**
   For each check that took all of the task folder as a shared input, by its id, a reader of the files its job runs; a
   check without one keeps the whole folder.
   */
  readonly jobFilesReaders?: ReadonlyMap<string, JobFilesReader>;
  /**
   Reads one folder's `BUILD` file, the root's under the empty folder.
   */
  readonly buildTextOf?: (folder: string,) => string;
};

/**
 Every check's answer for one run.

 @param input - the kind of run, this head, the anchors, the checks and the reads

 @returns each check's decision, in the order the catalogue lists them

 @example
 ```ts
 await planOf({ kind: 'push-main', headCommit, baseCommit: '', dayStart: '', checks, graph, recordOf, changedPathsFrom });
 ```
 */
export async function planOf(input: PlanInput,): Promise<readonly CheckDecision[]> {
  /**
   Each anchor's range, kept because several checks usually anchor at the same commit and one read answers them all.
   */
  const ranges = new Map<string, Promise<ChangedPaths>>();
  /**
   The range one anchor commit starts, read at most once.

   @param start - the commit the range starts at

   @returns what changed between that commit and this head

   @example
   ```ts
   await rangeAt(RECORDED);
   ```
   */
  function rangeAt(start: string,): Promise<ChangedPaths> {
    /**
     The read an earlier check already asked for, which a second check reuses.
     */
    const held = ranges.get(start,);
    if (held !== undefined) return held;
    /**
     This anchor's own read, kept before it settles so a later check shares it.
     */
    const read = input.changedPathsFrom(start,);
    ranges.set(
      start,
      read,
    );
    return read;
  }
  /**
   The plan's ignored changes, read once per range and shared across checks.
   */
  const ignored = ignoredChangesOfPlan({
    headCommit: input.headCommit,
    textAt: input.textAt ?? nothingToRead,
    ...(input.textsAt === undefined ? {} : { textsAt: input.textsAt, }),
  },);
  /**
   The checks a manual run names, which no other kind of run reads.
   */
  const named = new Set(input.kind === 'dispatch' ? input.namedChecks ?? [] : [],);
  for (const id of named) {
    if (!input.checks
      .some(function isCheck(check: PushCheck,): boolean {
        return check.id === id;
      },)) throw new SelectionError(`the manual run names a check this workflow does not have: ${id}`,);
  }
  /**
   The package folders a manual run names, which no other kind of run reads.
   */
  const namedPackages = input.kind === 'dispatch' ? input.namedPackages ?? [] : [];
  /**
   The folders each package-by-package check can check.
   */
  const nameable = nameablePackagesOf({
    testedFolders: input.testablePackages
      ?.tested
      .keys()
      ?? [],
    browserFolders: input.browserSuites
      ?.tested
      .keys()
      ?? [],
    cargoFolders: input.cargoFolders,
    lintedFolders: input.lintedFolders ?? new Set<string>(),
    testedCrateFolders: input.testableCrates
      ?.tested
      .keys()
      ?? [],
    containerTasks: input.testableContainerTasks ?? noContainerTasks(),
    fuzzTasks: input.testableFuzzTasks ?? { tested: new Map(), },
  },);
  requireNameablePackages({
    namedPackages,
    namedChecks: [...named,],
    nameable,
  },);
  /**
   The range of a cumulative comparison, read once because every check of one request compares against the same base.
   */
  const requestChanged = input.baseCommit === ''
    ? NO_RANGE
    : await rangeAt(input.baseCommit,);
  /**
   The request's range as the package-by-package checks read it, without version-only manifests and changelogs.
   */
  const packageRequestChanged = changedPathsWithoutIgnored({
    changed: requestChanged,
    ignoredPaths: await ignored.pathsAt(requestChanged,),
  },);
  /**
   Each of this run's answers, taken one check at a time so a read is never repeated for the same anchor.
   */
  const decisions: CheckDecision[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each check's range is read once and kept, so a concurrent read would ask the same question twice for the checks that share an anchor. */
  for (const check of input.checks) {
    if ((named.size > 0) && (!named.has(check.id,))) {
      decisions.push(unnamedDecisionOf(check,),);
      continue;
    }
    /**
     The record the store holds for this check, which a push to main reads for every check and the daily run for the
     checks that run at night; no record for any other run.
     */
    const stored = (input.kind === 'push-main') || ((input.kind === 'schedule') && (check.nightly === true))
      ? input.recordOf(check.id,)
      : NO_RECORD;
    /**
     The planner of this check, when it decides package by package.
     */
    const planner = packagePlannerOf({
      id: check.id,
      record: stored,
      kind: input.kind,
      requestChanged: packageRequestChanged,
      rangeAt: ignored.readableRangeAt(rangeAt,),
      graph: input.graph,
      cargoFolders: input.cargoFolders,
      testable: input.testablePackages ?? nothingTestable(),
      browserSuites: input.browserSuites ?? nothingTestable(),
      ...(input.lintedFolders === undefined ? {} : { lintedFolders: input.lintedFolders, }),
      crates: input.testableCrates ?? noTestableCrates(),
      containerTasks: input.testableContainerTasks ?? noContainerTasks(),
      fuzzTasks: input.testableFuzzTasks ?? { tested: new Map(), },
      isNamed: named.has(check.id,),
      headCommit: input.headCommit,
      textAt: input.textAt ?? nothingToRead,
      ...(input.textsAt === undefined ? {} : { textsAt: input.textsAt, }),
      ...(input.rootImpactReaders === undefined ? {} : { rootImpactReaders: input.rootImpactReaders, }),
      ...(input.jobFilesReaders === undefined ? {} : { jobFilesReaders: input.jobFilesReaders, }),
      ...(input.buildTextOf === undefined ? {} : { buildTextOf: input.buildTextOf, }),
      ...(input.oxlintSample === undefined ? {} : { oxlintSample: input.oxlintSample, }),
    },);
    if (planner.present) {
      /**
       The decision the check's own selection made, or the named packages' when a manual run names some and this check can be
       narrowed to packages, whose package list is carried in its own output line.
       */
      const decided = ((namedPackages.length > 0) && nameable.has(check.id,))
        ? planner.value
          .namedDecision
          ?.({ named: namedPackages, },)
          ?? namedPackagesDecisionOf({
            id: check.id,
            namedPackages,
            checkable: nameable.get(check.id,) ?? new Set<string>(),
          },)
        : await planner.value
          .decision();
      /**
       The carry token the plan job writes for this check.
       */
      const carry = carryTokenOf({
        check,
        kind: input.kind,
        decision: decided,
        record: stored,
        headCommit: input.headCommit,
      },);
      decisions.push({
        ...decided,
        matrix: await planner.value
          .matrixOf({ packages: decided.packages, },),
        ...(carry === '' ? {} : { carry, }),
      },);
      continue;
    }
    if ((check.nightly === true) && (input.kind === 'dispatch') && (named.size === 0)) {
      decisions.push({
        id: check.id,
        run: false,
        start: WHOLE_TREE_START,
        reason: 'a manual run starts it only when it names it',
        record: 'never',
        fail: false,
      },);
      continue;
    }
    /**
     The store's answer and this check's range.
     */
    const evidence = await evidenceOf({
      check,
      input,
      ignored,
      requestChanged,
      rangeAt,
    },);
    /**
     The check's decision.
     */
    const decision = decideCheck({
      check,
      kind: input.kind,
      evidence,
    },);
    /**
     The carry token the plan job writes for this check.
     */
    const carry = carryTokenOf({
      check,
      kind: input.kind,
      decision,
      record: evidence.record,
      headCommit: input.headCommit,
    },);
    decisions.push(carry === '' ? decision : {
      ...decision,
      carry,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return withAndroidAppShardMatrix({ decisions, },);
}

/**
 What one check reads at this head, and what the store answered for it.

 @param check - the check being decided

 @param input - the plan's own input

 @param requestChanged - the range of a request's cumulative comparison, or no range when it has no base

 @param rangeAt - reads one anchor commit's range, at most once per commit

 @param ignored - the plan's ignored changes, read at most once per range

 @returns the store's answer and the check's coverage

 @example
 ```ts
 await evidenceOf({ check, input, requestChanged: NO_RANGE });
 ```
 */
async function evidenceOf({
  check,
  input,
  ignored,
  requestChanged,
  rangeAt,
}: {
  readonly check: PushCheck;
  readonly input: PlanInput;
  readonly ignored: PlanIgnoredChanges;
  readonly requestChanged: ChangedPaths;
  readonly rangeAt: (start: string,) => Promise<ChangedPaths>;
},): Promise<CheckEvidence> {
  /**
   What this check reads out of one range, judging the workflow per check's job.

   @param range - the check's range

   @returns its coverage

   @example
   ```ts
   await coverageAt(requestChanged);
   ```
   */
  async function coverageAt(range: ChangedPaths,): Promise<CheckCoverage> {
    /**
     The reader of the root `BUILD` for this check, when the plan has one.
     */
    const rootReader = input.rootImpactReaders
      ?.get(check.id,);
    return await fixedCheckCoverageOf({
      check,
      changed: range,
      graph: input.graph,
      ignoredRangeChanges: await ignored.changesAt(range,),
      ...(await workflowJobChangeOfRange({
        changed: range,
        checkId: check.id,
        headCommit: input.headCommit,
        textAt: input.textAt ?? nothingToRead,
      },)),
      headCommit: input.headCommit,
      textAt: input.textAt ?? nothingToRead,
      ...(rootReader === undefined ? {} : { rootBuildImpactFrom: rootReader, }),
    },);
  }
  if (requestChanged.start !== WHOLE_TREE_START) {
    return {
      record: NO_RECORD,
      coverage: await coverageAt(requestChanged,),
    };
  }
  if ((input.kind === 'request') || (input.kind === 'dispatch')) return { record: NO_RECORD, };
  if (input.kind === 'schedule') {
    if (check.nightly === true) {
      /**
       The record of this check's last green night.
       */
      const record = input.recordOf(check.id,);
      if (record.kind !== 'found') return { record, };
      return {
        record,
        coverage: await coverageAt(await rangeAt(record.commit,),),
      };
    }
    if ((check.platform === 'linux') || (input.dayStart === '')) return { record: NO_RECORD, };
    return {
      record: NO_RECORD,
      coverage: await coverageAt(await input.changedPathsFrom(input.dayStart,),),
    };
  }
  /**
   What the store answered for this check under its current marker, which a push run and the daily run are the only runs
   that ask about.
   */
  const record = input.recordOf(check.id,);
  if (record.kind !== 'found') return { record, };
  return {
    record,
    coverage: await coverageAt(await rangeAt(record.commit,),),
  };
}

//endregion Assembling the plan
