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
  diskGiBArgument,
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
  readGcloudPriceList,
  type GcloudPriceListRead,
} from '../price-lists/gcloud-price-list.ts';
import { meetsFloors, } from '../offer-order.ts';
import { imageArchitectureOf, } from '../image-architecture.ts';
import {
  bootDiskTypeForMachineType,
  GCLOUD_MACHINE_TYPE_ENV,
  gcloudMachineTypeOverride,
} from './config.ts';
import { keptMachineTypesDir, } from './kept-machine-types-file.ts';
import { gcloudMachineTypes, } from './kept-machine-types.ts';
import { machineTypesThatMeetTheNeeds, } from './machine-types-with-nested-virtualization.ts';
import {
  gcloudPriceListClause,
  gcloudPriceListInfoOf,
} from './price-rows.ts';
import { resolveGcloudProject, } from './runner.ts';
import { resolveGcloudZones, } from './zones.ts';
import type { RentalKind, } from '../rental-kind.ts';
import {
  byPinnedPrice,
  candidateOf,
  namedCandidate,
  NO_CANDIDATE,
  typesByZone,
  type GcloudCandidate,
} from './sizes-candidates.ts';

//region Candidates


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
  rental = 'spot',
  taken,
}: {
  readonly candidate: GcloudCandidate;
  readonly rental?: RentalKind;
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
  const listClause = gcloudPriceListClause(candidate.priceList,);
  /**
   Stale-list clause, empty when the row came from a current list.
   */
  const staleClause = (candidate.priceRow
    ?.priceStatus
    === 'stale')
    ? ` (stale copy used: ${candidate.priceRow
      .priceReason
      ?? 'refresh failed'})`
    : '';
  /**
   Word this listing's rental kind uses for its rate.
   */
  const rateWord = (rental === 'spot') ? 'spot' : 'standard';
  /**
   Machine rate the price list gives for this rental kind, or absent.
   */
  const machineRate = (rental === 'spot')
    ? candidate.priceRow
      ?.spotUsdPerHour
    : candidate.priceRow
      ?.standardUsdPerHour;
  /**
   Card rate the price list gives for this rental kind, or absent.
   */
  const cardRate = (rental === 'spot')
    ? candidate.graphicsCardSpotUsdPerHour
    : candidate.graphicsCardStandardUsdPerHour;
  /**
   Machine and card rate together, or absent when either is unpriced.
   */
  const totalRate = (rental === 'spot')
    ? candidate.totalSpotUsdPerHour
    : candidate.totalStandardUsdPerHour;
  /**
   The price clause of this row.
   */
  const price = (machineRate === undefined)
    ? `the ${rateWord} price was not read for this machine type in this region in the ${listClause}`
    : `${String(machineRate,)} USD per hour ${rateWord} at the rate read on ${candidate.priceRow
      ?.readOn} from the ${listClause}${staleClause}, excluding tax`;
  /**
   Clause naming the attached card and its rate, empty when no card is
   needed.
   */
  const cardClause = (candidate.graphicsCardType === undefined)
    ? ''
    : (cardRate === undefined)
      ? ` plus ${String(candidate.graphicsCardCount ?? 0,)} ${candidate.graphicsCardType} graphics card whose ${rateWord} price was not read`
      : ` plus ${String(candidate.graphicsCardCount ?? 0,)} ${candidate.graphicsCardType} graphics card at ${String(cardRate,)} USD per hour ${rateWord}${(totalRate === undefined) ? '' : `, ${String(totalRate,)} USD per hour for machine and card together`}`;
  return `${(taken) ? '* ' : NOT_TAKEN_MARK}${candidate.machineType} in ${candidate.region} (${size}, ${diskType} boot disk): ${price}${cardClause}${(taken) ? TAKEN_MARK : ''}`;
}

/**
 The line saying machine types came from the kept answer, and how to have them
 read anew: the package has no command for that, so it names the folder.

 @param readAt - oldest time a used zone was read

 @returns the one line
 */
function keptTypesLine(readAt: string,): string {
  return `machine types as read from Google Cloud at ${readAt} or later; delete ${keptMachineTypesDir()} to read them anew`;
}

/**
 Prints what a Google Cloud create with the same arguments would take, without
 making anything.

 @param location - zone or region entries to search, or omitted for every zone
 gcloud lists

 @param memoryGiB - least memory requested, in gibibytes, or omitted

 @param needs - needs the job declares; `kvm` leaves out the types without `/dev/kvm`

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
  diskGiB,
  image,
  location,
  memoryGiB,
  needs = [],
  overrideFlag,
  rental = 'spot',
  serverType,
  vcpus,
}: SizesRequest,): Promise<SizesAnswer> {
  /**
   Floors this listing asks about, read exactly as a create reads them.
   */
  const request: SizeRequest = sizeRequest({
    diskGiB: diskGiBArgument(diskGiB,),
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
   Google Cloud's own price list read at this listing's choice.
   */
  const prices = await readGcloudPriceList();
  /**
   Line saying the types came from the kept answer, empty when all were asked now.
   */
  const keptLines: string[] = [];
  /**
   Every machine type offered in those zones that meets the needs, or the named one alone.
   */
  const types = machineTypesThatMeetTheNeeds({
    named,
    needs,
    types: await gcloudMachineTypes({
      onKept: function sayRead(readAt,) {
        keptLines.push(keptTypesLine(readAt,),);
      },
      project,
      wanted: (named === '') ? [] : [{ name: named, },],
      zones,
    },),
  },);
  /**
   Whether the job needs a graphics card, so each candidate names the card it
   attaches and is priced with it.
   */
  const graphicsCard = needs.includes('graphics-card',);
  /**
   Machine types grouped by the zone that offered them.
   */
  const grouped = typesByZone(types,);
  if (named !== '') {
    /**
     The named machine type in the first selected zone offering it, or absent.
     */
    const candidate = namedCandidate({
      graphicsCard,
      grouped,
      named,
      prices,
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
          rental,
          taken: true,
        },),
        ...keptLines,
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
  /**
   Architecture the selected image requires.
   */
  const architecture = imageArchitectureOf(image,);
  for (const zone of zones) {
    for (const type of grouped.get(zone,) ?? []) {
      if (((type.architecture ?? 'X86_64').toUpperCase() !== architecture)
        || (!meetsFloors({
          request: floors.request,
          type,
        },))) {
        continue;
      }
      /**
       Key of this machine type and region pair.
       */
      const key = `${type.name} in ${type.region}`;
      if (seen.has(key,))
        continue;
      seen.add(key,);
      candidates.push(candidateOf({
        graphicsCard,
        prices,
        type,
      },),);
    }
  }
  if (candidates.length === 0) {
    throw new Error(
      [
        `nothing on Google Cloud in ${zones.join(', ',)} can be made with ${describeFloors(floors,)}; name a machine type outright with ${overrideOptions}`,
        ...keptLines,
      ].join('; ',),
    );
  }
  /**
   Candidates cheapest first by the pinned rate of the rental kind asked for,
   with unpriced ones after every priced one and sorted by size.
   */
  const ordered = candidates.toSorted(byPinnedPrice(rental,),);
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
      } ${describeFloors(floors,)}, ordered cheapest first by the ${(rental === 'spot') ? 'spot' : 'standard'} rate from the ${gcloudPriceListClause(gcloudPriceListInfoOf(prices,),)}; the first ${String(rows.length,)}:`,
      ...rows.map(function oneRow(candidate,) {
        return sizesRow({
          candidate,
          rental,
          taken: candidate === taken,
        },);
      },),
      ...keptLines,
    ],
  };
}

//endregion Listing
