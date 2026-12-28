/**
 The plan itself: every check's answer for one run of the push-checks workflow; `ci-push-checks-plan-lines.ts` writes
 those answers into `GITHUB_OUTPUT`.

 The plan is assembled from three answers: what kind of run this is, what the record store holds for each check, and what
 each check reads out of the range its record anchors. `decideCheck` turns one check and those answers into one decision,
 so this module holds no rule of its own beyond the kind of run and which range anchors which check.

 @module
 */

import { withAndroidAppShardMatrix, } from './ci-push-checks-android-app-shards.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import { carryTokenOf, } from './ci-push-checks-carry.ts';
import { changedPathsWithoutIgnored, } from './ci-push-checks-ignored-range-changes.ts';
import {
  ignoredChangesOfPlan,
} from './ci-push-checks-plan-ignored-range-changes.ts';
import {
  decideCheck,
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
  evidenceOf,
  NO_RECORD,
} from './ci-push-checks-plan-evidence.ts';
import {
  notNamedNightlyDecisionOf,
} from './ci-push-checks-nightly-decision.ts';
import { packagePlannerOf, } from './ci-push-checks-plan-packages.ts';
import {
  nameablePackagesOf,
  namedPackagesDecisionOf,
  requireNameablePackages,
} from './ci-push-checks-plan-named-packages.ts';
import { oneShardMatrix, } from './ci-push-checks-per-package-shards.ts';
import {
  planMachinesOf,
  type PendingMatrix,
} from './ci-push-checks-plan-machines.ts';
import { STATE_MERGE_OF_CHECK, } from './ci-push-checks-per-package-state-checks.ts';
import {
  type ChangedPaths,
  type CheckDecision,
  type PushCheck,
  type RecordState,
  WHOLE_TREE_START,
  type WorkflowEventName,
} from './ci-push-checks-types.ts';

//region The words unnamed checks share

/**
 The decision of a check a manual run did not name, which starts nothing and records nothing.

 A check that runs packages in shards still gets one placeholder shard, because GitHub refuses an empty matrix before the
 job's condition can skip it.

 @param check - the check the run did not name

 @returns its decision

 @example
 ```ts
 unnamedDecisionOf(check);
 ```
 */
export function unnamedDecisionOf(check: PushCheck,): CheckDecision {
  /**
   Whether the check runs its packages in shards.
   */
  const sharded = STATE_MERGE_OF_CHECK.has(check.id,);
  return {
    id: check.id,
    run: false,
    start: WHOLE_TREE_START,
    reason: 'the manual run names other checks',
    record: 'never',
    fail: false,
    ...(sharded
      ? {
        packages: '',
        matrix: oneShardMatrix(),
      }
      : {}),
  };
}

//endregion The words unnamed checks share

//region The kind of run

/**
 The ref a push to `main` names.

 Only this ref writes a record: a pull-request head can sit in `main`'s ancestry after a merge while having been validated
 for its own diff alone (the watermark decision's own reading of the same hazard).
 */
export const MAIN_BRANCH_REF = 'refs/heads/main';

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
   The merge base of a manual run's branch with `main`, or an empty string when the run does not select changed paths.
   When set, every check decides as a push selects it from this commit, reading no recorded pass.
   */
  readonly changedFrom?: string;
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
   The guard case names a manual run gave, none when it gave none.
   */
  readonly namedCases?: readonly string[];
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
   The name of the runner the plan runs on, by which a check may take a Namespace machine; without one none does.
   */
  readonly runnerName?: string;
  /**
   The machine choice a hand-started run asked for, `github` when it named none; only `namespace` lets the TypeScript
   jobs take Namespace machines.
   */
  readonly machines?: string;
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
  return (await planDetailsOf(input,)).decisions;
}

