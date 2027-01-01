/**
 What one region of a create's walk answers, and what its quota lets it keep:
 the shape of a region's answer, the sized answer's shape, and the filter that
 keeps the candidates a region's quota holds.

 `region-plan.ts` reads one region and answers with these.

 @module
 */

import type { NoSizeFitsError, } from '../size-request.ts';
import type { OvhCreateCandidate, } from './create-plan.ts';
import type { FlavorFit, } from './flavors-a-request-may-use.ts';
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
export function keepWhatFits({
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
export type FitAnswer =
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
