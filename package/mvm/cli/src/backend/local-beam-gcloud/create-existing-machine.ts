/**
 What a create does before asking a provider: adopt or clear a crashed create's
 record, and refuse a name another provider already holds.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  NO_PROVIDER_RECORD,
} from '../provider-records.ts';
import {
  listAllProviders,
  listProvider,
  matchesOfName
} from './chain-listings.ts';
import { markReady, } from './chain-records.ts';
import {
  providerLabel,
  type VirtualContext,
} from './chain-types.ts';
import { removeRecordsWithoutAMachine, } from './leftover-records.ts';

//region Sentinels

/**
 Returned when an earlier creating record left no machine to adopt.
 */
export const NO_ADOPTED_MACHINE: unique symbol = Symbol('returned when no earlier creating record was adopted',);

//endregion Sentinels

//region Earlier creating record

/**
 Reads a name's earlier creating record: refuses while its owner is alive,
 adopts a machine it left standing, and removes a record whose create left none.

 @param ctx - virtual context

 @param name - machine name without mvm's prefix

 @param rl - logger

 @returns the adopted machine, or {@link NO_ADOPTED_MACHINE}

 @throws Error when a live create owns the name, or a listing cannot say whether a machine stands

 @example
 ```ts
 const adopted = await adoptOrClearCreatingRecord({ ctx, name: 'dev-01', rl });
 ```
 */
export async function adoptOrClearCreatingRecord({
  ctx,
  name,
  rl,
}: {
  readonly ctx: VirtualContext;
  readonly name: string;
  readonly rl: { readonly info: (message: string,) => void; };
},): Promise<CreatedMachine | typeof NO_ADOPTED_MACHINE> {
  /**
   Record the name has now.
   */
  const record = await ctx.records
    .read(name,);
  if ((record === NO_PROVIDER_RECORD) || (record.state !== 'creating'))
    return NO_ADOPTED_MACHINE;
  if (await ctx.records
    .ownerIsAlive(record,)) {
    throw new Error(
      `the create of ${VM_PREFIX}${name} is still in progress in process ${String(record.pid,)}; wait for that create to finish before creating it again`,
    );
  }
  /**
   Listing of the provider the crashed attempt chose.
   */
  const recordedListing = await listProvider({
    backend: ctx.providers[record.provider],
    provider: record.provider,
  },);
  if (recordedListing.failure !== '') {
    throw new Error(
      `the earlier create of ${VM_PREFIX}${name} was interrupted, and ${providerLabel(record.provider,)}'s listing could not be read to say whether it left a machine: ${recordedListing.failure}`,
    );
  }
  /**
   Whether the provider still holds the machine the crashed create made.
   */
  const exists = recordedListing.machines
    .some(function same(vm,) {
      return vm.name === name;
    },);
  if (!exists) {
    await ctx.records
      .remove(name,);
    return NO_ADOPTED_MACHINE;
  }
  /**
   Record marked ready for the adopted machine.
   */
  const ready = await markReady({
    ctx,
    creating: record,
    providerName: record.providerName ?? `${VM_PREFIX}${name}`,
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

//endregion Earlier creating record

//region Name check

/**
 Refuses a name any provider of the chain already holds and removes a stale
 record of a name no provider holds.

 @param ctx - virtual context

 @param name - machine name without mvm's prefix

 @throws Error when a provider listing fails or another machine holds the name

 @example
 ```ts
 await ensureNameIsFree({ ctx, name: 'dev-01' });
 ```
 */
export async function ensureNameIsFree({
  ctx,
  name,
}: {
  readonly ctx: VirtualContext;
  readonly name: string;
},): Promise<void> {
  /**
   Records that stood before the listing began, the only ones this create can prove are leftovers.
   */
  const before = await ctx.records
    .list();
  /**
   Listings of every provider, which decide whether the name is held.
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
  await removeRecordsWithoutAMachine({
    before,
    ctx,
    listings,
  },);
  /**
   Matches of the name across the providers.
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
  /**
   Record the name still carries, when one does.
   */
  const record = await ctx.records
    .read(name,);
  if ((record !== NO_PROVIDER_RECORD) && (record.state !== 'creating'))
    await ctx.records
      .remove(name,);
}

//endregion Name check
