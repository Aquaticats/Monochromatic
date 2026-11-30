/**
 What a create on OVHcloud would make, resolved once and read by both commands
 that need it: the create that makes the machine, and the list command that
 prints what a create would take without making anything.

 The project decided on 2026-11-28 that a list command "reads through the same
 resolution a create uses, so the two cannot disagree"
 (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
 "Decision 3: the size and its price are seen through the create's own line and a
 list command"). That resolution is {@link planOvhCreate}: the region fallback,
 the flavor list, the hourly prices, the family and floors rule and the image
 each candidate would boot, all read before anything is made. Both commands then
 take the machine they need from the plan, the create the first candidate and the
 list every candidate, so no second walk can pick a different size.

 @module
 */

import type { Logger, } from '@monochromatic-dev/logger-core/ts';

import {
  describeFloors,
  floorsInEffect,
  NoSizeFitsError,
  overrideWords,
  refuseSizeAndOverride,
  type SizeFloors,
  type SizeRequest,
} from '../size-request.ts';
import type { NO_PRICE, } from './catalog-prices.ts';
import {
  createInstance,
  listImages,
  listQuotas,
} from './api-resources.ts';
import {
  DEFAULT_IMAGE,
  FLAVOR_ENV,
  flavorOverride,
} from './config.ts';
import {
  hourlyPriceFor,
  NoFlavorInStockError,
  resolveFlavor,
  resolveFlavorsThatFit,
  type FlavorFit,
  type PriceChoice,
} from './flavors.ts';
import { describeMachine, } from './size-words.ts';
import {
  resolveImage,
  selectImage,
} from './images.ts';
import { readPriceChoice, } from './read-price-choice.ts';
import { resolveRegions, } from './regions.ts';
import {
  roomFor,
  roomsByRegion,
} from './room.ts';
import type {
  OvhFlavor,
  OvhImage,
  OvhInstance,
  OvhInstanceQuota,
} from './types.ts';

//region Shapes

/**
 How a create came to the size it takes, which decides how its own line words the
 choice and how the list command's first row is introduced.
 
 `sized` is a caller that wrote a number, and also a caller that wrote neither and
 was given the default floors: either way every size that meets both floors is a
 candidate and the first is taken. `named` is a caller that named a size
 outright, which is made exactly as typed.
 
 @example
 ```ts
 const kind: CreateKind = 'sized';
 ```
 */
export type CreateKind = 'named' | 'sized';

/**
 One machine a create could make in the plan's region: the size, the image it
 would boot, and what an hour of it costs.
 
 @example
 ```ts
 const candidate: OvhCreateCandidate = { flavor: d2_8, image: ubuntu, price: 0.06392 };
 ```
 */
export type OvhCreateCandidate = {
  /**
   Size the machine would be made from, already the flexible twin where the
   region lists one.
   */
  readonly flavor: OvhFlavor;
  /**
   Image the machine would boot.
   */
  readonly image: OvhImage;
  /**
   What an hour of it costs, or {@link NO_PRICE} when none could be read.
   */
  readonly price: number | typeof NO_PRICE;
};

/**
 Everything a create needs to know before it makes anything, in the order it
 would try the machines.

 The first candidate is the machine a create makes. Every candidate is a machine
 the same arguments could make, so the list command prints them and marks the
 first.
 
 @example
 ```ts
 const plan: OvhCreatePlan = { candidates: [candidate], floors, ... };
 ```
 */
export type OvhCreatePlan = {
  /**
   The floors the caller's arguments came to, and whether they were the default's:
   a create that wrote neither number is given them, and both commands say so.
   */
  readonly floors: SizeFloors;
  /**
   The machines the caller's arguments allow, in the order a create tries them;
   the first one is the machine a create makes.
   */
  readonly candidates: readonly [
    OvhCreateCandidate,
    ...OvhCreateCandidate[]
  ];
  /**
   Currency the hours are stated in, `''` when no price could be read.
   */
  readonly currency: string;
  /**
   How the create came to its size.
   */
  readonly kind: CreateKind;
  /**
   Which order put the machines in their place: the cheapest hourly price first,
   or the smallest numbers first because no price could be read.
   */
  readonly order: 'price' | 'size-numbers';
  /**
   Region the create would make its machine in, which is the first region of the
   fallback list that can give what was asked.
   */
  readonly region: string;
  /**
   The flexible twins OVHcloud lists and has none of in stock, whose plain sizes
   were therefore left out rather than made without their twin.
   */
  readonly twinsOutOfStock: readonly OvhFlavor[];
};

