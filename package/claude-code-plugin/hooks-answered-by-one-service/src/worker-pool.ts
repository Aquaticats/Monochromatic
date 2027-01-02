/**
 The service's pool of judgment workers: one task per worker, a timed-out worker is ended and replaced.
 @module
 */

import { errorNameOf, } from './hook-types.ts';
import {
  armQueueTimer,
  clearQueueTimer,
  failSlot,
  NO_QUEUE_TIMER,
  retireExtraSlot,
  timeOutQuestion,
  type PoolLifecycle,
  type PoolState,
} from './worker-pool-lifecycle.ts';
import {
  assignTask,
  spawnWorkerSlot,
} from './worker-pool-slot.ts';
import type {
  WorkerMessage,
} from './worker-protocol.ts';
import {
  DEFAULT_WORKER_COUNT,
  type HookWorkerPool,
  type JudgeOutcome,
  type JudgeTask,
  MAX_WORKER_COUNT,
  NO_ACTIVE_TASK,
  type PoolEvents,
  type PoolSlot,
  type QueuedTask,
} from './worker-pool-types.ts';

/**
 Creates and starts the worker pool, waiting until every worker is ready.
 
 @param workerCount - number of workers to keep
 
 @param events - callbacks reporting a timeout or a worker failure
 
 @param moduleUrl - URL of this package's entry module
 
 @returns the started pool
 
 @example
 ```ts
 await using pool = await createHookWorkerPool({ workerCount: 4, events, moduleUrl: new URL(import.meta.url) });
 ```
 */
