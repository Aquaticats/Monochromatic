/**
 Types and worker-count choice shared by the judgment worker pool.
 
 @module
 */

import type { Worker, } from 'node:worker_threads';


/**
 How many judgment workers the service keeps.

 Measured at 2027-01-02T04:53:06-05:00 on this Linux host (load average 51.4, 53.5, 50.6 then 50.2, 53.2, 50.5), three turned rounds per count:
 memory after 1000 questions median: 1 worker 104.0 MiB, 2 workers 120.6 MiB, 3 workers 138.6 MiB, 4 workers 153.7 MiB;
 ten questions at once median: 1 worker 4.83 ms, 2 workers 10.10 ms, 3 workers 9.11 ms, 4 workers 10.33 ms.
 Four costs 33.1 MiB more than two after 1000 questions for the same ten-question time, and lets four judgments hang without starting another worker.
 */
const DEFAULT_WORKER_COUNT = 4;

/**
 Most judgment workers the pool starts when questions keep waiting.

 Four kept workers answer the usual load; four more let eight questions wait at once before a later one waits for the first to finish.
 Each worker beyond the first costs about 16 MiB from the table beside `DEFAULT_WORKER_COUNT`, and the unit's memory and task caps
 are sized from a measured peak with all eight running.
 */
const MAX_WORKER_COUNT: number = 8;

/**
 How long a question waits for a busy pool before the pool starts one more worker.

 A fast judgment takes a few milliseconds, so a burst of fast questions drains before this and starts no worker.
 */
const QUEUE_WAIT_BEFORE_EXTRA_WORKER_MS: number = 250;

/**
 The libuv file thread count: every worker may have one file read waiting and one more thread still reads.
 */
const WORKER_THREADPOOL_SIZE: number = MAX_WORKER_COUNT + 1;

/**
 Sets the libuv file thread count before the service opens its first file, when the environment names none, so a
 hand-started bundle gets the same file concurrency the systemd unit sets.
 */
process.env
  .UV_THREADPOOL_SIZE ??= String(WORKER_THREADPOOL_SIZE,);

/**
 One judgment's answer from the pool.
 */
type JudgeOutcome =
  | Readonly<{
    readonly kind: 'answered';
    readonly body: string;
  }>
    | Readonly<{
      readonly kind: 'failed';
      readonly errorName: string;
    }>;

/**
 One task the pool runs.
 */
type JudgeTask = Readonly<{
  readonly endpoint: string;
  readonly entryModuleUrl?: string;
  readonly settings?: Readonly<Record<string, string>>;
  readonly raw: string;
  readonly deadlineMs: number;
  readonly deadlineBody: string;
}>;

/**
 Events the service logs from the pool without any event text.
 */
type PoolEvents = Readonly<{
  readonly onTimeout: (event: {
    readonly endpoint: string;
    readonly deadlineMs: number;
  },) => void;
  readonly onWorkerFailed: (event: {
    readonly endpoint: string;
    readonly errorName: string;
  },) => void;
  readonly onExtraWorker: (event: {
    readonly waited: number;
  },) => void;
}>;

/**
 A task assigned to one worker, holding the promise's resolver and its bound timer.
 */
type ActiveTask = {
  readonly id: number;
  readonly task: JudgeTask;
  readonly resolve: (outcome: JudgeOutcome,) => void;
  readonly timer: ReturnType<typeof setTimeout>;
};

/**
 A worker slot the pool tracks.
 */
type PoolSlot = {
  readonly worker: Worker;
  readonly kept: boolean;
  ready: boolean;
  task: ActiveTask | typeof NO_ACTIVE_TASK;
};

/**
 A task waiting for a ready worker, with the id and timer its bound started when the question arrived.
 */
type QueuedTask = {
  readonly id: number;
  readonly task: JudgeTask;
  readonly resolve: (outcome: JudgeOutcome,) => void;
  readonly timer: ReturnType<typeof setTimeout>;
};

/**
 A running pool of judgment workers.
 */
type HookWorkerPool = AsyncDisposable & {
  readonly judge: (task: JudgeTask,) => Promise<JudgeOutcome>;
  readonly close: () => Promise<void>;
};

/**
 Sentinel for a worker slot that holds no task.
 */
const NO_ACTIVE_TASK: unique symbol = Symbol('worker-pool/no-active-task',);

export type {
  ActiveTask,
  HookWorkerPool,
  JudgeOutcome,
  JudgeTask,
  PoolEvents,
  PoolSlot,
  QueuedTask,
};
export {
  DEFAULT_WORKER_COUNT,
  MAX_WORKER_COUNT,
  NO_ACTIVE_TASK,
  QUEUE_WAIT_BEFORE_EXTRA_WORKER_MS,
  WORKER_THREADPOOL_SIZE,
};
