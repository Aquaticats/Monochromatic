/**
 Destroying and listing on the Google Cloud backend.

 A destroy ends every instance of the name across the selected zones, returns
 only once two reads an interval apart find the instance and its boot disk gone
 from Google Cloud's listings, and says so and names the commands a person acts
 with when it cannot confirm that. The folder this host kept under a machine's
 name is removed only after the machine is gone, as the other cloud backends do.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { machineFolder, } from '../../vm-folder.ts';
import {
  cloudLeftoverNames,
  removeCloudMachineFolder,
  sweepCloudMachineFolders,
} from '../cloud-machine-folder.ts';
import type { DestroyTarget, } from '../types.ts';
import {
  DELETE_TIMEOUT_MS,
  validateGcloudName,
} from './config.ts';
import {
  gcloudMachinesHolding,
  readGcloudMachines,
  requireWholeGcloudListing,
} from './machine-presence.ts';
import {
  destroyNotConfirmedMessage,
  waitUntilGcloudGone,
} from './wait-until-a-gcloud-machine-is-gone.ts';
import { closeGcloudConnections, } from './kept-ssh-connection.ts';
import {
  gcloudRunCommitTemplateLines,
  refuseGcloudTemplateNameAsMachine,
} from './run-commit-templates.ts';
import { RUN_COMMIT_RUN_LABEL, } from './run-commit-disk-owner.ts';
import { maskGcloudText, } from './masking.ts';
import {
  resolveGcloudProject,
  type GcloudAnswer,
  type GcloudProject,
} from './runner.ts';
import { sendGcloudWriteUntilItAnswers, } from './gcloud-write-until-it-answers.ts';
import type { GcloudMachine, } from './types.ts';
import { resolveGcloudZones, } from './zones.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Helpers

/**
 The unprefixed name of one Google Cloud machine whose full name carries mvm's
 prefix.

 @param machine - machine read from Google Cloud's listing

 @returns the name without the mvm- prefix

 @example
 ```ts
 unprefixedName(machine); // 'dev-01'
 ```
 */
