/**
 What one run of the push checks says went wrong, read from its steps whatever else is missing beside it.

 A pass is read from a record of the whole check, which the other readers of record steps need complete. A failure needs
 less: a release must not take an older pass because the run that failed left no complete record. So a red that one leg
 of a check recorded counts although another leg recorded nothing, and a check whose record is written only when it
 passed states that it ran and did not in a step of its own.

 Imports only `node:` modules and sibling files that do, because the release job runs it with the runner's own Node.

 @module
 */

import { decodePackageRecordState, } from './ci-push-checks-per-package-record-state.ts';
import { recordedOf, } from './ci-push-checks-records-marks.ts';
import type { JobStep, } from './ci-push-checks-records-runs.ts';
import {
  present,
  type PushCheck,
} from './ci-push-checks-types.ts';

/**
 The prefix of a step's name that states a check ran and did not pass, followed by the check's id and marker. It is no
 record step, so the push plan, the night, the registry and the crate release never read it.
 */
const DID_NOT_PASS_STEP_PREFIX = 'failed ';

/**
 The failures of one run, by check: the crate folders its records name red, and an empty folder for a check that ran and
 did not pass as a whole.
 */
export type RunFailures = ReadonlyMap<string, ReadonlySet<string>>;

/**
 One failure a step states: a check, and the crate folder of it, empty for the check as a whole.
 */
type FailedFolder = {
  readonly checkId: string;
  readonly folder: string;
};

/**
 What one step says went wrong.

 @param name - the step's name

 @param checkOfId - the checks by id

 @returns the check and the folders, none for a step that states no failure

 @example
 ```ts
 failureOfStep({ name: 'record rust-tests ci-push-checks-rust-tests-v1 state=1:package/a/core-rust', checkOfId });
 ```
 */
function failureOfStep({
  name,
  checkOfId,
}: {
  readonly name: string;
  readonly checkOfId: ReadonlyMap<string, PushCheck>;
},): readonly FailedFolder[] {
  if (name.startsWith(DID_NOT_PASS_STEP_PREFIX,)) {
    /**
     The check and its marker, as the step names them.
     */
    const [checkId = '', marker = '',] = name
      .slice(DID_NOT_PASS_STEP_PREFIX.length,)
      .split(' ',);
    /**
     The check the step names, or nothing for an id the catalogue does not carry.
     */
    const stated = checkOfId.get(checkId,);
    return stated?.marker === marker
      ? [{
        checkId,
        folder: '',
      },]
      : [];
  }
  return recordedOf(name,)
    .flatMap(function redOfRecord(declared,): readonly FailedFolder[] {
      /**
       The check the record names, or nothing for an id the catalogue does not carry.
       */
      const recorded = checkOfId.get(declared.id,);
      // A carried record repeats an earlier commit's state, which says nothing of what this run found.
      if ((recorded?.marker !== declared.marker)
        || (declared.passed !== undefined)
        || (declared.state === undefined))
        return [];
      /**
       The packages this record step names red.
       */
      const red = decodePackageRecordState(present(declared.state,),);
      return red.present
        ? red.value
          .map(function ofFolder(folder: string,) {
            return {
              checkId: declared.id,
              folder,
            };
          },)
        : [];
    },);
}

/**
 What one run's steps say went wrong.

 @param jobs - the steps of the run's jobs

 @param checks - the checks a step may name, under the marker each carries today

 @returns the failures by check

 @example
 ```ts
 failuresInJobsOf({ jobs: stepsOf(answer), checks: CHECK_CATALOGUE });
 ```
 */
export function failuresInJobsOf({
  jobs,
  checks,
}: {
  readonly jobs: readonly (readonly JobStep[])[];
  readonly checks: readonly PushCheck[];
},): RunFailures {
  /**
   Every check by its id.
   */
  const checkOfId = new Map(checks.map(function entryOfCheck(check: PushCheck,): readonly [
    string,
    PushCheck,
  ] {
    return [
      check.id,
      check,
    ];
  },),);
  /**
   The folders found failed, by check.
   */
  const failures = new Map<string, Set<string>>();
  for (const step of jobs.flat()) {
    if (!step.succeeded)
      continue;
    for (const {
      checkId,
      folder,
    } of failureOfStep({
      name: step.name,
      checkOfId,
    },)) {
      /**
       What is already known failed of the check.
       */
      const folders = failures.get(checkId,) ?? new Set<string>();
      folders.add(folder,);
      failures.set(
        checkId,
        folders,
      );
    }
  }
  return failures;
}
