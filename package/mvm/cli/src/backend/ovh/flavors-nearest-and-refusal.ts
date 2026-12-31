/**
 What a region's list answers a sized request with: the sizes nearest an ask,
 the refusal when no size fits, and the reader that returns the sizes a request
 may use.

 `flavors.ts` reads these for the selection and the refusal, and re-exports the
 two public functions.

 @module
 */

import { compareBy, } from '@monochromatic-dev/compare-by-core/ts';

import {
  describeSizeRequest,
  NEAREST_SIZES_NAMED,
  NoSizeFitsError,
  refuseSizeAndOverride,
  type NearestSize,
  type SizeRequest,
} from '../size-request.ts';
import { listFlavors, } from './api-resources.ts';
import { flavorOverride, } from './config.ts';
import {
  flavorsThatFit,
  hourlyPriceFor,
  inStockSizes,
  largestFlavor,
  orderFlavors,
  sizeTaken,
  type FlavorFit,
  type PriceChoice,
} from './flavors-a-request-may-use.ts';
import { OVH_OVERRIDE_OPTIONS, } from './flavors-override-words.ts';
import {
  describeFlavor,
  describeHourlyPrice,
  describeMachineHolding,
  NO_FLAVOR,
} from './size-words.ts';
import type { OvhFlavor, } from './types.ts';

//region Sizes a request may use

//region The sizes nearest an ask

/**
 One size's distance from the ask, so the nearest can be ordered without losing
 which size each distance belongs to.
 */
type SizedDistance = {
  /**
   The machine this size would be made as.
   */
  readonly flavor: OvhFlavor;
  /**
   How far it stands off in memory, in the catalogue's own unit.
   */
  readonly memoryOff: number;
  /**
   Which way its numbers stand off the ask, in the words a refusal reads out.
   */
  readonly offBy: string;
  /**
   How far the size stands off the ask in virtual CPUs.
   */
  readonly vcpusOff: number;
};

/**
 Reads one sized flavor's distance from the ask in virtual CPUs.

 @param distance - sized flavor to read

 @returns how far its vCPUs stand from the ask
 */
function distanceVcpusOff(distance: SizedDistance,): number {
  return distance.vcpusOff;
}

/**
 Reads one sized flavor's distance from the ask in memory.

 @param distance - sized flavor to read

 @returns how far its memory stands from the ask
 */
function distanceMemoryOff(distance: SizedDistance,): number {
  return distance.memoryOff;
}

/**
 The sizes closest to an ask, with which way each stands off it and what an hour
 of it costs, so a refusal offers a person something to name outright.
 
 Each size is the machine a create would make of it, its flexible twin wherever
 the region lists one, so a name copied out of the refusal is a name that works.
 The order is the record's own: virtual CPUs first, then memory, each in either
 direction (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
 "Decision 2: when no size meets the ask, the create refuses and names the
 nearest sizes").
 
 @param flavors - the region's whole list, in stock or not
 
 @param priceChoice - the hourly prices, or the record that they could not be read
 
 @param request - the floors the caller set
 
 @returns at most {@link NEAREST_SIZES_NAMED} sizes, nearest first
 
 @example
 ```ts
 nearestSizes({ flavors, priceChoice, request: { vcpus: 64 } });
 ```
 */
