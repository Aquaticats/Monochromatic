/**
 Iterative layout work-stack helpers for the pane strip.

 @example
 ```ts
 popPane([firstPane]);
 ```
 */

import type { Pane, } from './strip-types.js';

/**
 Pops the next pane from a non-empty layout work stack, throwing when the stack
 is empty because the loop guard only enters while panes remain.
 
 @param stack - Mutable pre-order work stack.
 
 @returns Popped pane.
 
 @throws Error when the stack is empty.
 
 @example
 ```ts
 popPane([firstPane]);
 ```
 */
export function popPane(stack: Pane[]): Pane {
  /**
   Pane popped from the work stack.
   */
  const pane = stack.pop();

  if (pane === undefined)
    throw new Error('Layout walk popped an empty work stack.',);

  return pane;
}
