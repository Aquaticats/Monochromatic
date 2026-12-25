/**
 What one `sizes` asks Amazon: the enabled regions, what the account may use in
 each, which instance types there are, and what they cost where.

 The enabled regions are asked at every listing, since that also says whether a
 sign-in still stands. The instance types, the on-demand prices, the spot prices
 and the quotas are kept in one file per profile under this backend's data
 folder, each as long as it stays true enough: see `kept-offers-file.ts` for the
 limit of each kind and the source beside it.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { isKeptAnswerFresh, } from '../kept-answer-file.ts';
import type { PriceListRead, } from '../price-lists/price-list-types.ts';
import { localDateString, } from '../price-lists/price-list-types.ts';
import { AWS_ACCOUNT_REGION, } from './config.ts';
import {
  AwsCallError,
  AwsSignInError,
} from './failure.ts';
import {
  KEPT_INSTANCE_TYPES_MAX_AGE_MS,
  KEPT_ON_DEMAND_PRICES_MAX_AGE_MS,
  KEPT_QUOTAS_MAX_AGE_MS,
  KEPT_SPOT_PRICES_MAX_AGE_MS,
  keptOffersPath,
  readKeptOffers,
  type KeptSpotPrices,
} from './kept-offers-file.ts';
import {
  noteAwsFleetRefusals,
  rememberAwsInstanceTypes,
  rememberAwsLimits,
  rememberAwsOnDemandPrices,
  rememberAwsSpotPrices,
} from './kept-offers.ts';
import {
  amazonCodeOf,
} from './refusal-kinds.ts';
import {
  defaultQuotaValueOf,
  instanceTypesOf,
  quotaValuesOf,
  regionNamesOf,
  spotPricesOf,
  type AwsInstanceType,
  type AwsSpotPrice,
} from './records.ts';
import {
  onDemandPricesOf,
  type AwsOnDemandPrice,
} from './records-on-demand.ts';
import { runAws, } from './runner.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Code of the quota "Running On-Demand Standard (A, C, D, H, I, M, R, T, Z)
 instances", as the link of its row in
 https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/ec2-on-demand-instances.html
 gives it, read on 2026-12-25.
 */
export const ON_DEMAND_STANDARD_QUOTA_CODE = 'L-1216C47A';

/**
 Code of the quota "All Standard (A, C, D, H, I, M, R, T, Z) Spot Instance
 Requests", as the link of its row in
 https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/using-spot-limits.html
 gives it, read on 2026-12-25.
 */
export const SPOT_STANDARD_QUOTA_CODE = 'L-34B43A08';

/**
 The product description of the spot prices of a Linux machine.
 */
const LINUX_PRODUCT = 'Linux/UNIX';

//endregion Constants

//region Helpers

/**
 Whether a kept answer was read at or before this moment, so a time in the
 future or unreadable is not used as a fallback.

 @param readAt - ISO time the answer was read

 @param now - moment of this read

 @returns whether the time is readable and not after now
 */
function readNotAfter({
  readAt,
  now,
}: {
  readonly readAt: string;
  readonly now: Date;
},): boolean {
  /**
   Milliseconds the time names.
   */
  const readAtMs = Date.parse(readAt,);
  return Number.isFinite(readAtMs,) && (readAtMs <= now.getTime());
}

/**
 The prices of a kept spot price answer as a lookup by instance type.

 @param kept - kept spot prices of one region

 @returns each type's price
 */
function spotPricesOfKept(kept: KeptSpotPrices,): ReadonlyMap<string, AwsSpotPrice> {
  return new Map(kept.prices.map(function entry(price,) {
    return [
      price.instanceType,
      price,
    ] as const;
  },),);
}

//endregion Helpers

/**
 The regions enabled for the account.

 @returns their names, sorted

 @example
 ```ts
 const regions = await readRegions();
 ```
 */
export async function readRegions(): Promise<readonly string[]> {
  return regionNamesOf(await runAws({
    args: [
      'ec2',
      'describe-regions',
    ],
    region: AWS_ACCOUNT_REGION,
  },),);
}

/**
 How many vCPUs of the Standard types Amazon lets the account run in one region,
 rented either way.
 */
export type AwsLimits = {
  readonly spot: number;
  readonly onDemand: number;
};

/**
 One limit by its quota code: the applied value, or Amazon's default where the
 account's list does not carry it. Only this quota is asked for: the whole list
 of `ec2` is over a thousand quotas, a page of a hundred at a time.

 @param code - quota code

 @param region - region asked

 @returns vCPUs
 */
