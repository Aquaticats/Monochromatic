/**
 The local container step of the virtual provider's create chain: the `LXO`
 probe, the Podman toolchain check, the local container attempt, and its
 classification as a capacity or request failure.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  ContainerRouteFailureError,
  kindOfContainerRouteFailure,
} from '../route-failure.ts';
import {
  attemptMayStandSentence,
  discardFailedAttempt,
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
 What the local container step answered.
 */
export type LocalContainerStepOutcome =
  | {
    readonly kind: 'made';
    readonly made: Awaited<ReturnType<VirtualContext['providers']['podman']['create']>>;
  }
    | {
      readonly capacityRefusal: boolean;
      readonly kind: 'continue';
      /**
       Whether this machine was passed over only for how full it is, so that it
       still takes the job when no other place can.
       */
      readonly passedOverForLoad: boolean;
    };

//region Local container step

/**
 Tries this workstation's Podman container route when the `LXO` probe and the
 Podman toolchain check admit it.

 @param args - create request

 @param ctx - virtual context

 @param name - machine name without mvm's prefix

 @param refusals - sentences naming each provider's refusal, appended to

 @param rl - logger

 @param exclusions - places that cannot make the request's image

 @param whateverTheLoad - whether no other place took the job, so it runs here however full this machine is

 @returns the container made locally, or that the chain continues with whether local had no room

 @throws Error when a local container create failed for a request reason or left an unconfirmed container

 @example
 ```ts
 const local = await runLocalContainerStep({ args, ctx, exclusions, name: 'dev-01', refusals, rl });
 ```
 */
export async function runLocalContainerStep({
  args,
  ctx,
  exclusions,
  name,
  refusals,
  rl,
  whateverTheLoad,
}: {
  readonly args: VirtualCreateRequest;
  readonly ctx: VirtualContext;
  readonly exclusions: ImageExclusions;
  readonly name: string;
  readonly refusals: string[];
  readonly rl: { readonly info: (message: string,) => void; };
  readonly whateverTheLoad: boolean;
},): Promise<LocalContainerStepOutcome> {
  /**
   Why Podman cannot make this image, when it cannot.
   */
  const leftOut = exclusions.get('podman',);
  if (leftOut !== undefined) {
    rl.info(leftOut,);
    refusals.push(leftOut,);
    return {
      capacityRefusal: false,
      kind: 'continue',
      passedOverForLoad: false,
    };
  }
  /**
   What the local container toolchain check answered.
   */
  const toolchain = await ctx.containerToolchain();
  if (!toolchain.usable) {
    /**
     Sentence naming why local containers were skipped.
     */
    const reason = `local container route cannot run: ${toolchain.reason}`;
    rl.info(`not trying local Podman for ${VM_PREFIX}${name}: ${reason}`,);
    refusals.push(`local container: ${reason}`,);
    return {
      capacityRefusal: true,
      kind: 'continue',
      passedOverForLoad: false,
    };
  }
  /**
   This machine's readings at the moment of the create.
   */
  const probe = await ctx.probeResources();
  ctx.logReadings(probe,);
  /**
   Why the machine is passed over, or empty text.
   */
  const passedOver = localRefusalReason({
    ask: jobAsk({
      kind: 'container',
      ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
      ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
    },),
    probe,
  },);
  if ((passedOver !== '') && (!whateverTheLoad)) {
    rl.info(`not trying local Podman for ${VM_PREFIX}${name} while another place may take it: ${passedOver}`,);
    refusals.push(`local container: ${passedOver}`,);
    return {
      capacityRefusal: true,
      kind: 'continue',
      passedOverForLoad: true,
    };
  }
  if (passedOver !== '')
    rl.info(`running ${VM_PREFIX}${name} here because no other place took it, although ${passedOver}`,);
  /**
   What the local container create answered.
   */
  const localAttempt = await tryProvider({
    args,
    ctx,
    name,
    provider: 'podman',
    rl,
  },);
  if (localAttempt.kind === 'created') {
    return {
      kind: 'made',
      made: localAttempt.made,
    };
  }
  /**
   What the local container create threw.
   */
  const reason = caughtValueText(localAttempt.error,);
  /**
   Whether the refusal said the name is taken.
   */
  const nameTaken = kindOfContainerRouteFailure(localAttempt.error,) === 'name-taken';
  /**
   The listing check after the failed local container create.
   */
  const cleanup = await discardFailedAttempt({
    ctx,
    name,
    nameTaken,
    provider: 'podman',
  },);
  if (!cleanup.gone) {
    throw new Error(
      `creating ${name} failed on ${providerLabel('podman',)}: ${reason}. ${
        attemptMayStandSentence({
          failure: cleanup.failure,
          name,
          provider: 'podman',
        },)
      }`,
    );
  }
  if (nameTaken) {
    throw new Error(
      `creating ${name} failed on ${providerLabel('podman',)}: ${reason}; no container was removed because the name belongs to another caller`,
    );
  }
  /**
   Failure kind of this local container refusal.
   */
  const kind = (localAttempt.error instanceof ContainerRouteFailureError)
    ? localAttempt.error
      .kind
    : 'request';
  if ((kind !== 'capacity') && (kind !== 'outage')
    && (kind !== 'quota')) {
    throw new Error(
      `creating ${name} failed on ${providerLabel('podman',)} for a request reason: ${reason}; it was not moved to a cloud container offer`,
    );
  }
  refusals.push(`local container: ${reason}`,);
  rl.info(`local Podman could not run ${VM_PREFIX}${name}; trying the next container price`,);
  return {
    capacityRefusal: true,
    kind: 'continue',
    passedOverForLoad: false,
  };
}

//endregion Local container step
