/**
 Timing waiting questions, adding an extra worker when one waits too long, and ending failed, timed-out or idle extra workers.
 @module
 */

import { terminateWorker, } from './worker-pool-terminate.ts';
import {
  NO_ACTIVE_TASK,
  type PoolEvents,
  type PoolSlot,
  QUEUE_WAIT_BEFORE_EXTRA_WORKER_MS,
  type QueuedTask,
} from './worker-pool-types.ts';

/**
 Sentinel for a pool whose queue timer is not armed.
 */
const NO_QUEUE_TIMER: unique symbol = Symbol('worker-pool/no-queue-timer',);

/**
 Mutable state one pool shares with its lifecycle steps.
 */
type PoolState = {
  closing: boolean;
  nextTaskId: number;
  queueTimer: ReturnType<typeof setTimeout> | typeof NO_QUEUE_TIMER;
};

/**
 State one pool shares with its lifecycle steps.
 */
type PoolLifecycle = Readonly<{
  readonly state: PoolState;
  readonly slots: Set<PoolSlot>;
  readonly readyWaiters: Map<PoolSlot, () => void>;
  readonly queue: QueuedTask[];
  readonly workerLimit: number;
  readonly events: PoolEvents;
  readonly spawnExtraSlot: () => void;
  readonly spawnKeptSlot: () => void;
  readonly dispatch: () => void;
}>;

/**
 Clears the timer that watches the queue when one is armed.

 @param lifecycle - pool state the timer belongs to

 @example
 ```ts
 clearQueueTimer({ lifecycle });
 ```
 */
function clearQueueTimer({ lifecycle, }: { readonly lifecycle: PoolLifecycle; },): void {
  /**
   Pool state holding the queue timer.
   */
  const { state, } = lifecycle;
  if (state.queueTimer === NO_QUEUE_TIMER)
    return;
  clearTimeout(state.queueTimer,);
  state.queueTimer = NO_QUEUE_TIMER;
}

/**
 Says whether a ready worker holds no task.

 @param slots - every live worker slot

 @returns true when one ready slot is free
 */
function hasFreeWorker(slots: ReadonlySet<PoolSlot>,): boolean {
  for (const slot of slots) {
    if (slot.ready && (slot.task === NO_ACTIVE_TASK))
      return true;
  }
  return false;
}

/**
 Starts the queue timer when a question waits and no worker is free, so one more worker can start after the wait.

 @param lifecycle - pool state the timer belongs to

 @example
 ```ts
 armQueueTimer({ lifecycle });
 ```
 */
function armQueueTimer({ lifecycle, }: { readonly lifecycle: PoolLifecycle; },): void {
  /**
   Pool fields the queue timer and extra worker step read.
   */
  const {
    state,
    slots,
    queue,
    workerLimit,
    events,
    spawnExtraSlot,
    dispatch,
  } = lifecycle;
  if ((state.closing)
    || (state.queueTimer !== NO_QUEUE_TIMER)
    || (slots.size >= workerLimit)
    || hasFreeWorker(slots,))
    return;
  state.queueTimer = setTimeout(
    function queueWaited(): void {
      state.queueTimer = NO_QUEUE_TIMER;
      if (state.closing || (queue.length === 0))
        return;
      if ((!hasFreeWorker(slots,)) && (slots.size < workerLimit)) {
        spawnExtraSlot();
        events.onExtraWorker({ waited: queue.length, },);
      }
      dispatch();
    },
    QUEUE_WAIT_BEFORE_EXTRA_WORKER_MS,
  );
}

/**
 Removes one slot and spawns a kept slot's replacement unless the pool is closing.

 @param lifecycle - pool state the slot belongs to

 @param slot - slot to remove

 @example
 ```ts
 discardSlot({ lifecycle, slot });
 ```
 */
function discardSlot({
  lifecycle,
  slot,
}: {
  readonly lifecycle: PoolLifecycle;
  readonly slot: PoolSlot;
},): void {
  /**
   Pool fields removing one slot needs.
   */
  const {
    state,
    slots,
    readyWaiters,
    spawnKeptSlot,
  } = lifecycle;
  if (!slots.has(slot,))
    return;
  slots.delete(slot,);
  readyWaiters.delete(slot,);
  if (slot.kept && (!state.closing))
    spawnKeptSlot();
}

