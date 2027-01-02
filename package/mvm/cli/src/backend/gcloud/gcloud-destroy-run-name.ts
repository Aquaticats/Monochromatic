/**
 Ending every Google Cloud machine a `run-commit --name <name>` made: machines
 found by the run label, and creates Google accepted whose machine is not listed
 yet, found by their pending insert operations.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { removeProviderRecord, } from '../end-with-process.ts';
import { GCLOUD_PLACE_NAME_LIMITS, } from '../run-commit/place-name-limits.ts';
import {
  machineNameHeadFor,
  namedTemplateNameFor,
  wordsOf,
} from '../run-commit/run-commit-name-words.ts';
import {
  DESTROY_TIMEOUT_MS,
  gcloudDestroyPollMs,
} from './config.ts';
import { destroyGcloudFound, } from './destroy-gcloud-found.ts';
import {
  lookForRunMachines,
  waitForRunMachines,
} from './find-run-name-machines.ts';
import {
  deleteFailureOf,
  deleteGcloudInstance,
} from './gcloud-instance-delete.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  resolveGcloudProject,
  type GcloudProject,
} from './runner.ts';
import type { GcloudMachine, } from './types.ts';
import { resolveGcloudZones, } from './zones.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Destroy

/**
 Name of a machine without mvm's prefix.

 @param fullName - full machine name Google Cloud knows it by

 @returns the name without mvm's prefix

 @example
 ```ts
 machineNameOf('mvm-byname-1-of-1-e01a2b3c4'); // 'byname-1-of-1-e01a2b3c4'
 ```
 */
function machineNameOf(fullName: string,): string {
  return fullName.startsWith(VM_PREFIX,)
    ? fullName.slice(VM_PREFIX.length,)
    : fullName;
}

/**
 Destroys every Google Cloud machine `run-commit --name <name>` made across the
 selected zones, including a pending create Google accepted whose machine is not
 listed yet.

 @param word - run name the caller gave `run-commit --name`

 @throws Error naming each machine that could not be ended, when any

 @example
 ```ts
 await gcloudDestroyRunName({ word: 'byname-1-of-1' });
 ```
 */
