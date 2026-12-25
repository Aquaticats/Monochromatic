/**
 The virtual provider's create chain: validate the name, refuse a name already
 held, try this machine when the `LXO` probe admits it, and otherwise ask the
 fitting cloud offers, cheapest first (`offers-worth-their-price.ts`), until one
 answers. This machine takes the job last when only its load passed it over.

 A capacity or quota refusal moves to the next offer that draws on another quota,
 and a wait the caller allowed is spent only when no offer is left; the all-full
 notification fires only when every cloud offer refused for capacity or quota
 while this workstation also had no room.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { CreatedMachine, } from '../types.ts';
import { kindOfAwsCreateFailure, } from '../aws/refusal-kinds.ts';
import { kindOfBeamCreateFailure, } from '../beam/failure.ts';
import { kindOfGcloudCreateFailure, } from '../gcloud/failure.ts';
import {
  machineKindForNeeds,
  validateVirtualMachineNeeds,
  type MachineKind,
} from '../machine-kind.ts';
import { kindOfContainerRouteFailure, } from '../route-failure.ts';
import {
  allProvidersFull,
  tellOwnerAllFull,
} from './create-all-full.ts';
import {
  adoptOrClearCreatingRecord,
  ensureNameIsFree,
  NO_ADOPTED_MACHINE,
} from './create-existing-machine.ts';
import {
  machineInsteadOfContainerLines,
  offerPriceLine,
} from './create-offer-lines.ts';
import {
  isNotAboutRoom,
  movesToNextOffer,
  providerWords,
  type OfferFailureKind,
} from './create-failure-kinds.ts';
import { stepsOnThisWorkstation, } from './create-this-workstation.ts';
import {
  askOrder,
  type WorkstationStanding,
} from './creation-order.ts';
import { gatherCloudOffers, } from './gather-offers.ts';
import {
  imageExclusions,
  refuseImageNoPlaceMakes,
} from './image-exclusions.ts';
import {
  offersLeftOpen,
  quotaReachOf,
} from './offers-a-full-quota-leaves-open.ts';
import type { CloudOffer, } from './cloud-offer.ts';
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

//region Create over the chain

/**
 Creates a machine through the chain: this workstation first while the `LXO`
 lines admit the job, then every fitting cloud offer, cheapest first, then this
 workstation however full it is, when it was passed over only for its load.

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
    kind,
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
   What this workstation can be asked to do for this create.
   */
  const workstation = stepsOnThisWorkstation({
    args: {
      ...args,
      needs,
    },
    ctx,
    exclusions,
    kind,
    localOnly,
    name,
    notAboutRoom,
    refusals,
    rl,
  },);
  /**
   What the local step of the needed kind answered.
   */
  const local = await workstation.beforeEveryOtherPlace();
  if (local.kind === 'made')
    return workstation.madeHere(local.made,);
  /**
   Where this workstation stands for the rest of the asks: last when only its
   load passed it over, never when it cannot be asked again.
   */
  const standing: WorkstationStanding = local.passedOverForLoad ? 'last' : 'never';
  /**
   Places this job is still asked of, in the order the chain asks them.
   */
  const order = askOrder({ standing, },);
  /**
   Whether this workstation is the last place asked.
   */
  const workstationLast = order.at(-1,) === 'this-workstation';
  /**
   Fallback notes of the price lists the offers were read from.
   */
  const notes: string[] = [];
  /**
   Failure kinds collected per provider, so the all-full notification fires only
   when every offer of every provider refused for capacity or full quota.
   */
  const kinds: {
    readonly aws: OfferFailureKind[];
    readonly beam: OfferFailureKind[];
    readonly gcloud: OfferFailureKind[];
  } = {
    aws: [],
    beam: [],
    gcloud: [],
  };
  /**
   Every fitting offer, cheapest first.
   */
  const plan = await gatherCloudOffers({
    args: {
      ...args,
      needs,
    },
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
  for (const text of plan.notes) {
    notes.push(text,);
    rl.info(text,);
  }
  /**
   Offers still to ask, and the first one a quota refused that the caller allowed
   to wait for room.
   */
  const line: {
    open: readonly CloudOffer[];
    waitAt?: CloudOffer;
  } = { open: plan.offers, };
  for (;;) {
    /**
     Whether no offer is left to ask, so the allowed wait is spent now.
     */
    const waitsNow = line.open
      .length
      === 0;
    /**
     The offer asked now.
     */
    const offer = waitsNow ? line.waitAt : line.open[0];
    if (offer === undefined)
      break;
    /**
     The offers behind it.
     */
    const behind = line.open
      .slice(1,);
    /**
     Whether the caller allowed this offer a wait it is not given yet.
     */
    const waitHeldBack = (!waitsNow) && (!workstationLast)
      && ((offer.args
        .quotaWaitSeconds
        ?? 0) > 0);
    if (waitsNow)
      delete line.waitAt;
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
      rl.info(line,);
      return {
        ...attempt.made,
        notes: [
          ...(attempt.made
            .notes
            ?? []),
          ...notes,
          line,
          ...machineInsteadOfContainerLines({
            kind,
            offer,
          },),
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
        : (provider === 'aws')
          ? kindOfAwsCreateFailure(attempt.error,)
          : kindOfContainerRouteFailure(attempt.error,);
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
    line.open = offersLeftOpen<CloudOffer>({
      drawOf: function ofAnOffer(other,) {
        return {
          create: other.args,
          provider: other.provider,
        };
      },
      reach,
      refused: offer,
      rest: behind,
    },);
    if (waitHeldBack && (reach !== 'none'))
      line.waitAt ??= offer;
    rl.info(
      `${offer.description} was refused (${failureKind}); trying the next price up`,
    );
  }
  /**
   What the local step came to in the end: a machine passed over only for its
   load takes the job now that no other place did.
   */
  const last = workstationLast ? await workstation.afterEveryOtherPlace() : local;
  if (last.kind === 'made')
    return workstation.madeHere(last.made,);
  /**
   Whether every cloud offer refused for capacity or full quota while this
   workstation also had no room.
   */
  const allFull = allProvidersFull({
    awsKinds: kinds.aws,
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
  const fallbackNote = (notes.length === 0) ? '' : ` ${notes.join(' ')}`;
  throw new Error(
    `creating ${name} failed: every machine offer refused: ${refusals.length === 0 ? 'no machine offer was available' : refusals.join('; ',)}${fallbackNote}${
      (noteLine === '') ? '' : ` ${noteLine}`
    }`,
  );
}

//endregion Create over the chain
