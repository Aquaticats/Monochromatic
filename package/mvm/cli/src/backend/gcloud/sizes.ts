/**
 Printing what a Google Cloud create with the same arguments would take,
 without making anything.

 A create asks for floors of virtual CPUs and memory, reads the real machine
 types offered in the selected zones, and takes the cheapest fitting type by
 the whole hour in the pinned price table; a type with no price row is the
 fallback only when none of the fitting types has one, ordered by vCPUs and then
 memory, and the row says the price was not read. A machine type named outright
 is taken exactly as typed, and a floor beside it is refused naming both ways.

 @module
 */

import {
  describeFloors,
  floorsInEffect,
  memoryGiBArgument,
  overrideWords,
  refuseSizeAndOverride,
  sizeRequest,
  vcpusArgument,
  type SizeFloors,
  type SizeRequest,
} from '../size-request.ts';
import {
  LISTED_SIZES,
  NOT_TAKEN_MARK,
  TAKEN_MARK,
} from '../sizes-listing.ts';
import type {
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import {
  bootDiskTypeForMachineType,
  GCLOUD_MACHINE_TYPE_ENV,
  GCLOUD_RATES_READ_ON,
  gcloudMachineTypeOverride,
  gcloudPriceRowOf,
  NO_PRICE_ROW,
  type GcloudPriceRow,
} from './config.ts';
import { listGcloudMachineTypes, } from './machine-presence.ts';
import { resolveGcloudProject, } from './runner.ts';
import type { GcloudMachineType, } from './types.ts';
import { resolveGcloudZones, } from './zones.ts';

//region Candidates

/**
 Sentinel returned when no selected zone offers a named machine type.
 */
const NO_CANDIDATE: unique symbol = Symbol('returned for a named machine type no selected zone offers');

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
type GcloudCandidate = {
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
   Pinned price row for this machine type in this region, or absent when the
   table has none.
   */
  readonly priceRow?: GcloudPriceRow;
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
function candidateOf(type: GcloudMachineType,): GcloudCandidate {
  /**
   Pinned price row for this type in this zone's region, when the table has one.
   */
  const priceRow = gcloudPriceRowOf({
    machineType: type.name,
    region: type.region,
  },);
  return {
    machineType: type.name,
    memoryGiB: type.memoryGiB,
    ...((priceRow === NO_PRICE_ROW) ? {} : { priceRow, }),
    region: type.region,
    vcpus: type.vcpus,
    zone: type.zone,
  };
}

/**
 Whether a machine type meets the floors in effect.

 @param type - machine type to test

 @param request - floors in effect; an absent floor constrains nothing

 @returns whether both present floors are met

 @example
 ```ts
 meetsFloors(type, { memoryGiB: 8, vcpus: 4 });
 ```
 */
function meetsFloors({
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
 Orders two candidates by size: vCPUs, then memory, then machine type name, then
 zone.

 @param left - first candidate

 @param right - second candidate

 @returns a negative value, zero or a positive value in ascending size order

 @example
 ```ts
 compareBySize({ left: bigger, right: smaller });
 ```
 */
function compareBySize({
  left,
  right,
}: {
  readonly left: GcloudCandidate;
  readonly right: GcloudCandidate;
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
 Orders candidates cheapest first by the pinned spot rate, with unpriced
 candidates after every priced one and sorted by size.

 @returns a comparator for `toSorted`

 @example
 ```ts
 candidates.toSorted(byPinnedPrice());
 ```
 */
function byPinnedPrice(): (
  left: GcloudCandidate,
  right: GcloudCandidate,
) => number {
  return function compare(
    left,
    right,
  ) {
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
      return compareBySize({
        left,
        right,
      },);
    }
    if (left.priceRow !== undefined)
      return -1;
    if (right.priceRow !== undefined)
      return 1;
    return compareBySize({
      left,
      right,
    },);
  };
}

//endregion Candidates

//region Listing

/**
 One row of the listing: the machine type, region, size, boot disk type and
 pinned spot rate, with the one a create would take marked.

 @param candidate - candidate row to describe

 @param taken - whether a create with these arguments would take this candidate

 @returns the row as one printed line

 @example
 ```ts
 const row = sizesRow({ candidate, taken: true });
 ```
 */
function sizesRow({
  candidate,
  taken,
}: {
  readonly candidate: GcloudCandidate;
  readonly taken: boolean;
},): string {
  /**
   Boot disk type the machine type accepts.
   */
  const diskType = candidate.priceRow
    ?.bootDiskType
    ?? bootDiskTypeForMachineType(candidate.machineType,);
  /**
   Size the machine type holds.
   */
  const size = `${String(candidate.vcpus,)} vCPUs, ${String(candidate.memoryGiB,)} GiB`;
  /**
   What the row says about price.
   */
  const price = (candidate.priceRow === undefined)
    ? 'the price was not read for this machine type in this region'
    : `${String(candidate.priceRow
      .spotUsdPerHour,)} USD per hour spot at the pinned rates read on ${GCLOUD_RATES_READ_ON}, excluding tax`;
  return `${(taken) ? '* ' : NOT_TAKEN_MARK}${candidate.machineType} in ${candidate.region} (${size}, ${diskType} boot disk): ${price}${(taken) ? TAKEN_MARK : ''}`;
}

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
function typesByZone(types: readonly GcloudMachineType[],): Map<string, GcloudMachineType[]> {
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
function namedCandidate({
  grouped,
  named,
  zones,
}: {
  readonly grouped: ReadonlyMap<string, readonly GcloudMachineType[]>;
  readonly named: string;
  readonly zones: readonly string[];
},): GcloudCandidate | typeof NO_CANDIDATE {
  for (const zone of zones) {
    /**
     Types offered in this zone.
     */
    const offered = grouped.get(zone,) ?? [];
    for (const type of offered) {
      if (type.name === named)
        return candidateOf(type,);
    }
  }
  return NO_CANDIDATE;
}

/**
 Prints what a Google Cloud create with the same arguments would take, without
 making anything.

 @param location - zone or region entries to search, or omitted for every zone
 gcloud lists

 @param memoryGiB - least memory requested, in gibibytes, or omitted

 @param overrideFlag - option the calling command parses to name a machine type,
 or omitted when it parses none

 @param serverType - machine type named outright, or omitted to let the floors
 decide

 @param vcpus - fewest virtual CPUs requested, or omitted

 @returns the listing's lines

 @throws Error when a machine type is named beside a floor, when a named type is
 not offered in the selected zones, or when no offered type meets the floors

 @example
 ```ts
 const answer = await gcloudSizes({ memoryGiB: 8, vcpus: 4 });
 ```
 */
export async function gcloudSizes({
  location,
  memoryGiB,
  overrideFlag,
  serverType,
  vcpus,
}: SizesRequest,): Promise<SizesAnswer> {
  /**
   Floors this listing asks about, read exactly as a create reads them.
   */
  const request: SizeRequest = sizeRequest({
    memoryGiB: memoryGiBArgument(memoryGiB,),
    vcpus: vcpusArgument(vcpus,),
  },);
  /**
   Machine type a person named, or `''` when mvm picks one.
   */
  const named = gcloudMachineTypeOverride(serverType,);
  /**
   How the calling command can name a machine type outright: the flag it parses,
   if it parses one, and the environment variable every command reads.
   */
  const overrideOptions = overrideWords({
    environmentVariable: GCLOUD_MACHINE_TYPE_ENV,
    ...((overrideFlag === undefined) ? {} : { flag: overrideFlag, }),
  },);
  refuseSizeAndOverride({
    override: named,
    overrideOptions,
    request,
  },);
  /**
   The project the reads run in.
   */
  const project = await resolveGcloudProject();
  /**
   Ordered zones the listing reads from.
   */
  const zones = await resolveGcloudZones({
    ...((location === undefined) ? {} : { location, }),
    project,
  },);
  /**
   Every machine type offered in those zones.
   */
  const types = await listGcloudMachineTypes({
    project,
    zones,
  },);
  /**
   Machine types grouped by the zone that offered them.
   */
  const grouped = typesByZone(types,);
  if (named !== '') {
    /**
     The named machine type in the first selected zone offering it, or absent.
     */
    const candidate = namedCandidate({
      grouped,
      named,
      zones,
    },);
    if (candidate === NO_CANDIDATE) {
      throw new Error(
        `no Google Cloud machine type is named "${named}" in ${zones.join(', ',)}; name another type with ${overrideOptions} or drop it and let the floors choose`,
      );
    }
    return {
      lines: [
        `on Google Cloud in ${zones.join(', ',)}, a create that names a machine type outright makes it exactly as typed:`,
        sizesRow({
          candidate,
          taken: true,
        },),
      ],
    };
  }
  /**
   Floors in effect: the caller's own, or the default's 4 vCPUs and 8 GiB when
   the caller wrote neither number.
   */
  const floors: SizeFloors = floorsInEffect({
    named: false,
    request,
  },);
  /**
   One candidate per machine type and region offered in the selected zones.
   */
  const candidates: GcloudCandidate[] = [];
  /**
   Machine type and region pairs already collected, so a type offered in
   several zones of one region appears once.
   */
  const seen = new Set<string>();
  for (const zone of zones) {
    for (const type of grouped.get(zone,) ?? []) {
      if (!meetsFloors({
        request: floors.request,
        type,
      },)) {
        continue;
      }
      /**
       Key of this machine type and region pair.
       */
      const key = `${type.name} in ${type.region}`;
      if (seen.has(key,))
        continue;
      seen.add(key,);
      candidates.push(candidateOf(type,),);
    }
  }
  if (candidates.length === 0) {
    throw new Error(
      `nothing on Google Cloud in ${zones.join(', ',)} can be made with ${describeFloors(floors,)}; name a machine type outright with ${overrideOptions}`,
    );
  }
  /**
   Candidates cheapest first by the pinned spot rate, with unpriced ones after
   every priced one and sorted by size.
   */
  const ordered = candidates.toSorted(byPinnedPrice(),);
  /**
   The candidate a create would take, which exists because the refusal above
   threw when no type fit.
   */
  const taken = ordered[0] ?? ordered.at(0,);
  if (taken === undefined) {
    throw new Error('the fitting machine types were counted but not read, which this build does not expect',);
  }
  /**
   The rows this listing prints, the marked one among them where its price puts
   it.
   */
  const rows = ordered.slice(
    0,
    LISTED_SIZES,
  );
  return {
    lines: [
      `on Google Cloud in ${zones.join(', ',)}, ${String(candidates.length,)} machine ${
        (candidates.length === 1) ? 'type fits' : 'types fit'
      } ${describeFloors(floors,)}, ordered cheapest first by the pinned spot rate read on ${GCLOUD_RATES_READ_ON}; the first ${String(rows.length,)}:`,
      ...rows.map(function oneRow(candidate,) {
        return sizesRow({
          candidate,
          taken: candidate === taken,
        },);
      },),
    ],
  };
}

//endregion Listing
