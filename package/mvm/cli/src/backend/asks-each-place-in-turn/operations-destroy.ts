/**
 The virtual provider's operations beyond create: listing every provider,
 destroying and sweeping every provider, leftover folders, follow-up routing for
 exec, transfer and shell, cloning, sizing, update and ephemeral runs.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { VmInfo, } from '../../list.ts';
import { ephemeralRun, } from '../ephemeral-run.ts';
import { AwsSignInError, } from '../aws/failure.ts';
import {
  isChainPlaceName,
  isHostProviderName,
  NO_PROVIDER_RECORD,
  type ChainPlaceName,
} from '../provider-records.ts';
import { refuseRunNameReading, } from '../refuse-run-name-reading.ts';
import type {
  Backend,
  BackendKind,
  DestroyTarget,
  RunOutcome,
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import {
  attemptMayStandSentence,
  backendAt,
  chainPlaces,
  discardFailedAttempt,
  everyPlaceAutoAsks,
  listAllProviders,
  listingFailuresSentence,
  localOnlyReason,
  markReady,
  matchesOfName,
  newRecord,
  providerLabel,
  removeRecordsWithoutAMachine,
  routeFollowUp,
  validateNameAcrossChain,
  withGcloudPlacement,
  type ProviderListing,
  type VirtualContext,
} from './chain.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

//endregion Constants

//region Destroy

/**
 Destroys every machine one name holds on any provider of the chain, confirms
 every provider listing agrees it is gone, and removes the record only then.

 @param ctx - virtual context

 @param target - machine name and reading asked for

 @throws Error when the identifier reading was asked for, a listing or destroy
 failed, or a machine still stands after its destroy

 @example
 ```ts
 await destroyOverChain({ ctx, target: { word: 'dev-01' } });
 ```
 */
