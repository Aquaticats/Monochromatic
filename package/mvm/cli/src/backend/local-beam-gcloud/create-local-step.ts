/**
 The local step of the virtual provider's create chain: the local-only check, the
 `LXO` probe, the local create attempt, and its classification as a capacity or
 request failure.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  attemptMayStandSentence,
  discardFailedAttempt,
  isLocalCapacityFailure,
  providerLabel,
  thresholdRefusalReason,
} from './chain.ts';
import type { VirtualContext, } from './chain-types.ts';
import {
  tryProvider,
  type VirtualCreateRequest,
} from './create-attempt.ts';
import type { ImageExclusions, } from './image-exclusions.ts';

/**
 What the local step answered.
 */
export type LocalStepOutcome =
  | {
    readonly kind: 'made';
    readonly made: CreatedMachine
  }
    | {
      readonly capacityRefusal: boolean;
      readonly kind: 'continue'
    };

//region Local step

/**
 Tries the local backend when the `LXO` probe and local-only rules admit it.

 @param ctx - virtual context

 @param args - create request

 @param name - machine name without mvm's prefix

 @param localOnly - why the request is local only, or empty text

 @param refusals - sentences naming each provider's refusal, appended to

 @param rl - logger

 @param exclusions - places that cannot make the request's image

 @returns the machine made locally, or that the chain continues with whether
 local had no room

 @throws Error when a local-only request cannot run locally, or a local create
 failed for a request reason or left an unconfirmed machine

 @example
 ```ts
 const local = await runLocalStep({ args, ctx, exclusions, localOnly: '', name: 'dev-01', refusals, rl });
 ```
 */
export async function runLocalStep({
  args,
  ctx,
  exclusions,
  localOnly,
  name,
  refusals,
  rl,
}: {
  readonly args: VirtualCreateRequest;
  readonly ctx: VirtualContext;
  readonly exclusions: ImageExclusions;
  readonly localOnly: string;
  readonly name: string;
  readonly refusals: string[];
  readonly rl: { readonly info: (message: string,) => void; };
},): Promise<LocalStepOutcome> {
  /**
   This step's decisions.
   */
  const local = {
    admitted: false,
    capacityRefusal: false,
  };
  /**
   Why libvirt cannot make this image, when it cannot.
   */
  const leftOut = exclusions.get('libvirt',);
  if (leftOut !== undefined) {
    if (localOnly !== '')
      throw new Error(`creating ${name} needs this machine (${localOnly}), and ${leftOut}`,);
    rl.info(leftOut,);
    refusals.push(leftOut,);
    return {
      capacityRefusal: false,
      kind: 'continue',
    };
  }
  /**
   What the local toolchain check answered.
   */
  const toolchain = await ctx.toolchain();
  if (localOnly !== '') {
    if (!toolchain.usable) {
      throw new Error(
        `creating ${name} needs this machine (${localOnly}), and the local backend cannot run it: ${toolchain.reason}`,
      );
    }
    /**
     This machine's readings at the moment of the create.
     */
    const probe = await ctx.probeResources();
    ctx.logReadings(probe,);
    if (probe.atOrAboveThreshold) {
      /**
       The reading that sent the work away.
       */
      const reading = probe.thresholdResource;
      /**
       Sentence naming the resource and fraction.
       */
      const reason = (reading === undefined)
        ? 'a local resource is at or above the 60% LXO threshold'
        : thresholdRefusalReason(reading,);
      throw new Error(
        `creating ${name} needs this machine (${localOnly}), but this machine is at or above the LXO threshold: ${reason}; work never waits for room and no cloud provider can run this request`,
      );
    }
    local.admitted = true;
  }
  else if (!toolchain.usable) {
    local.capacityRefusal = true;
    /**
     Sentence naming why local was skipped.
     */
    const reason = `local backend cannot run: ${toolchain.reason}`;
    rl.info(`not trying local for ${VM_PREFIX}${name}: ${reason}`,);
    refusals.push(`local: ${reason}`,);
  }
  else {
    /**
     This machine's readings at the moment of the create.
     */
    const probe = await ctx.probeResources();
    ctx.logReadings(probe,);
    if (probe.atOrAboveThreshold) {
      local.capacityRefusal = true;
      /**
       The reading that sent the work away.
       */
      const reading = probe.thresholdResource;
      /**
       Sentence naming the resource and fraction.
       */
      const reason = (reading === undefined)
        ? 'a local resource is at or above the 60% LXO threshold'
        : thresholdRefusalReason(reading,);
      rl.info(`not trying local for ${VM_PREFIX}${name}: ${reason}`,);
      refusals.push(`local: ${reason}`,);
    }
    else {
      local.admitted = true;
    }
  }
  if (!local.admitted) {
    return {
      capacityRefusal: local.capacityRefusal,
      kind: 'continue',
    };
  }
  /**
   What the local create answered.
   */
  const localAttempt = await tryProvider({
    args,
    ctx,
    name,
    provider: 'libvirt',
    rl,
  },);
  if (localAttempt.kind === 'created') {
    return {
      kind: 'made',
      made: localAttempt.made,
    };
  }
  /**
   What the local create threw.
   */
  const reason = caughtValueText(localAttempt.error,);
  /**
   The listing check after the failed local create.
   */
  const cleanup = await discardFailedAttempt({
    ctx,
    name,
    nameTaken: false,
    provider: 'libvirt',
  },);
  if (!cleanup.gone) {
    throw new Error(
      `creating ${name} failed on ${providerLabel('libvirt',)}: ${reason}. ${
        attemptMayStandSentence({
          failure: cleanup.failure,
          name,
          provider: 'libvirt',
        },)
      }`,
    );
  }
  if (localOnly !== '') {
    throw new Error(
      `creating ${name} needs this machine (${localOnly}), and the local create failed: ${reason}`,
    );
  }
  if (!isLocalCapacityFailure(localAttempt.error,)) {
    throw new Error(
      `creating ${name} failed on ${providerLabel('libvirt',)} for a request reason: ${reason}; it was not moved to a cloud provider`,
    );
  }
  refusals.push(`local: ${reason}`,);
  rl.info(`local could not allocate ${VM_PREFIX}${name}; trying Beam next`,);
  return {
    capacityRefusal: true,
    kind: 'continue',
  };
}

//endregion Local step
