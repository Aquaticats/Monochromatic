/**
 Reading Amazon's answers through the kept offers file, remembering what was
 asked now, and dropping the answer a refusal of Amazon's contradicts.

 One file stands for each profile, so another profile or a sign-in that ended
 is never answered from what an earlier one kept. The file is updated under a
 queue within one process so parallel regions do not lose one another's
 entries, and each write publishes a whole file, so two programs at once leave
 a whole file and the later writer wins.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  keptOffersPath,
  readKeptOffers,
  writeKeptOffers,
  type KeptAwsOffers,
} from './kept-offers-file.ts';
import type {
  AwsInstanceType,
  AwsSpotPrice,
} from './records.ts';
import type { AwsOnDemandPrice, } from './records-on-demand.ts';
import { refusalKindOfCode, } from './refusal-kinds.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Queue

/**
 Tail of the updates of one kept file, so read, change and write of one
 process's parallel regions never overwrite one another.
 */
const pendingUpdates = new Map<string, Promise<void>>();

/**
 Changes one profile's kept answers and publishes the result.

 @param dir - folder of the kept answers

 @param profile - profile every call names

 @param update - answers the change produces, or undefined when nothing changes

 @throws the read's or the write's failure

 @example
 ```ts
 await updateKeptOffers({ update: (offers) => ({ ...offers, quotas: undefined }) });
 ```
 */
export async function updateKeptOffers({
  dir,
  profile,
  update,
}: {
  readonly dir?: string;
  readonly profile?: string;
  readonly update: (offers: KeptAwsOffers,) => KeptAwsOffers | undefined;
},): Promise<void> {
  /**
   File this update changes.
   */
  const path = keptOffersPath({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
  },);
  /**
   Update of this file that ran before, or none.
   */
  const earlier = pendingUpdates.get(path,) ?? Promise.resolve();
  /**
   This update, after the earlier ones finished, whether they succeeded or not.
   */
  const current = earlier.catch(function earlierFailed() {
    return undefined;
  },)
    .then(async function apply() {
      /**
       Answers on disk now.
       */
      const offers = await readKeptOffers(path,);
      /**
       Answers after the change, when it changed anything.
       */
      const changed = update(offers,);
      if (changed === undefined)
        return;
      await writeKeptOffers({
        offers: changed,
        path,
      },);
    },);
  pendingUpdates.set(
    path,
    current,
  );
  try {
    await current;
  }
  finally {
    if (pendingUpdates.get(path,) === current)
      pendingUpdates.delete(path,);
  }
}

/**
 Remembers a change to the kept answers, logging a write that failed so the
 next read asks again.

 @param failure - words naming what failed and what the next read does

 @param dir - folder of the kept answers

 @param profile - profile every call names

 @param update - the change
 */
async function remember({
  failure,
  dir,
  profile,
  update,
}: {
  readonly failure: string;
  readonly dir?: string;
  readonly profile?: string;
  readonly update: (offers: KeptAwsOffers,) => KeptAwsOffers | undefined;
},): Promise<void> {
  try {
    await updateKeptOffers({
      ...((dir === undefined) ? {} : { dir, }),
      ...((profile === undefined) ? {} : { profile, }),
      update,
    },);
  }
  catch (error: unknown) {
    // No caller needs the answer kept: the next one asks again.
    l.warn(`${failure}: ${caughtValueText(error,)}`,);
  }
}

//endregion Queue

//region Remembering

/**
 Keeps the instance types read at this moment.

 @param types - types asked of Amazon

 @param now - moment of the read

 @param dir - folder of the kept answers

 @param profile - profile every call names
 */
export async function rememberAwsInstanceTypes({
  types,
  now,
  dir,
  profile,
}: {
  readonly types: readonly AwsInstanceType[];
  readonly now: Date;
  readonly dir?: string;
  readonly profile?: string;
},): Promise<void> {
  await remember({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withTypes(offers,) {
      return {
        ...offers,
        instanceTypes: {
          readAt: now.toISOString(),
          types,
        },
      };
    },
    failure: 'the AWS instance types could not be kept, so the next read asks again',
  },);
}

