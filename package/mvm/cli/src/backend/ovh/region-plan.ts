/**
 What one region of a create's walk can make of the caller's arguments, read
 before anything is made.

 A create asks every region of the fallback list, in order, whether it can hold the
 machine; a region that can is the one the create uses, and a region that cannot
 says why and is walked past. Nothing here creates, changes or deletes anything, so
 the list command reads the same answers a create does and the two cannot disagree
 (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`, "Decision 3:
 the size and its price are seen through the create's own line and a list
 command").

 This is the region half of the walk {@link walkCreateRegions} in `create-plan.ts`
 runs: the shapes and the words of a plan stay there, and the reader that decides
 what one region can give lives here.

 @module
 */

import type { Logger, } from '@monochromatic-dev/logger-core/ts';

import {
  NoSizeFitsError,
  type SizeFloors,
  type SizeRequest,
} from '../size-request.ts';
import { listImages, } from './api-resources.ts';
import { DEFAULT_IMAGE, } from './config.ts';
import type { OvhCreateCandidate, } from './create-plan.ts';
import {
  hourlyPriceFor,
  type FlavorFit,
  type PriceChoice,
} from './flavors-a-request-may-use.ts';
import {
  NamedFlavorNotInStockError,
  NoFlavorInStockError,
  resolveFlavor,
  resolveFlavorsThatFit,
} from './flavors.ts';
import {
  resolveImage,
  selectImage,
} from './images.ts';
import { roomFor, } from './room.ts';
import type {
  OvhFlavor,
  OvhInstanceQuota,
} from './types.ts';

//region Shapes

/**
 One region's answer to the caller's arguments: the machines it can make, or why
 it can make none and the create moves to the next region.
 
 `room` is a region whose quota cannot hold the size it would make, `size` one
 that has no size meeting the floors, and `stock` one that has no flavor in stock
 at all. The three are told apart so a refusal that met only quotas can say the
 quota is the provider's and which command shows it.
 
 @example
 ```ts
 const answer: RegionAnswer = { kind: 'plan', candidates: [candidate], ... };
 ```
 */
export type RegionAnswer =
  | {
    readonly kind: 'plan';
    readonly candidates: readonly OvhCreateCandidate[];
    readonly order: 'price' | 'size-numbers';
    readonly twinsOutOfStock: readonly OvhFlavor[];
  }
    | {
    /**
     What this region could not give, in one line a reader can act on.
     */
      readonly line: string;
      readonly kind: 'refused';
      /**
       The refusal a caller may want in its own words, when the size walk made one.
       */
      readonly reason?: NoSizeFitsError;
      readonly why: 'room' | 'size' | 'stock';
    };


//endregion Shapes

//region Reading one region

/**
 Resolves the machines one region can make for a request, without making any,
 then keeps only those its quota can hold.
 
 A caller that names a size outright gets that size, then the image it can boot. A
 caller that wrote a floor, and a caller that wrote neither and was given the
 default floors, get every size that meets both floors, ordered as the price read
 decided, and each candidate's image is resolved so the list can say what would
 boot.

 The region's quota is read after the sizes, because which of its three numbers is
 short depends on the size; a size the quota cannot hold is left out, and a region
 whose every fitting size is short is walked past with a line naming the numbers.
 
 @param floors - the floors in effect, which are the caller's own or the default's
 
 @param image - image shorthand such as `ubuntu`, or omitted for `ubuntu`
 
 @param override - per-invocation flavor name or identifier, or `''` for none
 
 @param overrideOptions - how the calling command can name a size outright, which
 a refusal spells out
 
 @param priceChoice - the hourly prices, or the record that they could not be read
 
 @param quota - the region's instance quota, omitted when the API reported none
 
 @param region - region to resolve in
 
 @param rl - logger for the regions a create walks past
 
 @returns the machines the region can hold, in the order a create tries them
 
 @throws Error when the region's list cannot be read at all
 
 @example
 ```ts
 const answer = await regionPlan({ floors, override: '', priceChoice, quota, region: 'bhs5', rl });
 ```
 */
export async function regionPlan({
  floors,
  image,
  override,
  overrideOptions,
  priceChoice,
  quota,
  region,
  rl,
}: {
  readonly floors: SizeFloors;
  readonly image?: string;
  readonly override: string;
  readonly overrideOptions: string;
  readonly priceChoice: PriceChoice;
  readonly quota?: OvhInstanceQuota;
  readonly region: string;
  readonly rl: Logger;
},): Promise<RegionAnswer> {
  /**
   What this region can make of the caller's arguments, before its quota is read.
   */
  const answer = (override !== '')
    ? await namedCandidate({
      override,
      overrideOptions,
      priceChoice,
      region,
      rl,
      shorthand: image ?? DEFAULT_IMAGE,
    },)
    : await sizedCandidates({
      floors,
      overrideOptions,
      priceChoice,
      region,
      rl,
      shorthand: image ?? DEFAULT_IMAGE,
    },);
  if (answer.kind === 'refused') {
    return answer;
  }
  return keepWhatFits({
    answer,
    region,
    ...((quota === undefined) ? {} : { quota, }),
  },);
}