export function nearestSizes({
  flavors,
  priceChoice,
  request,
}: {
  readonly flavors: readonly OvhFlavor[];
  readonly priceChoice: PriceChoice;
  readonly request: SizeRequest;
},): readonly NearestSize[] {
  /**
   The region's list, split by stock and by the family rule.
   */
  const { kept, } = inStockSizes({ flavors, },);
  /**
   The machine each kept size becomes, one per plain size, in size order.
   */
  const machines: OvhFlavor[] = [];
  /**
   Identifiers already collected, so a plain size and its twin become one candidate.
   */
  const seen = new Set<string>();
  for (const flavor of kept) {
    /**
     What the region's list lets a create make of this size.
     */
    const choice = sizeTaken({
      flavor,
      flavors,
    },);
    if (choice.kind === 'twin-out-of-stock') {
      continue;
    }
    if (seen.has(choice.flavor
      .id,)) {
      continue;
    }
    seen.add(choice.flavor
      .id,);
    machines.push(choice.flavor,);
  }
  /**
   Where each machine stands in the plain size order, which breaks a tie on how
   close two of them are.
   */
  const rankOf = new Map<string, number>(orderFlavors({ flavors: machines, },)
    .map(function rank(
      flavor,
      index,
    ) {
      return [
        flavor.id,
        index,
      ] as const;
    },),);
  /**
   Currency the hours are stated in, empty when no price could be read.
   */
  const currency = (priceChoice.kind === 'priced') ? priceChoice.currency : '';
  return machines
    .map(function withDistance(flavor,): SizedDistance {
      return {
        flavor,
        offBy: describeOffBy({
          flavor,
          request,
        },),
        /**
         How far the size stands off the ask in virtual CPUs.
         */
        vcpusOff: Math.abs(flavor.vcpus - (request.vcpus ?? flavor.vcpus)),
        /**
         How far it stands off in memory, in the catalogue's own unit.
         */
        memoryOff: Math.abs(flavor.ram - (request.memoryGiB ?? flavor.ram)),
      };
    },)
    .toSorted(compareBy<SizedDistance>({
      keys: [
        {
          select: distanceVcpusOff,
        },
        {
          select: distanceMemoryOff,
        },
        {
          select: function rankOfFlavor(distance: SizedDistance,): number {
            return rankOf.get(distance.flavor
              .id,) ?? 0;
          },
        },
      ],
      label: 'nearestFirst',
    },),)
    .slice(
    0,
    NEAREST_SIZES_NAMED,
    )
    .map(function asNearest(entry,): NearestSize {
      return {
        described: describeMachineHolding({
          flavor: entry.flavor,
          named: false,
        },),
        offBy: entry.offBy,
        price: describeHourlyPrice({
          currency,
          price: hourlyPriceFor({
            flavor: entry.flavor,
            priceChoice,
          },),
        },),
      };
    },);
}

/**
 Which way one size's numbers stand off the ask, in the words a refusal reads
 out, one clause per number the caller asked for.
 
 @param flavor - the size being compared
 
 @param request - the floors the caller set
 
 @returns the clauses joined with `and`, or `''` when nothing was asked
 
 @example
 ```ts
 describeOffBy({ flavor: d2_8, request: { vcpus: 8 } }); // '4 fewer vCPUs than asked'
 ```
 */
function describeOffBy({
  flavor,
  request,
}: {
  readonly flavor: OvhFlavor;
  readonly request: SizeRequest;
},): string {
  /**
   One clause per number asked, in the order a person reads them.
   */
  const clauses: string[] = [];
  if (request.vcpus !== undefined) {
    /**
     How many vCPUs the size carries above the ask, negative below it.
     */
    const over = flavor.vcpus - request.vcpus;
    clauses.push((over === 0)
      ? `exactly the ${String(request.vcpus,)} vCPUs asked`
      : `${String(Math.abs(over,),)} ${(over > 0) ? 'more' : 'fewer'} vCPUs than asked`);
  }
  if (request.memoryGiB !== undefined) {
    /**
     How much memory the size carries above the ask, negative below it.
     */
    const over = flavor.ram - request.memoryGiB;
    clauses.push((over === 0)
      ? `exactly the ${String(request.memoryGiB,)} GiB of memory asked`
      : `${String(Math.abs(over,),)} GiB ${(over > 0) ? 'more' : 'less'} memory than asked`);
  }
  return clauses.join(' and ',);
}

//endregion The sizes nearest an ask

/**
 Builds the refusal for a region with no size mvm may use for what was asked.
 
 One builder serves both ways to a size: the walk that names no number, and the
 walk for a floor. Both hand in the region's own list, so the sizes the refusal
 names as nearest, the largest it could have used and the families it left out
 are all read from one place.
 
 @param asked - what the caller asked, described by {@link describeSizeRequest}
 
 @param flavors - the region's whole list, in stock or not
 
 @param overrideOptions - how the calling command can name a size outright
 
 @param place - where the search ran, which the refusal names
 
 @param priceChoice - the hourly prices, or the record that they could not be read
 
 @param request - the floors the caller set
 
 @param twinsOutOfStock - twins OVHcloud lists and has none of in stock, whose plain sizes were left out
 
 @returns the refusal to throw
 
 @example
 ```ts
 throw noSizeFits({ asked, flavors, overrideOptions, place, priceChoice, request, twinsOutOfStock: [] });
 ```
 */
