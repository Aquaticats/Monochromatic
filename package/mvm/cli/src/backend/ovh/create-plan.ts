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
  listImages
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
import type {
  OvhFlavor,
  OvhImage,
  OvhInstance,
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
 One region's answer to the caller's arguments: the machines it can make, or
 {@link NO_MACHINE} when it can make none and the create moves to the next region.
 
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
     The region can make none of the machines the caller's arguments allow, and
     says why when it refused a size, so a create can report every region it
     walked past.
     */
      readonly kind: 'refused';
      readonly reason?: NoSizeFitsError;
    };

/**
 Resolves the machines one region can make for a request, without making any.
 
 A caller that names a size outright gets that size, then the image it can boot. A
 caller that wrote a floor, and a caller that wrote neither and was given the
 default floors, get every size that meets both floors, ordered as the price read
 decided, and each candidate's image is resolved so the list can say what would
 boot.
 
 @param floors - the floors in effect, which are the caller's own or the default's
 
 @param image - image shorthand such as `ubuntu`, or omitted for `ubuntu`
 
 @param override - per-invocation flavor name or identifier, or `''` for none
 
 @param overrideOptions - how the calling command can name a size outright, which
 a refusal spells out
 
 @param priceChoice - the hourly prices, or the record that they could not be read
 
 @param region - region to resolve in
 
 @param rl - logger for the regions a create walks past
 
 @returns the machines the region can make, in the order a create tries them
 
 @throws Error when the region's list cannot be read at all
 
 @example
 ```ts
 const answer = await regionPlan({ floors, override: '', priceChoice, region: 'bhs5', rl });
 ```
 */
async function regionPlan({
  floors,
  image,
  override,
  overrideOptions,
  priceChoice,
  region,
  rl,
}: {
  readonly floors: SizeFloors;
  readonly image?: string;
  readonly override: string;
  readonly overrideOptions: string;
  readonly priceChoice: PriceChoice;
  readonly region: string;
  readonly rl: Logger;
},): Promise<RegionAnswer> {
  /**
   Image shorthand this create asked for.
   */
  const shorthand = image ?? DEFAULT_IMAGE;
  if (override !== '') {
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
          reason: error,
        };
      }
      if (error instanceof NoFlavorInStockError) {
        rl.info(`${region} has no flavor in stock, trying the next region`,);
        return { kind: 'refused', };
      }
      throw error;
    }
  }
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
  const fit = answer.fit;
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
    readonly reason: NoSizeFitsError;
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
        reason: error,
      };
    }
    throw error;
  }
}

/**
 Reads the hourly prices once, then walks the region fallback list until a region
 can give what was asked, and answers with the machines that region can make.

 Nothing is created, changed or deleted by any step of this read, so the list
 command runs it and a create runs it before it makes anything.
 
 @param image - image shorthand such as `ubuntu`, or omitted for `ubuntu`
 
 @param location - per-invocation region or comma-separated fallback series, or omitted
 
 @param overrideFlag - the option the calling command parses to name a size
 outright, or omitted when it parses none, so a refusal names only the ways that
 command has
 
 @param request - the floors the caller wrote, possibly neither, which the default
 fills when the caller wrote no number at all
 
 @param rl - logger for the price read and the regions a create walks past
 
 @param serverType - per-invocation flavor name or identifier, or omitted
 
 @returns the machines a create would make, cheapest or smallest first, in the first region that can give them
 
 @throws Error when a size is named beside a floor, when no region has a size in stock, when no region can give what was asked, or when no candidate boots the image
 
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
   One refusal per region that could give what was asked of none, reported
   together when no region can give the machine.
   */
  const refusals: NoSizeFitsError[] = [];
  for (const region of regions) {
    /**
     What this region can make of the caller's arguments, or that it can make none.
     */
    // oxlint-disable-next-line no-await-in-loop -- sequential so a region that can give nothing falls through to the next
    const answer = await regionPlan({
      floors,
      override,
      overrideOptions,
      priceChoice,
      region,
      rl,
      ...((image === undefined) ? {} : { image, }),
    },);
    if (answer.kind === 'refused') {
      if (answer.reason !== undefined) {
        refusals.push(answer.reason,);
      }
      continue;
    }
    /**
     The region's machines, the first of which a create makes.
     */
    const [taken, ...others] = answer.candidates;
    if (taken === undefined) {
      throw new Error(
        `region ${region} answered a plan with no machine in it, which this build does not expect`,
      );
    }
    return {
      candidates: [
        taken,
        ...others,
      ],
      currency: (priceChoice.kind === 'priced') ? priceChoice.currency : '',
      floors,
      kind: (override === '') ? 'sized' : 'named',
      order: answer.order,
      region,
      twinsOutOfStock: answer.twinsOutOfStock,
    };
  }
  if (refusals.length > 0) {
    /**
     What the regions could not give, in the words the caller's own line would use:
     the floors in effect, or, when a size was named and nothing in stock answered
     to it, the kind of size a create that names none takes.
     */
    const wanted = (override === '')
      ? describeFloors(floors,)
      : 'the size named outright';
    throw new Error(
      `no region among ${regions.join(', ',)} can give ${wanted}: ${
        refusals.map(function oneRefusal(refusal: { readonly message: string; },) {
          return refusal.message;
        },)
          .join(' | ',)
      }`,
    );
  }
  throw new Error(
    `no flavor is in stock in any of: ${regions.join(', ',)}`,
  );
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
