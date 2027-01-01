/**
 Resolving the machine one streamed Google Cloud command connects to, or writing
 the gone sentence and answering that the machine is gone.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  MACHINE_STILL_STANDS,
  runCommitMachineGoneSentence,
  type RunCommitMachineGoneReason,
} from '../run-commit/machine-gone.ts';
import { gcloudGoneOperationReason, } from './gcloud-gone-operation-reason.ts';
import {
  GcloudMachineNotFoundError,
  machineStatusSaysGone,
} from './find-machine.ts';
import { maskGcloudText, } from './masking.ts';
import {
  resolveGcloudTarget,
  type GcloudTarget,
} from './target.ts';
import type { GcloudProject, } from './runner.ts';

/**
 What resolving the stream's machine answered: its connection facts, or that the
 listing answered without it or named it stopped or terminated.
 */
export type GcloudCommandStreamTarget =
  | {
    readonly kind: 'gone';
    readonly project?: GcloudProject;
    readonly reason?: RunCommitMachineGoneReason;
    readonly zone?: string;
    readonly zones?: readonly string[];
  }
    | {
      readonly kind: 'target';
      readonly target: GcloudTarget;
    };

/**
 Resolves the machine of a streamed command, or answers that the listing said it
 is gone.

 @param name - machine name without mvm's prefix

 @param zone - zone the machine stood in, when known

 @returns the target, or gone after writing the gone sentence

 @throws Error when the listing failed for a reason other than a missing machine

 @example
 ```ts
 const resolved = await targetOfGcloudCommandStream('dev');
 if (resolved.kind === 'target') await connect(resolved.target);
 ```
 */
export async function targetOfGcloudCommandStream({
  name,
  zone,
}: {
  readonly name: string;
  readonly zone?: string;
},): Promise<GcloudCommandStreamTarget> {
  /**
   What the listing resolved, without writing anything yet.
   */
  const resolved = await resolvedTargetOf(name,);
  if (resolved.kind === 'gone') {
    /**
     Why Google Cloud's operation says the machine is gone.
     */
    const reason = await reasonOfGone({
      name,
      resolved,
      ...(zone === undefined ? {} : { zone, }),
    },);
    process.stderr
      .write(`${runCommitMachineGoneSentence({
      fullName: `${VM_PREFIX}${name}`,
      provider: 'gcloud',
      reason,
    })}\n`,);
    return {
      ...resolved,
      reason,
    };
  }
  return resolved;
}

/**
 Asks the listing whether the named Google Cloud machine still exists after a
 named result file failed to come back, as a loss during a command asks.

 @param name - machine name without mvm's prefix

 @param zone - zone the machine stood in, when known

 @returns why the machine is gone when the listing says it is, or that it stands

 @throws Error when the listing failed for a reason other than a missing machine

 @example
 ```ts
 const reason = await gcloudMachineGoneReasonOf('dev');
 ```
 */
export async function gcloudMachineGoneReasonOf({
  name,
  zone,
}: {
  readonly name: string;
  readonly zone?: string;
},): Promise<RunCommitMachineGoneReason | typeof MACHINE_STILL_STANDS> {
  /**
   What the listing resolved.
   */
  const resolved = await resolvedTargetOf(name,);
  if (resolved.kind === 'target')
    return MACHINE_STILL_STANDS;
  return await reasonOfGone({
    name,
    resolved,
    ...(zone === undefined ? {} : { zone, }),
  },);
}

/**
 Asks Google Cloud whether a machine still exists after a named result file
 failed to come back, treating an unanswered listing as still standing rather
 than as a lost machine.

 @param name - machine name without mvm's prefix

 @param rl - logger the unanswered question reports through

 @param zone - zone the machine stood in, when known

 @returns why the machine is gone, or that it stands

 @example
 ```ts
 const reason = await gcloudMachineGoneAfterPull({ name: 'dev', rl });
 ```
 */