export function noSizeFits({
  asked,
  flavors,
  overrideOptions,
  place,
  priceChoice,
  request,
  twinsOutOfStock,
}: {
  readonly asked: string;
  readonly flavors: readonly OvhFlavor[];
  readonly overrideOptions: string;
  readonly place: string;
  readonly priceChoice: PriceChoice;
  readonly request: SizeRequest;
  readonly twinsOutOfStock: readonly OvhFlavor[];
},): NoSizeFitsError {
  /**
   The region's list, split by stock and by the family rule.
   */
  const {
    kept,
    leftOut,
  } = inStockSizes({ flavors, },);
  /**
   Largest size the region could have given, which a caller may name outright.
   */
  const largest = largestFlavor({ flavors: kept, },);
  /**
   Largest size the family rule left out, which the refusal names when it left any.
   */
  const largestLeftOut = largestFlavor({ flavors: leftOut, },);
  return new NoSizeFitsError({
    asked,
    largest: (largest === NO_FLAVOR) ? '' : describeFlavor(largest,),
    largestLeftOut: (largestLeftOut === NO_FLAVOR) ? '' : describeFlavor(largestLeftOut,),
    leftOut: leftOut.length,
    nearest: nearestSizes({
      flavors,
      priceChoice,
      request,
    },),
    overrideOptions,
    place,
    twinsOutOfStock: twinsOutOfStock.map(function twinName(twin,) {
      return twin.name;
    },),
  },);
}

/**
 Reads the region's own flavor list and returns the sizes a request may use, in
 the order a create tries them.
 
 @param override - per-invocation flavor name or identifier from `--server-type`, or `undefined`
 
 @param overrideOptions - how the calling command can name a size outright, which
 a refusal spells out; a command that parses no such option names only the
 environment variable
 
 @param priceChoice - the hourly prices, or the record that they could not be read
 
 @param region - region to create in
 
 @param request - the floors the caller set
 
 @returns the surviving sizes in the order a create tries them, and the count the family rule left out
 
 @throws Error when a size is named outright beside a floor
 
 @throws Error when the prices were read and no size that fits has a published one
 
 @throws {@link NoSizeFitsError} when no size the region has in stock satisfies the request
 
 @example
 ```ts
 const fit = await resolveFlavorsThatFit({ priceChoice, region: 'bhs5', request: { vcpus: 2 } });
 ```
 */
export async function resolveFlavorsThatFit({
  override,
  overrideOptions = OVH_OVERRIDE_OPTIONS,
  priceChoice,
  region,
  request,
}: {
  readonly override?: string;
  readonly overrideOptions?: string;
  readonly priceChoice: PriceChoice;
  readonly region: string;
  readonly request: SizeRequest;
},): Promise<FlavorFit> {
  refuseSizeAndOverride({
    override: flavorOverride(override,),
    overrideOptions,
    request,
  },);
  /**
   Flavors the region offers, before any rule is applied.
   */
  const flavors = await listFlavors({ region, },);
  /**
   Sizes a request may use, and how many the family rule left out.
   */
  const fit = flavorsThatFit({
    flavors,
    priceChoice,
    request,
  },);
  if (fit.flavors
    .length
    === 0) {
    /**
     Sizes that meet the floors and the family rule, before the price rule.
     */
    const floorsOnly = flavorsThatFit({
      flavors,
      priceChoice: { kind: 'unpriced', },
      request,
    },)
      .flavors;
    if ((floorsOnly.length > 0) && (priceChoice.kind === 'priced')) {
      throw new Error(
        `no size in region ${region} is in stock with both a published hourly price and ${
          describeSizeRequest({ request, },)
        }: ${floorsOnly.length} size${(floorsOnly.length === 1) ? '' : 's'} would fit but ${
          (floorsOnly.length === 1) ? 'has' : 'have'
        } no price in the ${priceChoice.currency} catalogue; name a size outright with ${overrideOptions}`,
      );
    }
    throw noSizeFits({
      asked: describeSizeRequest({ request, },),
      flavors,
      overrideOptions,
      place: `region ${region} on OVHcloud`,
      priceChoice,
      request,
      twinsOutOfStock: fit.twinsOutOfStock,
    },);
  }
  return fit;
}

//endregion Sizes a request may use
