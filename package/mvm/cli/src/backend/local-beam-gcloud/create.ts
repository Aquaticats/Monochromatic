/**
 The virtual provider's create chain: validate the name, refuse a name already
 held, try this machine when the `LXO` probe admits it, then Beam with a zero
 quota wait, then Google Cloud with the caller's quota wait.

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
import {
  kindOfGcloudCreateFailure,
} from '../gcloud/failure.ts';
import {
  NO_PROVIDER_RECORD,
  type ProviderRecord,
} from '../provider-records.ts';
import {
  allProvidersFull,
  tellOwnerAllFull,
} from './create-all-full.ts';
import { runLocalStep, } from './create-local-step.ts';
import {
  tryProvider,
  type VirtualCreateRequest,
} from './create-attempt.ts';
import {
  attemptMayStandSentence,
  discardFailedAttempt,
  isLocalCapacityFailure,
  listAllProviders,
  listProvider,
  localOnlyReason,
  markReady,
  matchesOfName,
  providerLabel,
  thresholdRefusalReason,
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
 Creates a machine through the chain this machine, then Beam, then Google Cloud.

 @param ctx - virtual context

 @param args - create request

 @returns the created machine, naming the provider that made it

 @throws Error when the name is invalid or held, a local-only request cannot run
 locally, or every provider that could take it refused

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
   Sentences naming why each provider refused, in the order tried.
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
  if (local.kind === 'made')
    return local.made;
  /**
   What the Beam create answered, with a zero quota wait so an account quota
   refusal overflows at once.
   */
  const beamAttempt = await tryProvider({
    args: {
      ...args,
      quotaWaitSeconds: 0,
    },
    ctx,
    name,
    provider: 'beam',
    rl,
  },);
  if (beamAttempt.kind === 'created')
    return beamAttempt.made;
  /**
   Why Beam refused.
   */
  const beamReason = caughtValueText(beamAttempt.error,);
  /**
   Kind of Beam refusal.
   */
  const beamKind: BeamCreateFailureKind = kindOfBeamCreateFailure(beamAttempt.error,);
  /**
   Whether Beam said another caller holds the name.
   */
  const beamNameTaken = beamKind === 'name-taken';
  /**
   The listing check after the failed Beam create.
   */
  const beamCleanup = await discardFailedAttempt({
    ctx,
    name,
    nameTaken: beamNameTaken,
    provider: 'beam',
  },);
  if (!beamCleanup.gone) {
    throw new Error(
      `creating ${name} failed on ${providerLabel('beam',)}: ${beamReason}. ${
        attemptMayStandSentence({
          failure: beamCleanup.failure,
          name,
          provider: 'beam',
        },)
      }`,
    );
  }
  if (beamNameTaken) {
    throw new Error(
      `creating ${name} failed on ${providerLabel('beam',)}: ${beamReason}; no machine was removed because the name belongs to another caller`,
    );
  }
  /**
   Whether this Beam failure is a capacity, account-quota or outage refusal.
   */
  const beamOverflow = (beamKind === 'capacity')
    || (beamKind === 'account-quota')
    || (beamKind === 'outage');
  if (!beamOverflow) {
    throw new Error(
      `creating ${name} failed on ${providerLabel('beam',)}: ${beamReason}; this ${beamKind} refusal is not a capacity, account-quota or outage refusal, so it was not moved to Google Cloud`,
    );
  }
  refusals.push(`Beam: ${beamReason}`,);
  rl.info(`Beam did not take ${VM_PREFIX}${name} (${beamKind}); trying Google Cloud next`,);
  /**
   What the Google Cloud create answered.
   */
  const gcloudAttempt = await tryProvider({
    args,
    ctx,
    name,
    provider: 'gcloud',
    rl,
  },);
  if (gcloudAttempt.kind === 'created')
    return gcloudAttempt.made;
  /**
   Why Google Cloud refused.
   */
  const gcloudReason = caughtValueText(gcloudAttempt.error,);
  /**
   Kind of Google Cloud refusal.
   */
  const gcloudKind = kindOfGcloudCreateFailure(gcloudAttempt.error,);
  /**
   Whether Google Cloud said another caller holds the name.
   */
  const gcloudNameTaken = gcloudKind === 'name-taken';
  /**
   The listing check after the failed Google Cloud create.
   */
  const gcloudCleanup = await discardFailedAttempt({
    ctx,
    name,
    nameTaken: gcloudNameTaken,
    provider: 'gcloud',
  },);
  if (!gcloudCleanup.gone) {
    throw new Error(
      `creating ${name} failed on ${providerLabel('gcloud',)}: ${gcloudReason}. ${
        attemptMayStandSentence({
          failure: gcloudCleanup.failure,
          name,
          provider: 'gcloud',
        },)
      }`,
    );
  }
  refusals.push(`Google Cloud: ${gcloudReason}`,);
  if (gcloudNameTaken) {
    throw new Error(
      `creating ${name} failed on ${providerLabel('gcloud',)}: ${gcloudReason}; no machine was removed because the name belongs to another caller`,
    );
  }
  /**
   Whether local, Beam and Google Cloud all refused for want of room.
   */
  const allFull = allProvidersFull({
    beamKind,
    gcloudKind,
    localCapacityRefusal: local.capacityRefusal,
  },);
  /**
   The line written for the owner, empty unless all three were full.
   */
  const noteLine = allFull
    ? await tellOwnerAllFull({
      ctx,
      name,
      refusals,
    },)
    : '';
  throw new Error(
    `creating ${name} failed: every provider that could run it refused: ${refusals.join('; ',)}${
      (noteLine === '') ? '' : ` ${noteLine}`
    }`,
  );
}

//endregion Create over the chain
