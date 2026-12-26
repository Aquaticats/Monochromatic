/**
 Provider listing reads and match helpers of the virtual provider.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  IncompleteListingError,
  UnreadPlacesListingError,
} from '../../incomplete-listing.ts';
import type { VmInfo, } from '../../list.ts';
import type { Backend, } from '../types.ts';
import { AwsSignInError, } from '../aws/failure.ts';
import {
  isHostProviderName,
  type ChainPlaceName,
} from '../provider-records.ts';
import {
  backendAt,
  chainPlaces,
  providerLabel,
  type ChainProviders,
  type MachineMatch,
  type ProviderListing,
} from './chain-types.ts';
import { AUTO_HOST_BOUND_MS, } from './host-places-facts.ts';

//region Listings

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 The listings as far as they were read: a listing whose only gap is places that
 did not answer carries the rows of the places that did.

 @param listings - provider listing answers

 @returns the listings with those rows in place

 @example
 ```ts
 matchesOfName({ listings: asSeen(listings), name: 'dev-01' });
 ```
 */
export function asSeen(listings: readonly ProviderListing[],): readonly ProviderListing[] {
  return listings.map(function seen(listing,) {
    return (listing.unread === undefined)
      ? listing
      : {
        ...listing,
        machines: listing.partialMachines ?? [],
      };
  },);
}

/**
 Whether a recorded machine that no row shows may stand in a place that did not
 answer, so that its absence proves nothing.

 @param listings - provider listing answers

 @param provider - provider the machine is recorded on

 @param place - place it is recorded in, when known

 @returns whether that provider left the place unread

 @example
 ```ts
 mayStandUnread({ listings, provider: 'gcloud', place: 'us-central1-a' });
 ```
 */
export function mayStandUnread({
  listings,
  provider,
  place,
}: {
  readonly listings: readonly ProviderListing[];
  readonly provider: ChainPlaceName;
  readonly place?: string;
},): boolean {
  return listings.some(function leftItUnread(listing,) {
    /**
     What this listing left unread.
     */
    const { unread, } = listing;
    if ((listing.provider !== provider) || (unread === undefined))
      return false;
    /**
     The places it left unread, when they can be told.
     */
    const { places, } = unread;
    return (place === undefined) || (places === undefined)
      || places.includes(place,);
  },);
}

/**
 Failure sentences of the listings nothing can be decided from: every failure
 but places that did not answer.

 @param listings - provider listing answers

 @returns joined sentences, or empty text

 @example
 ```ts
 blockingFailuresSentence(listings);
 ```
 */
export function blockingFailuresSentence(listings: readonly ProviderListing[],): string {
  return listingFailuresSentence(listings.filter(function unreadable(listing,) {
    return listing.unread === undefined;
  },),);
}

/**
 Reads one provider's listing, turning a failure into an answer.

 @param provider - provider name

 @param backend - provider backend

 @returns the listing or why it failed

 @example
 ```ts
 await listProvider({ backend: beamBackend, provider: 'beam' });
 ```
 */
export async function listProvider({
  backend,
  host,
  provider,
}: {
  readonly backend: Backend;
  readonly host?: string;
  readonly provider: ChainPlaceName;
},): Promise<ProviderListing> {
  try {
    return {
      failure: '',
      machines: await backend.list(host === undefined ? {} : { host, },),
      provider,
    };
  }
  catch (error: unknown) {
    if (isHostProviderName(provider,)
      && Error.isError(error,)
      && error.message.includes('no hosts file at ',)) {
      tagged({
        l,
        tag: listProvider.name,
      },)
        .info(`${providerLabel(provider,)} was left out of this listing: ${error.message}`,);
      return {
        failure: '',
        machines: [],
        provider,
      };
    }
    if ((provider === 'aws') && (error instanceof AwsSignInError)) {
      tagged({
        l,
        tag: listProvider.name,
      },)
        .info(`leaving AWS out of this listing: ${error.message}`,);
      return {
        failure: '',
        machines: [],
        provider,
      };
    }
    return {
      ...(error instanceof IncompleteListingError ? { partialMachines: error.machines, } : {}),
      ...(error instanceof UnreadPlacesListingError
        ? { unread: (error.places === undefined) ? {} : { places: error.places, }, }
        : {}),
      failure: caughtValueText(error,),
      machines: [],
      provider,
    };
  }
}

/**
 Reads every provider's listing at once, keeping each failure separate.

 @param providers - the three backends

 @returns one listing answer per provider, in chain order

 @example
 ```ts
 const listings = await listAllProviders({ providers });
 ```
 */