function unprefixedName(machine: GcloudMachine,): string {
  return machine.fullName
    .startsWith(VM_PREFIX,)
    ? machine.fullName
      .slice(VM_PREFIX.length,)
    : machine.fullName;
}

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
function deleteFailureOf({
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

//region Destroy and list

/**
 Destroys every Google Cloud instance one word names across the selected zones
 and returns only once Google Cloud's listings have let the instances and their
 boot disks go.

 The word is a name and nothing else here: this backend knows its machines by
 the name mvm gave them, so the identifier reading is refused with a sentence
 saying so, as the Beam and Hetzner backends refuse it.

 @param by - which reading of the word the caller asked for, absent when it
 named none

 @param word - the machine's name without the mvm- prefix

 @throws Error when the identifier reading was asked for, when Google Cloud's
 listing cannot be read, when `gcloud compute instances delete` fails, when two
 reads an interval apart do not find the machine and its boot disk gone, or when
 no machine and no folder stands under the name

 @example
 ```ts
 await gcloudDestroy({ word: 'dev-01' });
 ```
 */
export async function gcloudDestroy({
  by,
  word,
}: DestroyTarget,): Promise<void> {
  if (by === 'id') {
    throw new Error(
      `the Google Cloud backend looks no machine up by an identifier: mvm ends a Google Cloud machine by the name this tool gave it, and only the OVHcloud backend reads an identifier, so --by id ends nothing here. Name the machine instead, as mvm --backend gcloud destroy <name>, and list the names with mvm --backend gcloud list.`,
    );
  }
  validateGcloudName(word,);
  /**
   Logger scoped to this destroy so its steps are namespaced.
   */
  const rl = tagged({
    tag: gcloudDestroy.name,
    l,
  },);
  /**
   The project the commands run in.
   */
  const project = await resolveGcloudProject();
  /**
   Ordered zones searched for the name.
   */
  const zones = await resolveGcloudZones({ project, },);
  /**
   Full name Google Cloud knows the machine by.
   */
  const fullName = `${VM_PREFIX}${word}`;
  /**
   Machines the listing holds under this name, one per zone that holds it, and
   whether a zone did not answer.
   */
  const {
    found,
    settleZones,
  } = await gcloudMachinesHolding({
    fullName,
    project,
    zones,
  },);
  /**
   Machines the listing holds under this name that carry mvm's ownership label.
   */
  const owned = found.filter(function carriesMvmLabel(machine,) {
    return machine.labels.mvm === 'true';
  },);
  if (owned.length === 0) {
    await refuseGcloudTemplateNameAsMachine({
      project,
      word,
      zones,
    },);
    rl.info(`no Google Cloud machine is named ${fullName} any more`,);
  }
  else {
    for (const machine of owned) {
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
      zones: settleZones,
    },);
    rl.info(
      `ended ${String(owned.length,)} Google Cloud instance${(owned.length === 1) ? '' : 's'} named ${fullName}`,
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
  if ((owned.length === 0) && (!hadFolder)) {
    throw new Error(
      `no mvm-managed Google Cloud machine named ${word}, and this host keeps no folder for it either: ${machineFolder({
        name: word,
      },)} does not exist`,
    );
  }
  if (hadFolder)
    rl.info(`nothing this host kept for ${word} is left`,);
}

/**
 Destroys every mvm-owned Google Cloud machine across the selected zones and
 sweeps the folders this host kept under cloud names no machine carries any
 more.

 Every machine is removed by its full name and zone, and the listings are read
 until every one of them and its boot disk are gone. A machine whose removal
 could not be confirmed does not stop the others: its name is recorded and the
 error at the end names it with the command that ends it.

 @throws Error when any machine's removal could not be confirmed, naming each

 @example
 ```ts
 await gcloudDestroyAll();
 ```
 */
export async function gcloudDestroyAll(): Promise<void> {
  /**
   Logger scoped to this sweep so its steps are namespaced.
   */
  const rl = tagged({
    tag: gcloudDestroyAll.name,
    l,
  },);
  /**
   The project the commands run in.
   */
  const project = await resolveGcloudProject();
  /**
   Ordered zones searched for every machine.
   */
  const zones = await resolveGcloudZones({ project, },);
  /**
   Every mvm-owned machine the listing shows, and what went unread.
   */
  const read = await readGcloudMachines({
    project,
    zones,
  },);
  /**
   Machines to end.
   */
  const { machines, } = read;
  /**
   Whether something went unread while machines that answered can still be ended.
   */
  const zoneUnread = (machines.length > 0) && read.onlyZonesUnread;
  if (!zoneUnread)
    requireWholeGcloudListing(read,);
  if (machines.length === 0) {
    rl.info('no VMs to destroy',);
  }
  else {
    rl.info(`destroying all ${String(machines.length,)} VMs`,);
  }
  /**
   Unprefixed names whose deletes were accepted, each once.
   */
  const ended: string[] = [];
  /**
   Names already added to {@link ended}.
   */
  const endedSeen = new Set<string>();
  /**
   Machines whose removal or confirmation failed, each with what was said.
   */
  const failures: {
    readonly name: string;
    readonly failure: string;
  }[] = [];
  for (const machine of machines) {
    /**
     Unprefixed name of this machine.
     */
    const name = unprefixedName(machine,);
    rl.info(`destroying ${machine.fullName} in ${machine.zone}`,);
    /**
     What `gcloud compute instances delete` answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one machine at a time, so a failure names its own machine
    const answer = await deleteGcloudInstance({
      deletesDisks: machine.labels[RUN_COMMIT_RUN_LABEL] !== undefined,
      fullName: machine.fullName,
      project,
      zone: machine.zone,
    },);
    if (answer.timedOut || (answer.status !== 0)) {
      failures.push({
        failure: deleteFailureOf({
          answer,
          project,
        },),
        name,
      },);
      continue;
    }
    if (!endedSeen.has(name,)) {
      endedSeen.add(name,);
      ended.push(name,);
    }
  }
  for (const name of ended) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one name at a time, each wait bounded
      await waitUntilGcloudGone({
        name,
        project,
        rl,
        zones: zoneUnread
          ? machines.filter(function sameName(machine,) {
            return unprefixedName(machine,) === name;
          },)
            .map(function zoneOf(machine,) {
              return machine.zone;
            },)
          : zones,
      },);
    }
    catch (error: unknown) {
      failures.push({
        failure: caughtValueText(error,),
        name,
      },);
    }
  }
  /**
   The machines the listing read before the deletes held, for the folder sweep.
   */
  const names = machines.map(function unmvm(machine,) {
    return unprefixedName(machine,);
  },);
  /**
   Folders this host kept under names no Google Cloud machine carries, none
   when a zone went unread and so may hold the machine of any folder.
   */
  const leftovers = zoneUnread ? [] : await cloudLeftoverNames({ machines: names, },);
  await sweepCloudMachineFolders({
    names: [
      ...names,
      ...leftovers,
    ],
    rl,
  },);
  /**
   What this sweep could not finish: machines not confirmed gone, then zones
   whose machines it never saw.
   */
  const unfinished: string[] = failures.map(function oneFailure(entry,) {
    return `the destroy of ${VM_PREFIX}${entry.name} did not confirm it gone: ${entry.failure}. It may still stand and bill; end it with: mvm --backend gcloud destroy ${entry.name}`;
  },);
  if (zoneUnread) {
    for (const problem of read.problems) {
      unfinished.push(`${problem.message}. A machine there may still stand and bill; check with: mvm --backend gcloud list`,);
    }
  }
  if (unfinished.length > 0) {
    throw new Error(unfinished.join('\n',),);
  }
  if (leftovers.length === 0) {
    rl.info('this host keeps no folder for a machine the project no longer holds',);
  }
  for (const line of await gcloudRunCommitTemplateLines({
    project,
    zones,
  },)) {
    rl.info(`keeping ${line}`,);
  }
}

export { gcloudList, } from './list-gcloud-machines.ts';

export { gcloudLeftovers, } from './leftovers.ts';

//endregion Destroy and list
