/**
 Terminating one timed-out worker and reporting a termination failure by error name only.
 @module
 */

import type {
  PoolEvents,
  PoolSlot,
} from './worker-pool-types.ts';
import { errorNameOf, } from './hook-types.ts';

/**
 Terminates one timed-out worker, reporting a termination failure without its message.

 @param slot - slot whose worker met its bound

 @param endpoint - endpoint of the task that timed out

 @param events - callbacks reporting a worker failure

 @example
 ```ts
 await terminateWorker({ slot, endpoint: '/guardrail', events });
 ```
 */
async function terminateWorker({
  slot,
  endpoint,
  events,
}: {
  readonly slot: PoolSlot;
  readonly endpoint: string;
  readonly events: PoolEvents;
},): Promise<void> {
  try {
    await slot.worker
      .terminate();
  }
  catch (error) {
    events.onWorkerFailed({
      endpoint,
      errorName: errorNameOf(error,),
    },);
  }
}

export { terminateWorker, };
