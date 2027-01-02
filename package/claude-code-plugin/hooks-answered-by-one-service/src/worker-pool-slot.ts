/**
 Creating one worker slot, wiring its events, and sending one queued judgment to it.
 @module
 */

import {
  Worker,
} from 'node:worker_threads';

import type {
  WorkerMessage,
  WorkerTask,
} from './worker-protocol.ts';
import {
  NO_ACTIVE_TASK,
  type PoolSlot,
  type QueuedTask,
} from './worker-pool-types.ts';

/**
 Callbacks one slot's worker events reach.
 */
type SlotHandlers = Readonly<{
  readonly onMessage: (event: {
    readonly slot: PoolSlot;
    readonly message: WorkerMessage;
  },) => void;
  readonly onError: (event: {
    readonly slot: PoolSlot;
    readonly error: unknown;
  },) => void;
  readonly onExit: (event: {
    readonly slot: PoolSlot;
    readonly code: number;
  },) => void;
}>;

/**
 Spawns one worker slot and wires its events.

 @param moduleUrl - URL of this package's entry module

 @param kept - whether this slot is one of the kept workers that stays

 @param handlers - callbacks one slot's worker events reach

 @returns the spawned slot, not yet ready

 @example
 ```ts
 const slot = spawnWorkerSlot({ moduleUrl, kept: true, handlers });
 ```
 */
function spawnWorkerSlot({
  moduleUrl,
  kept,
  handlers,
}: {
  readonly moduleUrl: URL;
  readonly kept: boolean;
  readonly handlers: SlotHandlers;
},): PoolSlot {
  /**
   Newly spawned worker slot.
   */
  const slot: PoolSlot = {
    worker: new Worker(moduleUrl,),
    kept,
    ready: false,
    task: NO_ACTIVE_TASK,
  };
  slot.worker
    .on(
    'message',
    function handleMessage(message: WorkerMessage,): void {
      handlers.onMessage({
        slot,
        message,
      },);
    },
    );
  slot.worker
    .on(
    'error',
    function handleError(error: unknown,): void {
      handlers.onError({
        slot,
        error,
      },);
    },
    );
  slot.worker
    .on(
    'exit',
    function handleExit(code: number,): void {
      handlers.onExit({
        slot,
        code,
      },);
    },
    );
  return slot;
}

/**
 Sends one queued task to a ready idle worker.

 @param slot - worker slot that takes the task

 @param queued - task waiting for a worker

 @example
 ```ts
 assignTask({ slot, queued });
 ```
 */
function assignTask({
  slot,
  queued,
}: {
  readonly slot: PoolSlot;
  readonly queued: QueuedTask;
},): void {
  slot.task = {
    id: queued.id,
    task: queued.task,
    resolve: queued.resolve,
    timer: queued.timer,
  };
  /**
   Message carrying the task to the worker.
   */
  const message: WorkerTask = {
    type: 'task',
    id: queued.id,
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

export {
  assignTask,
  spawnWorkerSlot,
};