/**
 Keeps one region's quotas read at this moment.

 @param region - region asked

 @param limits - the two quota values

 @param now - moment of the read

 @param dir - folder of the kept answers

 @param profile - profile every call names
 */
export async function rememberAwsLimits({
  region,
  limits,
  now,
  dir,
  profile,
}: {
  readonly region: string;
  readonly limits: {
    readonly spot: number;
    readonly onDemand: number;
  };
  readonly now: Date;
  readonly dir?: string;
  readonly profile?: string;
},): Promise<void> {
  await remember({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withLimits(offers,) {
      return {
        ...offers,
        quotas: {
          ...(offers.quotas ?? {}),
          [region]: {
            onDemand: limits.onDemand,
            readAt: now.toISOString(),
            spot: limits.spot,
          },
        },
      };
    },
    failure: `the AWS limits in ${region} could not be kept, so the next read asks again`,
  },);
}

/**
 Keeps one region's spot prices read at this moment.

 @param region - region asked

 @param prices - price of each type the history named

 @param asked - types asked of the history

 @param now - moment of the read

 @param dir - folder of the kept answers

 @param profile - profile every call names
 */
export async function rememberAwsSpotPrices({
  region,
  prices,
  asked,
  now,
  dir,
  profile,
}: {
  readonly region: string;
  readonly prices: readonly AwsSpotPrice[];
  readonly asked: readonly string[];
  readonly now: Date;
  readonly dir?: string;
  readonly profile?: string;
},): Promise<void> {
  await remember({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withSpotPrices(offers,) {
      return {
        ...offers,
        spotPrices: {
          ...(offers.spotPrices ?? {}),
          [region]: {
            asked,
            prices,
            readAt: now.toISOString(),
          },
        },
      };
    },
    failure: `the AWS spot prices in ${region} could not be kept, so the next read asks again`,
  },);
}

/**
 Keeps one region's on-demand prices read at this moment.

 @param region - region asked

 @param prices - price of each type the price list named

 @param now - moment of the read

 @param dir - folder of the kept answers

 @param profile - profile every call names
 */
export async function rememberAwsOnDemandPrices({
  region,
  prices,
  now,
  dir,
  profile,
}: {
  readonly region: string;
  readonly prices: readonly AwsOnDemandPrice[];
  readonly now: Date;
  readonly dir?: string;
  readonly profile?: string;
},): Promise<void> {
  await remember({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withOnDemandPrices(offers,) {
      return {
        ...offers,
        onDemandPrices: {
          ...(offers.onDemandPrices ?? {}),
          [region]: {
            asked,
            prices,
            readAt: now.toISOString(),
          },
        },
      };
    },
    failure: `the AWS on-demand prices in ${region} could not be kept, so the next read asks again`,
  },);
}

//endregion Remembering

//region Forgetting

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
  await remember({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withoutTypes(offers,) {
      if (offers.instanceTypes === undefined)
        return undefined;
      return {
        ...((offers.quotas === undefined) ? {} : { quotas: offers.quotas, }),
        ...((offers.spotPrices === undefined) ? {} : { spotPrices: offers.spotPrices, }),
        ...((offers.onDemandPrices === undefined) ? {} : { onDemandPrices: offers.onDemandPrices, }),
      };
    },
    failure: 'the AWS instance types could not be thrown away',
  },);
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
  await remember({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withoutQuota(offers,) {
      if (offers.quotas?.[region] === undefined)
        return undefined;
      return {
        ...offers,
        quotas: Object.fromEntries(Object.entries(offers.quotas,)
          .filter(function keepsOther([other,]) {
            return other !== region;
          },),),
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
  await remember({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withoutSpotPrices(offers,) {
      if (offers.spotPrices?.[region] === undefined)
        return undefined;
      return {
        ...offers,
        spotPrices: Object.fromEntries(Object.entries(offers.spotPrices,)
          .filter(function keepsOther([other,]) {
            return other !== region;
          },),),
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
  await remember({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withoutOnDemandPrices(offers,) {
      if (offers.onDemandPrices?.[region] === undefined)
        return undefined;
      return {
        ...offers,
        onDemandPrices: Object.fromEntries(Object.entries(offers.onDemandPrices,)
          .filter(function keepsOther([other,]) {
            return other !== region;
          },),),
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
],);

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
