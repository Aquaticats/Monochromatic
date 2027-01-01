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

import { describeSizeRequest, } from '../size-request.ts';
import { listFlavors, } from './api-resources.ts';
import { flavorOverride, } from './config.ts';
import {
  inStockSizes,
  orderFlavors,
  sizeTaken,
} from './flavors-a-request-may-use.ts';
import { noSizeFits, } from './flavors-nearest-and-refusal.ts';
import { OVH_OVERRIDE_OPTIONS, } from './flavors-override-words.ts';
import { describeFlavor, } from './size-words.ts';
import type { OvhFlavor, } from './types.ts';

export {
  OVH_CLONE_OVERRIDE_OPTIONS,
  OVH_OVERRIDE_OPTIONS,
} from './flavors-override-words.ts';
export {
  nearestSizes,
  resolveFlavorsThatFit,
} from './flavors-nearest-and-refusal.ts';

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
