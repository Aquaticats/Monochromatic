/**
 The detached worker that removes one expired kept `run-commit` template disk
 and leaves a line for the next disk listing when the removal fails.

 @module
 */

import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  printBackgroundMessages,
  writeBackgroundMessage,
} from '../background-process.ts';
import { providerRecordsDir, } from '../provider-records.ts';
import {
  maskGcloudText,
  shortProjectForm,
} from './masking.ts';
import { isRecord, } from './record-fields.ts';
import { sendGcloudWriteUntilItAnswers, } from './gcloud-write-until-it-answers.ts';
import type { GcloudProject, } from './runner.ts';

//region Constants

/**
 Hidden command-line word that runs the kept-disk sweep worker in its own
 process.
 */
export const INTERNAL_GCLOUD_KEPT_DISK_SWEEP_FLAG =
  '--internal-gcloud-kept-disk-sweep';

/**
 Key under which the worker leaves its failure line.
 */
export const GCLOUD_KEPT_DISK_MESSAGE_KEY = 'gcloud-kept-disk';

/**
 Folder under the provider-record folder holding kept-disk removal lines.
 */
const KEPT_DISK_MESSAGE_DIRECTORY_NAME = 'gcloud-kept-disk-messages';

//endregion Constants

//region Pending lines

/**
 Writes one queued line to standard error.

 @param text - line to write
 */
function writeToStderr(text: string,): void {
  process.stderr
    .write(text,);
}

/**
 Prints every line a failed kept-disk removal left for the next disk listing,
 once each, to standard error.

 @example
 ```ts
 await printGcloudKeptDiskMessages();
 ```
 */
export async function printGcloudKeptDiskMessages(): Promise<void> {
  await printBackgroundMessages({
    dir: keptDiskRemovalMessagesDir(),
    key: GCLOUD_KEPT_DISK_MESSAGE_KEY,
    write: writeToStderr,
  },);
}

//endregion Pending lines

//region Worker

/**
 Folder holding lines a failed kept-disk removal leaves for the next disk
 listing.

 @returns folder path

 @example
 ```ts
 keptDiskRemovalMessagesDir();
 ```
 */
export function keptDiskRemovalMessagesDir(): string {
  return join(
    providerRecordsDir(),
    KEPT_DISK_MESSAGE_DIRECTORY_NAME,
  );
}

/**
 Removes one expired kept template disk and leaves one line in the message
 folder when the provider refused or the command failed.

 @param taskJson - JSON naming the disk name, its zone and the project

 @example
 ```ts
 await runGcloudKeptDiskSweepWorker({ taskJson: JSON.stringify({ diskName, projectArgs, projectId, zone }) });
 ```
 */
export async function runGcloudKeptDiskSweepWorker({
  taskJson,
}: {
  readonly taskJson: string;
},): Promise<void> {
  /**
   Parsed task naming the disk and project.
   */
  const parsed: unknown = JSON.parse(taskJson,);
  if (!isRecord(parsed,))
    throw new Error('the kept-disk sweep task is not an object',);
  /**
   Task fields the worker needs.
   */
  const {
    diskName,
    projectArgs,
    projectId,
    zone,
  } = parsed;
  if ((typeof diskName) !== 'string')
    throw new Error('the kept-disk sweep task is missing its disk name',);
  if ((typeof zone) !== 'string')
    throw new Error('the kept-disk sweep task is missing its zone',);
  if ((typeof projectId) !== 'string')
    throw new Error('the kept-disk sweep task is missing its project',);
  if (!Array.isArray(projectArgs,))
    throw new Error('the kept-disk sweep task is missing its project arguments',);
  /**
   Words after the executable for the project this command names.
   */
  const projectWords = projectArgs.filter(function isText(word,): word is string {
    return (typeof word) === 'string';
  },);
  /**
   Project record this detached worker names from its task.
   */
  const project: GcloudProject = {
    id: projectId,
    projectArgs: projectWords,
    shortForm: shortProjectForm(projectId,),
  };
  /**
   Reason the removal failed, empty when it removed the disk.
   */
  const reason = await (async function removalFailureReason(): Promise<string> {
    try {
      /**
       What the provider answered.
       */
      const answer = await sendGcloudWriteUntilItAnswers({
        args: [
          'compute',
          'disks',
          'delete',
          diskName,
          `--zone=${zone}`,
          '--quiet',
          ...projectWords,
        ],
        confirmGone: {
          kind: 'disks',
          name: diskName,
          zone,
        },
        project,
        what: `deleting Google Cloud disk ${diskName} in ${zone}`,
      },);
      if ((!answer.timedOut) && (answer.status === 0))
        return '';
      /**
       Provider text with the project id masked.
       */
      const providerText = maskGcloudText({
        project: projectId,
        text: [
          answer.stderr,
          answer.stdout,
        ].join('',)
          .trim(),
      },);
      /**
       Status words of the failed command.
       */
      const how = answer.timedOut
        ? 'did not finish before its deadline'
        : ((answer.apiUnanswered === true)
          ? 'got no answer'
          : ((answer.status === undefined)
            ? 'ended by a signal'
            : `exited ${String(answer.status,)}`));
      /**
       Sentence naming the command and how it ended.
       */
      const exited = `gcloud compute disks delete ${how}`;
      return providerText === '' ? exited : `${exited}: ${providerText}`;
    }
    catch (error: unknown) {
      return caughtValueText(error,);
    }
  })();
  if (reason === '')
    return;
  try {
    await writeBackgroundMessage({
      dir: keptDiskRemovalMessagesDir(),
      key: GCLOUD_KEPT_DISK_MESSAGE_KEY,
      text: `could not end the expired kept run-commit disk ${diskName} in ${zone}: ${reason}`,
    },);
  }
  catch (error: unknown) {
    // A line that cannot be written never fails the command that started this worker.
    void caughtValueText(error,);
  }
}

//endregion Worker
