/**
 What one check reads at one head and what the record store answered for it, apart from the plan loop that asks.

 @module
 */

import type { CheckCoverage, } from './ci-push-checks-coverage.ts';
import type {
  CheckEvidence,
} from './ci-push-checks-decision.ts';
import { fixedCheckCoverageOf, } from './ci-push-checks-fixed-check-coverage.ts';
import { nightlyEvidenceOf, } from './ci-push-checks-nightly-decision.ts';
import { nothingToRead, } from './ci-push-checks-chooser-defaults.ts';
import type { PlanIgnoredChanges, } from './ci-push-checks-chooser-ignored-range-changes.ts';
import type { PlanInput, } from './ci-push-checks-chooser.ts';
import {
  type ChangedPaths,
  type PushCheck,
  type RecordState,
  WHOLE_TREE_START,
} from './ci-push-checks-types.ts';
import { workflowJobChangeOfRange, } from './ci-push-checks-what-a-workflow-change-reaches.ts';

//region What the store says when no run was read

/**
 What the store says about a check no run of it was ever read for.
 */
export const NO_RECORD: RecordState = { kind: 'absent', };

//endregion What the store says when no run was read

//region One check's evidence

/**
 What one check reads at this head, and what the store answered for it.

 @param check - the check being decided

 @param input - the check chooser's own input

 @param requestChanged - the range of a request's cumulative comparison, or no range when it has no base

 @param rangeAt - reads one anchor commit's range, at most once per commit

 @param ignored - the plan's ignored changes, read at most once per range

 @returns the store's answer and the check's coverage

 @example
 ```ts
 await evidenceOf({ check, input, requestChanged: NO_RANGE });
 ```
 */
export async function evidenceOf({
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
    /**
     The reader of the shared files this check's job uses, when only those count for it.
     */
    const jobReader = input.fixedJobFilesReaders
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
      ...(jobReader === undefined ? {} : { jobFilesFrom: jobReader, }),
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
      return await nightlyEvidenceOf({
        check,
        recordOf: input.recordOf,
        coverageAt,
        rangeAt,
      },);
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

//endregion One check's evidence
