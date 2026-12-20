/**
 Google Cloud Run job offers for the virtual provider: every region the Cloud
 Run price list names, at the job size the request's floors select, priced by
 the catalog's Jobs rates.

 @module
 */

import {
  cloudRunJobHourUsd,
  type CloudRunPriceListRead,
} from '../price-lists/cloudrun-price-list.ts';
import {
  NO_PRICE_RATE,
} from '../price-lists/price-list-types.ts';
import {
  cloudRunJobAllocation,
  GCLOUDRUN_DEFAULT_REGION,
} from './config.ts';

//region Types

/**
 One priced Google Cloud Run job offer the virtual provider may try.
 */
export type CloudRunPricedOffer = {
  /**
   Region the job is deployed in.
   */
  readonly region: string;
  /**
   vCPUs the job is given.
   */
  readonly vcpus: number;
  /**
   Memory the job is given, in gibibytes.
   */
  readonly memoryGiB: number;
  /**
   Hourly rate the price list gives, absent when unpriced.
   */
  readonly priceUsdPerHour?: number;
  /**
   Calendar day the price list was read, when one was read.
   */
  readonly priceReadOn?: string;
  /**
   Whether the price list was current, stale or unavailable.
   */
  readonly priceStatus: 'current' | 'stale' | 'unavailable';
  /**
   Why a stale or unavailable list fell back, when it did.
   */
  readonly priceReason?: string;
};

//endregion Types

//region Building offers

/**
 Builds every priced Cloud Run job offer a container request may try.

 @param args - container create request

 @param prices - Cloud Run price list read at the choice

 @returns ordered offers in region order

 @example
 ```ts
 const offers = gcloudRunPricedOffers({ args: { name: 'dev-01' }, prices });
 ```
 */
export function gcloudRunPricedOffers({
  args,
  prices,
}: {
  readonly args: {
    readonly name: string;
    readonly vcpus?: number;
    readonly memoryGiB?: number;
    readonly location?: string;
  };
  readonly prices: CloudRunPriceListRead;
},): readonly CloudRunPricedOffer[] {
  /**
   Job size this request selects.
   */
  const size = cloudRunJobAllocation({
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
  },);
  /**
   Regions the command line named, or every region the price list names.
   */
  const namedRegions = ((args.location === undefined) || (args.location === ''))
    ? []
    : args.location
      .split(',',)
      .map(function trim(region,) {
        return region.trim();
      },)
      .filter(function nonEmpty(region,) {
        return region !== '';
      },);
  /**
   Regions from the price list, each once.
   */
  const listedRegions = [...new Set((prices.entries ?? [])
    .map(function regionOf(entry,) {
      return entry.region;
    },),),];
  /**
   Regions offers are built for.
   */
  const regions = (namedRegions.length > 0)
    ? namedRegions
    : ((listedRegions.length > 0) ? listedRegions : [GCLOUDRUN_DEFAULT_REGION,]);
  return regions
    .map(function offerOfRegion(region,) {
      /**
       Hourly rate of this job in this region.
       */
      const hour = cloudRunJobHourUsd({
        memoryGiB: size.memoryGiB,
        prices,
        region,
        vcpus: size.vcpus,
      },);
      return {
        memoryGiB: size.memoryGiB,
        ...((hour === NO_PRICE_RATE) ? {} : { priceUsdPerHour: hour, }),
        ...((prices.readOn === undefined) ? {} : { priceReadOn: prices.readOn, }),
        ...((prices.reason === undefined) ? {} : { priceReason: prices.reason, }),
        priceStatus: prices.status,
        region,
        vcpus: size.vcpus,
      };
    },);
}

//endregion Building offers
