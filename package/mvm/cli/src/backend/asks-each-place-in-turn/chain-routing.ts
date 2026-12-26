/**
 Follow-up routing of the virtual provider: the record, a crashed create's
 reconciliation, and adoption of a machine with no record.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import {
  isChainPlaceName,
  NO_PROVIDER_RECORD,
  type ProviderRecord,
} from '../provider-records.ts';
import {
  asSeen,
  blockingFailuresSentence,
  listAllProviders,
  listProvider,
  listsName,
  listingFailuresSentence,
  matchesOfName,
} from './chain-listings.ts';
import {
  markReady,
  newRecord,
} from './chain-records.ts';
import {
  backendAt,
  everyPlaceAutoAsks,
  providerLabel,
  validateNameAcrossChain,
  type RoutedMachine,
  type VirtualContext,
} from './chain-types.ts';

/**
 Resolves which provider holds a machine for a follow-up call, adopting a
 machine with no record and reconciling a crashed create.

 @param ctx - virtual context

 @param name - machine name without mvm's prefix

 @param operation - operation name used in refusals

 @returns the provider record and backend that reaches the machine

 @throws Error when the name is held on more than one provider, a listing
 fails, a create is still in progress, or no machine exists

 @example
 ```ts
 const routed = await routeFollowUp({ ctx, name: 'dev-01', operation: 'exec' });
 ```
 */
export async function routeFollowUp({
  ctx,
  name,
  operation,
}: {
  readonly ctx: VirtualContext;
  readonly name: string;
  readonly operation: string;
},): Promise<RoutedMachine> {
  validateNameAcrossChain(name,);
  /**
   Record the machine has, held in one mutable object so each reconciliation
   step replaces it without a function-root `let`.
   */
  const state: { record: ProviderRecord | typeof NO_PROVIDER_RECORD; } = {
    record: await ctx.records
      .read(name,),
  };
  if ((state.record !== NO_PROVIDER_RECORD) && (state.record
    .state
    === 'creating')) {
    /**
     The creating record.
     */
    const creating = state.record;
    /**
     Provider the record names, when the chain reaches it.
     */
    const creatingProvider = creating.provider;
    if (!isChainPlaceName(creatingProvider,))
      throw new Error(
        `the provider record of ${VM_PREFIX}${name} names ${creatingProvider}, which the auto provider does not reach; use \`mvm --backend ${creatingProvider}\``,
      );
    /**
     Backend the creating record names.
     */
    const creatingBackend = backendAt({
      place: creatingProvider,
      providers: ctx.providers,
    },);
    if (creatingBackend === undefined)
      throw new Error(`the auto provider does not hold the ${creatingProvider} backend for ${VM_PREFIX}${name}`,);
    if (await ctx.records
      .ownerIsAlive(creating,)) {
      throw new Error(
        `the create of ${VM_PREFIX}${name} is still in progress in process ${String(creating.pid,)}; wait for that create to finish before running ${operation}`,
      );
    }
    /**
     Listing of the provider record named.
     */
    const recordedListing = await listProvider({
      backend: creatingBackend,
      provider: creatingProvider,
    },);
    /**
     Whether a row of the recorded provider shows the machine.
     */
    const found = listsName({
      listing: recordedListing,
      name,
    },);
    if ((!found) && (recordedListing.failure !== '')) {
      throw new Error(
        `the create of ${VM_PREFIX}${name} was interrupted, and ${providerLabel(creatingProvider,)}'s listing could not be read to say whether it left a machine: ${recordedListing.failure}`,
      );
    }
    if (found) {
      state.record = await markReady({
        ctx,
        creating,
        providerName: creating.providerName ?? `${VM_PREFIX}${name}`,
      },);
    }
    else {
      throw new Error(
        `the create of ${VM_PREFIX}${name} on ${providerLabel(creatingProvider,)} was interrupted and left no machine; run \`mvm --backend auto destroy ${name}\` to remove its stale record, or create it again`,
      );
    }
  }
  if ((state.record !== NO_PROVIDER_RECORD) && (state.record
    .state
    === 'refused')) {
    await ctx.records
      .remove(name,);
    state.record = NO_PROVIDER_RECORD;
  }
  if (state.record !== NO_PROVIDER_RECORD) {
    /**
     Provider the record names, when the chain reaches it.
     */
    const { provider: recordedProvider, } = state.record;
    if (!isChainPlaceName(recordedProvider,))
      throw new Error(
        `the provider record of ${VM_PREFIX}${name} names ${recordedProvider}, which the auto provider does not reach; use \`mvm --backend ${recordedProvider}\``,
      );
    /**
     Backend the record names.
     */
    const recordedBackend = backendAt({
      place: recordedProvider,
      providers: ctx.providers,
    },);
    if (recordedBackend === undefined)
      throw new Error(`the auto provider does not hold the ${recordedProvider} backend for ${VM_PREFIX}${name}`,);
    return {
      provider: recordedBackend,
      record: state.record,
    };
  }
  /**
   Listings of every provider, asked when no record routes the call.
   */
  const listings = await listAllProviders({ providers: ctx.providers, },);
  /**
   Failure sentences of any provider listing.
   */
  const failures = blockingFailuresSentence(listings,);
  if (failures !== '') {
    throw new Error(
      `no provider record routes ${VM_PREFIX}${name} for ${operation}, and a listing failed, so which provider holds it is unknown: ${failures}`,
    );
  }
  /**
   Every match of the name across the three providers.
   */
  const matches = matchesOfName({
    listings: asSeen(listings,),
    name,
  },);
  // A name no row shows may stand in a place that did not answer.
  if ((matches.length === 0) && (listingFailuresSentence(listings,) !== '')) {
    throw new Error(
      `no provider record routes ${VM_PREFIX}${name} for ${operation}, and a listing failed, so which provider holds it is unknown: ${listingFailuresSentence(listings,)}`,
    );
  }
  if (matches.length === 0) {
    throw new Error(
      `no mvm-managed machine named ${name} stands on any place auto asks (${everyPlaceAutoAsks()}), and no provider record routes it`,
    );
  }
  if (matches.length > 1) {
    /**
     Distinct provider labels of the matches.
     */
    const providers = [...new Set(matches.map(function label(match,) {
      return providerLabel(match.provider,);
    },),),].join(', ',);
    throw new Error(
      `${VM_PREFIX}${name} is listed on more than one provider (${providers}); run \`mvm --backend auto destroy ${name}\` to end every one of them`,
    );
  }
  /**
   The one match.
   */
  const [match,] = matches;
  if (match === undefined) {
    throw new Error(`no mvm-managed machine named ${name} stands on any provider`,);
  }
  /**
   Record adopted for the one match.
   */
  const adopted = await newRecord({
    ctx,
    name,
    provider: match.provider,
    providerName: `${VM_PREFIX}${name}`,
    state: 'ready',
  },);
  await ctx.records
    .writeReplacing(adopted,);
  /**
   Backend of the matched place.
   */
  const matchBackend = backendAt({
    place: match.provider,
    providers: ctx.providers,
  },);
  if (matchBackend === undefined)
    throw new Error(`the auto provider does not hold the ${match.provider} backend for ${VM_PREFIX}${name}`,);
  return {
    provider: matchBackend,
    record: {
      ...adopted,
      provider: match.provider,
    },
  };
}