//endregion Shapes

//region Describing the machine a plan takes

/**
 One machine in the words the create's own line uses: the size, what it holds,
 whether it is a flexible twin and what an hour of it costs.
 
 @param candidate - the machine to describe
 
 @param plan - the plan it belongs to
 
 @returns the machine described, beginning with the size's name
 
 @example
 ```ts
 describeCandidate({ candidate, plan: { currency: 'CAD', kind: 'sized', ... } });
 // 'd2-8 (4 vCPUs, ...), 0.06392 CAD per hour counting the instance, ...'
 ```
 */
export function describeCandidate({
  candidate,
  plan,
}: {
  readonly candidate: OvhCreateCandidate;
  readonly plan: OvhCreatePlan;
},): string {
  return describeMachine({
    currency: plan.currency,
    flavor: candidate.flavor,
    named: plan.kind === 'named',
    price: candidate.price,
  },);
}

/**
 The line a create prints about the machine it takes, which is also the size line
 an MCP caller is answered with, built from the plan so the two commands cannot
 word one machine two ways.
 
 @param candidate - the machine the plan takes, which is its first candidate
 
 @param plan - the plan it belongs to
 
 @returns one line naming the size, what it holds and what an hour of it costs
 
 @example
 ```ts
 describePlannedMachine({ candidate, plan });
 // 'size at least 2 vCPUs fits d2-8 (4 vCPUs, ...), 0.06392 CAD per hour counting ...'
 ```
 */
export function describePlannedMachine({
  candidate,
  plan,
}: {
  readonly candidate: OvhCreateCandidate;
  readonly plan: OvhCreatePlan;
},): string {
  /**
   The machine itself, with the price it is billed at.
   */
  const machine = describeCandidate({
    candidate,
    plan,
  },);
  if (plan.kind === 'named') {
    return `the size named outright, made as typed, is ${machine}`;
  }
  // A create that wrote neither number says so where a person reads the size, so
  // nobody has to guess where four vCPUs and 8 GiB came from.
  /**
   Whether the default set the floors, which word the line differently from a
   caller's own ask.
   */
  const { fromDefault, } = plan.floors;
  if (fromDefault) {
    return `${describeFloors(plan.floors,)} fit ${machine}`;
  }
  return `size ${describeFloors(plan.floors,)} fits ${machine}`;
}

//endregion Describing the machine a plan takes

//region Reading a plan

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
type RegionAnswer =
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

/**
 Everything one walk resolved once and every step of it shares: the regions in
 their order, the floors in effect and the currency the prices are stated in.
 
 @example
 ```ts
 const resolution: OvhCreateResolution = { floors, kind: 'sized', regions: ['BHS5'], ... };
 ```
 */
export type OvhCreateResolution = {
  /**
   Currency the hours are stated in, `''` when no price could be read.
   */
  readonly currency: string;
  /**
   The floors the caller's arguments came to, and whether they were the default's.
   */
  readonly floors: SizeFloors;
  /**
   How the create came to its size.
   */
  readonly kind: CreateKind;
  /**
   Regions the walk tries, in order.
   */
  readonly regions: readonly string[];
  /**
   What the caller asked for, in the words a refusal uses.
   */
  readonly wanted: string;
};

/**
 One step of a create's walk: a region that can hold the machine, or a region
 walked past and why.
 
 @example
 ```ts
 const step: OvhRegionStep = { kind: 'plan', region: 'BHS5', candidates: [candidate], ... };
 ```
 */
