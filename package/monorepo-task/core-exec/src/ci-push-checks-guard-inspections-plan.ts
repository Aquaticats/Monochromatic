/**
 The guard inspections check's place in the planner of checks that decide package by package, kept apart so that planner
 stays under the file line limit.

 Imports only sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import type { RunKind, } from './ci-push-checks-decision.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { PackagePlanner, } from './ci-push-checks-package-planner.ts';
import type {
  CommitTextReader,
  CommitTextsReader,
} from './ci-push-checks-package-tests-check.ts';
import type { PackageDecision, } from './ci-push-checks-per-package-decision.ts';
import { GUARD_INSPECTIONS_CHECK_ID, } from './ci-push-checks-guard-inspections-cases.ts';
import { decideGuardInspectionsCheck, } from './ci-push-checks-guard-inspections.ts';
import { guardInspectionsShardMatrixOf, } from './ci-push-checks-guard-inspections-shards.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type ChangedPaths,
  type RecordState,
} from './ci-push-checks-types.ts';

/**
 The planner of the guard inspections check, or nothing for another check.

 @param id - the check's id

 @param run - what every per-package decision reads of the run

 @param namedCases - the guard cases a manual run named, or none

 @param isNamed - whether a manual run names the check

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param textsAt - reads many files at one commit in one answer, when the plan supplies one

 @returns the planner, or nothing

 @example
 ```ts
 guardInspectionPlannerOf({ id, run, namedCases, isNamed, headCommit, textAt });
 ```
 */
export function guardInspectionPlannerOf({
  id,
  run,
  namedCases,
  isNamed,
  headCommit,
  textAt,
  textsAt,
}: {
  readonly id: string;
  readonly run: {
    readonly record: RecordState;
    readonly kind: RunKind;
    readonly requestChanged: ChangedPaths;
    readonly changedPathsFrom: (start: string,) => Promise<ChangedPaths>;
    readonly graph: DependencyGraph;
  };
  readonly namedCases?: readonly string[];
  readonly isNamed: boolean;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly textsAt?: CommitTextsReader;
},): Absence<PackagePlanner> {
  if (id !== GUARD_INSPECTIONS_CHECK_ID) return NOTHING_FOUND;
  return present({
    decision: async function decideGuardCases(): Promise<PackageDecision> {
      return await decideGuardInspectionsCheck({
        ...run,
        isNamed,
        ...(namedCases === undefined ? {} : { namedCases, }),
        headCommit,
        textAt,
        ...(textsAt === undefined ? {} : { textsAt, }),
      },);
    },
    matrixOf: guardInspectionsShardMatrixOf,
  },);
}