/**
 One region's answer for a caller that named a size outright: that size, made as
 typed, with the image it can boot.
 
 @param override - per-invocation flavor name or identifier
 
 @param overrideOptions - how the calling command can name a size outright
 
 @param priceChoice - the hourly prices, or the record that they could not be read
 
 @param region - region to resolve in
 
 @param rl - logger for the region a create walks past
 
 @param shorthand - image shorthand the create asked for
 
 @returns the one machine the region can make, or why it can make none
 
 @example
 ```ts
 const answer = await namedCandidate({ override: 'd2-8', priceChoice, region: 'bhs5', ... });
 ```
 */
async function namedCandidate({
  override,
  overrideOptions,
  priceChoice,
  region,
  rl,
  shorthand,
}: {
  readonly override: string;
  readonly overrideOptions: string;
  readonly priceChoice: PriceChoice;
  readonly region: string;
  readonly rl: Logger;
  readonly shorthand: string;
},): Promise<RegionAnswer> {
  try {
    /**
     The size a person named outright, made as typed, which no floor accompanies.
     */
    const flavor = await resolveFlavor({
      override,
      overrideOptions,
      region,
    },);
    return {
      kind: 'plan',
      candidates: [{
        flavor,
        image: await resolveImage({
          flavor,
          region,
          shorthand,
        },),
        price: hourlyPriceFor({
          flavor,
          priceChoice,
        },),
      },],
      order: (priceChoice.kind === 'priced') ? 'price' : 'size-numbers',
      twinsOutOfStock: [],
    };
  }
  catch (error: unknown) {
    if (error instanceof NoSizeFitsError) {
      rl.info(`${region} has no size that fits what was named, trying the next region`,);
      return {
        kind: 'refused',
        line: error.message,
        reason: error,
        why: 'size',
      };
    }
    if (error instanceof NoFlavorInStockError) {
      rl.info(`${region} has no flavor in stock, trying the next region`,);
      return {
        kind: 'refused',
        line: error.message,
        why: 'stock',
      };
    }
    if (error instanceof NamedFlavorNotInStockError) {
      rl.info(`${region} does not have the size named outright in stock, trying the next region`,);
      return {
        kind: 'refused',
        line: error.message,
        why: 'stock',
      };
    }
    throw error;
  }
}

/**
 One region's answer for a caller that wrote floors, or wrote neither number and
 was given the default floors: every size that meets them, cheapest first, with
 the image each can boot.
 
 @param floors - the floors in effect
 
 @param overrideOptions - how the calling command can name a size outright
 
 @param priceChoice - the hourly prices, or the record that they could not be read
 
 @param region - region to resolve in
 
 @param rl - logger for the region a create walks past
 
 @param shorthand - image shorthand the create asked for
 
 @returns the machines the region can make, or why it can make none
 
 @example
 ```ts
 const answer = await sizedCandidates({ floors, priceChoice, region: 'bhs5', shorthand: 'ubuntu', ... });
 ```
 */
async function sizedCandidates({
  floors,
  overrideOptions,
  priceChoice,
  region,
  rl,
  shorthand,
}: {
  readonly floors: SizeFloors;
  readonly overrideOptions: string;
  readonly priceChoice: PriceChoice;
  readonly region: string;
  readonly rl: Logger;
  readonly shorthand: string;
},): Promise<RegionAnswer> {
  /**
   Images this region offers, read once for every candidate the size walk tries.
   */
  const images = await listImages({ region, },);
  /**
   Sizes that meet the floors in effect, in the order the price read put them, or
   the refusal that says why the region can give none of them.
   */
  const answer = await flavorsThatFitOrRefusal({
    overrideOptions,
    priceChoice,
    region,
    request: floors.request,
    rl,
  },);
  if (answer.kind === 'refused') {
    return answer;
  }
  /**
   The sizes that fit, which the answer above guarantees are not empty.
   */
  const {fit} = answer;
  /**
   Refusals the image walk made, in candidate order; the first is reported when
   no candidate could boot one.
   */
  const refusals: unknown[] = [];
  /**
   Machines this region could make, in the order a create tries them.
   */
  const candidates: OvhCreateCandidate[] = [];
  for (const flavor of fit.flavors) {
    try {
      candidates.push({
        flavor,
        image: selectImage({
          flavor,
          images,
          region,
          shorthand,
        },),
        price: hourlyPriceFor({
          flavor,
          priceChoice,
        },),
      },);
    }
    catch (error: unknown) {
      refusals.push(error,);
    }
  }
  if (candidates.length > 0) {
    return {
      kind: 'plan',
      candidates,
      order: fit.order,
      twinsOutOfStock: fit.twinsOutOfStock,
    };
  }
  /**
   Refusal the smallest candidate earned, which is the one a create would hit.
   */
  const [firstRefusal,] = refusals;
  if (Error.isError(firstRefusal,)) {
    throw firstRefusal;
  }
  throw new Error(
    `no size in ${region} boots an image matching "${shorthand}": ${refusals.length === 0 ? 'no size that fits was in stock' : 'every candidate was refused'}`,
  );
}

