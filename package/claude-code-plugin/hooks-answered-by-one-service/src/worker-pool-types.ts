/**
 Types and worker-count choice shared by the judgment worker pool.
 
 @module
 */

import type { Worker, } from 'node:worker_threads';

/**
 How many judgment workers the service starts.

 Measured at 2027-01-01T23:08:59-05:00 on this Linux host (load average 73.4, 62.8, 56.8; 3 processors visible):
 100 concurrent harmless guardrail questions took median 51.4 ms with 1 worker,
 40.1 ms with 2,
 28.2 ms with 4 and 81.5 ms with 8 (rounds 24.5 to 83.0);
 50 sequential questions took 21.2 to 22.3 ms with 2, 4 and 8 workers,
 against 22.2 ms median with 1.
 Four workers had the fastest concurrent median and leave three other workers answering while one judgment hangs.
 */
const DEFAULT_WORKER_COUNT = 4;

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