export async function createHookWorkerPool({
  workerCount = DEFAULT_WORKER_COUNT,
  events,
  moduleUrl = new URL(import.meta.url,),
}: {
  readonly workerCount?: number;
  readonly events: PoolEvents;
  readonly moduleUrl?: URL;
},): Promise<HookWorkerPool> {
  if ((!Number.isInteger(workerCount,)) || (workerCount <= 0))
    throw new TypeError(`worker count must be a positive integer, got ${String(workerCount,)}`,);
  /**
   Most workers this pool may hold at once.
   */
  const workerLimit = Math.max(
    workerCount,
    MAX_WORKER_COUNT,
  );
  /**
   Mutable state shared by the pool's handlers.
   */
  const state: PoolState = {
    closing: false,
    nextTaskId: 1,
    queueTimer: NO_QUEUE_TIMER,
  };
  /**
   Every live worker slot.
   */
  const slots = new Set<PoolSlot>();
  /**
   Tasks waiting for a ready worker.
   */
  const queue: QueuedTask[] = [];
  /**
   Resolvers waiting for a slot's first ready message.
   */
  const readyWaiters = new Map<PoolSlot, () => void>();
  /**
   State the slot lifecycle steps share with this pool.
   */
  const lifecycle: PoolLifecycle = {
    state,
    slots,
    readyWaiters,
    queue,
    workerLimit,
    events,
    spawnExtraSlot: function spawnExtraSlotInPool(): void {
      spawnSlot({ kept: false, },);
    },
    spawnKeptSlot: function spawnKeptSlotInPool(): void {
      spawnSlot({ kept: true, },);
    },
    dispatch: function dispatchFromLifecycle(): void {
      dispatch();
    },
  };

  /**
   Gives queued tasks to ready workers, one per worker.
   */
  function dispatch(): void {
    if (slots.size === 0)
      return;
    for (const slot of slots) {
      if (queue.length === 0)
        break;
      if (slot.ready && (slot.task === NO_ACTIVE_TASK)) {
        /**
         Next task waiting for a worker.
         */
        const queued = queue.shift();
        if (queued !== undefined)
          assignTask({
            slot,
            queued,
          },);
      }
    }
    if (queue.length === 0)
      clearQueueTimer({ lifecycle, },);
    else
      armQueueTimer({ lifecycle, },);
  }

  /**
   Handles one message from a worker.
   */
  function onMessage({
    slot,
    message,
  }: {
    readonly slot: PoolSlot;
    readonly message: WorkerMessage;
  },): void {
    if ((!slots.has(slot,)) || state.closing)
      return;
    if (message.type === 'ready') {
      slot.ready = true;
      /**
       Resolver waiting for this slot to become ready.
       */
      const waiter = readyWaiters.get(slot,);
      if (waiter !== undefined) {
        readyWaiters.delete(slot,);
        waiter();
      }
      if ((!slot.kept)
        && (queue.length === 0)
        && (slot.task === NO_ACTIVE_TASK)) {
        retireExtraSlot({
          lifecycle,
          slot,
        },);
        return;
      }
      dispatch();
      return;
    }
    /**
     Task this slot currently runs.
     */
    const active = slot.task;
    if ((active === NO_ACTIVE_TASK) || (active.id !== message.id))
      return;
    clearTimeout(active.timer,);
    slot.task = NO_ACTIVE_TASK;
    if (message.state === 'done')
      active.resolve({
        kind: 'answered',
        body: message.output,
      },);
    else
      active.resolve({
        kind: 'failed',
        errorName: message.errorName,
      },);
    if ((!slot.kept)
      && (queue.length === 0)) {
      retireExtraSlot({
        lifecycle,
        slot,
      },);
      return;
    }
    dispatch();
  }

  /**
   Spawns one slot, wires its events and records it.

   @param kept - whether this slot is one of the kept workers that stays

   @returns the spawned slot, not yet ready
   */
  function spawnSlot({ kept, }: { readonly kept: boolean; },): PoolSlot {
    /**
     Newly spawned worker slot.
     */
    const slot = spawnWorkerSlot({
      moduleUrl,
      kept,
      handlers: {
        onMessage: onSlotMessage,
        onError: onSlotError,
        onExit: onSlotExit,
      },
    },);
    slots.add(slot,);
    return slot;
  }

  /**
   Passes one worker message to the pool.

   @param slot - slot that sent it

   @param message - message the worker sent
   */
  function onSlotMessage({
    slot: eventSlot,
    message,
  }: {
    readonly slot: PoolSlot;
    readonly message: WorkerMessage;
  },): void {
    onMessage({
      slot: eventSlot,
      message,
    },);
  }

  /**
   Reports one worker failure to the pool.

   @param slot - slot whose worker failed

   @param error - error the worker reported
   */
  function onSlotError({
    slot: eventSlot,
    error,
  }: {
    readonly slot: PoolSlot;
    readonly error: unknown;
  },): void {
    failSlot({
      lifecycle,
      slot: eventSlot,
      errorName: errorNameOf(error,),
    },);
  }

  /**
   Reports one worker exit to the pool unless it is closing.

   @param slot - slot whose worker exited

   @param code - exit status the worker reported
   */
  function onSlotExit({
    slot: eventSlot,
    code,
  }: {
    readonly slot: PoolSlot;
    readonly code: number;
  },): void {
    if (state.closing)
      return;
    failSlot({
      lifecycle,
      slot: eventSlot,
      errorName: `WorkerExit${String(code,)}`,
    },);
  }

  /**
   Slots started before the first task can be accepted.
   */
  const startSlots: PoolSlot[] = [];
  for (let index = 0; index < workerCount; index += 1)
    startSlots.push(spawnSlot({ kept: true, },),);
  await Promise.all(
    startSlots.map(async function waitReady(slot: PoolSlot,): Promise<void> {
      if (slot.ready)
        return;
      /**
       Deferred readiness notice of this slot.
       */
      const ready = Promise.withResolvers<void>();
      readyWaiters.set(
        slot,
        ready.resolve,
      );
      await ready.promise;
    },),
  );

  /**
   The running pool.
   */
  const pool: HookWorkerPool = {
    judge: function judge(task: JudgeTask,): Promise<JudgeOutcome> {
      if (state.closing)
        return Promise.resolve({
          kind: 'failed',
          errorName: 'ServiceClosing',
        },);
      /**
       Deferred answer to this task.
       */
      const result = Promise.withResolvers<JudgeOutcome>();
      /**
       Id matching this task's answer to its worker.
       */
      const id = state.nextTaskId;
      state.nextTaskId += 1;
      /**
       Task waiting for a worker, with its bound started at arrival.
       */
      const queued: QueuedTask = {
        id,
        task,
        resolve: result.resolve,
        timer: setTimeout(
          function boundReached(): void {
            timeOutQuestion({
              lifecycle,
              id,
            },);
          },
          task.deadlineMs,
        ),
      };
      queue.push(queued,);
      dispatch();
      return result.promise;
    },
    close: async function close(): Promise<void> {
      if (state.closing)
        return;
      state.closing = true;
      clearQueueTimer({ lifecycle, },);
      for (const queued of queue.splice(0,)) {
        clearTimeout(queued.timer,);
        queued.resolve({
          kind: 'failed',
          errorName: 'ServiceClosing',
        },);
      }
      /**
       Slots still open when closing began.
       */
      const openSlots = [...slots,];
      slots.clear();
      for (const slot of openSlots) {
        /**
         Task the closing slot held, when one was running.
         */
        const active = slot.task;
        if (active !== NO_ACTIVE_TASK) {
          clearTimeout(active.timer,);
          slot.task = NO_ACTIVE_TASK;
          active.resolve({
            kind: 'failed',
            errorName: 'ServiceClosing',
          },);
        }
      }
      await Promise.allSettled(openSlots.map(function stopWorker(slot: PoolSlot,): Promise<number> {
        return slot.worker
          .terminate();
      },),);
    },
    [Symbol.asyncDispose]: async function dispose(): Promise<void> {
      await pool.close();
    },
  };
  return pool;
}
