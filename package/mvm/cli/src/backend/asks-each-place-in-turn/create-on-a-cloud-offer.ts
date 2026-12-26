/**
 Asking the cloud offers of one `create`, cheapest first, until one makes the
 machine.

 A capacity or quota refusal moves to the next offer that draws on another quota.
 Every offer is asked without a wait; a wait the caller allowed is spent once, at
 the first offer a quota refused, when no other offer is left.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { kindOfAwsCreateFailure, } from '../aws/refusal-kinds.ts';
import { kindOfBeamCreateFailure, } from '../beam/failure.ts';
import { kindOfGcloudCreateFailure, } from '../gcloud/failure.ts';
import type { MachineKind, } from '../machine-kind.ts';
import type { ProviderName, } from '../provider-records.ts';
import { kindOfContainerRouteFailure, } from '../route-failure.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  attemptMayStandSentence,
  discardFailedAttempt,
  providerLabel,
} from './chain.ts';
import type { VirtualContext, } from './chain-types.ts';
import type { CloudOffer, } from './cloud-offer.ts';
import {
  tryProvider,
  type VirtualCreateRequest,
} from './create-attempt.ts';
import {
  isNotAboutRoom,
  movesToNextOffer,
  providerWords,
  type OfferFailureKind,
} from './create-failure-kinds.ts';
import {
  machineInsteadOfContainerLines,
  offerPriceLine,
} from './create-offer-lines.ts';
import { gatherCloudOffers, } from './gather-offers.ts';
import type { ImageExclusions, } from './image-exclusions.ts';
import {
  offersLeftOpen,
  quotaReachOf,
  type QuotaDraw,
} from './offers-a-full-quota-leaves-open.ts';

//region Types

/**
 Kind of each refusal, by the company that gave it.
 */
type RefusalKinds = {
  readonly aws: OfferFailureKind[];
  readonly beam: OfferFailureKind[];
  readonly gcloud: OfferFailureKind[];
};

/**
 What asking the cloud offers came to: the machine one of them made, or the kinds
 of their refusals and the notes about the price lists they were read from.
 */
export type CloudOffersAnswer =
  | {
    readonly kind: 'made';
    readonly made: CreatedMachine;
  }
    | {
      readonly kind: 'refused';
      readonly kinds: Readonly<Record<keyof RefusalKinds, readonly OfferFailureKind[]>>;
      readonly notes: readonly string[];
    };

//endregion Types

//region One refusal

/**
 Reads the kind of one refused create, as the provider that threw it names it.

 @param error - what the provider's create threw

 @param provider - provider that threw it

 @returns the failure kind

 @example
 ```ts
 kindOfRefusal({ error, provider: 'gcloud' }); // 'capacity'
 ```
 */
function kindOfRefusal({
  error,
  provider,
}: {
  readonly error: unknown;
  readonly provider: ProviderName;
},): OfferFailureKind {
  if (provider === 'beam')
    return kindOfBeamCreateFailure(error,);
  if (provider === 'gcloud')
    return kindOfGcloudCreateFailure(error,);
  if (provider === 'aws')
    return kindOfAwsCreateFailure(error,);
  return kindOfContainerRouteFailure(error,);
}

/**
 What says which quota one cloud offer draws on.

 @param args - create arguments of the offer

 @param provider - provider it asks

 @returns both, as a quota's reach is read from them

 @example
 ```ts
 whatAnOfferDrawsOn(offer).provider; // 'gcloud'
 ```
 */
function whatAnOfferDrawsOn({
  args,
  provider,
}: CloudOffer,): QuotaDraw {
  return {
    create: args,
    provider,
  };
}

//endregion One refusal

//region Asking

/**
 Asks every fitting cloud offer, cheapest first, until one makes the machine.

 @param args - create request with its validated needs

 @param ctx - virtual context

 @param exclusions - places that cannot make the request's image

 @param kind - kind of machine the job runs on

 @param name - machine name without mvm's prefix

 @param notAboutRoom - refusals that are not about room, appended to

 @param refusals - every refusal in the order given, appended to

 @param rl - logger

 @param workstationLast - whether this workstation takes the job when no offer does, so nothing is waited for

 @returns the machine, or the kinds of the refusals

 @throws Error when a refusal is of a kind that is not moved to a dearer machine, when a signal interrupted the
 create, or when a refused machine may still stand

 @mutates notAboutRoom - appends the refusals that are not about room

 @mutates refusals - appends every refusal

 @example
 ```ts
 const answer = await createOnACloudOffer({ args, ctx, exclusions, kind, name, notAboutRoom, refusals, rl, workstationLast });
 ```
 */
