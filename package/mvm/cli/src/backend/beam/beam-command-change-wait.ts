/**
 A wait for any change of the Beam command watch or for its own bound.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

//region Shapes

/**
 Waiter handle that wakes every current wait on a change and runs bounded waits.
 */
export type ChangeWait = {
  readonly wait: (milliseconds: number) => Promise<'changed' | 'elapsed'>;
  readonly wake: () => void;
};

//endregion Shapes

//region Waits

/**
 Makes one wait record shared by the sendings and the watch.

 @param isSettled - whether the phase already has its answer

 @returns the wake and wait functions

 @example
 ```ts
 const changes = createChangeWait({ isSettled: function isSettled() { return false; } });
 ```
 */
export function createChangeWait({
  isSettled,
}: {
  readonly isSettled: () => boolean;
},): ChangeWait {
  /**
   Waiters sleeping for any change or for their own bound.
   */
  const waiters = new Set<(outcome: 'changed' | 'elapsed',) => void>();
  /**
   Wakes every wait for a change.
   */
  function wake(): void {
    for (const finish of Array.from(waiters,))
      finish('changed',);
  }
  /**
   Waits for any change or for the given bound.

   @param milliseconds - bound of this wait

   @returns which ended the wait
   */
  function wait(milliseconds: number,): Promise<'changed' | 'elapsed'> {
    if (isSettled())
      return Promise.resolve('changed',);
    /**
     Promise of this wait.
     */
    const waiting = Promise.withResolvers<'changed' | 'elapsed'>();
    /**
     Abort controller that cancels the delay when a change wakes this wait.
     */
    const controller = new AbortController();
    /**
     Ends this wait once and clears its timer.

     @param outcome - which event ended the wait
     */
    function finish(outcome: 'changed' | 'elapsed',): void {
      if (!waiters.delete(finish,))
        return;
      controller.abort();
      waiting.resolve(outcome,);
    }
    waiters.add(finish,);
    void (async function awaitBound(): Promise<void> {
      try {
        await delay(
          milliseconds,
          'bound-reached',
          { signal: controller.signal, },
        );
      }
      catch (error: unknown) {
        if (!controller.signal
          .aborted)
          throw error;
      }
      finish('elapsed',);
    })();
    return waiting.promise;
  }
  return {
    wait,
    wake,
  };
}

//endregion Waits