/**
 Keeps the candidates one region's quota can hold, or says which of the three
 numbers is short for the first candidate a create would have taken.
 
 @param answer - the machines the region could make before its quota was read
 
 @param quota - the region's instance quota, omitted when the API reported none
 
 @param region - region name, the first word of a refusal
 
 @returns the region's answer, with only the machines its quota holds
 
 @example
 ```ts
 keepWhatFits({ answer, quota, region: 'BHS5' });
 ```
 */
function keepWhatFits({
  answer,
  quota,
  region,
}: {
  readonly answer: Extract<RegionAnswer, { readonly kind: 'plan'; }>;
  readonly quota?: OvhInstanceQuota;
  readonly region: string;
},): RegionAnswer {
  /**
   The region's quota as one argument every room check below spreads, since a
   region the API reported none for is a region nothing is known about.
   */
  const quotaOfRegion = (quota === undefined) ? {} : { quota, };
  /**
   The machines the region's quota can hold, in the order a create tries them.
   */
  const holds = answer.candidates
    .filter(function fits(candidate,) {
      return roomFor({
        flavor: candidate.flavor,
        region,
        ...quotaOfRegion,
      })
        .kind
        === 'room';
    },);
  if (holds.length > 0) {
    return {
      ...answer,
      candidates: holds,
    };
  }
  /**
   The machine a create would have taken, whose shortfall is the one to report.
   */
  const [first,] = answer.candidates;
  if (first === undefined) {
    throw new Error(
      `region ${region} answered a plan with no machine in it, which this build does not expect`,
    );
  }
  /**
   What the region's quota lacks for that machine.
   */
  const verdict = roomFor({
    flavor: first.flavor,
    region,
    ...quotaOfRegion,
  },);
  if (verdict.kind === 'room') {
    throw new Error(
      `region ${region} kept no machine although its quota holds ${first.flavor
        .name}, which this build does not expect`,
    );
  }
  return {
    kind: 'refused',
    line: verdict.line,
    why: 'room',
  };
}

/**
 One region's answer to a sized request: the sizes that fit, or the refusal that
 says why none does.
 */
type FitAnswer =
  | {
    readonly fit: FlavorFit;
    readonly kind: 'fit';
  }
    | {
      readonly kind: 'refused';
      readonly line: string;
      readonly reason: NoSizeFitsError;
      readonly why: 'size';
    };

/**
 The sizes one region can give for a request, or {@link NO_FIT} when it can give
 none.
 
 A region that can give none is one a create walks past, so this reads no further
 than the region's own lists and says so rather than failing the whole command.
 
 @param overrideOptions - how the calling command can name a size outright, which
 the refusal this answers with spells out
 
 @param priceChoice - the hourly prices, or the record that they could not be read
 
 @param region - region to resolve in
 
 @param request - the floors the caller set
 
 @param rl - logger for the regions a create walks past
 
 @returns the sizes that fit, in the order a create tries them, or {@link NO_FIT}
 
 @example
 ```ts
 const fit = await flavorsThatFitOrRefusal({ priceChoice, region: 'bhs5', request, rl });
 ```
 */
async function flavorsThatFitOrRefusal({
  overrideOptions,
  priceChoice,
  region,
  request,
  rl,
}: {
  readonly overrideOptions: string;
  readonly priceChoice: PriceChoice;
  readonly region: string;
  readonly request: SizeRequest;
  readonly rl: Logger;
},): Promise<FitAnswer> {
  try {
    return {
      fit: await resolveFlavorsThatFit({
        overrideOptions,
        priceChoice,
        region,
        request,
      },),
      kind: 'fit',
    };
  }
  catch (error: unknown) {
    if (error instanceof NoSizeFitsError) {
      rl.info(`${region} has no size that fits, trying the next region`,);
      return {
        kind: 'refused',
        line: error.message,
        reason: error,
        why: 'size',
      };
    }
    throw error;
  }
}


//endregion Reading one region
