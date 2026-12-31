/**
 Building Google Cloud create attempts for one zone and machine type: predefined
 fitting types, named types and custom E2 fallbacks, with each attempt priced from
 the Google Cloud price list.

 @module
 */

import { compareBy, } from '@monochromatic-dev/compare-by-core/ts';

import type { GcloudPriceListRead, } from '../price-lists/gcloud-price-list.ts';
import {
  memoryGiBForProcessors,
} from '../memory-for-a-rented-machine.ts';
import {
  DEFAULT_FLOOR_VCPUS,
  type SizeFloors,
  type SizeRequest,
} from '../size-request.ts';
import {
  bootDiskTypeForMachineType,
  NO_PRICE_ROW,
} from './config.ts';
import {
  GCLOUD_CUSTOM_VM_TYPE,
  GCLOUD_MEBIBYTES_PER_GIBIBYTE,
  type GcloudCreateAttempt,
  type GcloudCustomType,
} from './create-size-types.ts';
import {
  gcloudPriceListInfoOf,
  gcloudPriceRowOf,
} from './price-rows.ts';
import type { GcloudMachineType, } from './types.ts';

//region Building attempts

/**
 Reads one attempt's virtual CPUs.

 @param attempt - attempt to read

 @returns the attempt's vCPUs
 */
function attemptVcpus(attempt: GcloudCreateAttempt,): number {
  return attempt.vcpus;
}

/**
 Reads one attempt's memory.

 @param attempt - attempt to read

 @returns the attempt's memory in gibibytes
 */
function attemptMemory(attempt: GcloudCreateAttempt,): number {
  return attempt.memoryGiB;
}

/**
 Reads one attempt's machine type name.

 @param attempt - attempt to read

 @returns the machine type name
 */
function attemptMachineType(attempt: GcloudCreateAttempt,): string {
  return attempt.machineType;
}

/**
 Reads one attempt's zone.

 @param attempt - attempt to read

 @returns the zone name
 */
function attemptZone(attempt: GcloudCreateAttempt,): string {
  return attempt.zone;
}

/**
 Orders two attempts by size: vCPUs, then memory, then machine type, then zone.

 @param left - first attempt

 @param right - second attempt

 @returns negative, zero or positive in ascending size order

 @example
 ```ts
 compareGcloudAttemptsBySize({ left, right });
 ```
 */
export function compareGcloudAttemptsBySize({
  left,
  right,
}: {
  readonly left: GcloudCreateAttempt;
  readonly right: GcloudCreateAttempt;
},): number {
  /**
   Comparator applying the attempt keys in order.
   */
  const comparator = compareBy<GcloudCreateAttempt>({
    keys: [
      {
        select: attemptVcpus,
      },
      {
        select: attemptMemory,
      },
      {
        select: attemptMachineType,
        strings: 'locale',
      },
      {
        select: attemptZone,
        strings: 'locale',
      },
    ],
    label: compareGcloudAttemptsBySize.name,
  },);
  return comparator(
    left,
    right,
  );
}

/**
 Whether a machine type record meets both floors in effect.

 @param type - machine type record from the listing

 @param request - floors in effect

 @returns whether both present floors are met

 @example
 ```ts
 meetsGcloudFloors({ request: { memoryGiB: 8, vcpus: 4 }, type });
 ```
 */
export function meetsGcloudFloors({
  request,
  type,
}: {
  readonly request: SizeRequest;
  readonly type: GcloudMachineType;
},): boolean {
  if ((request.vcpus !== undefined) && (type.vcpus < request.vcpus))
    return false;
  if ((request.memoryGiB !== undefined) && (type.memoryGiB < request.memoryGiB))
    return false;
  return true;
}

/**
 Builds one predefined-type attempt for a zone and machine type record.

 @param type - machine type record the zone offers

 @param zone - zone the attempt stands in

 @param prices - Google Cloud price list answer

 @returns the attempt with its price row when the list prices it

 @example
 ```ts
 const attempt = predefinedAttempt({ prices, type, zone: 'us-central1-a' });
 ```
 */
export function predefinedAttempt({
  prices,
  type,
  zone,
}: {
  readonly prices: GcloudPriceListRead;
  readonly type: GcloudMachineType;
  readonly zone: string;
},): GcloudCreateAttempt {
  /**
   Price row for this type and region, when the price list carries both rates.
   */
  const priceRow = gcloudPriceRowOf({
    machineType: type.name,
    memoryGiB: type.memoryGiB,
    prices,
    region: type.region,
    vcpus: type.vcpus,
  },);
  return {
    architecture: type.architecture ?? 'X86_64',
    bootDiskType: ((priceRow === NO_PRICE_ROW)
      ? bootDiskTypeForMachineType(type.name,)
      : priceRow.bootDiskType),
    machineType: type.name,
    memoryGiB: type.memoryGiB,
    priceList: gcloudPriceListInfoOf(prices,),
    ...((priceRow === NO_PRICE_ROW) ? {} : { priceRow, }),
    region: type.region,
    vcpus: type.vcpus,
    zone,
  };
}

/**
 Groups machine types by the zone that offered them, keeping gcloud's order
 inside each zone.

 @param types - machine types read from the listing

 @returns each zone's types in the order gcloud listed them

 @example
 ```ts
 const grouped = gcloudTypesByZone(types);
 ```
 */
