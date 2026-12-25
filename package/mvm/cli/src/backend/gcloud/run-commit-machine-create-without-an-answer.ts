/**
 What a `run-commit` does when its create command ended without an answer.

 The command may have made the machine before its deadline or a signal ended it,
 so only a listing says what stands.

 @module
 */

import { gcloudFailureText, } from './failure.ts';
import { machineStatusSaysGone, } from './find-machine.ts';
import {
  type GcloudLog,
  gcloudMachinesHolding,
} from './machine-presence.ts';
import { GcloudRunCommitFailureError, } from './run-commit-failure.ts';
import { removeFailedAttempt, } from './run-commit-machine-failure.ts';
import type { GcloudRunCommitSetup, } from './run-commit-machine-setup.ts';
import type { GcloudAnswer, } from './runner.ts';

//region The question

/**
 Passes when the machine of an unanswered create stands, and otherwise removes
 what the attempt left and says that this place gave none.

 @param answer - what is known of the create command that gave no answer

 @param name - machine name without mvm's prefix

 @param removeDisk - removal of the attempt's candidate disk

 @param rl - logger

 @param setup - facts the run settled before its first option

 @throws {@link GcloudRunCommitFailureError} when the listing answers and names no standing machine

 @example
 ```ts
 await requireTheMachineOfAnUnansweredCreate({ answer, name: request.name, removeDisk: dropCandidate, rl, setup, });
 ```
 */
export async function requireTheMachineOfAnUnansweredCreate({
  answer,
  name,
  removeDisk,
  rl,
  setup,
}: {
  readonly answer: GcloudAnswer;
  readonly name: string;
  readonly removeDisk: () => Promise<void>;
  readonly rl: GcloudLog;
  readonly setup: Pick<GcloudRunCommitSetup, 'fullName' | 'project' | 'zones'>;
},): Promise<void> {
  /**
   Machines the listing names under this run's full name.
   */
  const { found, } = await gcloudMachinesHolding({
    fullName: setup.fullName,
    project: setup.project,
    zones: setup.zones,
  },);
  if (found.some(function stands(machine,) {
    return !machineStatusSaysGone(machine,);
  },))
    return;
  await removeFailedAttempt({
    fullName: setup.fullName,
    name,
    project: setup.project,
    removeDisk,
    rl,
    zones: setup.zones,
  },);
  /**
   Words of the command that gave no answer, with the project's name masked.
   */
  const words = gcloudFailureText({
    answer,
    project: setup.project
      .id,
  },);
  throw new GcloudRunCommitFailureError({
    kind: 'outage',
    message: `the gcloud command for the create of ${setup.fullName} gave no answer, and the listing named no machine standing: ${words}`,
  },);
}

//endregion The question
