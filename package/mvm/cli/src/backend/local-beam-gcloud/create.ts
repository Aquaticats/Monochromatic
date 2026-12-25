/**
 The virtual provider's create chain: validate the name, refuse a name already
 held, try this machine when the `LXO` probe admits it, and otherwise order every
 fitting Beam and Google Cloud machine offer by hourly price and make the
 cheapest that answers.

 A capacity or quota refusal moves to the next price up; the all-full
 notification fires only when every cloud offer refused for capacity or quota
 while this workstation also had no room.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { CreatedMachine, } from '../types.ts';
import { kindOfBeamCreateFailure, } from '../beam/failure.ts';
import type { GcloudPricedOffer, } from '../gcloud/create-offers.ts';
import type { CloudRunPricedOffer, } from '../gcloud-run/offers.ts';
import { kindOfGcloudCreateFailure, } from '../gcloud/failure.ts';
import {
  machineKindForNeeds,
  validateVirtualMachineNeeds,
  type MachineKind,
} from '../machine-kind.ts';
import { kindOfContainerRouteFailure, } from '../route-failure.ts';
import { localDateString, } from '../price-lists/price-list-types.ts';
import type { CloudRunPriceListRead, } from '../price-lists/cloudrun-price-list.ts';
import {
  allProvidersFull,
  tellOwnerAllFull,
} from './create-all-full.ts';
import {
  runLocalContainerStep,
  type LocalContainerStepOutcome,
} from './create-container-local-step.ts';
import {
  adoptOrClearCreatingRecord,
  ensureNameIsFree,
  NO_ADOPTED_MACHINE,
} from './create-existing-machine.ts';
import {
  runLocalStep,
  type LocalStepOutcome,
} from './create-local-step.ts';
import {
  localPriceLine,
  offerPriceLine,
} from './create-offer-lines.ts';
import {
  isCapacityKind,
  movesToNextOffer,
  providerWords,
  type OfferFailureKind,
} from './create-failure-kinds.ts';
import { planCloudOffers, } from './create-offers.ts';
import {
  imageExclusions,
  refuseImageNoPlaceMakes,
} from './image-exclusions.ts';
import {
  tryProvider,
  type VirtualCreateRequest,
} from './create-attempt.ts';
import {
  attemptMayStandSentence,
  discardFailedAttempt,
  localOnlyReason,
  providerLabel,
  validateNameAcrossChain,
} from './chain.ts';
import type { VirtualContext, } from './chain-types.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

export type {
  ProviderAttempt,
  VirtualCreateRequest,
} from './create-attempt.ts';

//region Failure kinds

//endregion Failure kinds


//region Create over the chain

/**
 Creates a machine through the chain: this workstation first while the `LXO`
 lines admit the job, then every fitting Beam and Google Cloud machine offer in
 hourly price order, then this workstation however full it is, when it was
 passed over only for its load.

 @param ctx - virtual context

 @param args - create request

 @returns the created machine, naming the provider, price, region and read date

 @throws Error when the name is invalid or held, a local-only request cannot run
 locally, or every machine offer refused

 @example
 ```ts
 const made = await createOverChain({ args: { name: 'dev-01' }, ctx });
 ```
 */
