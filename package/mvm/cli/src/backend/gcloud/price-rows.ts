/**
 Building one Google Cloud machine's hourly price row from the provider price
 list, and naming the list's read date or fallback in lines a person reads.

 No price is written into this module: every rate comes from the price list read
 from the Cloud Billing Catalog or its dated copy.

 @module
 */

import {
  gcloudMachineHourUsd,
  type GcloudPriceListRead,
} from '../price-lists/gcloud-price-list.ts';
import {
  priceListClause,
  type PriceListFacts,
} from '../price-lists/price-list-clause.ts';
import { NO_PRICE_RATE, } from '../price-lists/price-list-types.ts';
import {
  bootDiskTypeForMachineType,
  NO_PRICE_ROW,
  type GcloudPriceRow,
} from './config.ts';

//region Price list facts

/**
 Facts a line names about the Google Cloud price list it read.

 @example
 ```ts
 const info: GcloudPriceListInfo = { readOn: '2026-12-19', status: 'current' };
 ```
 */
export type GcloudPriceListInfo = PriceListFacts;

/**
 Extracts the facts a line prints about one price list read.

 @param prices - price list answer

 @returns status, read date and fallback reason when present

 @example
 ```ts
 gcloudPriceListInfoOf(prices);
 ```
 */
export function gcloudPriceListInfoOf(prices: GcloudPriceListRead,): GcloudPriceListInfo {
  return {
    status: prices.status,
    ...((prices.readOn === undefined) ? {} : { readOn: prices.readOn, }),
    ...((prices.reason === undefined) ? {} : { reason: prices.reason, }),
  };
}

/**
 Builds the clause naming the Google Cloud price list's read date, or its named
 fallback when stale or unavailable.

 @param info - price list facts

 @returns one clause a line can carry

 @example
 ```ts
 gcloudPriceListClause({ status: 'current', readOn: '2026-12-19' }); // 'Google Cloud price list read on 2026-12-19'
 ```
 */
export function gcloudPriceListClause(info: GcloudPriceListInfo,): string {
  return priceListClause({
    info,
    provider: 'Google Cloud',
  },);
}

//endregion Price list facts

//region Price row

/**
 Builds one machine type's price row from the Google Cloud price list.

 @param machineType - predefined machine type name

 @param vcpus - virtual CPUs the type has

 @param memoryGiB - memory the type has

 @param region - Compute Engine region

 @param prices - Google Cloud price list answer

 @returns the price row, or {@link NO_PRICE_ROW} when the list prices neither model

 @example
 ```ts
 gcloudPriceRowOf({ machineType: 'n4-highcpu-4', vcpus: 4, memoryGiB: 8, region: 'northamerica-northeast1', prices });
 ```
 */
export function gcloudPriceRowOf({
  machineType,
  memoryGiB,
  prices,
  region,
  vcpus,
}: {
  readonly machineType: string;
  readonly vcpus: number;
  readonly memoryGiB: number;
  readonly region: string;
  readonly prices: GcloudPriceListRead;
},): GcloudPriceRow | typeof NO_PRICE_ROW {
  if ((prices.entries === undefined) || (prices.readOn === undefined))
    return NO_PRICE_ROW;
  /**
   Spot hourly rate from the catalog's Preemptible rows, or the no-rate sentinel.
   */
  const spot = gcloudMachineHourUsd({
    machineType,
    memoryGiB,
    prices,
    region,
    usage: 'Preemptible',
    vcpus,
  },);
  /**
   Standard hourly rate from the catalog's OnDemand rows, or the no-rate sentinel.
   */
  const standard = gcloudMachineHourUsd({
    machineType,
    memoryGiB,
    prices,
    region,
    usage: 'OnDemand',
    vcpus,
  },);
  if ((spot === NO_PRICE_RATE) && (standard === NO_PRICE_RATE))
    return NO_PRICE_ROW;
  return {
    bootDiskType: bootDiskTypeForMachineType(machineType,),
    machineType,
    memoryGiB,
    priceStatus: (prices.status === 'stale') ? 'stale' : 'current',
    ...((prices.reason === undefined) ? {} : { priceReason: prices.reason, }),
    readOn: prices.readOn,
    region,
    ...((spot === NO_PRICE_RATE) ? {} : { spotUsdPerHour: spot, }),
    ...((standard === NO_PRICE_RATE) ? {} : { standardUsdPerHour: standard, }),
    vcpus,
  };
}

//endregion Price row
