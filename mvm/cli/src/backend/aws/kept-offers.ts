/**
 Remembering the answers Amazon gave in the kept offers file, and the queued
 whole-file update that two parallel regions of one process share.

 One file stands for each profile, so another profile or a sign-in that ended is
 never answered from what an earlier one kept. The file is updated under a queue
 within one process so parallel regions do not lose one another's entries, and
 each write publishes a whole file, so two programs at once leave a whole file
 and the later writer wins.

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

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Queue

/**
 Returned by a change that leaves the kept answers as they stood, so no write
 happens.
 */
export const NO_KEPT_CHANGE: unique symbol = Symbol(
  'returned when an update of the kept AWS offers changed nothing',
);

/**
 Tail of the updates of one kept file, so read, change and write of one
 process's parallel regions never overwrite one another.
 */
const pendingUpdates = new Map<string, Promise<void>>();

/**
 Changes one profile's kept answers and publishes the result.

 @param update - answers the change produces, or {@link NO_KEPT_CHANGE} when nothing changes

 @param dir - folder of the kept answers

 @param profile - profile every call names

 @throws the read's or the write's failure

 @example
 ```ts
 await updateKeptOffers({ update: function clearQuotas(offers) { return { ...offers }; } });
 ```
 */
export async function updateKeptOffers({
  update,
  dir,
  profile,
}: {
  readonly update: (offers: Readonly<KeptAwsOffers>,) => KeptAwsOffers | typeof NO_KEPT_CHANGE;
  readonly dir?: string;
  readonly profile?: string;
},): Promise<void> {
  /**
   File this update changes.
   */
  const path = keptOffersPath({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
  },);
  /**
   Applies the change on the answers on disk now.
   */
  async function apply(): Promise<void> {
    /**
     Answers on disk now.
     */
    const offers = await readKeptOffers(path,);
    /**
     Answers after the change, when it changed anything.
     */
    const changed = update(offers,);
    if (changed === NO_KEPT_CHANGE)
      return;
    await writeKeptOffers({
      offers: changed,
      path,
    },);
  }
  /**
   Update of this file that ran before, or none.
   */
  const earlier = pendingUpdates.get(path,) ?? Promise.resolve();
  /**
   This update, after the earlier ones finished, whether they succeeded or not.
   */
  const current = (async function afterEarlier(): Promise<void> {
    try {
      await earlier;
    }
    catch (earlierError: unknown) {
      // An earlier update's failure is told to its own caller; this update still runs.
      l.debug(`an earlier update of the kept AWS offers failed: ${caughtValueText(earlierError,)}`,);
    }
    await apply();
  })();
  pendingUpdates.set(
    path,
    current,
  );
  /**
   Removes this run from the queue when it is still the last.
   */
  function settled(): void {
    if (pendingUpdates.get(path,) === current)
      pendingUpdates.delete(path,);
  }
  try {
    await current;
  }
  catch (error: unknown) {
    settled();
    throw error;
  }
  settled();
}

/**
 Changes one profile's kept answers, logging a failure so the next read asks
 again.

 @param failure - words naming what failed and what the next read does

 @param update - answers the change produces, or {@link NO_KEPT_CHANGE} when nothing changes

 @param dir - folder of the kept answers

 @param profile - profile every call names

 @example
 ```ts
 await changeAwsKeptOffers({ failure: 'nothing was kept', update: function keep(offers) { return offers; } });
 ```
 */
export async function changeAwsKeptOffers({
  failure,
  update,
  dir,
  profile,
}: {
  readonly failure: string;
  readonly update: (offers: Readonly<KeptAwsOffers>,) => KeptAwsOffers | typeof NO_KEPT_CHANGE;
  readonly dir?: string;
  readonly profile?: string;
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

 @example
 ```ts
 const types = await rememberAwsInstanceTypes({ now: new Date(), types: [] });
 ```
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
  await changeAwsKeptOffers({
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

 @example
 ```ts
 await rememberAwsLimits({ limits: { onDemand: 5, spot: 5 }, now: new Date(), region: 'us-east-1' });
 ```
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
  await changeAwsKeptOffers({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withLimits(offers,) {
      return {
        ...offers,
        quotas: {
          ...offers.quotas,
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

 @example
 ```ts
 await rememberAwsSpotPrices({ asked: ['m7i.xlarge'], now: new Date(), prices: [], region: 'us-east-1' });
 ```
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
  await changeAwsKeptOffers({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withSpotPrices(offers,) {
      return {
        ...offers,
        spotPrices: {
          ...offers.spotPrices,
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

 @example
 ```ts
 await rememberAwsOnDemandPrices({ now: new Date(), prices: [], region: 'us-east-1' });
 ```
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
  await changeAwsKeptOffers({
    ...((dir === undefined) ? {} : { dir, }),
    ...((profile === undefined) ? {} : { profile, }),
    update: function withOnDemandPrices(offers,) {
      return {
        ...offers,
        onDemandPrices: {
          ...offers.onDemandPrices,
          [region]: {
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
