/**
 The size a clone makes when it picks one rather than naming it.

 A clone takes no numbers of its own, so a clone that picks a size is given the
 default floors, which live in one place and are read here. It orders the sizes by
 their numbers rather than by an hourly price, which is the order a clone has
 always used and needs no price read.

 This sits in its own module because the lifecycle module is at its line cap and
 the resolution is one idea: which size a clone of these floors makes.

 @module
 */

import {
  describeFloors,
  type SizeFloors,
} from '../size-request.ts';
import { resolveFlavorsThatFit } from './flavors.ts';
import type { OvhFlavor, } from './types.ts';

/**
 The size a clone makes of the floors in effect, in the region its snapshot lives
 in: the smallest size of a kept family that meets them.
 
 A clone takes no numbers of its own, so a clone that picks a size rather than
 naming one is given the default floors, and this reads them from the one place
 that holds them. It orders the sizes by their numbers rather than by an hourly
 price, which is the order a clone has always used and needs no price read.
 
 @param floors - the floors in effect
 
 @param region - region the snapshot lives in, which the clone is made in
 
 @returns the size to make the clone from
 
 @throws {@link NoSizeFitsError} when no size the region has in stock meets the floors
 
 @example
 ```ts
 const flavor = await flavorMeetingFloors({ floors, region: 'bhs5' });
 ```
 */
export async function flavorMeetingFloors({
  floors,
  region,
}: {
  readonly floors: SizeFloors;
  readonly region: string;
},): Promise<OvhFlavor> {
  /**
   The sizes this region can give for those floors, the first of which a clone
   makes; an empty answer refuses inside the walk.
   */
  const fit = await resolveFlavorsThatFit({
    priceChoice: { kind: 'unpriced', },
    region,
    request: floors.request,
  },);
  /**
   The machine a clone of those floors makes, which this walk answers whenever it
   returns instead of refusing.
   */
  const [smallest,] = fit.flavors;
  if (smallest === undefined) {
    throw new Error(
      `region ${region} answered no size that fits ${describeFloors(floors,)} and did not refuse, which this build does not expect`,
    );
  }
  return smallest;
}