/**
 Every check's answer for one run and the line the plan's log says about the run's end.

 @param input - the kind of run, this head, the anchors, the checks and the reads

 @returns each check's decision and the plan's machine log line

 @example
 ```ts
 await planDetailsOf({ kind: 'push-main', headCommit, baseCommit: '', dayStart: '', checks, graph, recordOf, changedPathsFrom });
 ```
 */
export async function planDetailsOf(input: PlanInput,): Promise<{
  readonly decisions: readonly CheckDecision[];
  readonly log: string;
}> {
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
   Whether this run selects the packages a push of the branch from its merge base with main would select.
   */
  const branchChanged = (input.changedFrom ?? '') !== '';
  /**
   The kind every check decides under: a changed manual run decides as a push to main does.
   */
  const decisionKind: RunKind = branchChanged ? 'push-main' : input.kind;
  /**
   The record a changed manual run gives every check: its merge base with no package red, so the whole branch range is
   selected and no recorded pass is reused.
   */
  const branchRecord: RecordState = {
    kind: 'found',
    commit: input.changedFrom ?? '',
    state: 'state=0',
  };
  /**
   What one check reads, with the branch's synthetic record when this run selects changed paths.
   */
  const evidenceInput = branchChanged
    ? {
      ...input,
      kind: 'push-main' as const,
      recordOf: function branchRecordOf(): RecordState {
        return branchRecord;
      },
    }
    : input;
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
  /**
   The shard matrices that wait until every selected check is known.
   */
  const pendingMatrices: PendingMatrix[] = [];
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
    const stored = branchChanged
      ? branchRecord
      : (input.kind === 'push-main') || ((input.kind === 'schedule') && (check.nightly === true))
        ? input.recordOf(check.id,)
        : NO_RECORD;
    /**
     The planner of this check, when it decides package by package.
     */
    const planner = packagePlannerOf({
      id: check.id,
      record: stored,
      kind: decisionKind,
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
      ...(input.namedCases === undefined ? {} : { namedCases: input.namedCases, }),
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
       The decision as this run's record step reads it, writing nothing on a branch check.
       */
      const recorded = branchChanged ? {
        ...decided,
        record: 'never' as const,
      } : decided;
      /**
       The carry token the plan job writes for this check.
       */
      const carry = carryTokenOf({
        check,
        kind: input.kind,
        decision: recorded,
        record: stored,
        headCommit: input.headCommit,
      },);
      pendingMatrices.push({
        decisionIndex: decisions.length,
        checkId: check.id,
        matrixOf: planner.value.matrixOf,
      },);
      decisions.push({
        ...recorded,
        ...(carry === '' ? {} : { carry, }),
      },);
      continue;
    }
    if (
      (check.nightly === true)
        && (input.kind === 'dispatch')
        && (named.size === 0)
        && (!branchChanged)
    ) {
      decisions.push(notNamedNightlyDecisionOf(check,),);
      continue;
    }
    /**
     The store's answer and this check's range.
     */
    const evidence = await evidenceOf({
      check,
      input: evidenceInput,
      ignored,
      requestChanged,
      rangeAt,
    },);
    /**
     The check's decision.
     */
    const decidedCheck = decideCheck({
      check,
      kind: decisionKind,
      evidence,
    },);
    /**
     The decision as this run's record step reads it, writing nothing on a branch check.
     */
    const decision = branchChanged ? {
      ...decidedCheck,
      record: 'never' as const,
    } : decidedCheck;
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
  /**
   The decisions with their shard matrices filled from the plan's one machine answer.
   */
  const machines = await planMachinesOf({
    decisions,
    checks: input.checks,
    pending: pendingMatrices,
    runnerName: input.runnerName ?? '',
    machines: input.machines ?? 'github',
    ...(input.lintedFolders === undefined ? {} : { lintedFolders: input.lintedFolders, }),
  },);
  return {
    decisions: withAndroidAppShardMatrix({ decisions: machines.decisions, },),
    log: machines.log,
  };
}

//endregion Assembling the plan
