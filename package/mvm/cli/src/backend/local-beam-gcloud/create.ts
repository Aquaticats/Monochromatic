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
import {
  kindOfBeamCreateFailure,
  type BeamCreateFailureKind,
} from '../beam/failure.ts';
import type { GcloudPricedOffer, } from '../gcloud/create-offers.ts';
import {
  kindOfGcloudCreateFailure,
  type GcloudCreateFailureKind,
} from '../gcloud/failure.ts';
import {
  NO_PROVIDER_RECORD,
  type ProviderRecord,
} from '../provider-records.ts';
import { localDateString, } from '../price-lists/price-list-types.ts';
import {
  allProvidersFull,
  tellOwnerAllFull,
} from './create-all-full.ts';
import { runLocalStep, } from './create-local-step.ts';
import {
  localPriceLine,
  offerPriceLine,
  planCloudOffers,
} from './create-offers.ts';
import {
  tryProvider,
  type VirtualCreateRequest,
} from './create-attempt.ts';
import {
  attemptMayStandSentence,
  discardFailedAttempt,
  listAllProviders,
  listProvider,
  localOnlyReason,
  markReady,
  matchesOfName,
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

/**
 What kind of failure one cloud offer ended with.
 */
type OfferFailureKind = BeamCreateFailureKind | GcloudCreateFailureKind;

/**
 Whether one cloud offer's refusal says the provider had no room for it.

 @param kind - failure kind of one offer

 @returns whether the refusal is a capacity or full-quota refusal

 @example
 ```ts
 isCapacityKind('capacity'); // true
 isCapacityKind('name-taken'); // false
 ```
 */
function isCapacityKind(kind: OfferFailureKind,): boolean {
  return (kind === 'capacity') || (kind === 'account-quota')
    || (kind === 'quota');
}

/**
 Whether one cloud offer's refusal may move the create to the next price up.

 @param kind - failure kind of one offer

 @returns whether the next priced offer is tried

 @example
 ```ts
 movesToNextOffer('quota'); // true
 movesToNextOffer('name-taken'); // false
 ```
 */
function movesToNextOffer(kind: OfferFailureKind,): boolean {
  return isCapacityKind(kind,) || (kind === 'outage')
    || (kind === 'shared-size');
}

//endregion Failure kinds

//region Create over the chain

/**
 Creates a machine through the chain: this workstation first while the `LXO`
 threshold admits it, then every fitting Beam and Google Cloud machine offer in
 hourly price order.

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
   Record an earlier operation left, held in one mutable object so reconciliation
   needs no function-root `let`.
   */
  const state: { record: ProviderRecord | typeof NO_PROVIDER_RECORD; } = {
    record: await ctx.records
      .read(name,),
  };
  if ((state.record !== NO_PROVIDER_RECORD) && (state.record
    .state
    === 'creating')) {
    /**
     The creating record an earlier create left.
     */
    const existing = state.record;
    if (await ctx.records
      .ownerIsAlive(existing,)) {
      throw new Error(
        `the create of ${VM_PREFIX}${name} is still in progress in process ${String(existing.pid,)}; wait for that create to finish before creating it again`,
      );
    }
    /**
     Listing of the provider the crashed attempt chose.
     */
    const recordedListing = await listProvider({
      backend: ctx.providers[existing.provider],
      provider: existing.provider,
    },);
    if (recordedListing.failure !== '') {
      throw new Error(
        `the earlier create of ${VM_PREFIX}${name} was interrupted, and ${providerLabel(existing.provider,)}'s listing could not be read to say whether it left a machine: ${recordedListing.failure}`,
      );
    }
    /**
     Whether the provider still holds the machine the crashed create made.
     */
    const exists = recordedListing.machines
      .some(function same(vm,) {
        return vm.name === name;
      },);
    if (exists) {
      /**
       Record marked ready for the adopted machine.
       */
      const ready = await markReady({
        ctx,
        creating: existing,
        providerName: existing.providerName ?? `${VM_PREFIX}${name}`,
      },);
      /**
       Human label of the provider holding it.
       */
      const label = providerLabel(ready.provider,);
      rl.info(`adopted ${VM_PREFIX}${name} already standing on the ${label} provider`,);
      return {
        notes: [`mvm: ${VM_PREFIX}${name} was already made on the ${label} provider; this create adopted it`],
        provider: ready.provider,
        ...(ready.providerName === undefined ? {} : { providerName: ready.providerName, }),
        ...(ready.project === undefined ? {} : { project: ready.project, }),
        sizeLine: `adopted existing machine ${VM_PREFIX}${name} on the ${label} provider`,
        ...(ready.zone === undefined ? {} : { zone: ready.zone, }),
      };
    }
    await ctx.records
      .remove(name,);
    state.record = NO_PROVIDER_RECORD;
  }
  /**
   Listings of all three providers, which decide whether the name is held.
   */
  const listings = await listAllProviders(ctx.providers,);
  /**
   Joined failure sentences of any listing that could not be read.
   */
  const failures = listings
    .filter(function failed(listing,) {
      return listing.failure !== '';
    },)
    .map(function one(listing,) {
      return `${providerLabel(listing.provider,)} listing failed: ${listing.failure}`;
    },)
    .join('; ',);
  if (failures !== '') {
    throw new Error(
      `could not check whether ${name} is free on local, Beam and Google Cloud: ${failures}`,
    );
  }
  /**
   Matches of the name across the three providers.
   */
  const matches = matchesOfName({
    listings,
    name,
  },);
  if (matches.length > 0) {
    /**
     Distinct provider labels holding the name.
     */
    const holders = [...new Set(matches.map(function label(match,) {
      return providerLabel(match.provider,);
    },),),].join(', ',);
    throw new Error(
      `${VM_PREFIX}${name} is already held on ${holders}; nothing was created. Run \`mvm --backend local-beam-gcloud destroy ${name}\` to end it if it is yours`,
    );
  }
  if (state.record !== NO_PROVIDER_RECORD) {
    await ctx.records
      .remove(name,);
  }
  /**
   Sentences naming why each offer refused, in the order tried.
   */
  const refusals: string[] = [];
  /**
   What the local step answered.
   */
  const local = await runLocalStep({
    args,
    ctx,
    localOnly,
    name,
    refusals,
    rl,
  },);
  if (local.kind === 'made') {
    /**
     The line naming this workstation's zero hourly charge.
     */
    const line = localPriceLine(
      localDateString(ctx.now(),),
    );
    rl.info(line,);
    return {
      ...local.made,
      notes: [
        ...(local.made
          .notes
          ?? []),
        line,
      ],
    };
  }
  /**
   Beam's published tier prices read at this choice.
   */
  const beamPrices = await ctx.readBeamPriceList();
  /**
   Google Cloud's Compute Engine prices read at this choice.
   */
  const gcloudPrices = await ctx.readGcloudPriceList();
  /**
   Google Cloud offers built from its catalogue and price list.
   */
  const gcloudOffers: readonly GcloudPricedOffer[] = await (async function offersOrFailure(): Promise<readonly GcloudPricedOffer[]> {
    try {
      return await ctx.listGcloudOffers({
        args,
        prices: gcloudPrices,
      },);
    }
    catch (error: unknown) {
      refusals.push(`Google Cloud offer listing failed: ${caughtValueText(error,)}`,);
      return [];
    }
  })();
  /**
   Every cloud offer in hourly price order and the named fallback notes.
   */
  const plan = planCloudOffers({
    args,
    beamPrices,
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
    const provider: 'beam' | 'gcloud' = offer.provider;
    /**
     What this priced offer's provider attempt answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- offers are tried one price at a time, stopping at the first that answers
    const attempt = await tryProvider({
      args: offer.args,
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
    const kind: OfferFailureKind = (provider === 'beam')
      ? kindOfBeamCreateFailure(attempt.error,)
      : kindOfGcloudCreateFailure(attempt.error,);
    /**
     Whether the refusal said another caller holds the name.
     */
    const nameTaken = kind === 'name-taken';
    /**
     The listing check after the failed offer.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bounded cleanup before trying the next price or reporting
    const cleanup = await discardFailedAttempt({
      ctx,
      name,
      nameTaken,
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
    refusals.push(`${provider === 'beam' ? 'Beam' : 'Google Cloud'} ${offer.description}: ${reason}`,);
    kinds[provider]
      .push(kind,);
    if (!movesToNextOffer(kind,)) {
      throw new Error(
        `creating ${name} failed on ${providerLabel(provider,)}: ${reason}; this ${kind} refusal is not a capacity, quota or outage refusal, so it was not moved to a dearer machine`,
      );
    }
    rl.info(
      `${offer.description} was refused (${kind}); trying the next price up`,
    );
  }
  /**
   Whether every cloud offer refused for capacity or full quota while this
   workstation also had no room.
   */
  const allFull = allProvidersFull({
    beamKinds: kinds.beam,
    gcloudKinds: kinds.gcloud,
    localCapacityRefusal: local.capacityRefusal,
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