export function gcloudTypesByZone(types: readonly GcloudMachineType[],): Map<string, GcloudMachineType[]> {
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
 Builds the custom attempts for every selected zone, in zone order.

 @param zones - ordered selected zone names

 @param custom - custom dimensions and series

 @param prices - Google Cloud price list answer

 @returns one custom attempt per selected zone

 @example
 ```ts
 const attempts = customAttempts({ custom, prices, zones });
 ```
 */
export function customAttempts({
  custom,
  prices,
  zones,
}: {
  readonly custom: GcloudCustomType;
  readonly prices: GcloudPriceListRead;
  readonly zones: readonly string[];
},): readonly GcloudCreateAttempt[] {
  /**
   Memory in mebibytes, which the custom machine type name carries.
   */
  const memoryMiB = custom.memoryGiB * GCLOUD_MEBIBYTES_PER_GIBIBYTE;
  /**
   Displayed name of this custom machine type.
   */
  const machineType = `${custom.vmType}-custom-${String(custom.vcpus,)}-${String(memoryMiB,)}`;
  return zones.map(function oneCustomZoneAttempt(zone,): GcloudCreateAttempt {
    return {
      architecture: 'X86_64',
      bootDiskType: bootDiskTypeForMachineType(machineType,),
      custom,
      machineType,
      memoryGiB: custom.memoryGiB,
      priceList: gcloudPriceListInfoOf(prices,),
      region: zone.slice(
        0,
        zone.lastIndexOf('-',),
      ),
      vcpus: custom.vcpus,
      zone,
    };
  },);
}

/**
 Builds the named-type attempts for every selected zone that offers the named
 machine type.

 @param grouped - machine types grouped by zone

 @param named - machine type the caller named

 @param prices - Google Cloud price list answer

 @param zones - ordered selected zone names

 @returns ordered attempts, or empty when no selected zone offers the type

 @example
 ```ts
 const attempts = namedTypeAttempts({ grouped, named: 'n4-highcpu-4', prices, zones });
 ```
 */
export function namedTypeAttempts({
  grouped,
  named,
  prices,
  zones,
}: {
  readonly grouped: ReadonlyMap<string, readonly GcloudMachineType[]>;
  readonly named: string;
  readonly prices: GcloudPriceListRead;
  readonly zones: readonly string[];
},): readonly GcloudCreateAttempt[] {
  /**
   Attempts collected so far, in zone order.
   */
  const attempts: GcloudCreateAttempt[] = [];
  for (const zone of zones) {
    /**
     Record for the named type in this zone, when the zone offers it.
     */
    const found = (grouped.get(zone,) ?? [])
      .find(function sameName(type,) {
        return type.name === named;
      },);
    if (found !== undefined) {
      attempts.push(predefinedAttempt({
        prices,
        type: found,
        zone,
      },),);
    }
  }
  return attempts;
}

/**
 Builds the attempts for a create with floors: all fitting predefined types,
 or a custom type in every zone when no predefined type fits.

 @param floors - floors in effect

 @param grouped - machine types grouped by zone

 @param prices - Google Cloud price list answer

 @param zones - ordered selected zone names

 @returns attempts, never empty

 @example
 ```ts
 const attempts = floorAttempts({ floors, grouped, prices, zones });
 ```
 */
export function floorAttempts({
  architecture = 'X86_64',
  floors,
  grouped,
  prices,
  zones,
}: {
  readonly architecture?: string;
  readonly floors: SizeFloors;
  readonly grouped: ReadonlyMap<string, readonly GcloudMachineType[]>;
  readonly prices: GcloudPriceListRead;
  readonly zones: readonly string[];
},): readonly GcloudCreateAttempt[] {
  /**
   One attempt per type and zone that fits the floors.
   */
  const fitting: GcloudCreateAttempt[] = [];
  for (const zone of zones) {
    for (const type of grouped.get(zone,) ?? []) {
      if (((type.architecture ?? 'X86_64').toUpperCase() === architecture.toUpperCase())
        && meetsGcloudFloors({
          request: floors.request,
          type,
        },)) {
        fitting.push(predefinedAttempt({
          prices,
          type,
          zone,
        },),);
      }
    }
  }
  if (fitting.length > 0) {
    return fitting.toSorted(function comparedBySize(
      left,
      right,
    ) {
      return compareGcloudAttemptsBySize({
        left,
        right,
      },);
    },);
  }
  /**
   Custom dimensions used when no predefined type meets the floors: each number
   the caller wrote, or the default floor for the one it left out.
   */
  /**
   Processors the custom type is made with.
   */
  const customVcpus = floors.request
    .vcpus
    ?? DEFAULT_FLOOR_VCPUS;
  /**
   Custom machine dimensions used when no predefined type meets the floors.
   */
  const custom: GcloudCustomType = {
    memoryGiB: memoryGiBForProcessors({
      ...((floors.request
        .memoryGiB
        === undefined)
        ? {}
        : { memoryGiB: floors.request
          .memoryGiB, }),
      vcpus: customVcpus,
    },),
    vcpus: customVcpus,
    vmType: GCLOUD_CUSTOM_VM_TYPE,
  };
  return customAttempts({
    custom,
    prices,
    zones,
  },);
}

//endregion Building attempts
