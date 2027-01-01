/**
 Reading Amazon's spot and on-demand prices through the kept offers file: each
 kept as long as it stays true enough, with a stale copy standing in when a read
 fails and the sign-in still stands, and a refusal dropping the answer it
 contradicts.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  isKeptAnswerFromBefore,
  isKeptAnswerFresh,
} from '../kept-answer-file.ts';
import {
  localDateString,
  type PriceListRead,
} from '../price-lists/price-list-types.ts';
import { AWS_ACCOUNT_REGION, } from './config.ts';
import {
  AwsCallError,
  AwsSignInError,
} from './failure.ts';
import { noteAwsFleetRefusals, } from './forget-aws-kept-offers.ts';
import {
  KEPT_ON_DEMAND_PRICES_MAX_AGE_MS,
  KEPT_SPOT_PRICES_MAX_AGE_MS,
  keptOffersPath,
  readKeptOffers,
  type KeptSpotPrices,
} from './kept-offers-file.ts';
import {
  rememberAwsOnDemandPrices,
  rememberAwsSpotPrices,
} from './kept-offers.ts';
import { amazonCodeOf, } from './refusal-kinds.ts';
import {
  spotPricesOf,
  type AwsSpotPrice,
} from './records.ts';
import {
  onDemandPricesOf,
  type AwsOnDemandPrice,
} from './records-on-demand.ts';
import { readAws, } from './read-aws.ts';

//region Constants

/**
 The product description of the spot prices of a Linux machine.
 */
const LINUX_PRODUCT = 'Linux/UNIX';

//endregion Constants

//region Helpers

/**
 The prices of a kept spot price answer as a lookup by instance type.

 @param kept - kept spot prices of one region

 @returns each type's price
 */
function spotPricesOfKept(kept: KeptSpotPrices,): ReadonlyMap<string, AwsSpotPrice> {
  /**
   Prices the kept answer holds.
   */
  const { prices, } = kept;
  return new Map(prices.map(function entry(price,) {
    return [
      price.instanceType,
      price,
    ] as const;
  },),);
}

/**
 What one region's kept spot prices said, with the moment they were read and
 whether they stood in for a read that failed.

 @example
 ```ts
 const answer: AwsSpotPriceRead = { prices: new Map(), readAt: '2026-12-25T05:00:00Z', status: 'current' };
 ```
 */
export type AwsSpotPriceRead = {
  readonly prices: ReadonlyMap<string, AwsSpotPrice>;
  readonly readAt: string;
  readonly status: 'current' | 'stale';
  readonly reason?: string;
};

/**
 The spot prices in effect in one region for some instance types. Naming the
 types keeps a far region's answer small: only those the limit there allows are
 asked about. A kept answer stands while it is younger than five minutes and
 names every type asked; a refused type is dropped from the kept instance types.

 @param instanceTypes - types asked about, at least one

 @param now - moment of the read, whose prices are asked

 @param region - region asked

 @returns each type's price in its cheapest zone, and when the answer was read

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @example
 ```ts
 const answer = await readSpotPrices({ instanceTypes: ['m7i.xlarge'], now: new Date(), region: 'us-east-1' });
 ```
 */
export async function readSpotPrices({
  instanceTypes,
  now,
  region,
}: {
  readonly instanceTypes: readonly string[];
  readonly now: Date;
  readonly region: string;
},): Promise<AwsSpotPriceRead> {
  /**
   This profile's kept answers.
   */
  const kept = await readKeptOffers(keptOffersPath(),);
  /**
   The kept spot prices of this region, when one is kept.
   */
  const held = kept.spotPrices?.[region];
  /**
   The kept prices as a lookup, when one is kept.
   */
  const heldPrices = (held === undefined) ? undefined : spotPricesOfKept(held,);
  /**
   Types asked when the kept answer was read, when they were recorded.
   */
  const asked = held?.asked;
  if ((held !== undefined) && (heldPrices !== undefined)
    && isKeptAnswerFresh({
      maxAgeMs: KEPT_SPOT_PRICES_MAX_AGE_MS,
      now,
      readAt: held.readAt,
    },)
    && ((asked === undefined)
      ? instanceTypes.every(function keptHere(type,) {
        return heldPrices.has(type,);
      },)
      : instanceTypes.every(function wasAsked(type,) {
        return asked.includes(type,);
      },))) {
    return {
      prices: heldPrices,
      readAt: held.readAt,
      status: 'current',
    };
  }
  try {
    /**
     What Amazon answered now.
     */
    const prices = spotPricesOf(await readAws({
      args: [
        'ec2',
        'describe-spot-price-history',
        // A history from this moment on holds the price in effect at this moment.
        '--start-time',
        now.toISOString(),
        '--product-descriptions',
        LINUX_PRODUCT,
        '--instance-types',
        ...instanceTypes,
      ],
      region,
    },),);
    /**
     The prices that answered, each once.
     */
    const answered = Array.from(prices.values(),);
    await rememberAwsSpotPrices({
      asked: instanceTypes,
      now,
      prices: answered,
      region,
    },);
    return {
      prices,
      readAt: now.toISOString(),
      status: 'current',
    };
  }
  catch (error: unknown) {
    if (error instanceof AwsSignInError)
      throw error;
    if (error instanceof AwsCallError) {
      /**
       Amazon's code, when it refused.
       */
      const code = amazonCodeOf(error.message,);
      if (code !== '') {
        await noteAwsFleetRefusals({
          refusals: [{
            code,
            message: error.message,
          },],
          region,
        },);
      }
    }
    if ((held !== undefined) && (heldPrices !== undefined)
      && isKeptAnswerFromBefore({
        now,
        readAt: held.readAt,
      },)) {
      return {
        prices: heldPrices,
        readAt: held.readAt,
        reason: `refresh failed: ${caughtValueText(error,)}`,
        status: 'stale',
      };
    }
    throw error;
  }
}