export async function createOverChain({
  args,
  ctx,
}: {
  readonly args: VirtualCreateRequest;
  readonly ctx: VirtualContext;
},): Promise<CreatedMachine> {
  /**
   Requested machine name without mvm's prefix.
   */
  const { name, } = args;
  validateNameAcrossChain(name,);
  /**
   Needs this job declared, validated.
   */
  const needs = validateVirtualMachineNeeds(args.needs ?? [],);
  /**
   Kind the job declared, before local-only requests are considered.
   */
  const declaredKind: MachineKind = machineKindForNeeds(needs,);
  /**
   Logger scoped to this create.
   */
  const rl = tagged({
    tag: createOverChain.name,
    l,
  },);
  /**
   Why this request can run only locally, or empty text.
   */
  const localOnly = await localOnlyReason({
    ...((args.image === undefined) ? {} : { image: args.image, }),
    isLocalCustomTemplate: ctx.isLocalCustomTemplate,
    ...(args.network === undefined ? {} : { network: args.network, }),
    ...(args.screen === undefined ? {} : { screen: args.screen, }),
  },);
  /**
   Machine kind this job runs on: a local-only request is one only a virtual
   machine meets.
   */
  const kind: MachineKind = (localOnly === '') ? declaredKind : 'virtual-machine';
  /**
   Image the request names, or empty text.
   */
  const image = args.image ?? '';
  /**
   Places that cannot make this image, left out before they are asked.
   */
  const exclusions = imageExclusions({
    image,
    providers: ctx.providers,
  },);
  refuseImageNoPlaceMakes({
    exclusions,
    image,
    kind,
    name,
  },);
  /**
   Adopted machine an earlier crashed create left, or the sentinel.
   */
  const adopted = await adoptOrClearCreatingRecord({
    ctx,
    name,
    rl,
  },);
  if (adopted !== NO_ADOPTED_MACHINE)
    return adopted;
  await ensureNameIsFree({
    ctx,
    name,
  },);
  /**
   Sentences naming why each offer refused, in the order tried.
   */
  const refusals: string[] = [];
  /**
   Those of them that are not about room, such as a bad configuration, which the
   person is told of even when the job then runs on this workstation.
   */
  const notAboutRoom: string[] = [];
  /**
   Runs the local step of the needed kind.

   @param whateverTheLoad - whether no other place took the job

   @returns what the step answered
   */
  async function tryHere(whateverTheLoad: boolean,): Promise<LocalStepOutcome | LocalContainerStepOutcome> {
    /**
     What both kinds of step are given.
     */
    const step = {
      args: {
        ...args,
        needs,
      },
      ctx,
      exclusions,
      name,
      refusals,
      rl,
      whateverTheLoad,
    };
    return (kind === 'container')
      ? await runLocalContainerStep(step,)
      : await runLocalStep({
        ...step,
        localOnly,
      },);
  }
  /**
   Answers a machine this workstation made, with the line naming its zero hourly
   charge.

   @param made - what the local create answered

   @returns the created machine
   */
  function madeHere(made: CreatedMachine,): CreatedMachine {
    /**
     The line naming this workstation's zero hourly charge.
     */
    const line = localPriceLine({
      kind,
      pricedOn: localDateString(ctx.now(),),
    },);
    rl.info(line,);
    return {
      ...made,
      notes: [
        ...(made.notes
          ?? []),
        line,
      ],
    };
  }
  /**
   What the local step of the needed kind answered.
   */
  const local = await tryHere(false,);
  if (local.kind === 'made')
    return madeHere(local.made,);
  /**
   Beam's published tier prices read at this choice.
   */
  const beamPrices = await ctx.readBeamPriceList();
  /**
   Google Cloud's Compute Engine prices read at this choice, for virtual machines only.
   */
  const gcloudPrices = (kind === 'virtual-machine')
    ? await ctx.readGcloudPriceList()
    : {
      reason: 'a container job uses no Compute Engine offer',
      status: 'unavailable' as const,
    };
  /**
   Cloud Run's job prices read at this choice, for containers only.
   */
  const cloudRunPrices: CloudRunPriceListRead = (kind === 'container')
    ? await ctx.readCloudRunPriceList()
    : {
      reason: 'a virtual machine job uses no Cloud Run offer',
      status: 'unavailable' as const,
    };
  /**
   Google Cloud offers built from its catalogue and price list.
   */
  const gcloudOffers: readonly GcloudPricedOffer[] = ((kind === 'container') || exclusions.has('gcloud',))
    ? []
    : await (async function offersOrFailure(): Promise<readonly GcloudPricedOffer[]> {
      try {
        return await ctx.listGcloudOffers({
          args,
          prices: gcloudPrices,
        },);
      }
      catch (error: unknown) {
        /**
         What the listing refused with.
         */
        const failure = `Google Cloud offer listing failed: ${caughtValueText(error,)}`;
        refusals.push(failure,);
        notAboutRoom.push(failure,);
        return [];
      }
    })();
  /**
   Cloud Run offers built from its price list.
   */
  const cloudRunOffers: readonly CloudRunPricedOffer[] = ((kind === 'container') && (!exclusions.has('gcloud-run',)))
    ? await (async function runOffersOrFailure(): Promise<readonly CloudRunPricedOffer[]> {
      try {
        return await ctx.listCloudRunOffers({
          args: {
            ...args,
            needs,
          },
          prices: cloudRunPrices,
        },);
      }
      catch (error: unknown) {
        /**
         What the listing refused with.
         */
        const failure = `Cloud Run offer listing failed: ${caughtValueText(error,)}`;
        refusals.push(failure,);
        notAboutRoom.push(failure,);
        return [];
      }
    })()
    : [];
  /**
   Every cloud offer in hourly price order and the named fallback notes.
   */
  const plan = planCloudOffers({
    args: {
      ...args,
      needs,
    },
    beamPrices,
    cloudRunOffers,
    cloudRunPrices,
    exclusions,
    gcloudOffers,
    gcloudPrices,
  },);
  for (const note of plan.notes) {
    rl.info(note,);
  }
  /**
   Failure kinds collected per provider, so the all-full notification fires only
   when every offer of every provider refused for capacity or full quota.
   */
  const kinds: {
    readonly beam: OfferFailureKind[];
    readonly gcloud: OfferFailureKind[];
  } = {
    beam: [],
    gcloud: [],
  };
  for (const offer of plan.offers) {
    /**
     Provider this offer would make the machine on.
     */
    const { provider, } = offer;
    /**
     What this priced offer's provider attempt answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- offers are tried one price at a time, stopping at the first that answers
    const attempt = await tryProvider({
      // A job this workstation was passed over for still has it to fall back on, so no place is waited for.
      args: local.passedOverForLoad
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
      rl.info(line,);
      return {
        ...attempt.made,
        notes: [
          ...(attempt.made
            .notes
            ?? []),
          ...plan.notes,
          line,
        ],
      };
    }
    /**
     What the provider refused with, in words a person reads.
     */
    const reason = caughtValueText(attempt.error,);
    /**
     Kind of refusal this offer ended with.
     */
    const failureKind: OfferFailureKind = (provider === 'beam')
      ? kindOfBeamCreateFailure(attempt.error,)
      : (provider === 'gcloud')
        ? kindOfGcloudCreateFailure(attempt.error,)
        : kindOfContainerRouteFailure(attempt.error,);
    /**
     Whether the refusal said another caller holds the name.
     */
    const nameTaken = failureKind === 'name-taken';
    /**
     The listing check after the failed offer.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bounded cleanup before trying the next price or reporting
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
    if ((!isCapacityKind(failureKind,)) && (failureKind !== 'shared-size'))
      notAboutRoom.push(`${providerWords(provider,)} ${offer.description}: ${reason}`,);
    if ((provider === 'beam') || (provider === 'beam-container'))
      kinds.beam
        .push(failureKind,);
    else
      kinds.gcloud
        .push(failureKind,);
    if (!movesToNextOffer(failureKind,)) {
      if (local.passedOverForLoad) {
        rl.info(`${offer.description} was refused (${failureKind}): ${reason}; no dearer machine is asked`,);
        break;
      }
      throw new Error(
        `creating ${name} failed on ${providerLabel(provider,)}: ${reason}; this ${failureKind} refusal is not a capacity, quota or outage refusal, so it was not moved to a dearer machine`,
      );
    }
    rl.info(
      `${offer.description} was refused (${failureKind}); trying the next price up`,
    );
  }
  /**
   What the local step came to in the end: a machine passed over only for its
   load takes the job now that no other place did.
   */
  const last = local.passedOverForLoad
    ? await (async function hereAfterAll(): Promise<LocalStepOutcome | LocalContainerStepOutcome> {
      try {
        return await tryHere(true,);
      }
      catch (error: unknown) {
        throw new Error(
          `creating ${name} failed: every other place refused: ${refusals.join('; ',)}; then this workstation: ${caughtValueText(error,)}`,
          { cause: error, },
        );
      }
    })()
    : local;
  if (last.kind === 'made') {
    /**
     The machine made here after every other place.
     */
    const here = madeHere(last.made,);
    if (notAboutRoom.length === 0)
      return here;
    /**
     The line telling the person what to look at.
     */
    const told = `mvm: a cloud refused for a reason that is not room: ${notAboutRoom.join('; ',)}`;
    rl.info(told,);
    return {
      ...here,
      notes: [
        ...(here.notes
          ?? []),
        told,
      ],
    };
  }
  /**
   Whether every cloud offer refused for capacity or full quota while this
   workstation also had no room.
   */
  const allFull = allProvidersFull({
    beamKinds: kinds.beam,
    gcloudKinds: kinds.gcloud,
    localCapacityRefusal: last.capacityRefusal,
  },);
  /**
   The line written for the owner, empty unless every provider was full.
   */
  const noteLine = allFull
    ? await tellOwnerAllFull({
      ctx,
      name,
      refusals,
    },)
    : '';
  /**
   Joined named fallback notes, empty when both price lists were current.
   */
  const fallbackNote = (plan.notes
    .length
    === 0) ? '' : ` ${plan.notes
      .join(' ')}`;
  throw new Error(
    `creating ${name} failed: every machine offer refused: ${refusals.length === 0 ? 'no machine offer was available' : refusals.join('; ',)}${fallbackNote}${
      (noteLine === '') ? '' : ` ${noteLine}`
    }`,
  );
}

//endregion Create over the chain
