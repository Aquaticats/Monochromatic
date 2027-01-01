/**
 What a create on Hetzner would make, printed without creating anything.

 The backend has no price ordering of its own: a create takes the smallest type
 that meets the floors, by cores, then memory, then disk, then name. The listing
 prints the same types the size walk keeps, from {@link typesThatFit}, and marks
 the one a create would take, so the mark is the create's own answer and not a
 second rule. It orders them cheapest first, which is what the project asked of a
 listing, and adds each type's own hourly gross price read from the server type's
 record.

 The figure is not a whole hour of a machine: Hetzner prices the server type, and
 the public IPv4 address every mvm server also gets is billed as its own product,
 which is why every row says so.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  describeFloors,
  floorsInEffect,
  memoryGiBArgument,
  overrideWords,
  refuseSizeAndOverride,
  sizeRequest,
  vcpusArgument,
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
import { refuseSpotOnOnDemandBackend, } from '../rental-kind.ts';
import { refuseDiskSizeOnProvider, } from '../disk-size-providers.ts';
import { listServerTypes, } from './api-resources.ts';
import {
  resolveLocations,
  SERVER_TYPE_ENV,
  serverTypeOverride,
} from './config.ts';
import {
  refusalFor,
  typesThatFit,
} from './server-type-fit.ts';
import {
  hourlyPriceOfType,
  priceCurrency,
} from './server-type-price.ts';
import {
  describeServerType,
  describeTypeHour,
  orderServerTypes,
} from './server-type-words.ts';
import type { HetznerServerType, } from './types.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Listing

/**
 One row of the listing: a type, what it holds, what an hour of it costs, and
 whether a create would take it.
 
 @param type - the server type to describe
 
 @param taken - whether a create with these arguments would make this type
 
 @param currency - currency the account's prices are quoted in
 
 @param locations - location codes the price was read for
 
 @returns the row as one printed line
 
 @example
 ```ts
 const row = listingRow({ currency: 'EUR', locations: ['fsn1'], taken: true, type });
 ```
 */
function listingRow({
  currency,
  locations,
  taken,
  type,
}: {
  readonly currency: string;
  readonly locations: readonly string[];
  readonly taken: boolean;
  readonly type: HetznerServerType;
},): string {
  return `${(taken) ? '* ' : NOT_TAKEN_MARK}${describeServerType(type,)}: ${describeTypeHour({
    currency,
    locations,
    type,
  },)}${(taken) ? TAKEN_MARK : ''}`;
}

/**
 Prints what a create with the same arguments would take, on Hetzner, without
 provisioning anything.
 
 A type named outright is printed as it is, because a create makes it exactly as
 typed. A create with no numbers takes the cheapest type the locations offer. A
 create with floors takes the smallest type that meets them, which the listing
 marks wherever it falls in the price order.
 
 @param location - location or comma-separated fallback series, or omitted for the default EU set
 
 @param memoryGiB - least memory asked for, in gibibytes, or omitted
 
 @param overrideFlag - the option the calling command parses to name a type
 outright, or omitted when it parses none
 
 @param serverType - type named outright, or omitted to let the floors decide
 
 @param vcpus - fewest virtual CPUs asked for, or omitted
 
 @returns the lines the command prints
 
 @throws Error when a type is named beside a floor, when the named type is not one Hetzner offers, or when no type the locations offer meets the request
 
 @example
 ```ts
 const answer = await hetznerSizes({ memoryGiB: 8, vcpus: 2 });
 ```
 */
