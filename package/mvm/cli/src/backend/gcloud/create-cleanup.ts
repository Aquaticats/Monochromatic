/**
 Removing what a failed, interrupted or unreadable Google Cloud create left, and
 the sentences naming what became of it.

 A failed create removes any instance of the requested name the listing holds,
 except a refusal saying the name already exists, whose machine is another
 caller's, and removes any labelled disk of the same name a failed create left.
 The removal is confirmed against the listing's two-read wait before the create
 reports the failure.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { DELETE_TIMEOUT_MS, } from './config.ts';
import { deleteGcloudInstance, } from './destroy-and-list.ts';
import {
  gcloudMachinesHolding,
  listGcloudDisks,
  type GcloudLog,
} from './machine-presence.ts';
import { waitUntilGcloudGone, } from './wait-until-a-gcloud-machine-is-gone.ts';
import { maskGcloudText, } from './masking.ts';
import { sendGcloudWriteUntilItAnswers, } from './gcloud-write-until-it-answers.ts';
import type {
  GcloudAnswer,
  GcloudProject,
} from './runner.ts';

//region Name prefix

/**
 The caller's machine-name prefix: the leading part up to and including its
 first hyphen, or the whole name when it holds none.

 @param name - requested machine name without mvm's prefix

 @returns the prefix its sibling machines share

 @example
 ```ts
 callerPrefixOf('qd-03'); // 'qd-'
 callerPrefixOf('dev'); // 'dev'
 ```
 */
export function callerPrefixOf(name: string,): string {
  /**
   Position of the first hyphen in the name.
   */
  const at = name.indexOf('-',);
  return (at === (-1)) ? name : name.slice(
    0,
    at + 1,
  );
}

//endregion Name prefix

//region Disk removal

/**
 Deletes one Google Cloud disk by name in one zone, naming the zone and quiet
 flag.

 @param project - the project the command runs in

 @param fullName - disk name to delete

 @param zone - zone the disk stands in

 @returns what the delete command answered

 @example
 ```ts
 const answer = await deleteGcloudDisk({ fullName: 'mvm-dev', project, zone: 'us-central1-a' });
 ```
 */
async function deleteGcloudDisk({
  fullName,
  project,
  zone,
}: {
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly zone: string;
},): Promise<GcloudAnswer> {
  return await sendGcloudWriteUntilItAnswers({
    args: [
      'compute',
      'disks',
      'delete',
      fullName,
      `--zone=${zone}`,
      '--quiet',
      ...project.projectArgs,
    ],
    confirmGone: {
      kind: 'disks',
      name: fullName,
      zone,
    },
    deadlineMs: DELETE_TIMEOUT_MS,
    project,
    what: `deleting Google Cloud disk ${fullName} in ${zone}`,
  },);
}

//endregion Disk removal

//region Discarding a failed create

/**
 What became of the instance and disk a failed create may have left.
 */
export type GcloudDiscardOutcome = {
  /**
   Whether anything of the requested name was found and removed.
   */
  readonly removed: boolean;
  /**
   Why removal could not be confirmed, masked, or empty text.
   */
  readonly failure: string;
};

/**
 Removes any instance of the full name across the selected zones and any
 labelled disk of the same name a failed create left, then waits until the
 listings no longer hold them.

 @param fullName - full machine name with mvm's prefix

 @param project - the project the commands run in

 @param removeLabelledDisk - whether to remove a labelled disk of the same name, defaulting to yes

 @param zones - ordered selected zones to search

 @param rl - logger the removal reports through

 @returns whether anything was removed, and why removal failed when it did

 @example
 ```ts
 const outcome = await discardFailedGcloudCreate({ fullName: 'mvm-dev', project, rl, zones });
 ```
 */
