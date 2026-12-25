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
  localRefusalReason,
} from './chain.ts';
import type { VirtualContext, } from './chain-types.ts';
import {
  tryProvider,
  type VirtualCreateRequest,
} from './create-attempt.ts';
import type { ImageExclusions, } from './image-exclusions.ts';
import { jobAsk, } from './job-ask.ts';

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
      readonly kind: 'continue';
      /**
       Whether this machine was passed over only for how full it is, so that it
       still takes the job when no other place can.
       */
      readonly passedOverForLoad: boolean
    };

//region Local step

/**
 Tries the local backend when the `LXO` lines admit the job, when the job is
 local only, or when no other place took it.

 @param ctx - virtual context

 @param args - create request

 @param name - machine name without mvm's prefix

 @param localOnly - why the request is local only, or empty text

 @param refusals - sentences naming each provider's refusal, appended to

 @param rl - logger

 @param whateverTheLoad - whether no other place took the job, so it runs here however full this machine is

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
  whateverTheLoad,
}: {
  readonly args: VirtualCreateRequest;
  readonly ctx: VirtualContext;
  readonly exclusions: ImageExclusions;
  readonly localOnly: string;
  readonly name: string;
  readonly refusals: string[];
  readonly rl: { readonly info: (message: string,) => void; };
  readonly whateverTheLoad: boolean;
},): Promise<LocalStepOutcome> {
  /**
   This step's decisions.
   */
  const local = {
    admitted: false,
    capacityRefusal: false,
    passedOverForLoad: false,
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
      passedOverForLoad: false,
    };
  }
  /**
   What the local toolchain check answered.
   */
  const toolchain = await ctx.toolchain();
  /**
   Why this machine's readings pass it over, or empty text; asked only of a
   machine whose toolchain can run the job.

   @returns the sentence, or empty text
   */
  async function loadReason(): Promise<string> {
    /**
     This machine's readings at the moment of the create.
     */
    const probe = await ctx.probeResources();
    ctx.logReadings(probe,);
    return localRefusalReason({
      ask: jobAsk({
        kind: 'virtual-machine',
        ...((args.image === undefined) ? {} : { image: args.image, }),
        ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
        ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
      },),
      probe,
    },);
  }
  if (localOnly !== '') {
    if (!toolchain.usable) {
      throw new Error(
        `creating ${name} needs this machine (${localOnly}), and the local backend cannot run it: ${toolchain.reason}`,
      );
    }
    /**
     Why the machine would be passed over for a job another place could take.
     */
    const reason = await loadReason();
    if (reason !== '')
      rl.info(`running ${VM_PREFIX}${name} here because no other place can take it (${localOnly}), although ${reason}`,);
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
     Why the machine is passed over, or empty text.
     */
    const reason = await loadReason();
    if (reason === '')
      local.admitted = true;
    else if (whateverTheLoad) {
      rl.info(`running ${VM_PREFIX}${name} here because no other place took it, although ${reason}`,);
      local.admitted = true;
    }
    else {
      local.capacityRefusal = true;
      local.passedOverForLoad = true;
      rl.info(`not trying local for ${VM_PREFIX}${name} while another place may take it: ${reason}`,);
      refusals.push(`local: ${reason}`,);
    }
  }
  if (!local.admitted) {
    return {
      capacityRefusal: local.capacityRefusal,
      kind: 'continue',
      passedOverForLoad: local.passedOverForLoad,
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
    passedOverForLoad: false,
  };
}

//endregion Local step
