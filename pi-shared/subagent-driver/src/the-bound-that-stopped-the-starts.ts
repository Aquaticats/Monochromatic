/**
 Why a run started Pi no more times: the bound that refused another start, in the words a summary, a run folder and a launcher all
 carry.

 @module
 */

import type { AnotherStart, } from './another-start-after-a-pi-exited-before-its-prompt.ts';
import type { NoFurtherStart, } from './driver-types.ts';

/**
 Says why the starts stopped once the pause the last one called for has run out: the bound the pause itself crossed, or the one
 the decision named before it.

 @param another - what the decision said before the pause

 @param now - where the driver reads the time after the pause

 @param deadline - when the run must be over

 @returns the bound that stopped the starts

 @example
 ```ts
 const why = stopReasonOf({ another, now: Date.now(), deadline, },);
 ```
 */
export function stopReasonOf({
  another,
  now,
  deadline,
}: {
  readonly another: AnotherStart;
  readonly now: number;
  readonly deadline: number;
},): NoFurtherStart {
  if (!another.startAgain) {
    return another.why;
  }
  // The decision above rules this out unless the clock moved under the pause: the bound is read again rather than assumed.
  return (now >= deadline) ? 'wall-clock-too-near' : 'start-sequence-spent';
}
