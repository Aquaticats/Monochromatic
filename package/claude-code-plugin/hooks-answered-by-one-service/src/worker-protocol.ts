/**
 Messages between the service and its hook worker threads.
 
 @module
 */

/**
 One judgment sent to a worker.
 */
export type WorkerTask = Readonly<{
  readonly type: 'task';
  readonly id: number;
  readonly endpoint: string;
  readonly entryModuleUrl?: string;
  readonly settings?: Readonly<Record<string, string>>;
  readonly raw: string;
}>;

/**
 A worker's answer to one judgment.
 */
export type WorkerAnswer =
  | Readonly<{
    readonly type: 'answer';
    readonly id: number;
    readonly state: 'done';
    readonly output: string;
  }>
    | Readonly<{
      readonly type: 'answer';
      readonly id: number;
      readonly state: 'failed';
      readonly errorName: string;
    }>;

/**
 A worker's notice that its module finished loading and it can take work.
 */
export type WorkerReady = Readonly<{
  readonly type: 'ready';
}>;

/**
 Anything a worker sends the service.
 */
export type WorkerMessage = WorkerAnswer | WorkerReady;