export type OvhRegionStep =
  | {
    readonly candidates: readonly OvhCreateCandidate[];
    readonly kind: 'plan';
    readonly order: 'price' | 'size-numbers';
    readonly region: string;
    readonly resolution: OvhCreateResolution;
    readonly twinsOutOfStock: readonly OvhFlavor[];
  }
    | {
      readonly kind: 'refused';
    /**
     What this region could not give, in one line.
     */
      readonly line: string;
      readonly region: string;
      readonly resolution: OvhCreateResolution;
      readonly why: 'room' | 'size' | 'stock';
    };

/**
 The plan one step that can hold the machine states: the machines it would make,
 the region, and what the whole walk shared.
 
 @param step - a walk step of kind `plan`
 
 @returns the plan a create and the list command both read
 
 @example
 ```ts
 const plan = planOfStep({ step });
 ```
 */
export function planOfStep({
  step,
}: {
  readonly step: Extract<OvhRegionStep, { readonly kind: 'plan'; }>;
},): OvhCreatePlan {
  /**
   The machines this region can hold, the first of which a create makes.
   */
  const [taken, ...others] = step.candidates;
  if (taken === undefined) {
    throw new Error(
      `region ${step.region} answered a plan with no machine in it, which this build does not expect`,
    );
  }
  return {
    candidates: [
      taken,
      ...others,
    ],
    currency: step.resolution
      .currency,
    floors: step.resolution
      .floors,
    kind: step.resolution
      .kind,
    order: step.order,
    region: step.region,
    twinsOutOfStock: step.twinsOutOfStock,
  };
}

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
 
 @param quota - the region's instance quota, or `undefined` when the API reported none
 
 @param region - region to resolve in
 
 @param rl - logger for the regions a create walks past
 
 @returns the machines the region can hold, in the order a create tries them
 
 @throws Error when the region's list cannot be read at all
 
 @example
 ```ts
 const answer = await regionPlan({ floors, override: '', priceChoice, quota, region: 'bhs5', rl });
 ```
 */