export async function destroyOverChain({
  ctx,
  target,
}: {
  readonly ctx: VirtualContext;
  readonly target: DestroyTarget;
},): Promise<void> {
  if (target.by === 'id') {
    throw new Error(
      'the auto backend looks no machine up by an identifier: name the machine instead, as mvm --backend auto destroy <name>, and list the names with mvm --backend auto list',
    );
  }
  if (target.by === 'run-name')
    refuseRunNameReading({ kind: 'auto', },);
  /**
   Machine name without mvm's prefix.
   */
  const name = target.word;
  validateNameAcrossChain(name,);
  /**
   Logger scoped to this destroy.
   */
  const rl = tagged({
    tag: destroyOverChain.name,
    l,
  },);
  /**
   Record the machine has, when one stands.
   */
  const record = await ctx.records
    .read(name,);
  /**
   Whether a host place is asked for this destroy: only when no record stands
   for the name, or when the record itself names a host place.
   */
  const asksHosts = (record === NO_PROVIDER_RECORD) || isHostProviderName(record.provider,);
  /**
   Records a host place is asked only when this name's record names it.
   */
  const hostPlaceOfRecord = (record === NO_PROVIDER_RECORD) ? undefined : record.provider;
  /**
   Host alias the record pins its listing to, when it names one.
   */
  const hostAliasOfRecord = (record === NO_PROVIDER_RECORD) ? undefined : record.host;
  /**
   Listings before any destroy: a cloud meaning of a host never asked, nor a
   host other than the one the record names.
   */
  const before = await listAllProviders({
    ...(hostAliasOfRecord === undefined ? {} : { hostAlias: hostAliasOfRecord, }),
    includeHosts: asksHosts,
    ...((hostPlaceOfRecord === undefined) || (!isHostProviderName(hostPlaceOfRecord,))
      ? {}
      : {
        includePlace: function namesThatHost(place: ChainPlaceName,): boolean {
          return (!isHostProviderName(place,)) || (place === hostPlaceOfRecord);
        },
      }),
    providers: ctx.providers,
  },);
  /**
   Sentences naming every failure, collected so every provider is tried.
   */
  const failures: string[] = [];
  /**
   Listings nobody could read. One of a provider the machine never stood on is no reason to call a finished destroy
   failed, so what they are worth is decided once the destroys are done.
   */
  const unread: {
    readonly provider: ChainPlaceName;
    readonly sentence: string;
  }[] = [];
  /**
   Providers whose listing succeeded.
   */
  const readable = before.filter(function ok(listing,) {
    if (listing.failure === '')
      return true;
    unread.push({
      provider: listing.provider,
      sentence: `${providerLabel(listing.provider,)} listing failed: ${listing.failure}`,
    },);
    return false;
  },);
  /**
   Machines of this name the readable listings hold.
   */
  const matches = matchesOfName({
    listings: readable,
    name,
  },);
  for (const match of matches) {
    rl.info(`destroying ${VM_PREFIX}${name} on ${providerLabel(match.provider,)}`,);
    /**
     Backend of the place that lists the machine.
     */
    const matchBackend = backendAt({
      place: match.provider,
      providers: ctx.providers,
    },);
    /**
     Host alias the record names, when one stands.
     */
    const recordedHost = (record === NO_PROVIDER_RECORD) ? undefined : record.host;
    /**
     Host alias the listing row names.
     */
    const hostInVm = match.vm
      .region;
    /**
     Host alias the machine stands on, when it is a host place.
     */
    const matchHost = isHostProviderName(match.provider,)
      ? (recordedHost ?? hostInVm)
      : undefined;
    try {
      // oxlint-disable-next-line no-await-in-loop -- one provider's destroy at a time, so a failure names its provider
      await matchBackend.destroy({
        ...(matchHost === undefined ? {} : { host: matchHost, }),
        word: name,
      },);
    }
    catch (error: unknown) {
      failures.push(
        `destroying ${VM_PREFIX}${name} on ${providerLabel(match.provider,)} failed: ${
          caughtValueText(error,)
        }. Run \`mvm --backend ${match.provider} destroy ${name}\` for that provider alone, or \`mvm --backend auto destroy ${name}\` to sweep all three`,
      );
    }
  }
  if ((matches.length === 0) && (record === NO_PROVIDER_RECORD)
    && (failures.length === 0)
    && (unread.length === 0)) {
    throw new Error(
      `no mvm-managed machine named ${name} stands on any place auto asks (${everyPlaceAutoAsks()}), and no provider record names it`,
    );
  }
  /**
   Listings after the destroys, which confirm every provider agrees, with the
   same host places asked as before.
   */
  const after = await listAllProviders({
    ...(hostAliasOfRecord === undefined ? {} : { hostAlias: hostAliasOfRecord, }),
    includeHosts: asksHosts,
    ...((hostPlaceOfRecord === undefined) || (!isHostProviderName(hostPlaceOfRecord,))
      ? {}
      : {
        includePlace: function namesThatHost(place: ChainPlaceName,): boolean {
          return (!isHostProviderName(place,)) || (place === hostPlaceOfRecord);
        },
      }),
    providers: ctx.providers,
  },);
  for (const listing of after) {
    if (listing.failure !== '') {
      unread.push({
        provider: listing.provider,
        sentence: `${providerLabel(listing.provider,)} listing failed after the destroy: ${listing.failure}`,
      },);
    }
    else if (listing.machines
      .some(function same(vm,) {
        return vm.name === name;
      },)) {
      failures.push(
        `${providerLabel(listing.provider,)} still lists ${VM_PREFIX}${name} after its destroy; run \`mvm --backend ${listing.provider} destroy ${name}\``,
      );
    }
  }
  /**
   Whether this call ended the machine where its record puts it and that provider then listed it no more. The record is
   written by the create, so no other provider is owed a look.
   */
  const goneWhereRecorded = (record !== NO_PROVIDER_RECORD)
    && matches.some(function onTheRecordedProvider(match,) {
      return match.provider === record.provider;
    },)
    && after.some(function listsItNoMore(listing,) {
      return (listing.provider === record.provider)
        && (listing.failure === '')
        && listing.machines
          .every(function isAnother(vm,) {
            return vm.name !== name;
          },);
    },);
  /**
   Provider the record names, when the chain reaches it.
   */
  const recordedProvider = (record === NO_PROVIDER_RECORD)
    ? undefined
    : record.provider;
  for (const listing of unread) {
    if ((record !== NO_PROVIDER_RECORD) && goneWhereRecorded
      && (recordedProvider !== undefined)
      && isChainPlaceName(recordedProvider,)
      && (listing.provider !== recordedProvider)) {
      rl.warn(
        `${listing.sentence}. ${VM_PREFIX}${name} stood on ${providerLabel(recordedProvider,)} and is gone from there, so this destroy is done`,
      );
    }
    else {
      failures.push(listing.sentence,);
    }
  }
  if (failures.length > 0) {
    throw new Error(
      `${failures.join('; ')}. The provider record was left in place; run \`mvm --backend auto destroy ${name}\` to sweep every provider`,
    );
  }
  if (record !== NO_PROVIDER_RECORD) {
    await ctx.records
      .remove(name,);
  }
  rl.info(`VM ${name} destroyed: no provider whose listing could be read names ${VM_PREFIX}${name} any more`,);
}