/**
 The on-demand prices of one region's Linux machines on shared hardware, from
 the kept answer while it is younger than a day and from the Price List Query
 API otherwise.

 @param now - moment of the read

 @param region - region priced

 @returns current prices, stale ones with their old date, or why there are none

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @example
 ```ts
 const prices = await readOnDemandPrices({ now: new Date(), region: 'us-east-1' });
 ```
 */
export async function readOnDemandPrices({
  now,
  region,
}: {
  readonly now: Date;
  readonly region: string;
},): Promise<PriceListRead<readonly AwsOnDemandPrice[]>> {
  /**
   Attributes a product must have: the plain Linux rate, on demand, on shared
   hardware, with nothing installed and no reservation.
   */
  const wanted: readonly (readonly [
    string,
    string,
  ])[] = [
    [
      'regionCode',
      region,
    ],
    [
      'operatingSystem',
      'Linux',
    ],
    [
      'operation',
      'RunInstances',
    ],
    [
      'tenancy',
      'Shared',
    ],
    [
      'preInstalledSw',
      'NA',
    ],
    [
      'capacitystatus',
      'Used',
    ],
    [
      'marketoption',
      'OnDemand',
    ],
  ];
  /**
   This profile's kept answers.
   */
  const kept = await readKeptOffers(keptOffersPath(),);
  /**
   The kept on-demand prices of this region, when one is kept.
   */
  const held = kept.onDemandPrices?.[region];
  if ((held !== undefined)
    && isKeptAnswerFresh({
      maxAgeMs: KEPT_ON_DEMAND_PRICES_MAX_AGE_MS,
      now,
      readAt: held.readAt,
    },)) {
    return {
      entries: held.prices,
      readAt: held.readAt,
      readOn: localDateString(new Date(held.readAt,),),
      source: 'dated-copy',
      status: 'current',
    };
  }
  try {
    /**
     The prices Amazon answered now.
     */
    const prices = onDemandPricesOf(await readAws({
      args: [
        'pricing',
        'get-products',
        '--service-code',
        'AmazonEC2',
        '--filters',
        ...wanted.map(function filter([
          field,
          value,
        ],) {
          return `Type=TERM_MATCH,Field=${field},Value=${value}`;
        },),
      ],
      region: AWS_ACCOUNT_REGION,
    },),);
    await rememberAwsOnDemandPrices({
      now,
      prices,
      region,
    },);
    return {
      entries: prices,
      readAt: now.toISOString(),
      readOn: localDateString(now,),
      source: 'live',
      status: 'current',
    };
  }
  catch (error: unknown) {
    if (error instanceof AwsSignInError)
      throw error;
    /**
     Why the live refresh failed.
     */
    const refreshFailure = caughtValueText(error,);
    if ((held !== undefined)
      && isKeptAnswerFromBefore({
        now,
        readAt: held.readAt,
      },)) {
      return {
        entries: held.prices,
        readAt: held.readAt,
        readOn: localDateString(new Date(held.readAt,),),
        reason: `refresh failed: ${refreshFailure}`,
        source: 'dated-copy',
        status: 'stale',
      };
    }
    return {
      reason: `price list could not be refreshed: ${refreshFailure}`,
      status: 'unavailable',
    };
  }
}
