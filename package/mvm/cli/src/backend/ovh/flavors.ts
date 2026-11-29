/**
 Which flavor (plan) an instance is created with in one region.

 OVHcloud's flavor identifiers churn the way any provider's plans do, so no
 identifier is written here: a size is chosen at call time from what the API
 reports, unless `--server-type` or `MVM_OVH_FLAVOR` names one outright.

 Both ways to a size keep to the families OVHcloud sells as general-purpose
 Linux machines (see `flavor-families.ts`), so a GPU, storage shaped, bare metal
 or other-OS size is never taken by a command that named no size. Naming one
 outright is the other way to size a machine, and it stays the person's own
 choice whatever family it belongs to.

 A create that names no number takes the smallest in-stock size of a kept
 family, by virtual CPUs, then memory, then disk, then the identifier, so the
 choice is fixed rather than whatever order OVHcloud answers in. When the region
 has no kept size in stock the create refuses, saying how many in-stock sizes the
 family rule left out, the largest of them, and how to name a size outright.

 When a create asks for a number of virtual CPUs or an amount of memory, the same
 families are candidates, a size is kept when its virtual CPUs and its memory are
 both at least what was asked, and the survivors are ordered cheapest first. A
 request no size satisfies refuses in the same shape.

 Every size this module picks itself is made as OVHcloud's flexible instance:
 the size it takes is the flexible twin OVHcloud lists for the one it chose. A
 size OVHcloud lists no twin for, which is every `d2` size, is made as it is, and
 the line a create prints says which of the two happened. A size a person names
 outright is made exactly as named, twin or not, because naming one is that
 person's own choice (the owner's answers of 2026-11-28,
 `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`).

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
import {
  NO_PRICE,
  planHourOf,
  type OvhPlanHour,
} from './catalog-prices.ts';
import {
  describeFlavor,
  describeHourlyPrice,
  describeMachineHolding,
  FLEX_SUFFIX,
  isFlexFlavor,
  NO_FLAVOR,
} from './size-words.ts';
import { listFlavors, } from './api-resources.ts';
import {
  FLAVOR_ENV,
  flavorOverride,
} from './config.ts';
import {
  isKeptFlavor,
} from './flavor-families.ts';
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
  flag: undefined,
},);

//endregion Selection

/**
 What one region's own list says about the flexible twin of one size.
 
 @example
 ```ts
 const answer: FlexTwin = { kind: 'twin', twin: b3_16_flex };
 ```
 */
export type FlexTwin =
  | {
    /**
     The twin is listed and in stock, so it is the size to make.
     */
    readonly kind: 'twin';
    /**
     The twin itself, with the plain size's own virtual CPUs and memory and 50 GB.
     */
    readonly twin: OvhFlavor;
  }
    | {
    /**
     The region lists no twin for this size, which every `d2` size is.
     */
      readonly kind: 'none';
    }
    | {
    /**
     The region lists a twin for this size and has none of it in stock.
     */
      readonly kind: 'out-of-stock';
    /**
     The twin the region lists, which a refusal names.
     */
      readonly twin: OvhFlavor;
    };

/**
 Reads the flexible twin a region's list holds for one size.
 
 The lookup is the name alone, so a region that lists a twin under another
 spelling is one this build does not find; OVHcloud's own list of 2026-11-28
 spelled every twin its plain size's name plus `-flex`.
 
 @param flavor - size to find the twin of
 
 @param flavors - the region's whole list, in stock or not, so a twin out of stock is told apart from no twin at all
 
 @returns the twin and whether it is in stock, or that the region lists none
 
 @example
 ```ts
 flexTwinOf({ flavor: c3_4, flavors }); // { kind: 'twin', twin: c3_4_flex }
 flexTwinOf({ flavor: d2_4, flavors }); // { kind: 'none' }
 ```
 */