export async function gcloudDestroyRunName({ word, }: { readonly word: string; },): Promise<void> {
  /**
   Logger scoped to this destroy.
   */
  const rl: GcloudLog = tagged({
    tag: gcloudDestroyRunName.name,
    l,
  },);
  /**
   The project the commands run in.
   */
  const project = await resolveGcloudProject();
  /**
   Ordered zones searched.
   */
  const zones = await resolveGcloudZones({ project, },);
  /**
   Name limits and random digit count of the Google Cloud place.
   */
  const limits = GCLOUD_PLACE_NAME_LIMITS;
  /**
   Run name the machine labels carry.
   */
  const runLabel = namedTemplateNameFor({
    limits,
    name: word,
  },);
  /**
   Machine name words before the random suffix.
   */
  const head = machineNameHeadFor({
    limits,
    words: wordsOf(word,),
  },);
  /**
   Listed machines and unresolved pending creates of this run name.
   */
  const {
    incomplete,
    machines,
    machinesListFailure,
    operationsListFailure,
    pending,
  } = await waitForRunMachines({
    look: async function look() {
      return await lookForRunMachines({
        head,
        limits,
        project,
        runLabel,
        zones,
      },);
    },
    pollMs: gcloudDestroyPollMs(),
    timeoutMs: DESTROY_TIMEOUT_MS,
  },);
  /**
   Whether a list could not be read.
   */
  const unreadList = (machinesListFailure !== undefined) || (operationsListFailure !== undefined);
  if ((machines.length === 0) && (pending.length === 0)
    && (!unreadList)) {
    rl.info(`no Google Cloud machine was made by run-commit ${word} any more`,);
    return;
  }
  /**
   Machines grouped by their unprefixed name, which is the name the ordinary
   destroy and the provider record use.
   */
  const byName = new Map<string, GcloudMachine[]>();
  for (const machine of machines) {
    /**
     Name without mvm's prefix.
     */
    const name = machineNameOf(machine.fullName,);
    /**
     Machines already collected under that name.
     */
    const group = byName.get(name,);
    if (group === undefined)
      byName.set(
        name,
        [machine,],
      );
    else
      group.push(machine,);
  }
  /**
   Sentences naming every machine that could not be ended.
   */
  const failures: string[] = [];
  for (const [name, found,] of byName) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one machine name at a time, so a failure names its own
      await destroyGcloudFound({
        found,
        project,
        rl,
        word: name,
        // A wait over a zone that does not answer would never read a whole listing.
        zones: incomplete
          ? found.map(function zoneOf(machine,) {
            return machine.zone;
          },)
          : zones,
      },);
      // oxlint-disable-next-line no-await-in-loop -- remove the ended machine's record before the next
      await removeProviderRecord({
        kind: 'gcloud',
        name,
      },);
    }
    catch (error: unknown) {
      failures.push(`could not end the Google Cloud machine ${VM_PREFIX}${name}: ${caughtValueText(error,)}`,);
      rl.info(`could not end ${VM_PREFIX}${name}: ${caughtValueText(error,)}`,);
    }
  }
  for (const target of pending) {
    if (machinesListFailure !== undefined) {
      try {
        /**
         What the delete answered.
         */
        // oxlint-disable-next-line no-await-in-loop -- one machine at a time, so a failure names its own
        const answer = await deleteGcloudInstance({
          deletesDisks: true,
          fullName: target.fullName,
          project,
          zone: target.zone,
        },);
        if (answer.timedOut || (answer.status !== 0)) {
          failures.push(`could not end the Google Cloud machine ${target.fullName} in ${target.zone}: ${deleteFailureOf({
            answer,
            project,
          },)}`,);
          rl.info(`could not end ${target.fullName} in ${target.zone}`,);
        }
        else {
          rl.info(`ended ${target.fullName} in ${target.zone}`,);
          // oxlint-disable-next-line no-await-in-loop -- remove the ended machine's record before the next
          await removeProviderRecord({
            kind: 'gcloud',
            name: machineNameOf(target.fullName,),
          },);
        }
      }
      catch (error: unknown) {
        failures.push(`could not end the Google Cloud machine ${target.fullName} in ${target.zone}: ${caughtValueText(error,)}`,);
        rl.info(`could not end ${target.fullName} in ${target.zone}: ${caughtValueText(error,)}`,);
      }
      continue;
    }
    failures.push(`could not end the Google Cloud machine ${target.fullName} in ${target.zone} whose create was still on its way`,);
    rl.info(`could not end ${target.fullName} in ${target.zone} whose create was still on its way`,);
  }
  if (incomplete) {
    failures.push(
      `not every Google Cloud zone answered, so a machine of run-commit ${word} may still stand in one that did not: run the command again`,
    );
  }
  if ((operationsListFailure !== undefined) && (machinesListFailure !== undefined)) {
    /**
     Whether no machine was known to end.
     */
    const noneEnded = (machines.length === 0) && (pending.length === 0);
    failures.push(
      `${noneEnded ? 'nothing was ended: ' : ''}could not read the Google Cloud operations list (${operationsListFailure}) and the Google Cloud instances list (${machinesListFailure}) for run-commit ${word}; a machine may still be on its way: run the command again`,
    );
  }
  else if (operationsListFailure !== undefined) {
    failures.push(
      `could not read the Google Cloud operations list for run-commit ${word}: ${operationsListFailure}; a machine may still be on its way: run the command again`,
    );
  }
  else if (machinesListFailure !== undefined) {
    failures.push(
      `could not read the Google Cloud instances list for run-commit ${word}: ${machinesListFailure}; a machine may still be on its way: run the command again`,
    );
  }
  if (failures.length > 0)
    throw new Error(failures.join('\n',),);
}

//endregion Destroy