async function limitOf({
  code,
  region,
}: {
  readonly code: string;
  readonly region: string;
},): Promise<number> {
  /**
   The applied value the account's list carries, when it does.
   */
  const applied = quotaValuesOf(await runAws({
    args: [
      'service-quotas',
      'list-service-quotas',
      '--service-code',
      'ec2',
      '--quota-code',
      code,
    ],
    region,
  },),);
  return applied.get(code,) ?? defaultQuotaValueOf(await runAws({
    args: [
      'service-quotas',
      'get-aws-default-service-quota',
      '--service-code',
      'ec2',
      '--quota-code',
      code,
    ],
    region,
  },),);
}

/**
 Reads one region's limits, from the kept answer while it is young enough and
 from Amazon otherwise. A quota the account's list does not carry has its
 applied value unavailable, so Amazon's default for it is asked.

 @param region - region asked

 @param now - moment of the read

 @returns the two limits

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when Amazon refuses and no copy is kept

 @example
 ```ts
 const limits = await readLimits('us-east-1');
 ```
 */
export async function readLimits(
  region: string,
  now: Date = new Date(),
): Promise<AwsLimits> {
  /**
   This profile's kept answers.
   */
  const kept = await readKeptOffers(keptOffersPath(),);
  /**
   The kept limits of this region, when one is kept.
   */
  const held = kept.quotas?.[region];
  if ((held !== undefined)
    && isKeptAnswerFresh({
      maxAgeMs: KEPT_QUOTAS_MAX_AGE_MS,
      now,
      readAt: held.readAt,
    },)) {
    return {
      onDemand: held.onDemand,
      spot: held.spot,
    };
  }
  try {
    /**
     The two limits.
     */
    const [
      spot,
      onDemand,
    ] = await Promise.all([
      limitOf({
        code: SPOT_STANDARD_QUOTA_CODE,
        region,
      },),
      limitOf({
        code: ON_DEMAND_STANDARD_QUOTA_CODE,
        region,
      },),
    ],);
    /**
     The limits Amazon answered.
     */
    const limits = {
      onDemand,
      spot,
    };
    await rememberAwsLimits({
      limits,
      now,
      region,
    },);
    return limits;
  }
  catch (error: unknown) {
    if (error instanceof AwsSignInError)
      throw error;
    if ((held !== undefined)
      && readNotAfter({
        now,
        readAt: held.readAt,
      },)) {
      l.debug(`the kept AWS limits of ${region} stand in for a read that failed: ${caughtValueText(error,)}`,);
      return {
        onDemand: held.onDemand,
        spot: held.spot,
      };
    }
    throw error;
  }
}

/**
 Every instance type of every region, asked of one region that is near, and kept
 for a day: what a type holds does not change from region to region, and which
 region offers it shows in that region's prices. A copy a day old stays in use
 when it cannot be read anew.

 @param now - moment of the read

 @returns the types

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when the types cannot be read and no copy is kept

 @example
 ```ts
 const types = await readInstanceTypes(new Date());
 ```
 */
export async function readInstanceTypes(now: Date,): Promise<readonly AwsInstanceType[]> {
  /**
   This profile's kept answers.
   */
  const kept = await readKeptOffers(keptOffersPath(),);
  /**
   The kept copy, when one is kept.
   */
  const held = kept.instanceTypes;
  if ((held !== undefined)
    && isKeptAnswerFresh({
      maxAgeMs: KEPT_INSTANCE_TYPES_MAX_AGE_MS,
      now,
      readAt: held.readAt,
    },))
    return held.types;
  try {
    /**
     The types Amazon answered.
     */
    const types = instanceTypesOf(await runAws({
      args: [
        'ec2',
        'describe-instance-types',
        '--include-unsupported-in-region',
      ],
      region: AWS_ACCOUNT_REGION,
    },),);
    await rememberAwsInstanceTypes({
      now,
      types,
    },);
    return types;
  }
  catch (error: unknown) {
    if (error instanceof AwsSignInError)
      throw error;
    if ((held !== undefined)
      && readNotAfter({
        now,
        readAt: held.readAt,
      },))
      return held.types;
    throw error;
  }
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
  if ((held !== undefined) && (heldPrices !== undefined)
    && isKeptAnswerFresh({
      maxAgeMs: KEPT_SPOT_PRICES_MAX_AGE_MS,
      now,
      readAt: held.readAt,
    },)
    && ((held.asked === undefined)
      ? instanceTypes.every(function keptHere(type,) {
        return heldPrices.has(type,);
      },)
      : instanceTypes.every(function wasAsked(type,) {
        return held.asked?.includes(type,);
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
    const prices = spotPricesOf(await runAws({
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
      && readNotAfter({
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
    const prices = onDemandPricesOf(await runAws({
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
      && readNotAfter({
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
