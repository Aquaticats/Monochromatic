/**
 What Hetzner's own prices say about a server type: its hourly gross rate in the
 locations a create would use, and the currency the account's prices are quoted in.

 Hetzner prices a server type, not a whole hour of a machine: the public IPv4
 address every mvm server also gets is billed as its own product, and the gross
 figure includes VAT at the account's own rate. Every line built from these
 numbers says both, so a person reading one knows what it does and does not cover.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts';

import { getPricing, } from './api-resources.ts';
import type { HetznerServerType, } from './types.ts';

//region Names

/**
 Sentinel hourly price meaning "not offered in the requested locations"; any
 real price compares lower.
 */
export const NOT_OFFERED: number = Number.POSITIVE_INFINITY;

//endregion Names

//region Reading a price

/**
 Lowest hourly price of a server type across the requested locations, or
 {@link NOT_OFFERED} when it is offered in none of them.
 
 The figure is Hetzner's own `price_hourly.gross`, which its documentation calls
 "Price with VAT added", quoted in the currency the account's pricing header
 states. It is the type's own price and not a whole hour of a machine: the public
 IPv4 address every mvm server also gets is billed apart, which is why every line
 this figure appears on says so.
 
 @param locations - location codes to consider
 
 @param type - server type whose prices are scanned
 
 @returns lowest hourly gross price, or {@link NOT_OFFERED}
 
@example
 ```ts
 hourlyPriceOfType({ type, locations: ['fsn1', 'nbg1'] }); // 0.008
 ```
 */
export function hourlyPriceOfType(
  {
    locations,
    type,
  }: {
    readonly locations: readonly string[];
    readonly type: HetznerServerType;
  },
): number {
  return type.prices
    .reduce(
    function cheaper(
      best,
      price,
    ) {
      /**
       This location's hourly price, only when the location is in scope.
       */
      const here = locations.includes(price.location,)
        ? Number(price.price_hourly
          .gross,)
        : NOT_OFFERED;
      return (here < best) ? here : best;
    },
    NOT_OFFERED,
    );
}

/**
 The currency Hetzner quotes this account's prices in, or `''` when the pricing
 read cannot be had.
 
 A listing still prints its figures without a currency when this fails, which is
 what a person reading one needs to know before naming a size.
 
 @param rl - logger for a read that cannot be had
 
 @returns the ISO 4217 code, or `''`
 
@example
 ```ts
 const currency = await priceCurrency({ rl });
 ```
 */
export async function priceCurrency({
  rl,
}: {
  readonly rl: Logger;
},): Promise<string> {
  try {
    return (await getPricing()).currency;
  }
  catch (error: unknown) {
    rl.info(
      `Hetzner's pricing header could not be read (${caughtValueText(error,)}), so the hours below carry no currency`,
    );
    return '';
  }
}

//endregion Reading a price
