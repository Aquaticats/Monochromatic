/**
 Canonical dedup promotion when a pane closes.
 
 The strip keeps one registered canonical pane per location; forced duplicates
 are unregistered. Closing the canonical pane transfers registration to the
 earliest surviving duplicate so a later revisit focuses that duplicate instead
 of minting another pane.
 
 @example
 ```ts
 const panes = promoteEarliestDuplicate({ location, survivors });
 ```
 
 @packageDocumentation
 */

import { sameLocation, } from './strip-query.js';
import type {
  Pane,
  PaneLocation,
} from './strip-types.js';

/**
 Rebuilds surviving panes with the earliest live duplicate for `location`
 registered as the canonical dedup holder.
 
 @param location - Location whose canonical pane just closed.
 
 @param survivors - Live panes after the close.
 
 @returns Survivors with the promotion applied when a duplicate exists.
 
 @example
 ```ts
 promoteEarliestDuplicate({ location: directoryLocation({ path: '/home/docs' }), survivors: [] });
 ```
 */
export function promoteEarliestDuplicate(
  {
    location,
    survivors,
  }: {
    readonly location: PaneLocation;
    readonly survivors: readonly Pane[];
  },
): readonly Pane[] {
  /**
   Earliest surviving pane showing the closed pane's location.
   */
  const [duplicate,] = survivors
    .filter(function showsSameLocation(pane,): boolean {
      return sameLocation({
        left: pane.location,
        right: location,
      },);
    },)
    .toSorted(function bySpawnOrder(
      left,
      right,
    ): number {
      return left.id - right.id;
    },);

  if (duplicate === undefined)
    return survivors;

  return survivors.map(function withPromotion(pane,): Pane {
    if (pane.id !== duplicate.id)
      return pane;

    return {
      ...pane,
      registeredForDedup: true,
    };
  },);
}