export function flexTwinOf({
  flavor,
  flavors,
}: {
  readonly flavor: OvhFlavor;
  readonly flavors: readonly OvhFlavor[];
},): FlexTwin {
  if (isFlexFlavor(flavor,)) {
    // A size whose name carries the suffix is already a twin; it has no twin of its own.
    return { kind: 'none', };
  }
  /**
   The size the region lists under this size's name with the suffix, when it lists one.
   */
  const twin = flavors.find(function sameNameWithSuffix(candidate,) {
    return candidate.name === `${flavor.name}${FLEX_SUFFIX}`;
  },);
  if (twin === undefined) {
    return { kind: 'none', };
  }
  return (twin.available)
    ? {
      kind: 'twin',
      twin,
    }
    : {
      kind: 'out-of-stock',
      twin,
    };
}

/**
 The size a create takes for one size it may pick, and what stands in the way when
 it can take neither.
 
 @example
 ```ts
 const taken: TakenSize = { kind: 'twin', flavor: b3_16_flex };
 ```
 */
export type TakenSize =
  | {
    /**
     The size to make: the flexible twin, or the size itself when it is one.
     */
    readonly kind: 'twin';
    /**
     The size to make.
     */
    readonly flavor: OvhFlavor;
  }
    | {
    /**
     The region lists no twin, so the size is made as it is.
     */
      readonly kind: 'as-listed';
    /**
     The size to make, as the region lists it.
     */
      readonly flavor: OvhFlavor;
    }
    | {
    /**
     The region lists a twin and has none of it in stock, and no plain size stands in its place.
     */
      readonly kind: 'twin-out-of-stock';
    /**
     The plain size the region could not flex.
     */
      readonly flavor: OvhFlavor;
    /**
     The twin the region lists and has none of in stock.
     */
      readonly twin: OvhFlavor;
    };

/**
 Chooses the size a create makes for one size it may pick, which is OVHcloud's
 flexible instance wherever the region offers one.
 
 The owner typed "For OVH, 'flexible instance' should always be checked" on
 2026-11-28, and answered the three things that sentence left open the same day:
 a size with no twin stays a candidate and is made as it is; a size a person
 names outright is made exactly as typed; and the sizes mvm picks itself are an
 ask with numbers, a create without numbers and a clone that names no size
 (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`). A twin
 the region has run out of is not replaced by its plain size: the plain size is
 what the owner's sentence asks mvm not to make.
 
 @param flavor - one size the region lists and that a create may pick
 
 @param flavors - the region's whole list, so a twin out of stock is told apart from no twin at all
 
 @returns the size to make, or the twin that stands in the way
 
 @example
 ```ts
 sizeTaken({ flavor: c3_4, flavors }); // { kind: 'twin', flavor: c3_4_flex }
 sizeTaken({ flavor: d2_4, flavors }); // { kind: 'as-listed', flavor: d2_4 }
 ```
 */
export function sizeTaken({
  flavor,
  flavors,
}: {
  readonly flavor: OvhFlavor;
  readonly flavors: readonly OvhFlavor[];
},): TakenSize {
  if (isFlexFlavor(flavor,)) {
    return {
      kind: 'twin',
      flavor,
    };
  }
  /**
   What the region's list says about this size's twin.
   */
  const twin = flexTwinOf({
    flavor,
    flavors,
  },);
  if (twin.kind === 'twin') {
    return {
      kind: 'twin',
      flavor: twin.twin,
    };
  }
  if (twin.kind === 'none') {
    return {
      kind: 'as-listed',
      flavor,
    };
  }
  if (twin.kind === 'out-of-stock') {
    return {
      kind: 'twin-out-of-stock',
      flavor,
      twin: twin.twin,
    };
  }
  throw new Error(
    `the region's list answered a twin of ${flavor.name} that this build does not know`,
  );
}

//endregion The flexible twin

//region Ordering and choosing

/**
 Sorts flavors smallest first: virtual CPUs, then memory, then disk, then the
 plain size before its flex twin, then the identifier. Pure, and used by both the
 default choice and the error text.
 
 The plain-before-twin step only makes a list that holds both of them read in one
 fixed order: the sized walk makes one machine per plain size, never both, so it
 never decides which machine a create takes.
 
 @param flavors - flavors to order
 
 @returns a new array in ascending size order
 
 @example
 ```ts
 orderFlavors({ flavors }); // [c3-4, c3-4-flex, b3-8, ...]
 ```
 */
