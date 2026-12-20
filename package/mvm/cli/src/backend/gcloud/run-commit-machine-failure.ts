/**
 Failed-attempt cleanup and refusal classification of one Google Cloud
 `run-commit` create.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  gcloudFailureText,
  isNameTakenRefusal,
  isQuotaExceededRefusal,
  isZoneCapacityRefusal,
} from './failure.ts';
import type { GcloudLog, } from './machine-presence.ts';
import { isBusyTemplateRefusal, } from './run-commit-machine-args.ts';
import {
  removeRunCommitInstance,
} from './run-commit-machine-state.ts';
import type {
  GcloudProject,
  GcloudAnswer,
} from './runner.ts';

//region Cleanup

/**
 Removes the instance a failed create may have left and, when asked, the
 candidate disk this run created.

 @param fullName - full machine name

 @param name - machine name without mvm's prefix

 @param project - project the commands run in

 @param removeDisk - function that deletes the candidate disk and confirms it gone

 @param rl - logger

 @param zones - zones searched

 @example
 ```ts
 await removeFailedAttempt({ fullName: 'mvm-wt-e1a2b3c4', name: 'wt-e1a2b3c4', project, removeDisk, rl, zones });
 ```
 */
export async function removeFailedAttempt({
  fullName,
  name,
  project,
  removeDisk,
  rl,
  zones,
}: {
  readonly fullName: string;
  readonly name: string;
  readonly project: GcloudProject;
  readonly removeDisk: () => Promise<void>;
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
},): Promise<void> {
  try {
    await removeRunCommitInstance({
      fullName,
      name,
      project,
      rl,
      zones,
    },);
  }
  catch (error: unknown) {
    rl.info(`could not remove the failed run-commit instance: ${caughtValueText(error,)}`,);
  }
  await removeDisk();
}

//endregion Cleanup

//region Classification

/**
 What kind of refusal one failed `gcloud compute instances create` answer was.
 */
export type RunCommitCreateFailureKind =
  | 'busy-template'
    | 'capacity'
    | 'name-taken'
    | 'outage'
    | 'quota';

/**
 Classifies one failed `gcloud compute instances create` answer.

 @param answer - what the command answered

 @param projectId - project id to mask

 @returns the failure kind and masked words

 @example
 ```ts
 const classified = classifyCreateFailure({ answer, projectId: 'blue-example-project' });
 ```
 */
export function classifyCreateFailure({
  answer,
  projectId,
}: {
  readonly answer: GcloudAnswer;
  readonly projectId: string;
},): {
  readonly kind: RunCommitCreateFailureKind;
  readonly reason: string
} {
  /**
   Masked words the command printed.
   */
  const reason = gcloudFailureText({
    answer,
    project: projectId,
  },);
  if (!answer.timedOut) {
    if (isBusyTemplateRefusal(answer,))
      return {
        kind: 'busy-template',
        reason,
      };
    if (isNameTakenRefusal(answer,))
      return {
        kind: 'name-taken',
        reason,
      };
    if (isQuotaExceededRefusal(answer,))
      return {
        kind: 'quota',
        reason,
      };
    if (isZoneCapacityRefusal(answer,))
      return {
        kind: 'capacity',
        reason,
      };
  }
  return {
    kind: 'outage',
    reason,
  };
}

//endregion Classification
