/**
 The messages and size line a Beam create throws or reports when no tier could
 take the machine.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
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
 Translate the limit in a Beam refusal to the part a person supplies.
 The provider counts the full name including the prefix and can change its limit.
 Keep every other diagnostic as Beam gave it after masking.

 @param reason - masked refusal from the attempted tier

 @returns refusal with the usable length when Beam states its naming rule

 @example
 ```ts
 beamCreateReason('Error: image not found');
 ```
 */
export function beamCreateReason(reason: string,): string {
  /**
   The name rule begins in a provider message, after its error prefix.
   */
  const before = 'name must begin with a letter and contain at most ';
  /**
   The allowed character set follows the length in the same sentence.
   */
  const after = ' lowercase letters, digits or hyphens';
  /**
   Where this refusal names the rule, if it does.
   */
  const marker = reason.indexOf(before,);
  if (marker === (-1))
    return reason;
  /**
   First character of the reported limit.
   */
  const start = marker + before.length;
  /**
   End of the limit, excluding the leading space of the allowed alphabet.
   */
  const end = reason.indexOf(
    after,
    start,
  );
  if (end === (-1))
    return reason;
  /**
   Only accept a decimal count that survives a round trip unchanged.
   */
  const stated = reason.slice(
    start,
    end,
  );
  /**
   Limit on the full machine name, as stated for this request.
   */
  const limit = Number(stated,);
  if (
    (!Number.isSafeInteger(limit,))
      || (String(limit,) !== stated)
      || (limit <= VM_PREFIX.length)
  )
    return reason;
  /**
   Remaining space after adding the same prefix the create sent.
   */
  const available = limit - VM_PREFIX.length;
  return `${reason} mvm adds the ${VM_PREFIX} prefix before asking Beam. Use at most ${String(available,)} characters for the name you give mvm, using lowercase letters, digits or hyphens with no leading or trailing hyphen`;
}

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