async function regionPlan({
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
  readonly quota: OvhInstanceQuota | undefined;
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
    quota,
    region,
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
 
 @param quota - the region's instance quota, or `undefined` when the API reported none
 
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
  readonly quota: OvhInstanceQuota | undefined;
  readonly region: string;
},): RegionAnswer {
  /**
   The machines the region's quota can hold, in the order a create tries them.
   */
  const holds = answer.candidates
    .filter(function fits(candidate,) {
      return roomFor({
        flavor: candidate.flavor,
        quota,
        region,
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
    quota,
    region,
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

/**
 Reads the hourly prices once, then walks the region fallback list in order,
 yielding each region that can hold the machine or the reason it cannot.

 Nothing is created, changed or deleted by any step of this read, so the list
 command runs the whole walk and a create stops at the first step it can make.
 Each region's quota is read once for the whole walk, before any region is asked
 for its sizes, so a region another run has filled is passed without reading its
 flavor and image lists.

 @param image - image shorthand such as `ubuntu`, or omitted for `ubuntu`
 
 @param location - per-invocation region or comma-separated fallback series, or omitted
 
 @param overrideFlag - the option the calling command parses to name a size
 outright, or omitted when it parses none, so a refusal names only the ways that
 command has
 
 @param request - the floors the caller wrote, possibly neither, which the default
 fills when the caller wrote no number at all
 
 @param rl - logger for the price read and the regions a create walks past
 
 @param serverType - per-invocation flavor name or identifier, or omitted
 
 @yields each region's answer, in fallback order
 
 @throws Error when a size is named beside a floor
 
 @example
 ```ts
 for await (const step of walkCreateRegions({ request: {}, rl })) {
   if (step.kind === 'plan') break;
 }
 ```
 */
export async function * walkCreateRegions({
  image,
  location,
  overrideFlag,
  request,
  rl,
  serverType,
}: {
  readonly image?: string;
  readonly location?: string;
  readonly overrideFlag: string | undefined;
  readonly request: SizeRequest;
  readonly rl: Logger;
  readonly serverType?: string;
},): AsyncGenerator<OvhRegionStep, void, void> {
  /**
   Size the environment or the command line names outright, `''` for none.
   */
  const override = flavorOverride(serverType,);
  /**
   How the calling command can name a size outright: the flag it parses, if it
   parses one, and the environment variable every command reads.
   */
  const overrideOptions = overrideWords({
    environmentVariable: FLAVOR_ENV,
    flag: overrideFlag,
  },);
  refuseSizeAndOverride({
    override,
    overrideOptions,
    request,
  },);
  /**
   The floors in effect: the caller's own, or the two the default sets because the
   caller wrote neither number. A size named outright is made as typed, so no
   floor accompanies it.
   */
  const floors = floorsInEffect({
    named: override !== '',
    request,
  },);
  /**
   Regions to try, in fallback order, each with the same floors.
   */
  const regions = await resolveRegions(location,);
  /**
   Hourly prices of this create, read once, or the record that they could not be.
   */
  const priceChoice = await readPriceChoice({ rl, },);
  /**
   The instance quota of every region, read once so a region that is full costs
   no further read.
   */
  const rooms = roomsByRegion({ quotas: await listQuotas(), },);
  /**
   What every step of this walk shares: what was asked for, in the words a
   refusal uses.
   */
  const resolution: OvhCreateResolution = {
    currency: (priceChoice.kind === 'priced') ? priceChoice.currency : '',
    floors,
    kind: (override === '') ? 'sized' : 'named',
    regions,
    wanted: (override === '')
      ? describeFloors(floors,)
      : 'the size named outright',
  };
  for (const region of regions) {
    /**
     This region's instance quota, `undefined` when the API reported none.
     */
    const quota = rooms.get(region,);
    /**
     Whether this region can hold one more instance at all, which answers without
     reading its flavor and image lists.
     */
    const instances = roomFor({
      flavor: undefined,
      quota,
      region,
    },);
    if (instances.kind === 'short') {
      rl.info(`${instances.line}; trying the next region`,);
      yield {
        kind: 'refused',
        line: instances.line,
        region,
        resolution,
        why: 'room',
      };
      continue;
    }
    /**
     What this region can make of the caller's arguments, or that it can make none.
     */
    // oxlint-disable-next-line no-await-in-loop -- sequential so a region that can give nothing falls through to the next
    const answer = await regionPlan({
      floors,
      override,
      overrideOptions,
      priceChoice,
      quota,
      region,
      rl,
      ...((image === undefined) ? {} : { image, }),
    },);
    if (answer.kind === 'refused') {
      yield {
        kind: 'refused',
        line: answer.line,
        region,
        resolution,
        why: answer.why,
      };
      continue;
    }
    yield {
      candidates: answer.candidates,
      kind: 'plan',
      order: answer.order,
      region,
      resolution,
      twinsOutOfStock: answer.twinsOutOfStock,
    };
  }
}

/**
 One refused region's line with its region named once.
 
 A size refusal the flavor walk wrote already begins with the region it is about
 (`region BHS5 on OVHcloud …`), so that line is printed as it stands rather than
 with the region said twice; a room line and a stock line are prefixed with the
 region they belong to.
 
 @param step - a walk step of kind `refused`
 
 @returns the sentence naming that region and what it lacked
 
 @example
 ```ts
 refusedRegionLine({ step }); // 'region BHS5 has no room for c3-8 (4 vCPUs, 8 GiB): cores: 6 of 6 used'
 ```
 */
export function refusedRegionLine({
  step,
}: {
  readonly step: Extract<OvhRegionStep, { readonly kind: 'refused'; }>;
},): string {
  return step.line
    .startsWith(`region ${step.region}`,)
    ? step.line
    : `region ${step.region}: ${step.line}`;
}

/**
 What a refusal says when no region of the walk can give what was asked: every
 region tried with what it lacked, then the quota's own owner and the command that
 shows it when quotas are all that stood in the way.
 
 @param steps - the regions that refused, in the order they were tried
 
 @param resolution - the walk these steps belong to, which holds the regions tried
 
 @returns the sentence a create throws
 
 @example
 ```ts
 noRegionCanGiveMessage({ steps: refused, resolution });
 ```
 */
export function noRegionCanGiveMessage({
  resolution,
  steps,
}: {
  readonly resolution: OvhCreateResolution;
  readonly steps: readonly Extract<OvhRegionStep, { readonly kind: 'refused'; }>[];
},): string {
  /**
   One clause per region, in the order the walk tried them.
   */
  const lacked = steps.map(function oneRegion(step,) {
    return refusedRegionLine({ step, },);
  },);
  /**
   Whether the quota is what stood in every region's way, which is the provider's
   number and not this build's.
   */
  const onlyRoom = steps.every(function shortOfRoom(step,) {
    return step.why === 'room';
  },);
  /**
   Who sets the number, and where a reader sees it.
   */
  const quota = onlyRoom
    ? ' The quota is OVHcloud\'s, per region; `mvm --backend ovh update` reports it for every region of the list.'
    : '';
  return `no region among ${resolution.regions
    .join(', ',)} can give ${
    resolution.wanted
  }: ${lacked.join(' | ')}.${quota}`;
}

/**
 Reads the machines a create would make, in the first region whose quota holds
 them, without making anything.

 @param image - image shorthand such as `ubuntu`, or omitted for `ubuntu`
 
 @param location - per-invocation region or comma-separated fallback series, or omitted
 
 @param overrideFlag - the option the calling command parses to name a size
 
 @param request - the floors the caller wrote, possibly neither
 
 @param rl - logger for the price read and the regions a create walks past
 
 @param serverType - per-invocation flavor name or identifier, or omitted
 
 @returns the machines a create would make, cheapest or smallest first, in the first region that can give them
 
 @throws Error when a size is named beside a floor, or when no region can give what was asked
 
 @example
 ```ts
 const plan = await planOvhCreate({ location: 'bhs5', request: { vcpus: 2 }, rl });
 ```
 */
export async function planOvhCreate({
  image,
  location,
  overrideFlag,
  request,
  rl,
  serverType,
}: {
  readonly image?: string;
  readonly location?: string;
  readonly overrideFlag: string | undefined;
  readonly request: SizeRequest;
  readonly rl: Logger;
  readonly serverType?: string;
},): Promise<OvhCreatePlan> {
  /**
   Regions the walk refused, in the order it tried them, for the refusal when none
   can give the machine.
   */
  const refusals: Extract<OvhRegionStep, { readonly kind: 'refused'; }>[] = [];
  /**
   What every step of this walk shares, read from the first step it yielded; a
   walk over no region at all is one this build does not expect.
   */
  let resolution: OvhCreateResolution | undefined;
  for await (const step of walkCreateRegions({
    overrideFlag,
    request,
    rl,
    ...((image === undefined) ? {} : { image, }),
    ...((location === undefined) ? {} : { location, }),
    ...((serverType === undefined) ? {} : { serverType, }),
  },)) {
    resolution ??= step.resolution;
    if (step.kind === 'refused') {
      refusals.push(step,);
      continue;
    }
    return planOfStep({ step, },);
  }
  if (resolution === undefined) {
    throw new Error('the region walk yielded no region at all, which this build does not expect',);
  }
  throw new Error(noRegionCanGiveMessage({
    resolution,
    steps: refusals,
  },),);
}

//endregion Reading a plan
//region Making the machine a plan takes

/**
 Makes the machine a plan's first candidate names, and nothing else.
 
 This is the one step of a create that changes anything, kept apart from
 {@link planOvhCreate} so the list command can read the same plan and stop.
 
 @param candidate - the machine to make, which is the plan's first
 
 @param name - full instance name including the mvm- prefix
 
 @param region - region the plan resolved in
 
 @param sshKeyId - identifier of the key to inject
 
 @returns the instance as OVHcloud answers the create
 
 @example
 ```ts
 const created = await makePlannedMachine({ candidate, name: 'mvm-dev', region: 'bhs5', sshKeyId: 'key-1' });
 ```
 */
export function makePlannedMachine({
  candidate,
  name,
  region,
  sshKeyId,
}: {
  readonly candidate: OvhCreateCandidate;
  readonly name: string;
  readonly region: string;
  readonly sshKeyId: string;
},): Promise<OvhInstance> {
  return createInstance({
    flavorId: candidate.flavor
      .id,
    imageId: candidate.image
      .id,
    name,
    region,
    sshKeyId,
  },);
}

//endregion Making the machine a plan takes
