/**
 Types and worker-count choice shared by the judgment worker pool.
 
 @module
 */

import type { Worker, } from 'node:worker_threads';

/**
 How many judgment workers the service starts.

 Measured at 2027-01-02T04:53:06-05:00 on this Linux host (load average 51.4, 53.5, 50.6 then 50.2, 53.2, 50.5), three turned rounds per count:
 memory after 1000 questions median: 1 worker 104.0 MiB, 2 workers 120.6 MiB, 3 workers 138.6 MiB, 4 workers 153.7 MiB;
 ten questions at once median: 1 worker 4.83 ms, 2 workers 10.10 ms, 3 workers 9.11 ms, 4 workers 10.33 ms.
 Two is the smallest count from two that stays within a few milliseconds of four, and it leaves one worker answering while one judgment hangs.
 */
const DEFAULT_WORKER_COUNT = 2;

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
  ready: boolean;
  task: ActiveTask | typeof NO_ACTIVE_TASK;
};

/**
 A task waiting for a ready worker.
 */
type QueuedTask = {
  readonly task: JudgeTask;
  readonly resolve: (outcome: JudgeOutcome,) => void;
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
  NO_ACTIVE_TASK,
};
