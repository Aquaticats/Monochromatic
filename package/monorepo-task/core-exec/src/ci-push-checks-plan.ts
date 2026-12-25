/**
 The plan itself: every check's answer for one run of the push-checks workflow, and the lines a workflow step writes into
 `GITHUB_OUTPUT`.

 The plan is assembled from three answers: what kind of run this is, what the record store holds for each check, and what
 each check reads out of the range its record anchors. `decideCheck` turns one check and those answers into one decision,
 so this module holds no rule of its own beyond the kind of run and which range anchors which check.

 @module
 */

import { androidAppShardMatrixOf, } from './ci-push-checks-android-app-shards.ts';
import { coverageOf, } from './ci-push-checks-coverage.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import { carryTokenOf, } from './ci-push-checks-carry.ts';
import {
  decideCheck,
  type CheckEvidence,
  type RunKind,
} from './ci-push-checks-decision.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { TestableContainerTasks, } from './ci-push-checks-container-tests-targets.ts';
import type { TestableFuzzTasks, } from './ci-push-checks-fuzz-targets.ts';
import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import type { TestablePackages, } from './ci-push-checks-package-tests-targets.ts';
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
 The id of the Android music player's check, whose job runs the Kotlin linter's check in the same matrix.
 */
const ANDROID_APP_CHECK_ID = 'music-player-android-app';

/**
 The id of the Kotlin linter's check, which the Android app's job runs on one matrix leg.
 */
const LINTER_KOTLIN_CHECK_ID = 'linter-kotlin';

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
      requestChanged,
      rangeAt,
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
      ...(input.rootImpactReaders === undefined ? {} : { rootImpactReaders: input.rootImpactReaders, }),
      ...(input.jobFilesReaders === undefined ? {} : { jobFilesReaders: input.jobFilesReaders, }),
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
       The carry token the quick job writes for this check.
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
        matrix: planner.value
          .matrixOf({ packages: decided.packages, },),
        ...(carry === '' ? {} : { carry, }),
      },);
      continue;
    }
    /**
     The store's answer and this check's range.
     */
    const evidence = await evidenceOf({
      check,
      input,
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
     The carry token the quick job writes for this check.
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
   The Android app's check decision, which carries the matrix the job's legs read.
   */
  const androidAppDecision = decisions.find(function isAndroidApp(decision: CheckDecision,): boolean {
    return decision.id === ANDROID_APP_CHECK_ID;
  },);
  if (androidAppDecision !== undefined) {
    /**
     Whether the Kotlin linter's check runs in the same job.
     */
    const linterKotlinRuns = decisions.some(function isLinterKotlin(decision: CheckDecision,): boolean {
      return (decision.id === LINTER_KOTLIN_CHECK_ID) && decision.run;
    },);
    decisions[decisions.indexOf(androidAppDecision,)] = {
      ...androidAppDecision,
      matrix: androidAppShardMatrixOf({
        runs: androidAppDecision.run,
        linterKotlinRuns,
      },),
    };
  }
  return decisions;
}

/**
 What one check reads at this head, and what the store answered for it.

 @param check - the check being decided

 @param input - the plan's own input

 @param requestChanged - the range of a request's cumulative comparison, or no range when it has no base

 @param rangeAt - reads one anchor commit's range, at most once per commit

 @returns the store's answer and the check's coverage

 @example
 ```ts
 await evidenceOf({ check, input, requestChanged: NO_RANGE });
 ```
 */
async function evidenceOf({
  check,
  input,
  requestChanged,
  rangeAt,
}: {
  readonly check: PushCheck;
  readonly input: PlanInput;
  readonly requestChanged: ChangedPaths;
  readonly rangeAt: (start: string,) => Promise<ChangedPaths>;
},): Promise<CheckEvidence> {
  if (requestChanged.start !== WHOLE_TREE_START) {
    return {
      record: NO_RECORD,
      coverage: coverageOf({
        check,
        changed: requestChanged,
        graph: input.graph,
      },),
    };
  }
  if ((input.kind === 'request') || (input.kind === 'dispatch')) return { record: NO_RECORD, };
  if (input.kind === 'schedule') {
    if ((check.platform === 'linux') || (input.dayStart === '')) return { record: NO_RECORD, };
    return {
      record: NO_RECORD,
      coverage: coverageOf({
        check,
        changed: await input.changedPathsFrom(input.dayStart,),
        graph: input.graph,
      },),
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
    coverage: coverageOf({
      check,
      changed: await rangeAt(record.commit,),
      graph: input.graph,
    },),
  };
}

//endregion Assembling the plan

//region The lines a workflow step writes

/**
 Every line the plan writes into `GITHUB_OUTPUT`, one per line, each in the `name=value` form a workflow reads.

 The lines are per check and hold no newline: a check's reason is one sentence, so a step that appends these lines needs
 no heredoc. `checks-run` and `checks-failed` gather the ids, so the one Linux job can read the selected tasks from one
 value instead of twenty.

 @param event - the event that started the run

 @param headCommit - the commit this run validates

 @param decisions - each check's answer

 @param recordsDetail - the store's own line, or why this run read none

 @returns the lines, in a stable order: the run's own facts, then each check's

 @example
 ```ts
 outputLinesOf({ event: 'push', headCommit, decisions, recordsDetail: '2 run(s) read' });
 ```
 */
export function outputLinesOf({
  event,
  headCommit,
  decisions,
  recordsDetail,
}: {
  readonly event: WorkflowEventName;
  readonly headCommit: string;
  readonly decisions: readonly CheckDecision[];
  readonly recordsDetail: string;
},): readonly string[] {
  /**
   The checks the workflow must run, in catalogue order.
   */
  const running = decisions.filter(function runs(decision: CheckDecision,): boolean {
    return decision.run;
  },);
  /**
   The checks that must be reported as failed without running.
   */
  const failing = decisions.filter(function fails(decision: CheckDecision,): boolean {
    return decision.fail;
  },);
  /**
   The run's own facts, which a workflow reads once, and then each check's answer.
   */
  const lines = [
    `event=${event}`,
    `head=${headCommit}`,
    `records=${recordsDetail}`,
    `checks-run=${idsOf(running,)}`,
    `checks-failed=${idsOf(failing,)}`,
  ];
  for (const decision of decisions) {
    lines.push(
      `check-${decision.id}-runs=${String(decision.run,)}`,
      `check-${decision.id}-since=${decision.start}`,
      `check-${decision.id}-record=${decision.record}`,
      `check-${decision.id}-carry=${decision.carry ?? ''}`,
      `check-${decision.id}-fail=${String(decision.fail,)}`,
      `check-${decision.id}-reason=${decision.reason}`,
    );
    if (decision.packages !== undefined) {
      lines.push(`check-${decision.id}-packages=${decision.packages}`,);
    }
    if (decision.matrix !== undefined) {
      lines.push(`check-${decision.id}-matrix=${decision.matrix}`,);
    }
  }
  return lines;
}

/**
 The ids of some checks, as one space-separated value.

 @param decisions - the checks whose ids are named

 @returns each check's id, space-separated

 @example
 ```ts
 idsOf(decisions); // 'unit-logger-core unit-toml-edit-core'
 ```
 */
function idsOf(decisions: readonly CheckDecision[],): string {
  return decisions.map(function idOf(decision: CheckDecision,): string {
    return decision.id;
  },)
    .join(' ',);
}

//endregion The lines a workflow step writes
