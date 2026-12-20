/**
 The messages and size line a Beam create throws or reports when no tier could
 take the machine.

 @module
 */

import type { BeamPriceListRead, } from '../price-lists/beam-price-list.ts';
import type { SizeFloors, } from '../size-request.ts';
import type { BeamTier, } from './config.ts';
import { BeamCreateFailureError, } from './failure.ts';
import type { BeamMachine, } from './records.ts';
import {
  describeBeamMachine,
  type BeamAllocation,
} from './size.ts';

/**
 Builds the sentence naming the machine's size and every tier refusal.

 @param name - requested machine name without mvm's prefix

 @param vcpus - virtual CPUs asked for

 @param memoryGiB - gibibytes asked for

 @param refusals - one refusal sentence per tier

 @returns the message

 @example
 ```ts
 beamNoTierMessage({ memoryGiB: 8, name: 'dev-01', refusals: [], vcpus: 4 });
 ```
 */
export function beamNoTierMessage({
  memoryGiB,
  name,
  refusals,
  vcpus,
}: {
  readonly memoryGiB: number;
  readonly name: string;
  readonly refusals: readonly string[];
  readonly vcpus: number;
},): string {
  return `creating ${name} failed: no Beam tier could take a machine of ${String(vcpus,)} vCPUs and ${String(memoryGiB,)} GiB of memory: ${
    refusals.length === 0 ? 'no tier answered' : refusals.join('; ',)
  }`;
}

/**
 Throws the refusal a Beam create reports when no tier could take the machine.

 @param allocation - vCPUs and GiB the create asked for

 @param name - requested machine name without mvm's prefix

 @param refusals - one refusal sentence per tier

 @throws BeamCreateFailureError always, carrying the capacity kind

 @example
 ```ts
 throwNoTierFailure({ allocation, name: 'dev-01', refusals: [] });
 ```
 */
export function throwNoTierFailure({
  allocation,
  name,
  refusals,
}: {
  readonly allocation: BeamAllocation;
  readonly name: string;
  readonly refusals: readonly string[];
},): never {
  throw new BeamCreateFailureError({
    kind: 'capacity',
    message: beamNoTierMessage({
      memoryGiB: allocation.memoryGiB,
      name,
      refusals,
      vcpus: allocation.vcpus,
    },),
  },);
}

/**
 Builds the size line a Beam create reports for the machine a tier made.

 @param allocation - vCPUs and GiB the create asked for

 @param floors - floors in effect

 @param made - machine the create answer named

 @param madeTier - tier that made the machine

 @param prices - Beam price list answer read at the choice

 @returns the size line

 @example
 ```ts
 const line = beamSizeLineOf({ allocation, floors, made, madeTier: 'spot', prices });
 ```
 */
export function beamSizeLineOf({
  allocation,
  floors,
  made,
  madeTier,
  prices,
}: {
  readonly allocation: BeamAllocation;
  readonly floors: SizeFloors;
  readonly made: BeamMachine;
  readonly madeTier: BeamTier;
  readonly prices: BeamPriceListRead;
},): string {
  return describeBeamMachine({
    allocation: {
      memoryGiB: made.memoryGiB > 0 ? made.memoryGiB : allocation.memoryGiB,
      vcpus: made.vcpus > 0 ? made.vcpus : allocation.vcpus,
    },
    floors,
    prices,
    requestedTier: 'spot',
    tier: made.tier ?? madeTier,
  },);
}