export function orderFlavors({
  flavors,
}: {
  readonly flavors: readonly OvhFlavor[];
},): readonly OvhFlavor[] {
  return flavors.toSorted(function bySize(
    left,
    right,
  ) {
    if (left.vcpus !== right.vcpus) {
      return left.vcpus - right.vcpus;
    }
    if (left.ram !== right.ram) {
      return left.ram - right.ram;
    }
    if (left.disk !== right.disk) {
      return left.disk - right.disk;
    }
    /**
     Whether each side is the flex variation; the plain one sorts first.
     */
    const flexOrder = Number(isFlexFlavor(left,),) - Number(isFlexFlavor(right,),);
    if (flexOrder !== 0) {
      return flexOrder;
    }
    return left.id
      .localeCompare(right.id,);
  },);
}

/**
 One region's flavors in stock, split by whether mvm may pick one without being
 told a size.

 @example
 ```ts
 const sizes: InStockSizes = { inStock, kept, leftOut };
 ```
 */
type InStockSizes = {
  /**
   Every flavor the region has in stock, whatever its family.
   */
  readonly inStock: readonly OvhFlavor[];
  /**
   Of those, the ones from a family mvm may pick without being told a size.
   */
  readonly kept: readonly OvhFlavor[];
  /**
   Of those, the ones the family rule leaves out.
   */
  readonly leftOut: readonly OvhFlavor[];
};

/**
 Splits a region's flavor list by stock and by the family rule, so every walk in
 this module reads the rule from one place.

 @param flavors - flavors the region offers

 @returns the sizes in stock, the kept ones, and the ones the family rule left out

 @example
 ```ts
 inStockSizes({ flavors }); // { inStock: [...], kept: [...], leftOut: [...] }
 ```
 */
function inStockSizes({
  flavors,
}: {
  readonly flavors: readonly OvhFlavor[];
},): InStockSizes {
  /**
   Flavors the region has in stock; an unavailable one is refused at creation.
   */
  const inStock = flavors.filter(function inStockFlavor(flavor,) {
    return flavor.available;
  },);
  /**
   Of those, the ones from a family mvm may pick without being told a size.
   */
  const kept = inStock.filter(function keptFamily(flavor,) {
    return isKeptFlavor({ flavor, },);
  },);
  return {
    inStock,
    kept,
    leftOut: inStock.filter(function specialFamily(flavor,) {
      return !isKeptFlavor({ flavor, },);
    },),
  };
}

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

 @throws Error when the override names nothing in stock there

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
      throw new Error(
        `no flavor named "${override}" is in stock in region ${region}; available: ${
          orderFlavors({ flavors: inStock, },)
            .map(function flavorId(flavor,) {
              return flavor.id;
            },)
            .join(', ',)
        }`,
      );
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

//endregion Ordering and choosing

//region Reading

/**
 Resolves the flavor to create with in one region, from the region's own list.

 @param override - per-invocation flavor name or identifier, or `undefined`

 @param overrideOptions - how the calling command can name a size outright, which a refusal spells out

 @param region - region to create in

 @returns the flavor to create with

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

/**
 Whether the hourly prices could be read, which decides the order among sizes
 that fit: by price when they could, by the numbers alone when they could not.
 
 @example
 ```ts
 const priced: PriceChoice = { kind: 'priced', currency: 'CAD', prices: new Map() };
 const fallback: PriceChoice = { kind: 'unpriced' };
 ```
 */
export type PriceChoice =
  | {
    /**
     The prices were read, so the cheapest size that fits wins.
     */
    readonly kind: 'priced';
    /**
     Currency the prices are stated in.
     */
    readonly currency: string;
    /**
     The three lines OVHcloud bills an hour of each instance plan by, in the
     catalogue's own integer units, by plan code.
     */
    readonly prices: ReadonlyMap<string, OvhPlanHour>;
  }
    | {
    /**
     The prices could not be read, so the smallest numbers win.
     */
      readonly kind: 'unpriced';
    };