export async function createOnACloudOffer({
  args,
  ctx,
  exclusions,
  kind,
  name,
  notAboutRoom,
  refusals,
  rl,
  workstationLast,
}: {
  readonly args: VirtualCreateRequest;
  readonly ctx: VirtualContext;
  readonly exclusions: ImageExclusions;
  readonly kind: MachineKind;
  readonly name: string;
  readonly notAboutRoom: string[];
  readonly refusals: string[];
  readonly rl: { readonly info: (message: string,) => void; };
  readonly workstationLast: boolean;
},): Promise<CloudOffersAnswer> {
  /**
   Failure kinds collected per provider, so the all-full notification fires only
   when every offer of every provider refused for capacity or full quota.
   */
  const kinds: RefusalKinds = {
    aws: [],
    beam: [],
    gcloud: [],
  };
  /**
   Every fitting offer, cheapest first.
   */
  const plan = await gatherCloudOffers({
    args,
    ctx,
    exclusions,
    listingFailed: function noteRefusal({
      provider,
      reason,
    },) {
      /**
       What the listing refused with.
       */
      const failure = `${
        (provider === 'gcloud')
          ? 'Google Cloud'
          : (provider === 'aws' ? 'AWS' : 'Cloud Run')
      } offer listing failed: ${reason}`;
      if (provider === 'aws') {
        rl.info(`leaving AWS out of this create: ${failure}`,);
        return;
      }
      refusals.push(failure,);
      notAboutRoom.push(failure,);
    },
  },);
  for (const text of plan.notes)
    rl.info(text,);
  /**
   Offers still to ask, and the first one a quota refused that the caller allowed
   to wait for room.
   */
  const asks: {
    open: readonly CloudOffer[];
    waitAt?: CloudOffer;
  } = { open: plan.offers, };
  for (;;) {
    /**
     Whether no offer is left to ask, so the allowed wait is spent now.
     */
    const waitsNow = asks.open
      .length
      === 0;
    /**
     The offer asked now.
     */
    const offer = waitsNow ? asks.waitAt : asks.open[0];
    if (offer === undefined)
      break;
    /**
     The offers behind it.
     */
    const behind = asks.open
      .slice(1,);
    /**
     Whether the caller allowed this offer a wait it is not given yet.
     */
    const waitHeldBack = (!waitsNow) && (!workstationLast)
      && ((offer.args
        .quotaWaitSeconds
        ?? 0) > 0);
    if (waitsNow)
      delete asks.waitAt;
    /**
     Provider this offer would make the machine on.
     */
    const { provider, } = offer;
    /**
     What this priced offer's provider attempt answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- offers are asked one at a time, stopping at the first that answers
    const attempt = await tryProvider({
      // Nobody waits at one place while another may have room, and a job this workstation was passed over for has it to fall back on.
      args: (workstationLast || waitHeldBack)
        ? {
          ...offer.args,
          quotaWaitSeconds: 0,
        }
        : offer.args,
      ctx,
      name,
      provider,
      rl,
    },);
    if (attempt.kind === 'created') {
      /**
       The line naming the price, region and read date of the chosen offer.
       */
      const line = offerPriceLine(offer,);
      /**
       What is different for a job a container could have run.
       */
      const different = machineInsteadOfContainerLines({
        kind,
        offer,
      },);
      // Said here too, because a run prints no notes of the machine it makes.
      for (const text of [
        line,
        ...different,
      ])
        rl.info(text,);
      return {
        kind: 'made',
        made: {
          ...attempt.made,
          notes: [
            ...(attempt.made
              .notes
              ?? []),
            ...plan.notes,
            line,
            ...different,
          ],
        },
      };
    }
    /**
     What the provider refused with, in words a person reads.
     */
    const reason = caughtValueText(attempt.error,);
    /**
     Kind of refusal this offer ended with.
     */
    const failureKind = kindOfRefusal({
      error: attempt.error,
      provider,
    },);
    /**
     Whether the refusal said another caller holds the name.
     */
    const nameTaken = failureKind === 'name-taken';
    /**
     The listing check after the failed offer.
     */
    // oxlint-disable-next-line no-await-in-loop -- one refused machine is confirmed gone before the next offer is asked
    const cleanup = await discardFailedAttempt({
      ctx,
      name,
      nameTaken,
      placedBy: offer.args,
      provider,
    },);
    if (!cleanup.gone) {
      throw new Error(
        `creating ${name} failed on ${providerLabel(provider,)}: ${reason}. ${
          attemptMayStandSentence({
            failure: cleanup.failure,
            name,
            provider,
          },)
        }`,
      );
    }
    if (nameTaken) {
      throw new Error(
        `creating ${name} failed on ${providerLabel(provider,)}: ${reason}; no machine was removed because the name belongs to another caller`,
      );
    }
    refusals.push(`${providerWords(provider,)} ${offer.description}: ${reason}`,);
    if (isNotAboutRoom(failureKind,))
      notAboutRoom.push(`${providerWords(provider,)} ${offer.description}: ${reason}`,);
    if ((provider === 'beam') || (provider === 'beam-container'))
      kinds.beam
        .push(failureKind,);
    else if (provider === 'aws')
      kinds.aws
        .push(failureKind,);
    else
      kinds.gcloud
        .push(failureKind,);
    // Whoever interrupted the create wants the machine nowhere else, this workstation included.
    if (failureKind === 'interrupted')
      throw new Error(`creating ${name} was interrupted on ${providerLabel(provider,)}: ${reason}`,);
    if (!movesToNextOffer(failureKind,)) {
      if (workstationLast) {
        rl.info(`${offer.description} was refused (${failureKind}): ${reason}; no dearer machine is asked`,);
        break;
      }
      throw new Error(
        `creating ${name} failed on ${providerLabel(provider,)}: ${reason}; this ${failureKind} refusal is not a capacity, quota or outage refusal, so it was not moved to a dearer machine`,
      );
    }
    /**
     How far the quota that refused reaches.
     */
    const reach = quotaReachOf({
      error: attempt.error,
      provider,
    },);
    asks.open = offersLeftOpen({
      drawOf: whatAnOfferDrawsOn,
      reach,
      refused: offer,
      rest: behind,
    },);
    if (waitHeldBack && (reach !== 'none'))
      asks.waitAt ??= offer;
    rl.info(
      `${offer.description} was refused (${failureKind}); trying the next price up`,
    );
  }
  return {
    kind: 'refused',
    kinds,
    notes: plan.notes,
  };
}

//endregion Asking
