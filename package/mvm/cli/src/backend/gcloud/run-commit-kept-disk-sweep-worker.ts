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
import { maskGcloudText, } from './masking.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';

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
    write: function toStderr(text: string,): void {
      process.stderr
        .write(text,);
    },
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
 await runGcloudKeptDiskSweepWorker({ taskJson: JSON.stringify({ diskName, project, zone }) });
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
  const task = JSON.parse(taskJson,) as {
    readonly diskName: string;
    readonly project: GcloudProject;
    readonly zone: string;
  };
  /**
   Reason the removal failed, empty when it removed the disk.
   */
  const reason = await (async function removalFailureReason(): Promise<string> {
    try {
      /**
       What the provider answered.
       */
      const answer = await runGcloud({
        args: [
          'compute',
          'disks',
          'delete',
          task.diskName,
          `--zone=${task.zone}`,
          '--quiet',
          ...task.project
            .projectArgs,
        ],
      },);
      if (answer.status === 0)
        return '';
      /**
       Provider text with the project id masked.
       */
      const providerText = maskGcloudText({
        project: task.project
          .id,
        text: [
          answer.stderr,
          answer.stdout,
        ]
          .join('',)
          .trim(),
      },);
      /**
       Status words of the failed command.
       */
      const exited = `gcloud compute disks delete exited ${String(answer.status ?? 'without a status',)}`;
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
      text: `could not end the expired kept run-commit disk ${task.diskName} in ${task.zone}: ${reason}`,
    },);
  }
  catch (error: unknown) {
    // A line that cannot be written never fails the command that started this worker.
    void caughtValueText(error,);
  }
}

//endregion Worker