/**
 Ends an idle extra worker when nothing waits for it.

 @param lifecycle - pool state the slot belongs to

 @param slot - extra slot to end

 @example
 ```ts
 retireExtraSlot({ lifecycle, slot });
 ```
 */
function retireExtraSlot({
  lifecycle,
  slot,
}: {
  readonly lifecycle: PoolLifecycle;
  readonly slot: PoolSlot;
},): void {
  /**
   Pool fields retiring an extra worker needs.
   */
  const {
    slots,
    readyWaiters,
    events,
  } = lifecycle;
  if ((!slots.has(slot,))
    || slot.kept
    || (slot.task !== NO_ACTIVE_TASK))
    return;
  slots.delete(slot,);
  readyWaiters.delete(slot,);
  void terminateWorker({
    slot,
    endpoint: 'extra worker',
    events,
  },);
}

/**
 Fails the task a departing worker held and replaces a kept worker.

 @param lifecycle - pool state the slot belongs to

 @param slot - slot whose worker failed

 @param errorName - name of the failure

 @example
 ```ts
 failSlot({ lifecycle, slot, errorName: 'Error' });
 ```
 */
function failSlot({
  lifecycle,
  slot,
  errorName,
}: {
  readonly lifecycle: PoolLifecycle;
  readonly slot: PoolSlot;
  readonly errorName: string;
},): void {
  /**
   Pool fields failing a slot needs.
   */
  const {
    slots,
    events,
    dispatch,
  } = lifecycle;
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
  discardSlot({
    lifecycle,
    slot,
  },);
  dispatch();
}

/**
 Ends a worker that met its bound and answers with the entry's deadline answer.

 @param lifecycle - pool state the slot belongs to

 @param slot - slot whose worker met its bound

 @example
 ```ts
 timeOutSlot({ lifecycle, slot });
 ```
 */
function timeOutSlot({
  lifecycle,
  slot,
}: {
  readonly lifecycle: PoolLifecycle;
  readonly slot: PoolSlot;
},): void {
  /**
   Pool fields timing a slot out needs.
   */
  const {
    slots,
    events,
    dispatch,
  } = lifecycle;
  if ((!slots.has(slot,))
    || (slot.task === NO_ACTIVE_TASK))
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
  discardSlot({
    lifecycle,
    slot,
  },);
  void terminateWorker({
    slot,
    endpoint: active.task
      .endpoint,
    events,
  },);
  dispatch();
}

/**
 Answers a question at its bound, whether a worker holds it or it still waits in the queue.

 @param lifecycle - pool state the task belongs to

 @param id - id of the task whose bound was met

 @example
 ```ts
 timeOutQuestion({ lifecycle, id: 1 });
 ```
 */
function timeOutQuestion({
  lifecycle,
  id,
}: {
  readonly lifecycle: PoolLifecycle;
  readonly id: number;
},): void {
  /**
   Pool fields answering a timed-out question needs.
   */
  const {
    slots,
    queue,
    events,
    dispatch,
  } = lifecycle;
  for (const slot of slots) {
    /**
     Task this slot currently runs.
     */
    const active = slot.task;
    if ((active !== NO_ACTIVE_TASK)
      && (active.id === id)) {
      timeOutSlot({
        lifecycle,
        slot,
      },);
      return;
    }
  }
  /**
   Queued task whose bound was met, when it still waits.
   */
  const queued = queue.find(function hasId(candidate,): boolean {
    return candidate.id === id;
  },);
  if (queued === undefined)
    return;
  /**
   Position of the timed-out task in the queue.
   */
  const queuedAt = queue.indexOf(queued,);
  if (queuedAt !== (-1)) {
    queue.splice(
      queuedAt,
      1,
    );
  }
  clearTimeout(queued.timer,);
  queued.resolve({
    kind: 'answered',
    body: queued.task
      .deadlineBody,
  },);
  events.onTimeout({
    endpoint: queued.task
      .endpoint,
    deadlineMs: queued.task
      .deadlineMs,
  },);
  dispatch();
}

export type {
  PoolLifecycle,
  PoolState,
};
export {
  armQueueTimer,
  clearQueueTimer,
  discardSlot,
  failSlot,
  NO_QUEUE_TIMER,
  retireExtraSlot,
  timeOutQuestion,
  timeOutSlot,
};
