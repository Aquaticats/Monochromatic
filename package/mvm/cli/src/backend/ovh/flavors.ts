/**
 What a region's list answers a create with: the flavor it creates with, and the
 refusal when nothing in stock may be used, naming the sizes nearest the ask.

 OVHcloud's flavor identifiers churn the way any provider's plans do, so no
 identifier is written here: a size is chosen at call time from what the API
 reports, unless `--server-type` or `MVM_OVH_FLAVOR` names one outright.

 Both ways to a size keep to the families OVHcloud sells as general-purpose
 Linux machines (see `flavor-families.ts`), so a GPU, storage shaped, bare metal
 or other-OS size is never taken by a command that named no size. Naming one
 outright is the other way to size a machine, and it stays the person's own
 choice whatever family it belongs to.

 When a create asks for a number of virtual CPUs or an amount of memory, the same
 families are candidates, and a request no size satisfies refuses naming how many
 in-stock sizes the family rule left out, the largest of them, the nearest sizes,
 and how to name a size outright.

 The sizes a request may use, the twin each is made as, which the list keeps, the
 order they are read in and what an hour of each costs are
 `flavors-a-request-may-use.ts`, which this module reads.

 @module
 */

import {
  describeSizeRequest,
  NEAREST_SIZES_NAMED,
  NoSizeFitsError,
  overrideWords,
  refuseSizeAndOverride,
  SERVER_TYPE_FLAG,
  type NearestSize,
  type SizeRequest,
} from '../size-request.ts';
import { listFlavors, } from './api-resources.ts';
import {
  FLAVOR_ENV,
  flavorOverride,
} from './config.ts';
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
import {
  describeFlavor,
  describeHourlyPrice,
  describeMachineHolding,
  NO_FLAVOR,
} from './size-words.ts';
import type { OvhFlavor, } from './types.ts';

//region Errors

/**
 One region offers no flavor in stock, so a create advances to the next region
 rather than failing the whole request.
 
 @example
 ```ts
 try { await resolveFlavor({ region: 'bhs5' }); }
 catch (error) { if (error instanceof NoFlavorInStockError) nextRegion(); }
 ```
 */
export class NoFlavorInStockError extends Error {
  /**
   Region that offered nothing.
   */
  readonly region: string;

  /**
   @param region - region that offered no available flavor
   */
  constructor({ region, }: { readonly region: string; },) {
    super(`no flavor is in stock in region ${region}`,);
    this.name = 'NoFlavorInStockError';
    this.region = region;
  }
}

/**
 One region does not have the size a person named outright in stock, so a create
 advances to the next region rather than failing the whole request. The size is
 still made exactly as named, in whichever region of the list has it: the owner's
 words of 2026-11-29 open every region to this backend
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "`mvm` on OVHcloud may make its machines in any region").

 @example
 ```ts
 try { await resolveFlavor({ override: 'c3-16-flex', region: 'de1' }); }
 catch (error) { if (error instanceof NamedFlavorNotInStockError) nextRegion(); }
 ```
 */
export class NamedFlavorNotInStockError extends Error {
  /**
   Region that does not have the named size in stock.
   */
  readonly region: string;

  /**
   @param inStock - names of sizes the region does have in stock, listed so a reader sees what could be named there instead

   @param override - size the person named, by name or by identifier, quoted so a mistyped name is visible

   @param region - region that does not have it in stock
   */
  constructor({
    inStock,
    override,
    region,
  }: {
    readonly inStock: readonly string[];
    readonly override: string;
    readonly region: string;
  },) {
    super(`no flavor named "${override}" is in stock in region ${region}; available: ${inStock.join(', ',)}`,);
    this.name = 'NamedFlavorNotInStockError';
    this.region = region;
  }
}

//endregion Errors

//region Selection

/**
 How a caller names a flavor outright, on the command line and in the environment.
 */
export const OVH_OVERRIDE_OPTIONS: string = overrideWords({
  environmentVariable: FLAVOR_ENV,
  flag: SERVER_TYPE_FLAG,
},);

/**
 How a clone names a flavor outright. `create --from` refuses a `--server-type`,
 so the environment variable is the only way a clone can name one, and a refusal
 on that path names only that.
 */
export const OVH_CLONE_OVERRIDE_OPTIONS: string = overrideWords({
  environmentVariable: FLAVOR_ENV,
},);

//endregion Selection

//region Choosing