export async function hetznerSizes({
  diskGiB,
  location,
  memoryGiB,
  overrideFlag,
  rental,
  serverType,
  vcpus,
}: SizesRequest,): Promise<SizesAnswer> {
  refuseDiskSizeOnProvider({
    ...((diskGiB === undefined) ? {} : { diskGiB, }),
    provider: 'hetzner',
  },);
  if (rental !== undefined)
    refuseSpotOnOnDemandBackend({
      backend: 'hetzner',
      rental,
    },);
  /**
   Logger scoped to this listing so the lines it shares with a create are
   namespaced the same way.
   */
  const rl = tagged({
    tag: hetznerSizes.name,
    l,
  },);
  /**
   The floors this listing asks about, read exactly as a create reads them.
   */
  const request: SizeRequest = sizeRequest({
    memoryGiB: memoryGiBArgument(memoryGiB,),
    vcpus: vcpusArgument(vcpus,),
  },);
  /**
   The type a person named, or `''` when mvm picks one.
   */
  const explicitType = serverTypeOverride(serverType,);
  /**
   How the calling command can name a type outright: the flag it parses, if it
   parses one, and the environment variable every command reads.
   */
  const overrideOptions = overrideWords({
    environmentVariable: SERVER_TYPE_ENV,
    ...((overrideFlag === undefined) ? {} : { flag: overrideFlag, }),
  },);
  refuseSizeAndOverride({
    override: explicitType,
    overrideOptions,
    request,
  },);
  /**
   Locations to read the types and their prices from, in fallback order.
   */
  const locations = resolveLocations(location,);
  /**
   Every server type the account offers, deprecated ones included.
   */
  const types = await listServerTypes();
  /**
   The currency Hetzner quotes this account's prices in, `''` when the read fails.
   */
  const currency = await priceCurrency({ rl, },);
  if (explicitType !== '') {
    /**
     The record of the type the person named, when Hetzner's list describes it.
     */
    const named = types.find(function matches(type,) {
      return type.name === explicitType;
    },);
    if (named === undefined) {
      throw new Error(
        `no Hetzner server type is named "${explicitType}"; offered: ${
          orderServerTypes({ types, },)
            .map(function typeName(type,) {
              return type.name;
            },)
            .join(', ',)
        }`,
      );
    }
    return {
      lines: [
        `in ${locations.join(', ',)} on Hetzner, a create that names a type outright makes it exactly as typed:`,
        listingRow({
          currency,
          locations,
          taken: true,
          type: named,
        },),
      ],
    };
  }
  /**
   The floors in effect: the caller's own, or the two the default sets because the
   caller wrote neither number, which the header below names so a reader knows
   where the numbers came from.
   */
  const floors = floorsInEffect({
    named: false,
    request,
  },);
  /**
   The types that meet the floors in effect, smallest first, which is the order a
   create tries them in.
   */
  const fitting = typesThatFit({
    locations,
    request: floors.request,
    types,
  },);
  if (fitting.length === 0) {
    throw refusalFor({
      asked: describeFloors(floors,),
      currency,
      locations,
      overrideOptions,
      request: floors.request,
      types,
    },);
  }
  /**
   The type a create takes, which is the first of the fitting types and exists
   because the refusal above threw when none fit.
   */
  const taken = fitting[0] ?? fitting.at(0,);
  if (taken === undefined) {
    throw new Error('the fitting types were counted but not read, which this build does not expect',);
  }
  /**
   Where each type stands in the size order, which breaks a tie on price.
   */
  const rankOf = new Map<string, number>(fitting.map(function rank(
    type,
    index,
  ) {
    return [
      type.name,
      index,
    ] as const;
  },),);
  /**
   The fitting types, cheapest first, as the project asked of a listing.
   */
  const byPrice = [...fitting,].toSorted(function cheaperFirst(
    left,
    right,
  ) {
    /**
     Hourly price of the left type in the requested locations.
     */
    const leftPrice = hourlyPriceOfType({
      locations,
      type: left,
    },);
    /**
     Hourly price of the right type in the requested locations.
     */
    const rightPrice = hourlyPriceOfType({
      locations,
      type: right,
    },);
    if (leftPrice !== rightPrice) {
      return leftPrice - rightPrice;
    }
    return (rankOf.get(left.name,) ?? 0) - (rankOf.get(right.name,) ?? 0);
  },);
  /**
   The rows this listing prints, the marked one among them wherever its price puts it.
   */
  const rows = byPrice.slice(
    0,
    LISTED_SIZES,
  );
  return {
    lines: [
      `in ${locations.join(', ',)} on Hetzner, ${String(fitting.length,)} server ${
        (fitting.length === 1) ? 'type is' : 'types are'
      } sold with shared cores and fit ${
        describeFloors(floors,)
      }, ordered by Hetzner's own hourly price, cheapest first; the first ${String(rows.length,)}:`,
      ...rows.map(function oneRow(type,) {
        return listingRow({
          currency,
          locations,
          taken: type.name === taken.name,
          type,
        },);
      },),
    ],
  };
}

//endregion Listing
