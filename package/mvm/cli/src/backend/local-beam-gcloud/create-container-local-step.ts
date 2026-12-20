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
  thresholdRefusalReason,
} from './chain.ts';
import type { VirtualContext, } from './chain-types.ts';
import {
  tryProvider,
  type VirtualCreateRequest,
} from './create-attempt.ts';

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

 @returns the container made locally, or that the chain continues with whether local had no room

 @throws Error when a local container create failed for a request reason or left an unconfirmed container

 @example
 ```ts
 const local = await runLocalContainerStep({ args, ctx, name: 'dev-01', refusals, rl });
 ```
 */
export async function runLocalContainerStep({
  args,
  ctx,
  name,
  refusals,
  rl,
}: {
  readonly args: VirtualCreateRequest;
  readonly ctx: VirtualContext;
  readonly name: string;
  readonly refusals: string[];
  readonly rl: { readonly info: (message: string,) => void; };
},): Promise<LocalContainerStepOutcome> {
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
    };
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
    rl.info(`not trying local Podman for ${VM_PREFIX}${name}: ${reason}`,);
    refusals.push(`local container: ${reason}`,);
    return {
      capacityRefusal: true,
      kind: 'continue',
    };
  }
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
  };
}

//endregion Local container step
