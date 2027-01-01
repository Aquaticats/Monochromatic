/**
 The guard inspections check's place in the chooser of checks that decide package by package, kept apart so that chooser
 stays under the file line limit.

 Imports only sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import type { RunKind, } from './ci-push-checks-decision.ts';
import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type { PackageChooser, } from './ci-push-checks-package-chooser.ts';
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
 The chooser of the guard inspections check, or nothing for another check.

 @param id - the check's id

 @param run - what every per-package decision reads of the run

 @param namedCases - the guard cases a manual run named, or none

 @param isNamed - whether a manual run names the check

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @param textsAt - reads many files at one commit in one answer, when the check chooser supplies one

 @returns the chooser, or nothing

 @example
 ```ts
 guardInspectionChooserOf({ id, run, namedCases, isNamed, headCommit, textAt });
 ```
 */
export function guardInspectionChooserOf({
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
},): Absence<PackageChooser> {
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