/**
 The flavors a request may use, in the order a create tries them, with the count
 of in-stock sizes the family rule left out.
 
 @example
 ```ts
 const fit: FlavorFit = { flavors: [c3_4], chosenBy: 'price', leftOut: 3 };
 ```
 */
export type FlavorFit = {
  /**
   The machines that satisfy the request, cheapest or smallest first, each one
   per plain size; empty when none does.
   */
  readonly flavors: readonly OvhFlavor[];
  /**
   How many sizes in stock the family rule left out, so a refusal can say so.
   */
  readonly leftOut: number;
  /**
   The largest size the family rule left out, so a refusal can name what it
   declined to use, or {@link NO_FLAVOR} when it left none out.
   */
  readonly largestLeftOut: OvhFlavor | typeof NO_FLAVOR;
  /**
   Which order put the sizes in their place: the cheapest hourly price first, or
   the smallest numbers first because no price could be read.
   */
  readonly order: 'price' | 'size-numbers';
  /**
   The flexible twins OVHcloud lists and has none of in stock, whose plain sizes
   were therefore left out rather than made without their twin.
   */
  readonly twinsOutOfStock: readonly OvhFlavor[];
};

/**
 Keeps the sizes a request may use: in stock, from a family OVHcloud sells as a
 general-purpose Linux machine, and at least the asked virtual CPUs and memory;
 and turns each of them into the machine a create would make for it, which is its
 flexible twin wherever the region lists one.
 
 With the prices in hand the survivors are ordered by hourly price, cheapest
 first, so the machine costs the least that meets the ask rather than being the
 smallest that meets it; the project chose that order on 2026-11-28. Each twin is
 priced by the hour it is billed, which counts its own 50 GB of local storage
 rather than its plain size's GB. A machine the catalogue publishes no hourly
 price for is never a candidate then. Without the prices the survivors are
 ordered by the numbers alone, and the fit says so.
 
 @param flavors - flavors the region offers
 
 @param request - the floors the caller set
 
 @param priceChoice - the hourly prices, or the record that they could not be read
 
 @returns the machines in the order a create tries them, the count the family rule left out, and the twins out of stock
 
 @example
 ```ts
 flavorsThatFit({ flavors, priceChoice: { kind: 'unpriced' }, request: { vcpus: 2, memoryGiB: 4 } });
 ```
 */
export function flavorsThatFit({
  flavors,
  priceChoice,
  request,
}: {
  readonly flavors: readonly OvhFlavor[];
  readonly priceChoice: PriceChoice;
  readonly request: SizeRequest;
},): FlavorFit {
  /**
   The region's list, split by stock and by the family rule.
   */
  const {
    kept,
    leftOut,
  } = inStockSizes({ flavors, },);
  /**
   Sizes from a kept family that meet both floors.
   */
  const fitting = kept.filter(function fitsFloors(flavor,) {
    return ((request.vcpus === undefined) || (flavor.vcpus >= request.vcpus))
      && ((request.memoryGiB === undefined) || (flavor.ram >= request.memoryGiB));
  },);
  /**
   The machine each fitting size becomes, one per plain size, in size order.
   */
  const taken: OvhFlavor[] = [];
  /**
   Identifiers of the machines already collected, so a plain size and its twin
   that both meet the floors become one candidate.
   */
  const takenIds = new Set<string>();
  /**
   Twins OVHcloud lists and has none of in stock, which a refusal names.
   */
  const twinsOutOfStock: OvhFlavor[] = [];
  for (const flavor of fitting) {
    /**
     What the region's list lets a create make of this size.
     */
    const choice = sizeTaken({
      flavor,
      flavors,
    },);
    if (choice.kind === 'twin-out-of-stock') {
      twinsOutOfStock.push(choice.twin,);
      continue;
    }
    if (takenIds.has(choice.flavor
      .id,)) {
      continue;
    }
    takenIds.add(choice.flavor
      .id,);
    taken.push(choice.flavor,);
  }
  return {
    flavors: (priceChoice.kind === 'priced')
      ? orderFlavorsByPrice({
        flavors: taken.filter(function priced(flavor,) {
          return hourlyPriceFor({
            flavor,
            priceChoice,
          },) !== NO_PRICE;
        },),
        priceChoice,
      },)
      : orderFlavors({ flavors: taken, },),
    largestLeftOut: largestFlavor({ flavors: leftOut, },),
    leftOut: leftOut.length,
    order: (priceChoice.kind === 'priced') ? 'price' : 'size-numbers',
    twinsOutOfStock,
  };
}