/**
 Chooses the flavor to create with.

 Without an override the smallest in-stock size of a family mvm may pick wins. A
 size named outright is taken whatever family it belongs to, because naming one
 is the person's own choice.

 @param flavors - flavors the region offers

 @param override - flavor name or identifier from `--server-type` or the environment, `''` for the smallest kept size

 @param overrideOptions - how the calling command can name a size outright, which the refusal spells out

 @param region - region the flavors belong to, named in errors

 @returns the flavor to create with

 @throws {@link NamedFlavorNotInStockError} when the override names nothing in stock there

 @throws {@link NoFlavorInStockError} when the region offers nothing in stock

 @throws {@link NoSizeFitsError} when every size in stock is of a family mvm does not pick without being told one

 @example
 ```ts
 selectFlavor({ flavors, override: '', region: 'bhs5' });      // the smallest kept size in stock
 selectFlavor({ flavors, override: 'b3-8', region: 'bhs5' });  // that one, by name or id
 ```
 */
export function selectFlavor({
  flavors,
  override,
  overrideOptions = OVH_OVERRIDE_OPTIONS,
  region,
}: {
  readonly flavors: readonly OvhFlavor[];
  readonly override: string;
  readonly overrideOptions?: string;
  readonly region: string;
},): OvhFlavor {
  /**
   The region's list, split by stock and by the family rule.
   */
  const {
    inStock,
    kept,
  } = inStockSizes({ flavors, },);
  if (override !== '') {
    /**
     The named flavor, by identifier or by name, whatever family it belongs to,
     made exactly as named: the owner chose "Keep what was named" on 2026-11-28,
     so a plain size a person types is not changed to its twin.
     */
    const named = inStock.find(function matches(flavor,) {
      return (flavor.id === override) || (flavor.name === override);
    },);
    if (named === undefined) {
      throw new NamedFlavorNotInStockError({
        inStock: orderFlavors({ flavors: inStock, },)
          .map(function flavorName(flavor,) {
            return flavor.name;
          },),
        override,
        region,
      },);
    }
    return named;
  }
  /**
   Smallest kept size, the only kind a create that names no number may take.
   */
  const [smallestKept,] = orderFlavors({ flavors: kept, },);
  if (smallestKept !== undefined) {
    /**
     The machine that size becomes: its flexible twin, or the size itself when the
     region lists no twin for it.
     */
    const taken = sizeTaken({
      flavor: smallestKept,
      flavors,
    },);
    if (taken.kind !== 'twin-out-of-stock') {
      return taken.flavor;
    }
    throw new Error(
      `the smallest kept size in stock in region ${region} is ${describeFlavor(smallestKept,)}, and the flexible twin OVHcloud lists for it, ${taken.twin
        .name}, is out of stock: mvm takes no plain size in place of a twin, so name a size outright with ${overrideOptions}, or wait until OVHcloud has the twin in stock`,
    );
  }
  if (inStock.length === 0) {
    throw new NoFlavorInStockError({ region, },);
  }
  throw noSizeFits({
    asked: describeSizeRequest({ request: {}, },),
    flavors,
    overrideOptions,
    place: `region ${region} on OVHcloud`,
    priceChoice: { kind: 'unpriced', },
    request: {},
    twinsOutOfStock: [],
  },);
}

//endregion Choosing

//region Reading

/**
 Resolves the flavor to create with in one region, from the region's own list.

 @param override - per-invocation flavor name or identifier, or `undefined`

 @param overrideOptions - how the calling command can name a size outright, which a refusal spells out

 @param region - region to create in

 @returns the flavor to create with

 @throws {@link NamedFlavorNotInStockError} when the override names nothing in stock there

 @throws {@link NoFlavorInStockError} when the region offers nothing in stock

 @throws {@link NoSizeFitsError} when every size in stock is of a family mvm does not pick without being told one

 @example
 ```ts
 const flavor = await resolveFlavor({ region: 'bhs5' });
 ```
 */
export async function resolveFlavor({
  override,
  overrideOptions,
  region,
}: {
  readonly override?: string;
  readonly overrideOptions?: string;
  readonly region: string;
},): Promise<OvhFlavor> {
  return selectFlavor({
    flavors: await listFlavors({ region, },),
    override: flavorOverride(override,),
    ...((overrideOptions === undefined) ? {} : { overrideOptions, }),
    region,
  },);
}

//endregion Reading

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
    .toSorted(function nearestFirst(
      left: SizedDistance,
      right: SizedDistance,
    ) {
      if (left.vcpusOff !== right.vcpusOff) {
        return left.vcpusOff - right.vcpusOff;
      }
      if (left.memoryOff !== right.memoryOff) {
        return left.memoryOff - right.memoryOff;
      }
      return (rankOf.get(left.flavor
        .id,) ?? 0) - (rankOf.get(right.flavor
          .id,) ?? 0);
    },)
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
function noSizeFits({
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
