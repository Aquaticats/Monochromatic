/**
 Naming a provider price list's read date or fallback in the clause a person
 reads, in the same words whichever provider's list it was.

 @module
 */

import type { PriceListStatus, } from './price-list-types.ts';

/**
 Facts a line names about the price list it read: whether it was current or
 stale, its read date, and why it fell back.

 @example
 ```ts
 const info: PriceListFacts = { readOn: '2026-12-19', status: 'current' };
 ```
 */
export type PriceListFacts = {
  /**
   Whether the list was current, stale or unavailable.
   */
  readonly status: PriceListStatus;
  /**
   Calendar day the list was read, when one was read.
   */
  readonly readOn?: string;
  /**
   Exact moment the list was read, when one is kept with it.
   */
  readonly readAt?: string;
  /**
   Why a stale or unavailable list fell back.
   */
  readonly reason?: string;
};

/**
 Builds the clause naming a price list's source and read date, or its named
 fallback when stale or unavailable.

 @param info - price list facts

 @param provider - provider as the clause names it, such as `Google Cloud`

 @returns one clause a line can carry

 @example
 ```ts
 priceListClause({ info: { status: 'current', readOn: '2026-12-19' }, provider: 'AWS' }); // 'AWS price list read on 2026-12-19'
 ```
 */
export function priceListClause({
  info,
  provider,
}: {
  readonly info: PriceListFacts;
  readonly provider: string;
},): string {
  if (info.status === 'unavailable') {
    return `${provider} price list could not be read${
      (info.reason === undefined) ? '' : ` (${info.reason})`
    }`;
  }
  /**
   Read date, or a phrase saying none was recorded.
   */
  const readOn = info.readOn ?? 'an unrecorded date';
  if (info.status === 'stale') {
    return `stale ${provider} price list dated ${readOn}${
      (info.reason === undefined) ? ' (refresh failed)' : ` (${info.reason})`
    }`;
  }
  return `${provider} price list read on ${readOn}`;
}
