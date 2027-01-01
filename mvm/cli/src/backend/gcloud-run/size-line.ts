/**
 Price words of a Google Cloud Run job from Google Cloud's own price list.

 @module
 */

import {
  cloudRunJobHourUsd,
  readCloudRunPriceList,
} from '../price-lists/cloudrun-price-list.ts';
import {
  NO_PRICE_RATE,
  type PriceListRead,
} from '../price-lists/price-list-types.ts';

//region Constants

/**
 Decimals an answer line prints an hourly price with.
 */
const PRICE_DECIMALS: number = 4;

//endregion Constants

//region Words

/**
 Builds the price words of one Cloud Run job from a price list answer.

 @param memoryGiB - memory the job is given, in gibibytes

 @param prices - Cloud Run price list answer

 @param region - region the job stands in

 @param vcpus - vCPUs the job is given

 @returns price, region and read-date clause

 @example
 ```ts
 const words = priceOfJobFromList({ memoryGiB: 1, prices, region: 'us-central1', vcpus: 1 });
 ```
 */
export function priceOfJobFromList({
  memoryGiB,
  prices,
  region,
  vcpus,
}: {
  readonly memoryGiB: number;
  readonly prices: PriceListRead<readonly {
    readonly region: string;
    readonly resource: 'CPU' | 'RAM';
    readonly usdPerHour: number;
  }[]>;
  readonly region: string;
  readonly vcpus: number;
},): string {
  /**
   Hourly rate of this job.
   */
  const hour = cloudRunJobHourUsd({
    memoryGiB,
    prices,
    region,
    vcpus,
  },);
  /**
   Read-date clause.
   */
  const readOn = (prices.readOn === undefined) ? 'no price-read date' : `price list read on ${prices.readOn}`;
  if (hour === NO_PRICE_RATE) {
    return `price unknown in region ${region}, ${readOn} (fallback: ${
      prices.reason ?? 'Cloud Run price list unreadable'
    })`;
  }
  /**
   Stale prefix of the read-date clause.
   */
  const stale = (prices.status === 'stale') ? 'stale ' : '';
  return `${hour.toFixed(PRICE_DECIMALS,)} USD per hour in region ${region}, ${stale}${readOn}`;
}

/**
 Reads Google Cloud's Cloud Run prices at this choice and answers the price
 words for one job.

 @param memoryGiB - memory the job is given, in gibibytes

 @param region - region the job stands in

 @param vcpus - vCPUs the job is given

 @returns price, region and read-date clause

 @example
 ```ts
 const words = await priceWordsOfJob({ memoryGiB: 1, region: 'us-central1', vcpus: 1 });
 ```
 */
export async function priceWordsOfJob({
  memoryGiB,
  region,
  vcpus,
}: {
  readonly memoryGiB: number;
  readonly region: string;
  readonly vcpus: number;
},): Promise<string> {
  /**
   Cloud Run prices read at this choice.
   */
  const prices = await readCloudRunPriceList();
  return priceOfJobFromList({
    memoryGiB,
    prices,
    region,
    vcpus,
  },);
}

//endregion Words
