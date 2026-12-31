/**
 The sizes one region's list lets a request use: the flexible twin each is made
 as, which of the list's sizes are kept, the order they are read in, and what an
 hour of each costs.

 OVHcloud sells one family as general-purpose Linux machines and lists a flexible
 twin beside most of its sizes. Every size this build picks itself is made as that
 twin, because the plain size's storage cannot be resized and the twin's can; a
 size with no twin is made as it is. A size a person names outright is made
 exactly as named, twin or not (the owner's answers of 2026-11-28,
 `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`).

 What a request asks for is read here too: the sizes that meet the floors, ordered
 by hourly price when the prices could be read and by their numbers when they
 could not, which is the fit a create takes its first machine from.

 The refusal when nothing fits, the sizes nearest an ask that it names, and the
 reader that turns a region's list into an answer are `flavors.ts`, which reads
 what this module keeps.

 @module
 */

import type { SizeRequest, } from '../size-request.ts';
import {
  NO_PRICE,
  planHourOf,
  type OvhPlanHour,
} from './catalog-prices.ts';
import { compareBy, } from '@monochromatic-dev/compare-by-core/ts';

import { isKeptFlavor, } from './flavor-families.ts';
import {
  FLEX_SUFFIX,
  isFlexFlavor,
  NO_FLAVOR,
} from './size-words.ts';
import type { OvhFlavor, } from './types.ts';

//region The flexible twin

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
 Orders flavors by virtual CPUs, memory, disk, plain before flex and identifier.
 */
const flavorComparator = compareBy<OvhFlavor>({
  keys: [
    {
      select: function vcpusOf(flavor: OvhFlavor,): number {
        return flavor.vcpus;
      },
    },
    {
      select: function memoryOf(flavor: OvhFlavor,): number {
        return flavor.ram;
      },
    },
    {
      select: function diskOf(flavor: OvhFlavor,): number {
        return flavor.disk;
      },
    },
    {
      select: function flexOrderOf(flavor: OvhFlavor,): number {
        return Number(isFlexFlavor(flavor,),);
      },
    },
    {
      select: function idOf(flavor: OvhFlavor,): string {
        return flavor.id;
      },
      strings: 'locale',
    },
  ],
  label: orderFlavors.name,
},);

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
  return flavors.toSorted(flavorComparator,);
}

/**
 One region's flavors in stock, split by whether mvm may pick one without being
 told a size.

 @example
 ```ts
 const sizes: InStockSizes = { inStock, kept, leftOut };
 ```
 */
export type InStockSizes = {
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
export function inStockSizes({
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


//endregion Ordering and choosing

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


//endregion Sizes a request may use