/**
 Orders sizes by their hourly price, cheapest first, breaking a tie on price with
 the size order so the answer is fixed rather than whatever order the catalogue
 answered in.
 
 @param flavors - sizes to order, each with a published hourly price
 
 @param priceChoice - the hourly prices each size's own plan code is priced by
 
 @returns a new array, cheapest first
 
 @example
 ```ts
 orderFlavorsByPrice({ flavors, priceChoice }); // [d2-8, b2-7]
 ```
 */
function orderFlavorsByPrice({
  flavors,
  priceChoice,
}: {
  readonly flavors: readonly OvhFlavor[];
  readonly priceChoice: PriceChoice;
},): readonly OvhFlavor[] {
  return orderFlavors({ flavors, },)
    .toSorted(function byPrice(
      left,
      right,
    ) {
      /**
       Hourly price of the left size; both sides are priced, which is what
       selected them before this order ran.
       */
      const leftPrice = hourlyPriceFor({
        flavor: left,
        priceChoice,
      },);
      /**
       Hourly price of the right size.
       */
      const rightPrice = hourlyPriceFor({
        flavor: right,
        priceChoice,
      },);
      if ((leftPrice === NO_PRICE) || (rightPrice === NO_PRICE)) {
        return 0;
      }
      return leftPrice - rightPrice;
    },);
}

/**
 Whole-hour price of one size's machine, for a caller that ranks and prints the
 pick.
 
 A flexible twin carries its plain size's hourly plan code, so the catalogue
 prices both of them by one row; what tells their hours apart is the GB of local
 storage the machine carries, which is 50 for a twin and the plain size's own
 amount otherwise.
 
 @param flavor - size to price
 
 @param priceChoice - the lines each plan is billed by, or the record that they could not be read
 
 @returns the price per hour in the catalogue's currency, or {@link NO_PRICE}
 
 @example
 ```ts
 hourlyPriceFor({ flavor, priceChoice }); // 0.06392
 ```
 */
export function hourlyPriceFor({
  flavor,
  priceChoice,
}: {
  readonly flavor: OvhFlavor;
  readonly priceChoice: PriceChoice;
},): number | typeof NO_PRICE {
  if (priceChoice.kind !== 'priced') {
    return NO_PRICE;
  }
  /**
   Plan code the catalogue prices this flavor by, when the body carries one.
   */
  const planCode = flavor.planCodes
    ?.hourly;
  if (planCode === undefined) {
    return NO_PRICE;
  }
  /**
   The three lines one hour of that plan is billed by, when the answer prices it.
   */
  const hour = priceChoice.prices
    .get(planCode,);
  if (hour === undefined) {
    return NO_PRICE;
  }
  return planHourOf({
    hour,
    storageGb: flavor.disk,
  },);
}

/**
 The largest size among those given, which is what a refusal offers when nothing
 satisfies the request.
 
 @param flavors - flavors to search
 
 @returns the largest of them, or {@link NO_FLAVOR} when there are none
 
 @example
 ```ts
 largestFlavor({ flavors }); // b3-256
 ```
 */
export function largestFlavor({
  flavors,
}: {
  readonly flavors: readonly OvhFlavor[];
},): OvhFlavor | typeof NO_FLAVOR {
  return orderFlavors({ flavors, },)
    .at(-1,)
    ?? NO_FLAVOR;
}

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
