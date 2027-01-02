/**
 The service's pool of judgment workers: one task per worker, a timed-out worker is ended and replaced.
 @module
 */

import { Worker, } from 'node:worker_threads';

import { errorNameOf, } from './hook-types.ts';
import { terminateWorker, } from './worker-pool-terminate.ts';
import type {
  WorkerMessage,
  WorkerTask,
} from './worker-protocol.ts';
import {
  type ActiveTask,
  DEFAULT_WORKER_COUNT,
  type HookWorkerPool,
  type JudgeOutcome,
  type JudgeTask,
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
   Mutable state shared by the pool's handlers.
   */
  const state = {
    closing: false,
    nextTaskId: 1,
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
   Removes one slot and spawns its replacement unless the pool is closing.

   @param slot - slot to remove
   */
  function discardSlot(slot: PoolSlot,): void {
    if (!slots.has(slot,))
      return;
    slots.delete(slot,);
    readyWaiters.delete(slot,);
    if (!state.closing)
      spawnSlot();
  }

  /**
   Fails the task a departing worker held and replaces the worker.
   */
  function failSlot({
    slot,
    errorName,
  }: {
    readonly slot: PoolSlot;
    readonly errorName: string;
  },): void {
    if (!slots.has(slot,))
      return;
    /**
     Task the failed worker held, when one was running.
     */
    const active = slot.task;
    if (active !== NO_ACTIVE_TASK) {
      clearTimeout(active.timer,);
      slot.task = NO_ACTIVE_TASK;
      active.resolve({
        kind: 'failed',
        errorName,
      },);
      events.onWorkerFailed({
        endpoint: active.task
          .endpoint,
        errorName,
      },);
    }
    discardSlot(slot,);
    dispatch();
  }

  /**
   Ends a worker that met its bound and answers with the entry's deadline answer.

   @param slot - slot whose worker met its bound
   */
  function timeOutSlot(slot: PoolSlot,): void {
    if ((!slots.has(slot,)) || (slot.task === NO_ACTIVE_TASK))
      return;
    /**
     Task the timed-out worker held.
     */
    const active = slot.task;
    clearTimeout(active.timer,);
    slot.task = NO_ACTIVE_TASK;
    active.resolve({
      kind: 'answered',
      body: active.task
        .deadlineBody,
    },);
    events.onTimeout({
      endpoint: active.task
        .endpoint,
      deadlineMs: active.task
        .deadlineMs,
    },);
    discardSlot(slot,);
    void terminateWorker({
      slot,
      endpoint: active.task
        .endpoint,
      events,
    },);
    dispatch();
  }

  /**
   Sends one queued task to a ready idle worker.
   */
  function assign({
    slot,
    queued,
  }: {
    readonly slot: PoolSlot;
    readonly queued: QueuedTask;
  },): void {
    /**
     Id matching this task's answer to its slot.
     */
    const id = state.nextTaskId;
    state.nextTaskId += 1;
    /**
     Timer that ends this worker when its bound is met.
     */
    const timer = setTimeout(
      function boundReached(): void {
        timeOutSlot(slot,);
      },
      queued.task
        .deadlineMs,
    );
    slot.task = {
      id,
      task: queued.task,
      resolve: queued.resolve,
      timer,
    };
    /**
     Message carrying the task to the worker.
     */
    const message: WorkerTask = {
      type: 'task',
      id,
      endpoint: queued.task
        .endpoint,
      ...(queued.task
        .entryModuleUrl
        === undefined ? {} : { entryModuleUrl: queued.task
          .entryModuleUrl, }),
      ...(queued.task
        .settings
        === undefined ? {} : { settings: queued.task
          .settings, }),
      raw: queued.task
        .raw,
    };
    slot.worker
      // oxlint-disable-next-line unicorn/require-post-message-target-origin -- node:worker_threads Worker.postMessage takes no targetOrigin
      .postMessage(message,);
  }

  /**
   Gives queued tasks to ready workers, one per worker.
   */
  function dispatch(): void {
    if (slots.size === 0)
      return;
    for (const slot of slots) {
      if (queue.length === 0)
        return;
      if (slot.ready && (slot.task === NO_ACTIVE_TASK)) {
        /**
         Next task waiting for a worker.
         */
        const queued = queue.shift();
        if (queued !== undefined)
          assign({
            slot,
            queued,
          },);
      }
    }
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
    dispatch();
  }

  /**
   Spawns one slot and wires its events.

   @returns the spawned slot, not yet ready
   */
  function spawnSlot(): PoolSlot {
    /**
     Newly spawned worker slot.
     */
    const slot: PoolSlot = {
      worker: new Worker(moduleUrl,),
      ready: false,
      task: NO_ACTIVE_TASK,
    };
    slots.add(slot,);
    slot.worker
      .on(
      'message',
      function handleMessage(message: WorkerMessage,): void {
        onMessage({
          slot,
          message,
        },);
      },
      );
    slot.worker
      .on(
      'error',
      function handleError(error: unknown,): void {
        failSlot({
          slot,
          errorName: errorNameOf(error,),
        },);
      },
      );
    slot.worker
      .on(
      'exit',
      function handleExit(code: number,): void {
        if (state.closing)
          return;
        failSlot({
          slot,
          errorName: `WorkerExit${String(code,)}`,
        },);
      },
      );
    return slot;
  }

  /**
   Slots started before the first task can be accepted.
   */
  const startSlots: PoolSlot[] = [];
  for (let index = 0; index < workerCount; index += 1)
    startSlots.push(spawnSlot(),);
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
      queue.push({
        task,
        resolve: result.resolve,
      },);
      dispatch();
      return result.promise;
    },
    close: async function close(): Promise<void> {
      if (state.closing)
        return;
      state.closing = true;
      for (const queued of queue.splice(0,)) {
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