/**
 Sweeps every provider of the chain, continuing past one provider's failure so
 the others still end their machines, and removes records whose machines no
 provider lists.

 @param ctx - virtual context

 @throws Error naming every provider whose sweep failed

 @example
 ```ts
 await destroyAllOverChain({ ctx });
 ```
 */
export async function destroyAllOverChain({ ctx, }: { readonly ctx: VirtualContext; },): Promise<void> {
  /**
   Logger scoped to this sweep.
   */
  const rl = tagged({
    tag: destroyAllOverChain.name,
    l,
  },);
  /**
   Records standing before the sweep, which say which hosts to ask.
   */
  const before = await ctx.records
    .list();
  /**
   Places to sweep: cloud and local places, and only the host places whose
   machines have a record here.
   */
  const askedPlaces = chainPlaces({ providers: ctx.providers, },)
    .filter(function hasRecordHere(place,) {
      if (!isHostProviderName(place,))
        return true;
      return before.some(function atThisHost(record,) {
        return (record.provider === place) && ((record.host ?? '') !== '');
      },);
    },);
  /**
   Every provider's sweep answer, kept apart.
   */
  const swept = await Promise.allSettled(askedPlaces.map(function sweep(provider,) {
    /**
     Backend of this place.
     */
    const backend = backendAt({
      place: provider,
      providers: ctx.providers,
    },);
    return backend.destroyAll();
  },),);
  /**
   Failure sentences of providers whose sweep failed.
   */
  const failures: string[] = [];
  askedPlaces.forEach(function check(
    provider,
    index,
  ) {
    /**
     This provider's settled answer.
     */
    const answer = swept[index];
    if ((answer !== undefined) && (answer.status === 'rejected')) {
      if ((provider === 'aws') && (answer.reason instanceof AwsSignInError)) {
        /**
         One line saying why AWS was left out.
         */
        const why = answer.reason
          .message;
        rl.info(`leaving AWS out of this sweep: ${why}`,);
        return;
      }
      failures.push(`${providerLabel(provider,)} sweep failed: ${caughtValueText(answer.reason,)}`,);
    }
  },);
  /**
   Host places this sweep asked, so the listing after asks only them too.
   */
  const askedHosts = new Set<ChainPlaceName>(askedPlaces.filter(function isAHost(place,) {
    return isHostProviderName(place,);
  },),);
  /**
   Listings after the sweeps, to remove stale records and catch leftovers.
   */
  const listings = await listAllProviders({
    includePlace: function onlyAskedHosts(place: ChainPlaceName,): boolean {
      return (!isHostProviderName(place,)) || askedHosts.has(place,);
    },
    providers: ctx.providers,
  },);
  /**
   Joined listing failures.
   */
  const listingFailures = listingFailuresSentence(listings,);
  if (listingFailures !== '') {
    failures.push(listingFailures,);
  }
  else {
    await removeRecordsWithoutAMachine({
      before,
      ctx,
      listings,
    },);
  }
  if (failures.length > 0) {
    throw new Error(
      `the sweep left some providers unconfirmed: ${failures.join('; ')}`,
    );
  }
  rl.info('no machine stands on any provider of the chain',);
}

//endregion Destroy
