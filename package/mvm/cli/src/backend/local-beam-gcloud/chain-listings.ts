/**
 Provider listing reads and match helpers of the virtual provider.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { IncompleteListingError, } from '../../incomplete-listing.ts';
import type { Backend, } from '../types.ts';
import {
  PROVIDER_NAMES,
  type ProviderName,
} from '../provider-records.ts';
import {
  providerLabel,
  type ChainProviders,
  type MachineMatch,
  type ProviderListing,
} from './chain-types.ts';

//region Listings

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
  provider,
}: {
  readonly backend: Backend;
  readonly provider: ProviderName;
},): Promise<ProviderListing> {
  try {
    return {
      failure: '',
      machines: await backend.list(),
      provider,
    };
  }
  catch (error: unknown) {
    return {
      ...(error instanceof IncompleteListingError ? { partialMachines: error.machines, } : {}),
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
 const listings = await listAllProviders(providers);
 ```
 */
export async function listAllProviders(providers: ChainProviders,): Promise<readonly ProviderListing[]> {
  return await Promise.all(PROVIDER_NAMES.map(function oneProvider(provider,) {
    return listProvider({
      backend: providers[provider],
      provider,
    },);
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

//endregion Listings
