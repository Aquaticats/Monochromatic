/**
 The shapes a create plan takes and the words it is printed in: how a create
 came to its size, the machine a plan can make and the plan itself, and the
 lines the create and the sizes listing word a candidate with.

 `create-plan.ts` resolves and walks the plan, and exports these at its path.

 @module
 */

import {
  describeFloors,
  type SizeFloors,
} from '../size-request.ts';
import type { NO_PRICE, } from './catalog-prices.ts';
import { describeMachine, } from './size-words.ts';
import type {
  OvhFlavor,
  OvhImage,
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
