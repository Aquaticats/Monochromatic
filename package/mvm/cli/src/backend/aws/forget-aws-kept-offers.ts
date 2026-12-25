/**
 Dropping the kept answers a refusal of Amazon's contradicts, so that the next
 read asks anew.

 @module
 */

import {
  changeAwsKeptOffers,
  NO_KEPT_CHANGE,
} from './kept-offers.ts';
import type { KeptAwsOffers, } from './kept-offers-file.ts';
import { refusalKindOfCode, } from './refusal-kinds.ts';

//region Forgetting

/**
 Kept answers without the instance types, or {@link NO_KEPT_CHANGE} when none
 are kept.

 @param offers - kept answers

 @returns the answers without types, or {@link NO_KEPT_CHANGE}

 @example
 ```ts
 withoutInstanceTypes({}); // NO_KEPT_CHANGE
 ```
 */
function withoutInstanceTypes(
  offers: Readonly<KeptAwsOffers>,
): KeptAwsOffers | typeof NO_KEPT_CHANGE {
  if (offers.instanceTypes === undefined)
    return NO_KEPT_CHANGE;
  return {
    ...((offers.quotas === undefined) ? {} : { quotas: offers.quotas, }),
    ...((offers.spotPrices === undefined) ? {} : { spotPrices: offers.spotPrices, }),
    ...((offers.onDemandPrices === undefined) ? {} : { onDemandPrices: offers.onDemandPrices, }),
  };
}

/**
 Throws away the kept instance types after Amazon refused a type as gone or
 not supported, so the next read asks for the types anew.

 @param dir - folder of the kept answers

 @param profile - profile every call names

 @example
 ```ts
 await forgetAwsKeptInstanceTypes();
 ```
 */
export async function forgetAwsKeptInstanceTypes({
  dir,
  profile,
}: {
  readonly dir?: string;
  readonly profile?: string;
} = {},): Promise<void> {
  await changeAwsKeptOffers({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: withoutInstanceTypes,
    failure: 'the AWS instance types could not be thrown away',
  },);
}

/**
 Entries of one region-keyed record with one region left out.

 @param held - record by region

 @param region - region whose entry is left out

 @returns the other entries

 @example
 ```ts
 entriesWithout({ held: { 'us-east-1': 1, 'eu-west-1': 2 }, region: 'us-east-1' }); // { 'eu-west-1': 2 }
 ```
 */
function entriesWithout<Value,>({
  held,
  region,
}: {
  readonly held: Readonly<Record<string, Value>>;
  readonly region: string;
},): Record<string, Value> {
  return Object.fromEntries(Object.entries(held,)
    .filter(function keepsOther([other,]) {
      return other !== region;
    },),);
}

/**
 Throws away one region's kept quotas after Amazon refused a request for a
 limit of the account, so the next read asks the limits anew.

 @param region - region whose limits are thrown away

 @param dir - folder of the kept answers

 @param profile - profile every call names

 @example
 ```ts
 await forgetAwsKeptQuota({ region: 'us-east-1' });
 ```
 */
export async function forgetAwsKeptQuota({
  region,
  dir,
  profile,
}: {
  readonly region: string;
  readonly dir?: string;
  readonly profile?: string;
},): Promise<void> {
  await changeAwsKeptOffers({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withoutQuota(offers,) {
      /**
       Kept quota values of every region, when any are kept.
       */
      const held = offers.quotas;
      if ((held === undefined) || (held[region] === undefined))
        return NO_KEPT_CHANGE;
      return {
        ...offers,
        quotas: entriesWithout({
          held,
          region,
        },),
      };
    },
    failure: `the AWS limits in ${region} could not be thrown away`,
  },);
}

/**
 Throws away one region's kept spot prices after Amazon refused a spot price
 above what was asked, so the next read asks them anew.

 @param region - region whose spot prices are thrown away

 @param dir - folder of the kept answers

 @param profile - profile every call names

 @example
 ```ts
 await forgetAwsKeptSpotPrices({ region: 'us-east-1' });
 ```
 */
