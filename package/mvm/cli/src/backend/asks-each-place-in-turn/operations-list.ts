/**
 The virtual provider's operations beyond create: listing every provider,
 destroying and sweeping every provider, leftover folders, follow-up routing for
 exec, transfer and shell, cloning, sizing, update and ephemeral runs.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { IncompleteListingError, } from '../../incomplete-listing.ts';
import type { VmInfo, } from '../../list.ts';
import { ephemeralRun, } from '../ephemeral-run.ts';
import { AwsSignInError, } from '../aws/failure.ts';
import {
  isHostProviderName,
  type ChainPlaceName,
} from '../provider-records.ts';
import type {
  Backend,
  BackendKind,
  DestroyTarget,
  Leftover,
  RunOutcome,
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import {
  attemptMayStandSentence,
  backendAt,
  chainPlaces,
  discardFailedAttempt,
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

/**
 Why a host backend left a leftovers listing with no hosts file, or empty text.

 @param reason - rejection reason the host backend gave

 @returns its message when only a missing hosts file refused it, else empty
 */
function missingHostsFileWhy(reason: unknown,): string {
  if (!Error.isError(reason,))
    return '';
  return reason.message
    .includes('no hosts file at ',)
    ? reason.message
    : '';
}

//region Constants

//endregion Constants

//region Listing and leftovers

/**
 Lists every machine on every provider of the chain, naming the provider of each
 row and removing provider records whose machine no provider lists.

 @param ctx - virtual context

 @returns every machine with its provider field

 @throws IncompleteListingError when a provider failed and the visible subset cannot prove absence

 @example
 ```ts
 const vms = await listOverChain({ ctx });
 ```
 */
export async function listOverChain({ ctx, }: { readonly ctx: VirtualContext; },): Promise<readonly VmInfo[]> {
  /**
   Records that stood before the listing began, the only ones it can prove to be leftovers.
   */
  const before = await ctx.records
    .list();
  /**
   Host places a record here names, so no other host is asked by an auto listing.
   */
  const recordedHosts = new Set<ChainPlaceName>(chainPlaces({ providers: ctx.providers, },)
    .filter(function hasRecordHere(place,) {
      if (!isHostProviderName(place,))
        return false;
      return before.some(function atThisHost(record,) {
        return (record.provider === place) && ((record.host ?? '') !== '');
      },);
    },),);
  /**
   Listings of every cloud, local place, and each host a record here names.
   */
  const listings = await listAllProviders({
    includePlace: function recordedPlace(place: ChainPlaceName,): boolean {
      return (!isHostProviderName(place,)) || recordedHosts.has(place,);
    },
    providers: ctx.providers,
  },);
  /**
   Joined failure sentences of any listing that failed.
   */
  const failures = listingFailuresSentence(listings,);
  /**
   Rows a caller can display even if another provider could not answer.
   */
  const visible = listings.flatMap(function rows(listing,) {
    return (listing.partialMachines ?? listing.machines)
      .map(function withProvider(vm,) {
        return {
          ...vm,
          provider: listing.provider,
        };
      },);
  },);
  if (failures !== '') {
    // A missing provider can still hold any recorded machine. Keep every record.
    throw new IncompleteListingError({
      machines: visible,
      unavailable: listings
        .filter(function failed(listing,) {
          return listing.failure !== '';
        },)
        .map(function label(listing,) {
          return providerLabel(listing.provider,);
        },)
        .join(', ',),
      detail: `could not list every provider of the chain: ${failures}`,
    },);
  }
  await removeRecordsWithoutAMachine({
    before,
    ctx,
    listings,
  },);
  return visible;
}

/**
 Lists every provider's leftover entries, keeping one folder entry per name and
 one template entry per provider and name.

 @param ctx - virtual context

 @returns every leftover entry, each kept once in chain order

 @throws Error when any provider's leftovers read failed

 @example
 ```ts
 const leftovers = await leftoversOverChain({ ctx });
 ```
 */
export async function leftoversOverChain({ ctx, }: { readonly ctx: VirtualContext; },): Promise<readonly Leftover[]> {
  /**
   Places to ask, hosts included when the context holds them.
   */
  const askedPlaces = chainPlaces({ providers: ctx.providers, },);
  /**
   Answers and failures of the providers, each kept apart.
   */
  const answers = await Promise.allSettled(askedPlaces.map(function ask(provider,) {
    /**
     Backend of this place.
     */
    const backend = backendAt({
      place: provider,
      providers: ctx.providers,
    },);
    return backend.leftovers();
  },),);
  /**
   Failure sentences of providers that could not answer.
   */
  const failures: string[] = [];
  /**
   Leftover entries collected so far.
   */
  const entries: Leftover[] = [];
  /**
   Keys already collected, so one folder is named once across providers and one
   provider's template is kept apart from another provider's of the same name.
   */
  const seen = new Set<string>();
  askedPlaces.forEach(function collect(
    provider,
    index,
  ) {
    /**
     This provider's settled answer.
     */
    const answer = answers[index];
    if (answer === undefined)
      return;
    if (answer.status === 'rejected') {
      if (isHostProviderName(provider,)) {
        /**
         Why the host was left out when only a missing hosts file refused it.
         */
        const why = missingHostsFileWhy(answer.reason,);
        if (why !== '') {
          l.info(`${providerLabel(provider,)} was left out of this leftovers listing: ${why}`,);
          return;
        }
      }
      if ((provider === 'aws') && (answer.reason instanceof AwsSignInError)) {
        /**
         One line saying why AWS was left out.
         */
        const why = answer.reason
          .message;
        l.info(`leaving AWS out of this leftovers listing: ${why}`,);
        return;
      }
      failures.push(`${providerLabel(provider,)} leftovers failed: ${caughtValueText(answer.reason,)}`,);
      return;
    }
    for (const entry of answer.value) {
      /**
       Dedupe key: folder names once across backends, templates per backend.
       */
      const key = (entry.kind === 'machine-folder')
        ? `${entry.kind}:${entry.name}`
        : `${entry.kind}:${entry.backend}:${entry.name}`;
      if (seen.has(key,))
        continue;
      seen.add(key,);
      entries.push(entry,);
    }
  },);
  if (failures.length > 0) {
    throw new Error(`could not list every provider's leftovers: ${failures.join('; ',)}`,);
  }
  return entries;
}

//endregion Listing and leftovers