export async function discardFailedGcloudCreate({
  fullName,
  project,
  removeLabelledDisk = true,
  rl,
  zones,
}: {
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly removeLabelledDisk?: boolean;
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
},): Promise<GcloudDiscardOutcome> {
  /**
   Failures met while listing or deleting, masked, joined at the end.
   */
  const failures: string[] = [];
  /**
   Whether any instance or disk of the name was found and removed.
   */
  const removed: boolean[] = [];
  /**
   Zones the wait for what was removed reads.
   */
  const waited = { zones, };
  try {
    /**
     Machines of this name, also when an unrelated zone did not answer.
     */
    const {
      found,
      settleZones,
    } = await gcloudMachinesHolding({
      fullName,
      project,
      zones,
    },);
    waited.zones = settleZones;
    for (const machine of found) {
      rl.info(`removing ${fullName} in ${machine.zone} because its create did not finish`,);
      /**
       What the delete command answered.
       */
      // oxlint-disable-next-line no-await-in-loop -- one instance at a time, each named in the failure
      const answer = await deleteGcloudInstance({
        fullName,
        project,
        zone: machine.zone,
      },);
      if (answer.timedOut || (answer.status !== 0)) {
        /**
         The delete command's masked words.
         */
        const said = maskGcloudText({
          project: project.id,
          text: `${answer.stderr}${answer.stdout}`.trim(),
        },);
        failures.push(
          `gcloud compute instances delete ${
            answer.timedOut
              ? 'did not finish before its deadline'
              : ((answer.apiUnanswered === true)
                ? 'got no answer'
                : ((answer.status === undefined) ? 'ended by a signal' : `exited ${String(answer.status,)}`))
          }${(said === '') ? '' : `: ${said}`}`,
        );
      }
      else {
        removed.push(true,);
      }
    }
  }
  catch (error: unknown) {
    failures.push(caughtValueText(error,),);
  }
  try {
    /**
     Disks the selected zones list, to find a leftover disk of this name.
     */
    const disks = removeLabelledDisk
      ? await listGcloudDisks({
        project,
        zones,
      },)
      : [];
    for (const disk of disks) {
      if ((disk.name !== fullName) || (disk.labels
        .mvm
        !== 'true'))
        continue;
      rl.info(`removing leftover disk ${fullName} in ${disk.zone}`,);
      /**
       What the disk delete command answered.
       */
      // oxlint-disable-next-line no-await-in-loop -- one disk at a time, each named in the failure
      const answer = await deleteGcloudDisk({
        fullName,
        project,
        zone: disk.zone,
      },);
      if (answer.timedOut || (answer.status !== 0)) {
        /**
         The disk delete command's masked words.
         */
        const said = maskGcloudText({
          project: project.id,
          text: `${answer.stderr}${answer.stdout}`.trim(),
        },);
        failures.push(
          `gcloud compute disks delete ${
            answer.timedOut
              ? 'did not finish before its deadline'
              : ((answer.apiUnanswered === true)
                ? 'got no answer'
                : ((answer.status === undefined) ? 'ended by a signal' : `exited ${String(answer.status,)}`))
          }${(said === '') ? '' : `: ${said}`}`,
        );
      }
      else {
        removed.push(true,);
      }
    }
  }
  catch (error: unknown) {
    failures.push(caughtValueText(error,),);
  }
  if ((failures.length === 0) && (removed.length > 0)) {
    try {
      await waitUntilGcloudGone({
        name: fullName.slice(VM_PREFIX.length,),
        project,
        rl,
        zones: waited.zones,
      },);
    }
    catch (error: unknown) {
      failures.push(caughtValueText(error,),);
    }
  }
  return {
    failure: failures.join('; ',),
    removed: removed.length > 0,
  };
}

/**
 The sentence appended to a failed or interrupted create's error saying what
 became of its machine and disk.

 @param outcome - what discarding the failed create came to

 @param fullName - full machine name with mvm's prefix

 @param name - requested machine name without mvm's prefix

 @returns a sentence beginning with a space, or empty text when nothing was left

 @example
 ```ts
 discardFailedCreateSentence({ fullName: 'mvm-dev', name: 'dev', outcome });
 ```
 */
export function discardFailedCreateSentence({
  fullName,
  name,
  outcome,
}: {
  readonly fullName: string;
  readonly name: string;
  readonly outcome: GcloudDiscardOutcome;
},): string {
  if (outcome.failure !== '') {
    return ` Removing ${fullName} also failed: ${outcome.failure}. The machine may still stand and bill; run \`mvm --backend gcloud list\` to see the machines this backend holds, and \`mvm --backend gcloud destroy ${name}\` to end it.`;
  }
  return (outcome.removed) ? ` ${fullName} was removed, so nothing is left billed.` : '';
}

/**
 The sentence a create prints when its refusal says the name already exists: the
 machine under that name belongs to another caller and is left alone.

 @param name - name without mvm's prefix, for the destroy command

 @returns one sentence naming both commands a person acts with

 @example
 ```ts
 createMayStandSentence({ name: 'dev-01' });
 ```
 */
export function createMayStandSentence({
  name,
}: {
  readonly name: string;
},): string {
  return `This create removed no machine because it cannot know whether a machine of that name is its own: run \`mvm --backend gcloud list\` to see the machines this backend holds, and \`mvm --backend gcloud destroy ${name}\` to end it if it is yours.`;
}

/**
 What became of any machine one refusal left: a name conflict leaves another
 caller's machine alone.

 @param fullName - full machine name with mvm's prefix

 @param nameTaken - whether the refusal said the name already exists

 @param project - the project the commands run in

 @param rl - logger the removal reports through

 @param zones - ordered selected zones to search

 @returns what removing the machine came to

 @example
 ```ts
 const outcome = await outcomeAfterRefusal({ fullName: 'mvm-dev', nameTaken: false, project, rl, zones });
 ```
 */
export async function outcomeAfterRefusal({
  fullName,
  nameTaken,
  project,
  rl,
  zones,
}: {
  readonly fullName: string;
  readonly nameTaken: boolean;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
},): Promise<Awaited<ReturnType<typeof discardFailedGcloudCreate>>> {
  if (nameTaken)
    return {
      failure: '',
      removed: false,
    };
  return await discardFailedGcloudCreate({
    fullName,
    project,
    rl,
    zones,
  },);
}

//endregion Discarding a failed create
