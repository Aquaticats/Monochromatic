/**
 Removing what one Beam dev-tools template bake made: the template on a failed
 or interrupted bake, and the temporary machine on every bake. Beam keeps no
 separate disk resource, so the provider-neutral rule's disk step is skipped.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { storedImageBakeRemovals, } from '../stored-cloud-images/index.ts';
import { beamFailureText, } from './failure.ts';
import {
  type BeamLog,
  beamRmTimeoutMs,
  listBeamMachines,
  waitUntilBeamGone,
} from './machine-presence.ts';
import { runBeam, } from './runner.ts';
import { removeBeamTemplateRecord, } from './stored-image-store.ts';

//region Machine removal

/**
 Removes the temporary bake machine if Beam's listing still holds it and
 confirms it left.

 @param fullName - full name of the bake machine

 @param rl - logger the removal reports through

 @throws Error when Beam refuses the removal or the listing keeps showing the
 machine to its bound
 */
async function removeBeamBakeMachine({
  fullName,
  rl,
}: {
  readonly fullName: string;
  readonly rl: BeamLog;
},): Promise<void> {
  /**
   Machines Beam lists now.
   */
  const machines = await listBeamMachines();
  /**
   Whether Beam still lists the bake machine.
   */
  const stands = machines.some(function sameMachine(machine,) {
    return machine.fullName === fullName;
  },);
  if (!stands) {
    rl.debug(`the bake machine ${fullName} was already gone`,);
    return;
  }
  /**
   What `beam vm rm` answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'rm',
      fullName,
    ],
    deadlineMs: beamRmTimeoutMs(),
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(`removing the bake machine ${fullName} failed: ${beamFailureText(answer,)}`,);
  }
  /**
   Unprefixed name the wait reads.
   */
  const name = fullName.startsWith(VM_PREFIX,)
    ? fullName.slice(VM_PREFIX.length,)
    : fullName;
  await waitUntilBeamGone({
    name,
    rl,
  },);
}

//endregion Machine removal

//region Removal

/**
 Removes what a failed, interrupted or completed Beam template bake leaves
 according to the provider-neutral removal rule: the template on a failed or
 interrupted bake as well as the temporary machine, or the temporary machine
 alone on a completed bake. A template or machine Beam no longer holds counts as
 already removed.

 @param completed - whether the bake finished

 @param fullName - bake machine full name

 @param machineCreated - whether this bake made, or may have left, a machine

 @param rl - logger the removal reports through

 @param templateCreated - whether this bake may have made a template

 @param templateName - template this bake made, or empty text when it made none

 @param tolerateFailures - whether a failed removal is logged and the next one
 still tried

 @throws Error when a removal fails and failures are not tolerated

 @example
 ```ts
 await removeBeamBakeResources({ completed: true, fullName: 'mvm-bake-x', machineCreated: true, rl, templateCreated: true, templateName: 'mvm-dt-x', tolerateFailures: false });
 ```
 */
export async function removeBeamBakeResources({
  completed,
  fullName,
  machineCreated,
  rl,
  templateCreated,
  templateName,
  tolerateFailures,
}: {
  readonly completed: boolean;
  readonly fullName: string;
  readonly machineCreated: boolean;
  readonly rl: BeamLog;
  readonly templateCreated: boolean;
  readonly templateName: string;
  readonly tolerateFailures: boolean;
},): Promise<void> {
  for (const resource of storedImageBakeRemovals({
    completed,
    imageCreated: templateCreated,
    machineCreated,
  },)) {
    try {
      if (resource === 'image') {
        if (templateName !== '') {
          // oxlint-disable-next-line no-await-in-loop -- one resource removed at a time, template first so a failed bake leaves no template
          await removeBeamTemplateRecord({
            name: templateName,
          },);
          rl.info(`removed the failed bake's template ${templateName}`,);
        }
      }
      else if (resource === 'machine') {
        // oxlint-disable-next-line no-await-in-loop -- one resource removed at a time, after the template
        await removeBeamBakeMachine({
          fullName,
          rl,
        },);
      }
      else {
        rl.debug('Beam removes a machine and its disk together, so the bake has no separate disk to remove',);
      }
    }
    catch (error: unknown) {
      if (!tolerateFailures)
        throw error;
      rl.info(`could not remove one bake resource (${resource}): ${caughtValueText(error,)}`,);
    }
  }
}

//endregion Removal