export async function listAllProviders(
  {
    hostAlias,
    hostBoundMs = AUTO_HOST_BOUND_MS,
    includeHosts = true,
    includePlace,
    providers,
  }: {
    readonly providers: ChainProviders;
    readonly includeHosts?: boolean;
    readonly includePlace?: (place: ChainPlaceName,) => boolean;
    readonly hostAlias?: string;
    readonly hostBoundMs?: number;
  },
): Promise<readonly ProviderListing[]> {
  return await Promise.all(chainPlaces({
    includeHosts,
    providers,
  },)
    .filter(function chosen(place,) {
      return (includePlace === undefined) || includePlace(place,);
    },)
    .map(async function oneProvider(provider,): Promise<ProviderListing> {
      /**
       Backend of this place.
       */
      const backend = backendAt({
        place: provider,
        providers,
      },);
      /**
       Host alias to ask, when one host was named.
       */
      const host = (isHostProviderName(provider,) && (hostAlias !== undefined)) ? hostAlias : undefined;
      /**
       The listing call.
       */
      const answer = listProvider({
        backend,
        ...(host === undefined ? {} : { host, }),
        provider,
      },);
      if (!isHostProviderName(provider,))
        return await answer;
      /**
       Timers started for this host's bound.
       */
      const timers: ReturnType<typeof setTimeout>[] = [];
      /**
       Clears the host bound when the listing answers first.
       */
      using _clear = {
        [Symbol.dispose](): void {
          for (const timer of timers)
            clearTimeout(timer,);
        },
      };
      return await Promise.race([
        answer,
        new Promise<ProviderListing>(function waitOut(resolve,) {
          timers.push(setTimeout(
            function timesUp() {
              resolve({
                failure: `${providerLabel(provider,)} did not answer within ${String(hostBoundMs,)} ms`,
                machines: [],
                provider,
              },);
            },
            hostBoundMs,
          ),);
        },),
      ],);
    },),);
}

/**
 Every match of a machine name in provider listings.

 @param listings - provider listing answers

 @param name - machine name without mvm's prefix

 @returns matches in chain order

 @example
 ```ts
 matchesOfName({ listings, name: 'dev-01' });
 ```
 */
export function matchesOfName({
  listings,
  name,
}: {
  readonly listings: readonly ProviderListing[];
  readonly name: string;
},): readonly MachineMatch[] {
  /**
   Matches collected so far.
   */
  const matches: MachineMatch[] = [];
  for (const listing of listings) {
    for (const vm of listing.machines) {
      if (vm.name === name) {
        matches.push({
          provider: listing.provider,
          vm,
        },);
      }
    }
  }
  return matches;
}

/**
 Describes every provider listing failure as one sentence.

 @param listings - provider listing answers

 @returns joined failure sentences, or empty text when all succeeded

 @example
 ```ts
 listingFailuresSentence(listings);
 ```
 */
export function listingFailuresSentence(listings: readonly ProviderListing[],): string {
  return listings
    .filter(function failed(listing,) {
      return listing.failure !== '';
    },)
    .map(function one(listing,) {
      return `${providerLabel(listing.provider,)} listing failed: ${listing.failure}`;
    },)
    .join('; ',);
}

/**
 Whether a listing shows a machine of this name, in the places it read.

 @param listing - provider listing answer

 @param name - machine name without mvm's prefix

 @returns whether a row carries the name

 @example
 ```ts
 listsName({ listing, name: 'dev-01' });
 ```
 */
export function listsName({
  listing,
  name,
}: {
  readonly listing: ProviderListing;
  readonly name: string;
},): boolean {
  return asSeen([listing,],)
    .some(function holds(seen,) {
      return seen.machines
        .some(function same(vm,) {
          return vm.name === name;
        },);
    },);
}

/**
 Whether a listing that does not show a machine proves it is not there: a whole
 listing, or one whose unread places are known and hold none of this attempt's.

 @param listing - provider listing answer

 @param place - place the attempt asked for, when known

 @returns whether absence from the rows is absence

 @example
 ```ts
 provesAbsence({ listing, place: 'us-central1-a' });
 ```
 */
export function provesAbsence({
  listing,
  place,
}: {
  readonly listing: ProviderListing;
  readonly place?: string;
},): boolean {
  if (listing.failure === '')
    return true;
  return (listing.unread !== undefined) && (!mayStandUnread({
    listings: [listing,],
    provider: listing.provider,
    ...(place === undefined ? {} : { place, }),
  },));
}

//endregion Listings
