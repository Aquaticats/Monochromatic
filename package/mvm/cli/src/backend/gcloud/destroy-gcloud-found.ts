/**
 Ending the Google Cloud machines a listing found under one machine name: the
 deletes, the wait for them and their disks to leave the listing, the kept
 connections, and the folder this host kept under the name.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { removeCloudMachineFolder, } from '../cloud-machine-folder.ts';
import {
  deleteFailureOf,
  deleteGcloudInstance,
} from './gcloud-instance-delete.ts';
import { closeGcloudConnections, } from './kept-ssh-connection.ts';
import type { GcloudLog, } from './machine-presence.ts';
import type { GcloudProject, } from './runner.ts';
import { RUN_COMMIT_RUN_LABEL, } from './run-commit-disk-owner.ts';
import type { GcloudMachine, } from './types.ts';
import {
  destroyNotConfirmedMessage,
  waitUntilGcloudGone,
} from './wait-until-a-gcloud-machine-is-gone.ts';

//region Destroy

/**
 Deletes every found instance of one name, waits for them and their boot disks
 to leave the listing, closes kept connections and removes the folder this host
 kept under the name.

 @param found - machines of this name read from Google Cloud's listing

 @param project - the project the commands run in

 @param rl - logger the steps and their answers go to

 @param word - machine name without mvm's prefix

 @param zones - zones the wait searches

 @returns whether a folder stood under the name on this host and went

 @throws Error when a delete fails or the wait cannot confirm the machines gone

 @example
 ```ts
 await destroyGcloudFound({ found, project, rl, word: 'dev-01', zones });
 ```
 */
export async function destroyGcloudFound({
  found,
  project,
  rl,
  word,
  zones,
}: {
  readonly found: readonly GcloudMachine[];
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly word: string;
  readonly zones: readonly string[];
},): Promise<boolean> {
  /**
   Full name Google Cloud knows the machine by.
   */
  const fullName = `${VM_PREFIX}${word}`;
  if (found.length > 0) {
    for (const machine of found) {
      rl.info(`destroying ${fullName} in ${machine.zone}`,);
      /**
       What `gcloud compute instances delete` answered.
       */
      // oxlint-disable-next-line no-await-in-loop -- one zone's delete at a time, so a failure names its zone
      const answer = await deleteGcloudInstance({
        deletesDisks: machine.labels[RUN_COMMIT_RUN_LABEL] !== undefined,
        fullName,
        project,
        zone: machine.zone,
      },);
      if (answer.timedOut || (answer.status !== 0)) {
        throw new Error(destroyNotConfirmedMessage({
          name: word,
          reason: deleteFailureOf({
            answer,
            project,
          },),
        },),);
      }
    }
    await waitUntilGcloudGone({
      name: word,
      project,
      rl,
      zones,
    },);
    rl.info(
      `ended ${String(found.length,)} Google Cloud instance${(found.length === 1) ? '' : 's'} named ${fullName}`,
    );
    rl.info(`VM ${word} destroyed: Google Cloud's listing no longer names ${fullName}`,);
  }
  // A connection opened while the listings were read, or left to a machine
  // already gone, ends with this destroy too.
  await closeGcloudConnections({ name: word, },);
  /**
   Whether a folder stood under the machine's name on this host and went.
   */
  const hadFolder = await removeCloudMachineFolder({
    kind: 'gcloud',
    name: word,
    rl,
  },);
  if (hadFolder)
    rl.info(`nothing this host kept for ${word} is left`,);
  return hadFolder;
}

//endregion Destroy
