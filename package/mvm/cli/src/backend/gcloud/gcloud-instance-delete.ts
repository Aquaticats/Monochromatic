/**
 Deleting one Google Cloud instance in one zone and words for a failed delete.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { DELETE_TIMEOUT_MS, } from './config.ts';
import { maskGcloudText, } from './masking.ts';
import type {
  GcloudAnswer,
  GcloudProject,
} from './runner.ts';
import { sendGcloudWriteUntilItAnswers, } from './gcloud-write-until-it-answers.ts';
import { closeGcloudConnections, } from './kept-ssh-connection.ts';

//region Helpers

/**
 Why one `gcloud compute instances delete` did not confirm the deletion, masked
 and named by what the command did.

 @param answer - what the delete command answered

 @param project - project id to mask in the command's words

 @returns a clause naming what the command did and its masked words

 @example
 ```ts
 const reason = deleteFailureOf({ answer, project });
 ```
 */
export function deleteFailureOf({
  answer,
  project,
}: {
  readonly answer: GcloudAnswer;
  readonly project: GcloudProject;
},): string {
  /**
   What the command printed, masked.
   */
  const said = maskGcloudText({
    project: project.id,
    text: `${answer.stderr}${answer.stdout}`.trim(),
  },);
  /**
   How the command ended.
   */
  const how = answer.timedOut
    ? 'did not finish before its deadline'
    : ((answer.apiUnanswered === true)
      ? 'got no answer'
      : ((answer.status === undefined)
        ? 'ended by a signal'
        : `exited ${String(answer.status,)}`));
  return `gcloud compute instances delete ${how}${(said === '') ? '' : `: ${said}`}`;
}

/**
 Deletes one instance of the full name in one zone, naming the zone and the
 quiet flag.

 @param answerWhenAccepted - whether the delete is answered when Google
 returned its operation, without waiting for the operation to finish

 @param deletesDisks - whether the instance's attached disks go with it

 @param project - the project the command runs in

 @param fullName - full machine name to delete

 @param signal - abort signal that ends the wait at once, when any

 @param zone - zone the instance stands in

 @returns what the delete command answered

 @example
 ```ts
 const answer = await deleteGcloudInstance({ fullName: 'mvm-dev', project, zone: 'us-central1-a' });
 ```
 */
export async function deleteGcloudInstance({
  answerWhenAccepted,
  deletesDisks = false,
  fullName,
  project,
  signal,
  zone,
}: {
  readonly answerWhenAccepted?: boolean;
  readonly deletesDisks?: boolean;
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly signal?: AbortSignal;
  readonly zone: string;
},): Promise<GcloudAnswer> {
  /**
   What the delete answered, asked again with the same request id when Google
   gave no answer and settled by the listing at the bound.
   */
  const answer = await sendGcloudWriteUntilItAnswers({
    ...((answerWhenAccepted === true) ? { answerWhenAccepted: true, } : {}),
    args: [
      'compute',
      'instances',
      'delete',
      fullName,
      `--zone=${zone}`,
      '--quiet',
      // Sets the disks to go with the machine before it asks for the delete, so Google Cloud removes both once it
      // has the request, also when this process ends while the delete runs.
      ...(deletesDisks ? ['--delete-disks=all',] : []),
      ...project.projectArgs,
    ],
    confirmGone: {
      kind: 'instances',
      name: fullName,
      zone,
    },
    deadlineMs: DELETE_TIMEOUT_MS,
    project,
    ...((signal === undefined) ? {} : { signal, }),
    what: `deleting Google Cloud instance ${fullName} in ${zone}`,
  },);
  if ((!answer.timedOut) && (answer.status === 0)) {
    await closeGcloudConnections({
      name: fullName.slice(VM_PREFIX.length,),
    },);
  }
  return answer;
}

//endregion Helpers