export async function forgetAwsKeptSpotPrices({
  region,
  dir,
  profile,
}: {
  readonly region: string;
  readonly dir?: string;
  readonly profile?: string;
},): Promise<void> {
  await changeAwsKeptOffers({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withoutSpotPrices(offers,) {
      /**
       Kept spot prices of every region, when any are kept.
       */
      const held = offers.spotPrices;
      if ((held === undefined) || (held[region] === undefined))
        return NO_KEPT_CHANGE;
      return {
        ...offers,
        spotPrices: entriesWithout({
          held,
          region,
        },),
      };
    },
    failure: `the AWS spot prices in ${region} could not be thrown away`,
  },);
}

/**
 Throws away one region's kept on-demand prices after a refusal contradicts
 them, so the next read asks them anew.

 @param region - region whose on-demand prices are thrown away

 @param dir - folder of the kept answers

 @param profile - profile every call names

 @example
 ```ts
 await forgetAwsKeptOnDemandPrices({ region: 'us-east-1' });
 ```
 */
export async function forgetAwsKeptOnDemandPrices({
  region,
  dir,
  profile,
}: {
  readonly region: string;
  readonly dir?: string;
  readonly profile?: string;
},): Promise<void> {
  await changeAwsKeptOffers({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withoutOnDemandPrices(offers,) {
      /**
       Kept on-demand prices of every region, when any are kept.
       */
      const held = offers.onDemandPrices;
      if ((held === undefined) || (held[region] === undefined))
        return NO_KEPT_CHANGE;
      return {
        ...offers,
        onDemandPrices: entriesWithout({
          held,
          region,
        },),
      };
    },
    failure: `the AWS on-demand prices in ${region} could not be thrown away`,
  },);
}

//endregion Forgetting

//region Refusals

/**
 Whether Amazon's words say an instance type asked for is gone or not supported.

 @param message - refusal words

 @returns whether they name an invalid or unsupported type
 */
function isGoneTypeWords(message: string,): boolean {
  /**
   The words in lowercase, so the match does not depend on their case.
   */
  const words = message.toLowerCase();
  return words.includes('instance type',)
    && (words.includes('invalid',)
      || words.includes('not supported',)
      || words.includes('not exist',)
      || words.includes('unsupported'));
}

/**
 Codes saying a type is gone or not supported where it was asked.
 */
const GONE_TYPE_CODES: ReadonlySet<string> = new Set([
  'InvalidInstanceType',
  'UnsupportedInstanceType',
]);

/**
 Drops every kept answer a refusal of one fleet request contradicts: a type
 gone drops the instance types, a limit of the account drops that region's
 quotas, and a spot price above what was asked drops that region's spot prices.

 @param region - region of the request

 @param refusals - Amazon's codes and words

 @param dir - folder of the kept answers

 @param profile - profile every call names

 @example
 ```ts
 await noteAwsFleetRefusals({ refusals: [{ code: 'VcpuLimitExceeded', message: '' }], region: 'us-east-1' });
 ```
 */
export async function noteAwsFleetRefusals({
  region,
  refusals,
  dir,
  profile,
}: {
  readonly region: string;
  readonly refusals: readonly {
    readonly code: string;
    readonly message: string;
  }[];
  readonly dir?: string;
  readonly profile?: string;
},): Promise<void> {
  /**
   Shared arguments of each drop.
   */
  const place = {
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
  };
  for (const refusal of refusals) {
    if (GONE_TYPE_CODES.has(refusal.code,)
      || isGoneTypeWords(refusal.message,)) {
      // oxlint-disable-next-line no-await-in-loop -- one drop per distinct refusal
      await forgetAwsKeptInstanceTypes(place,);
      continue;
    }
    if (refusal.code === 'SpotMaxPriceTooLow') {
      // oxlint-disable-next-line no-await-in-loop -- one drop per distinct refusal
      await forgetAwsKeptSpotPrices({
        ...place,
        region,
      },);
      continue;
    }
    if (refusalKindOfCode(refusal.code,) === 'quota') {
      // oxlint-disable-next-line no-await-in-loop -- one drop per distinct refusal
      await forgetAwsKeptQuota({
        ...place,
        region,
      },);
    }
  }
}

//endregion Refusals
