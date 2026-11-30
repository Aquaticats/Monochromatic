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

 What one region can give of that resolution is `region-plan.ts`, read for a
 region at a time; this module holds the shapes a plan and its steps take, the
 words they are printed in, the walk over the fallback list and the one step that
 makes anything.

 @module
 */

import type { Logger, } from '@monochromatic-dev/logger-core/ts';

import {
  describeFloors,
  floorsInEffect,
  overrideWords,
  refuseSizeAndOverride,
  type SizeFloors,
  type SizeRequest,
} from '../size-request.ts';
import type { NO_PRICE, } from './catalog-prices.ts';
import {
  createInstance,
  listQuotas,
} from './api-resources.ts';
import {
  FLAVOR_ENV,
  flavorOverride,
} from './config.ts';
import { regionPlan, } from './region-plan.ts';
import { describeMachine, } from './size-words.ts';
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
 Reads the hourly prices once, then walks the region fallback list in order,
 yielding each region that can hold the machine or the reason it cannot.

 Nothing is created, changed or deleted by any step of this read, so the list
 command runs the whole walk and a create stops at the first step it can make.
 Each region's quota is read once for the whole walk, before any region is asked
 for its sizes, so a region another run has filled is passed without reading its
 flavor and image lists.

 @param image - image shorthand such as `ubuntu`, or omitted for `ubuntu`
 
 @param location - per-invocation region or comma-separated fallback series, or omitted
 
 @param overrideFlag - the option the calling command parses to name a size, or omitted when it parses none
 
 @param request - the floors the caller wrote, possibly neither, which the default
 fills when the caller wrote no number at all
 
 @param rl - logger for the price read and the regions a create walks past
 
 @param serverType - per-invocation flavor name or identifier, or omitted
 
 @yields each region's answer, in fallback order
 
 @returns nothing: every region arrives through `@yields`, and the walk answers no
 value of its own
 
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
  readonly overrideFlag?: string;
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
    ...((overrideFlag === undefined) ? {} : { flag: overrideFlag, }),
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
     This region's instance quota as one argument both readers below spread, since
     a region the API reported none for is a region nothing is known about.
     */
    const quota = rooms.get(region,);
    /**
     That quota as the argument a reader takes, empty when the API reported none.
     */
    const quotaOfRegion = (quota === undefined) ? {} : { quota, };
    /**
     Whether this region can hold one more instance at all, which answers without
     reading its flavor and image lists.
     */
    const instances = roomFor({
      region,
      ...quotaOfRegion,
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
      region,
      rl,
      ...((image === undefined) ? {} : { image, }),
      ...quotaOfRegion,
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
 
 @param overrideFlag - the option the calling command parses to name a size, or omitted when it parses none
 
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
  readonly overrideFlag?: string;
  readonly request: SizeRequest;
  readonly rl: Logger;
  readonly serverType?: string;
},): Promise<OvhCreatePlan> {
  /**
   Regions the walk refused, in the order it tried them, for the refusal when none
   can give the machine.
   */
  const refusals: Extract<OvhRegionStep, { readonly kind: 'refused'; }>[] = [];
  for await (const step of walkCreateRegions({
    request,
    rl,
    ...((image === undefined) ? {} : { image, }),
    ...((location === undefined) ? {} : { location, }),
    ...((overrideFlag === undefined) ? {} : { overrideFlag, }),
    ...((serverType === undefined) ? {} : { serverType, }),
  },)) {
    if (step.kind === 'refused') {
      refusals.push(step,);
      continue;
    }
    return planOfStep({ step, },);
  }
  /**
   The first region the walk refused, which carries what every step of the walk
   shared; a walk over no region at all is one this build does not expect.
   */
  const [refused,] = refusals;
  if (refused === undefined) {
    throw new Error('the region walk yielded no region at all, which this build does not expect',);
  }
  throw new Error(noRegionCanGiveMessage({
    resolution: refused.resolution,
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