export async function gcloudMachineGoneAfterPull({
  name,
  rl,
  zone,
}: {
  readonly name: string;
  readonly rl: { readonly debug: (message: string,) => void };
  readonly zone?: string;
},): Promise<RunCommitMachineGoneReason | typeof MACHINE_STILL_STANDS> {
  try {
    return await gcloudMachineGoneReasonOf({
      name,
      ...(zone === undefined ? {} : { zone, }),
    },);
  }
  catch (error: unknown) {
    rl.debug(`could not ask Google Cloud whether ${name} still exists after a file pull failed: ${
      maskGcloudText({
        text: caughtValueText(error,),
      },)
    }`,);
    return MACHINE_STILL_STANDS;
  }
}

/**
 Resolves the machine of a streamed command, answering gone when the listing
 answered without it or named it stopped or terminated.

 @param name - machine name without mvm's prefix

 @returns the target, or gone

 @throws Error when the listing failed for a reason other than a missing machine
 */
async function resolvedTargetOf(name: string,): Promise<GcloudCommandStreamTarget> {
  try {
    /**
     Machine and connection facts the listing resolved.
     */
    const target = await resolveGcloudTarget({ name, },);
    if (machineStatusSaysGone(target.machine,)) {
      /**
       Machine row the listing answered.
       */
      const machineRow = target.machine;
      return {
        kind: 'gone',
        project: target.project,
        zone: machineRow.zone,
        zones: target.zones,
      };
    }
    return {
      kind: 'target',
      target,
    };
  }
  catch (error: unknown) {
    if (error instanceof GcloudMachineNotFoundError) {
      return {
        kind: 'gone',
        project: error.project,
        zones: error.zones,
      };
    }
    throw error;
  }
}

/**
 Asks Google Cloud's operations for the reason one gone machine's listing
 cannot give.

 @param name - machine name without mvm's prefix

 @param resolved - gone answer of the listing

 @param zone - zone the machine stood in, when known

 @returns the stated reason, or unknown when no operation says
 */
async function reasonOfGone({
  name,
  resolved,
  zone,
}: {
  readonly name: string;
  readonly resolved: Extract<GcloudCommandStreamTarget, { readonly kind: 'gone'; }>;
  readonly zone?: string;
},): Promise<RunCommitMachineGoneReason> {
  /**
   Project the machine stood in.
   */
  const { project, } = resolved;
  /**
   Zone the machine stood in, or empty when neither the caller nor the listing named it.
   */
  const chosenZone = chosenZoneOf({
    resolved,
    ...(zone === undefined ? {} : { zone, }),
  },);
  /**
   Zones to ask operations in.
   */
  const zones = zonesToAsk({
    chosenZone,
    resolved,
  },);
  if ((project === undefined) || (zones.length === 0))
    return { kind: 'unknown', };
  return await gcloudGoneOperationReason({
    fullName: `${VM_PREFIX}${name}`,
    project,
    zones,
  },);
}

/**
 Zone one gone machine stood in, when either the caller or the listing named it.

 @param resolved - gone answer of the listing

 @param zone - zone the caller named, when any

 @returns the zone, or empty text when unknown
 */
function chosenZoneOf({
  resolved,
  zone,
}: {
  readonly resolved: Extract<GcloudCommandStreamTarget, { readonly kind: 'gone'; }>;
  readonly zone?: string;
},): string {
  if (zone !== undefined)
    return zone;
  return resolved.zone ?? '';
}

/**
 Zones whose operations are asked for one gone machine.

 @param chosenZone - zone the machine stood in, empty when unknown

 @param resolved - gone answer of the listing

 @returns the zones to ask
 */
function zonesToAsk({
  chosenZone,
  resolved,
}: {
  readonly chosenZone: string;
  readonly resolved: Extract<GcloudCommandStreamTarget, { readonly kind: 'gone'; }>;
},): readonly string[] {
  if (chosenZone !== '')
    return [chosenZone,];
  /**
   Zones the listing searched.
   */
  const { zones, } = resolved;
  return zones ?? [];
}
