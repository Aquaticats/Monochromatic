/**
 Candidate machine types and zones of the Google Cloud size listing, priced from
 Google Cloud's own price list.

 @module
 */

import type { GcloudPriceListRead, } from '../price-lists/gcloud-price-list.ts';
import { byHourlyPrice, } from '../offer-order.ts';
import { NO_PRICE_RATE, } from '../price-lists/price-list-types.ts';
import {
  bootDiskTypeForMachineType,
  NO_PRICE_ROW,
  type GcloudPriceRow,
} from './config.ts';
import {
  gcloudPriceListInfoOf,
  gcloudPriceRowOf,
  type GcloudPriceListInfo,
} from './price-rows.ts';
import type { GcloudMachineType, } from './types.ts';

//region Candidates

/**
 Sentinel returned when no selected zone offers a named machine type.
 */
export const NO_CANDIDATE: unique symbol = Symbol('returned for a named machine type no selected zone offers');

/**
 One machine type offered in one zone, with the pinned price row for its region
 when the table has one.

 @example
 ```ts
 const candidate: GcloudCandidate = {
   machineType: 'n4-highcpu-4',
   memoryGiB: 8,
   priceRow: GCLOUD_PRICE_ROWS[0],
   region: 'northamerica-northeast1',
   vcpus: 4,
   zone: 'northamerica-northeast1-a',
 };
 ```
 */
export type GcloudCandidate = {
  /**
   Machine type name.
   */
  readonly machineType: string;
  /**
   Virtual CPUs the type has.
   */
  readonly vcpus: number;
  /**
   Memory the type has, in gibibytes.
   */
  readonly memoryGiB: number;
  /**
   Zone the type is offered in.
   */
  readonly zone: string;
  /**
   Region the zone belongs to.
   */
  readonly region: string;
  /**
   Price row for this machine type in this region, or absent when the list
   prices neither model.
   */
  readonly priceRow?: GcloudPriceRow;
  /**
   Facts about the price list this candidate's row names.
   */
  readonly priceList: GcloudPriceListInfo;
};

/**
 Builds one candidate from a machine type record and the pinned price table.

 @param type - machine type read from the listing

 @returns the candidate

 @example
 ```ts
 const candidate = candidateOf(type);
 ```
 */
export function candidateOf({
  prices,
  type,
}: {
  readonly prices: GcloudPriceListRead;
  readonly type: GcloudMachineType;
},): GcloudCandidate {
  /**
   Price row for this type in this zone's region, when the price list prices it.
   */
  const priceRow = gcloudPriceRowOf({
    machineType: type.name,
    memoryGiB: type.memoryGiB,
    prices,
    region: type.region,
    vcpus: type.vcpus,
  },);
  return {
    machineType: type.name,
    memoryGiB: type.memoryGiB,
    priceList: gcloudPriceListInfoOf(prices,),
    ...((priceRow === NO_PRICE_ROW) ? {} : { priceRow, }),
    region: type.region,
    vcpus: type.vcpus,
    zone: type.zone,
  };
}

/**
 The words telling candidates of equal size apart.

 @param candidate - candidate

 @returns machine type and zone
 */
function typeThenZone(candidate: GcloudCandidate,): readonly string[] {
  return [
    candidate.machineType,
    candidate.zone,
  ];
}

/**
 A candidate's pinned spot rate.

 @param candidate - candidate

 @returns USD per hour, or {@link NO_PRICE_RATE}
 */
function spotRate(candidate: GcloudCandidate,): number | typeof NO_PRICE_RATE {
  return candidate.priceRow
    ?.spotUsdPerHour
    ?? NO_PRICE_RATE;
}

/**
 Orders candidates cheapest first by the pinned spot rate, with unpriced
 candidates after every priced one and sorted by size.

 @returns a comparator for `toSorted`

 @example
 ```ts
 candidates.toSorted(byPinnedPrice());
 ```
 */
export function byPinnedPrice(): (
  left: GcloudCandidate,
  right: GcloudCandidate,
) => number {
  return byHourlyPrice<GcloudCandidate>({
    namesOf: typeThenZone,
    priceOf: spotRate,
  },);
}

//endregion Candidates

/**
 Groups the machine types the listing answered by their zone, keeping gcloud's
 order inside each zone.

 @param types - machine types read from the listing

 @returns each zone's types in the order gcloud listed them

 @example
 ```ts
 const byZone = typesByZone(types);
 ```
 */
export function typesByZone(types: readonly GcloudMachineType[],): Map<string, GcloudMachineType[]> {
  /**
   Types per zone, built once.
   */
  const grouped = new Map<string, GcloudMachineType[]>();
  for (const type of types) {
    /**
     Types already collected for this zone.
     */
    const forZone = grouped.get(type.zone,);
    if (forZone === undefined) {
      grouped.set(
        type.zone,
        [type,],
      );
    }
    else {
      forZone.push(type,);
    }
  }
  return grouped;
}

/**
 The candidate a named machine type makes in the first selected zone that
 offers it, or `undefined` when no selected zone offers it.

 @param named - machine type name the caller chose

 @param zones - ordered selected zones

 @param grouped - machine types grouped by zone

 @returns the candidate, or `undefined`

 @example
 ```ts
 const named = namedCandidate({ grouped, named: 'n4-highcpu-4', zones });
 ```
 */
export function namedCandidate({
  grouped,
  named,
  prices,
  zones,
}: {
  readonly grouped: ReadonlyMap<string, readonly GcloudMachineType[]>;
  readonly named: string;
  readonly prices: GcloudPriceListRead;
  readonly zones: readonly string[];
},): GcloudCandidate | typeof NO_CANDIDATE {
  for (const zone of zones) {
    /**
     Types offered in this zone.
     */
    const offered = grouped.get(zone,) ?? [];
    for (const type of offered) {
      if (type.name === named) {
        return candidateOf({
          prices,
          type,
        },);
      }
    }
  }
  return NO_CANDIDATE;
}
