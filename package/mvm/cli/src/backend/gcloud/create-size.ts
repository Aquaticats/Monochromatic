/**
 Choosing the machine type and the ordered zone attempts a Google Cloud create
 uses.

 A named machine type is used exactly as typed and tried in each selected zone
 that offers it. A create with floors takes the cheapest fitting predefined type
 by the pinned spot rate read on 2026-12-19, falls back to the smallest fitting
 type when no price row exists, and skips a zone that does not offer the type.
 When no predefined type meets the floors, a custom E type is made at the floors
 (the cheapest measured N/E family in the pinned table), with the published 5%
 custom-machine premium named on the line.

 @module
 */

import {
  DEFAULT_FLOOR_MEMORY_GIB,
  DEFAULT_FLOOR_VCPUS,
  floorsInEffect,
  type SizeFloors,
  type SizeRequest,
} from '../size-request.ts';
import {
  bootDiskTypeForMachineType,
  gcloudPriceRowOf,
  NO_PRICE_ROW,
  type GcloudBootDiskType,
  type GcloudPriceRow,
} from './config.ts';
import { listGcloudMachineTypes, } from './machine-presence.ts';
import type { GcloudProject, } from './runner.ts';
import type { GcloudMachineType, } from './types.ts';

//region Constants

/**
 Custom machine series this backend makes: E2, whose pinned standard row is the
 cheapest measured N or E family row in the pinned table, and which
 `gcloud compute instances create --help` of 596.0.1 names among the accepted
 `--custom-vm-type` series.

 The 5% on-demand premium over predefined types is the published custom-machine
 rule recorded in `doc/planning/google-cloud-in-place-of-beam.md`
 ("Machine types and sizes"), read on 2026-12-19.
 */
export const GCLOUD_CUSTOM_VM_TYPE = 'e2';

/**
 Custom-machine price premium over the predefined on-demand rate, as a fraction,
 from the published custom-machine rule of 2026-12-19
 (`doc/planning/google-cloud-in-place-of-beam.md`, "Machine types and sizes").
 */
export const GCLOUD_CUSTOM_MACHINE_PREMIUM = 0.05;

/**
 Outstanding provisioning models, in the order a create tries them in one zone.
 */
export type GcloudProvisioningModel = 'SPOT' | 'STANDARD';

/**
 Mebibytes in one gibibyte, for the custom machine type's name and memory flag.
 */
export const GCLOUD_MEBIBYTES_PER_GIBIBYTE = 1_024;

/**
 The provisioning models a create tries in one zone, spot first and standard on
 a capacity refusal.
 */
export const MODELS_TO_TRY: readonly GcloudProvisioningModel[] = [
  'SPOT',
  'STANDARD',
];

//endregion Constants

//region Types

/**
 The custom machine type one create attempt asks for, or absent for a predefined
 type.

 @example
 ```ts
 const custom: GcloudCustomType = { memoryGiB: 32, vcpus: 4, vmType: 'e2' };
 ```
 */
export type GcloudCustomType = {
  /**
   Base series named to `--custom-vm-type`.
   */
  readonly vmType: string;
  /**
   Virtual CPUs the custom type has.
   */
  readonly vcpus: number;
  /**
   Memory the custom type has, in gibibytes.
   */
  readonly memoryGiB: number;
};

/**
 One ordered create attempt in one zone, with the type and pinned price row it
 uses.

 @example
 ```ts
 const attempt: GcloudCreateAttempt = { ... };
 ```
 */
export type GcloudCreateAttempt = {
  /**
   Zone this attempt creates in.
   */
  readonly zone: string;
  /**
   Region the zone belongs to.
   */
  readonly region: string;
  /**
   Machine type name shown on the line; for a custom type the custom name.
   */
  readonly machineType: string;
  /**
   Custom machine type dimensions, or absent for a predefined type.
   */
  readonly custom?: GcloudCustomType;
  /**
   Virtual CPUs the machine has.
   */
  readonly vcpus: number;
  /**
   Memory the machine has, in gibibytes.
   */
  readonly memoryGiB: number;
  /**
   Boot disk type the machine type accepts.
   */
  readonly bootDiskType: GcloudBootDiskType;
  /**
   Pinned price row for this machine type and region, or absent when no price
   was read for that pair.
   */
  readonly priceRow?: GcloudPriceRow;
};

/**
 The ordered create plan for one request: its floors and every zone attempt in
 the order a create tries them.

 @example
 ```ts
 const plan = await chooseGcloudCreatePlan({ ... });
 ```
 */
