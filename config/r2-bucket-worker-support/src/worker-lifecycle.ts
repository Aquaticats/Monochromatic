/**
 The logger and log-flush lifecycle the Workers share: a root logger writing
 to the console sink alone, built on the first request, a scope guard that
 hands its flush to the platform's `waitUntil`, and the outer request handler
 that runs both around a caller's handler.

 The console sink is chosen by hand because the default logger also probes
 IndexedDB, sessionStorage and localStorage, none of which exist in workerd, and
 that discovery runs inside the first request of every new isolate, where the
 Workers Free plan allows 10 ms of CPU in total (2 to 4 ms measured live).

 @module
 */

import {
  createLogger,
  type Logger,
  sinks,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import type { ExecutionContextLike, } from './object-store.ts';

/**
 Parameters for {@link consoleWorkerLogger}.
 */
export type ConsoleWorkerLoggerParams = {
  /**
   Tag naming the Worker in every log line.
   */
  readonly tag: string;
};

/**
 Build one memoized root logger writing to the console sink alone.

 The memo stays empty until the first call, so building it in module scope runs
 no sink verification: the verification uses timers, which workerd forbids in
 global scope (issue #493).

 @param tag - tag naming the Worker in every log line

 @returns function returning the same logger on every call

 @example
 ```ts
 const rootLogger = consoleWorkerLogger({ tag: 'flatpak-r2-worker' });
 const l = rootLogger();
 ```
 */
export function consoleWorkerLogger({ tag, }: ConsoleWorkerLoggerParams,): () => Logger {
  /**
   Memo for the root logger, empty until the first call.
   */
  const memo: { root?: Logger; } = {};
  return function rootLogger(): Logger {
    if (memo.root !== undefined) {
      return memo.root;
    }
    /**
     Logger writing to the console sink alone.
     */
    const { logger, } = createLogger({ sinks: [sinks.createConsoleSink(),], },);
    memo.root = tagged({
      tag,
      l: logger,
    },);
    return memo.root;
  };
}

/**
 Parameters for {@link flushOnExit}.
 */
export type FlushOnExitParams = {
  /**
   Execution context that outlives the response.
   */
  readonly ctx: ExecutionContextLike;
  /**
   Logger whose flush is scheduled.
   */
  readonly l: Logger;
};

/**
 Disposable that hands the logger's flush to `waitUntil` when the handler scope
 ends, on success and failure alike.

 @param ctx - execution context that outlives the response

 @param l - logger whose flush is scheduled

 @returns disposable whose dispose schedules the flush

 @example
 ```ts
 using flushAtExit = flushOnExit({ ctx, l });
 ```
 */
export function flushOnExit({
  ctx,
  l,
}: FlushOnExitParams,): Disposable {
  return {
    [Symbol.dispose](): void {
      ctx.waitUntil(l.flush(),);
    },
  };
}

/**
 What one request handler does, with the root logger already built.
 */
export type WorkerFetchHandler<TEnv> = (
  request: Request,
  env: TEnv,
  ctx: ExecutionContextLike,
  l: Logger,
) => Promise<Response> | Response;

/**
 Parameters for {@link createWorkerFetch}.
 */
export type CreateWorkerFetchParams<TEnv> = {
  /**
   Root logger for one request. The caller chooses its sink and when it is
   built, so a Worker whose runtime forbids timers in global scope builds it
   here rather than at module load.
   */
  readonly logger: () => Logger;
  /**
   Handler routing one request.
   */
  readonly handle: WorkerFetchHandler<TEnv>;
};

/**
 Build the `fetch` entry wrangler invokes, logging and rethrowing any
 unexpected failure so the platform reports it as a 500 instead of hiding it.

 @param logger - function returning the root logger for one request

 @param handle - handler routing one request

 @returns worker object with a `fetch` handler

 @example
 ```ts
 const worker = createWorkerFetch({ logger: () => l, handle });
 export default worker;
 ```
 */
export function createWorkerFetch<TEnv>({
  logger,
  handle,
}: CreateWorkerFetchParams<TEnv>,): {
  readonly fetch: (
    request: Request,
    env: TEnv,
    ctx: ExecutionContextLike,
  ) => Promise<Response>;
} {
  return {
    async fetch(
      request: Request,
      env: TEnv,
      ctx: ExecutionContextLike,
    ): Promise<Response> {
      /**
       Root logger for this request.
       */
      const l = logger();
      /**
       Flush scheduled when this scope exits.
       */
      using flushAtExit = flushOnExit({
        ctx,
        l,
      },);
      try {
        return await handle(
          request,
          env,
          ctx,
          l,
        );
      }
      catch (error) {
        l.error(`unhandled failure for ${request.method} ${request.url}: ${String(error,)}`,);
        throw error;
      }
    },
  };
}