export type GcloudCreatePlan = {
  /**
   Floors in effect, saying whether the default set them.
   */
  readonly floors: SizeFloors;
  /**
   Whether the caller named a machine type outright.
   */
  readonly named: boolean;
  /**
   Ordered zone attempts, never empty.
   */
  readonly attempts: readonly GcloudCreateAttempt[];
};

//endregion Types

//region Candidate ordering

/**
 Whether a machine type record meets both floors in effect.

 @param type - machine type recipe from the listing

 @param request - floors in effect

 @returns whether both present floors are met

 @example
 ```ts
 meetsGcloudFloors({ request: { memoryGiB: 8, vcpus: 4 }, type });
 ```
 */
function meetsGcloudFloors({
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
 Orders two attempts by size: vCPUs, then memory, then machine type, then zone.

 @param left - first attempt

 @param right - second attempt

 @returns negative, zero or positive in ascending size order

 @example
 ```ts
 compareGcloudAttemptsBySize({ left, right });
 ```
 */
function compareGcloudAttemptsBySize({
  left,
  right,
}: {
  readonly left: GcloudCreateAttempt;
  readonly right: GcloudCreateAttempt;
},): number {
  if (left.vcpus !== right.vcpus)
    return left.vcpus - right.vcpus;
  if (left.memoryGiB !== right.memoryGiB)
    return left.memoryGiB - right.memoryGiB;
  if (left.machineType !== right.machineType)
    return left.machineType
      .localeCompare(right.machineType,);
  return left.zone
    .localeCompare(right.zone,);
}

/**
 Orders two attempts cheapest first by the pinned spot rate, with unpriced
 attempts after every priced one and sorted by size.

 @param left - first attempt

 @param right - second attempt

 @returns negative, zero or positive in ascending price order

 @example
 ```ts
 compareGcloudAttemptsByPrice({ left, right });
 ```
 */
function compareGcloudAttemptsByPrice({
  left,
  right,
}: {
  readonly left: GcloudCreateAttempt;
  readonly right: GcloudCreateAttempt;
},): number {
  if ((left.priceRow !== undefined) && (right.priceRow !== undefined)) {
    if (left.priceRow
      .spotUsdPerHour
      !== right.priceRow
        .spotUsdPerHour) {
      return left.priceRow
        .spotUsdPerHour
        - right.priceRow
          .spotUsdPerHour;
    }
    return compareGcloudAttemptsBySize({
      left,
      right,
    },);
  }
  if (left.priceRow !== undefined)
    return -1;
  if (right.priceRow !== undefined)
    return 1;
  return compareGcloudAttemptsBySize({
    left,
    right,
  },);
}

/**
 Builds one predefined-type attempt for a zone and machine type record.

 @param type - machine type record the zone offers

 @param zone - zone the attempt stands in

 @returns the attempt with its pinned price row when one exists

 @example
 ```ts
 const attempt = predefinedAttempt({ type, zone: 'us-central1-a' });
 ```
 */
function predefinedAttempt({
  type,
  zone,
}: {
  readonly type: GcloudMachineType;
  readonly zone: string;
},): GcloudCreateAttempt {
  /**
   Pinned row for this type and region, when the table has one.
   */
  const priceRow = gcloudPriceRowOf({
    machineType: type.name,
    region: type.region,
  },);
  return {
    bootDiskType: ((priceRow === NO_PRICE_ROW)
      ? bootDiskTypeForMachineType(type.name,)
      : priceRow.bootDiskType),
    machineType: type.name,
    memoryGiB: type.memoryGiB,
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
function gcloudTypesByZone(types: readonly GcloudMachineType[],): Map<string, GcloudMachineType[]> {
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

//endregion Candidate ordering

//region Choosing attempts

/**
 Builds the custom attempts for every selected zone, in zone order.

 @param zones - ordered selected zone names

 @param custom - custom dimensions and series

 @returns one custom attempt per selected zone

 @example
 ```ts
 const attempts = customAttempts({ custom, zones });
 ```
 */
function customAttempts({
  custom,
  zones,
}: {
  readonly custom: GcloudCustomType;
  readonly zones: readonly string[];
},): readonly GcloudCreateAttempt[] {
  /**
   Start of the region part of a zone name, before its final hyphen.
   */
  const memoryMiB = custom.memoryGiB * GCLOUD_MEBIBYTES_PER_GIBIBYTE;
  /**
   Displayed name of this custom machine type.
   */
  const machineType = `${custom.vmType}-custom-${String(custom.vcpus,)}-${String(memoryMiB,)}`;
  return zones.map(function oneCustomZoneAttempt(zone,): GcloudCreateAttempt {
    return {
      bootDiskType: bootDiskTypeForMachineType(machineType,),
      custom,
      machineType,
      memoryGiB: custom.memoryGiB,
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

 @param zones - ordered selected zone names

 @returns ordered attempts, or empty when no selected zone offers the type

 @example
 ```ts
 const attempts = namedTypeAttempts({ grouped, named: 'n4-highcpu-4', zones });
 ```
 */
function namedTypeAttempts({
  grouped,
  named,
  zones,
}: {
  readonly grouped: ReadonlyMap<string, readonly GcloudMachineType[]>;
  readonly named: string;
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
        type: found,
        zone,
      },),);
    }
  }
  return attempts;
}

/**
 Builds the ordered attempts for a create with floors: all fitting predefined
 types sorted cheapest by the pinned spot rate, each tried in every selected zone
 that offers it, or a custom type in every zone when no predefined type fits.

 @param floors - floors in effect

 @param grouped - machine types grouped by zone

 @param zones - ordered selected zone names

 @returns ordered attempts, never empty

 @example
 ```ts
 const attempts = floorAttempts({ floors, grouped, zones });
 ```
 */
function floorAttempts({
  floors,
  grouped,
  zones,
}: {
  readonly floors: SizeFloors;
  readonly grouped: ReadonlyMap<string, readonly GcloudMachineType[]>;
  readonly zones: readonly string[];
},): readonly GcloudCreateAttempt[] {
  /**
   One attempt per type, zone and region pair that fits the floors.
   */
  const fitting: GcloudCreateAttempt[] = [];
  for (const zone of zones) {
    for (const type of grouped.get(zone,) ?? []) {
      if (meetsGcloudFloors({
        request: floors.request,
        type,
      },)) {
        fitting.push(predefinedAttempt({
          type,
          zone,
        },),);
      }
    }
  }
  if (fitting.length > 0) {
    return fitting.toSorted(function compared(
      left,
      right,
    ) {
      return compareGcloudAttemptsByPrice({
        left,
        right,
      },);
    },);
  }
  /**
   Custom dimensions used when no predefined type meets the floors: each number
   the caller wrote, or the default floor for the one it left out.
   */
  const custom: GcloudCustomType = {
    memoryGiB: floors.request
      .memoryGiB
      ?? DEFAULT_FLOOR_MEMORY_GIB,
    vcpus: floors.request
      .vcpus
      ?? DEFAULT_FLOOR_VCPUS,
    vmType: GCLOUD_CUSTOM_VM_TYPE,
  };
  return customAttempts({
    custom,
    zones,
  },);
}

/**
 Resolves which zone attempts and machine types one Google Cloud create tries,
 reading the machine types offered in the selected zones.

 @param named - machine type the caller named, or `''` to choose by floors

 @param overrideOptions - how a caller names a type outright, for the refusal

 @param project - project the commands run in

 @param request - floors the caller wrote

 @param zones - ordered selected zone names

 @returns the ordered plan

 @throws Error when a named type is offered in no selected zone

 @example
 ```ts
 const plan = await chooseGcloudCreatePlan({ named: '', overrideOptions: '--server-type or MVM_GCLOUD_MACHINE_TYPE', project, request: {}, zones });
 ```
 */
export async function chooseGcloudCreatePlan({
  named,
  overrideOptions,
  project,
  request,
  zones,
}: {
  readonly named: string;
  readonly overrideOptions: string;
  readonly project: GcloudProject;
  readonly request: SizeRequest;
  readonly zones: readonly string[];
},): Promise<GcloudCreatePlan> {
  /**
   Machine types offered in the selected zones.
   */
  const types = await listGcloudMachineTypes({
    project,
    zones,
  },);
  /**
   Types grouped by the zone offering them.
   */
  const grouped = gcloudTypesByZone(types,);
  if (named !== '') {
    /**
     Attempts in zones offering the named type.
     */
    const attempts = namedTypeAttempts({
      grouped,
      named,
      zones,
    },);
    if (attempts.length === 0) {
      throw new Error(
        `no Google Cloud machine type is named "${named}" in ${zones.join(', ',)}; name another type with ${overrideOptions} or drop it and let the floors choose`,
      );
    }
    return {
      attempts,
      floors: {
        fromDefault: false,
        request: {},
      },
      named: true,
    };
  }
  /**
   Floors in effect, the default's 4 vCPUs and 8 GiB when the caller wrote
   neither number.
   */
  const floors = floorsInEffect({
    named: false,
    request,
  },);
  return {
    attempts: floorAttempts({
      floors,
      grouped,
      zones,
    },),
    floors,
    named: false,
  };
}

//endregion Choosing attempts
