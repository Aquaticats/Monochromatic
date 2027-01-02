/**
 The standing HTTP service: answers `/guardrail` and `/bash-output-filter`, judges in workers, and retires after its own file is replaced.
 
 @module
 */

import {
  createServer,
  type IncomingMessage,
  type Server,
  type ServerResponse,
} from 'node:http';

import {
  buildEndpointRuntimes,
  type HookOverride,
} from './endpoint-runtimes.ts';
import { errorNameOf, } from './hook-types.ts';
import {
  LOOPBACK_HOST,
  sendAnswer,
} from './http-request-policy.ts';
import { answerRequest, } from './request-answerer.ts';
import { watchRunnerFile, } from './runner-replacement-watch.ts';
import { serviceLogger, } from './service-logger.ts';
import { createHookWorkerPool, } from './worker-pool.ts';
import { DEFAULT_WORKER_COUNT, } from './worker-pool-types.ts';

/**
 Options for starting the service.
 */
export type StartHooksServiceOptions = Readonly<{
  readonly port?: number;
  readonly listenFd?: number;
  readonly runnerFile?: string;
  readonly watchRunnerFile?: boolean;
  readonly hookOverrides?: Readonly<Record<string, HookOverride>>;
  readonly workerCount?: number;
}>;

/**
 A started service.
 */
export type RunningHooksService = AsyncDisposable & {
  readonly port: number;
  readonly retired: Promise<void>;
  readonly close: () => Promise<void>;
};

/**
 Sentinel for a service that watches no runner file.
 */
const NO_WATCHER: unique symbol = Symbol('service/no-runner-file-watcher',);

/**
 Logs one judgment timeout at its endpoint.

 @param endpoint - endpoint that timed out

 @param deadlineMs - bound the judgment met
 */
function onTimeout({
  endpoint,
  deadlineMs,
}: {
  readonly endpoint: string;
  readonly deadlineMs: number;
},): void {
  serviceLogger.warn(`judgment at ${endpoint} met its ${String(deadlineMs,)} ms bound; its worker was ended and replaced`,);
}

/**
 Logs one judgment failure by its error name.

 @param endpoint - endpoint whose judgment failed

 @param errorName - name of the failure
 */
function onWorkerFailed({
  endpoint,
  errorName,
}: {
  readonly endpoint: string;
  readonly errorName: string;
},): void {
  serviceLogger.warn(`judgment at ${endpoint} failed with ${errorName}; its worker was replaced`,);
}

/**
 Starts the HTTP service and its worker pool.
 
 @param port - loopback port to listen on when no socket is inherited
 
 @param listenFd - inherited systemd socket descriptor
 
 @param runnerFile - file whose replacement retires the service
 
 @param watchRunnerFile - whether to watch runnerFile
 
 @param hookOverrides - test hook module URLs replacing built-in entries
 
 @param workerCount - number of judgment workers
 
 @returns the running service
 
 @throws Error when neither a socket nor a port is given, or a listener cannot start
 
 @example
 ```ts
 await using service = await startHooksService({ port: 0 });
 ```
 */
export async function startHooksService({
  port,
  listenFd,
  runnerFile,
  watchRunnerFile: shouldWatchRunnerFile = false,
  hookOverrides,
  workerCount = DEFAULT_WORKER_COUNT,
}: StartHooksServiceOptions = {},): Promise<RunningHooksService> {
  process.env
    .MONOCHROMATIC_LOG_CONSOLE ??= 'stderr';
  if ((listenFd === undefined) && (port === undefined))
    throw new Error('the service needs either an inherited socket or --port',);
  /**
   Every endpoint this service answers.
   */
  const endpoints = await buildEndpointRuntimes(hookOverrides,);
  /**
   Worker threads that judge questions.
   */
  const pool = await createHookWorkerPool({
    workerCount,
    events: {
      onTimeout,
      onWorkerFailed,
    },
  },);

  /**
   Mutable lifecycle state of the started service.
   */
  const state: {
    localPort: number;
    retiring: boolean;
    activeRequests: number;
    finalized: boolean;
    stopWatching: (() => void) | typeof NO_WATCHER;
  } = {
    localPort: 0,
    retiring: false,
    activeRequests: 0,
    finalized: false,
    stopWatching: NO_WATCHER,
  };
  /**
   Promise whose resolver settles when retirement finished.
   */
  const retiredDeferred = Promise.withResolvers<void>();

  /**
   Stops accepting connections and closes any idle ones.
   
   */
  function closeServer(): Promise<void> {
    if (!server.listening)
      return Promise.resolve();
    /**
     Deferred completion of the server close.
     */
    const closed = Promise.withResolvers<void>();
    server.close(function serverClosed(): void {
      closed.resolve();
    },);
    server.closeIdleConnections();
    return closed.promise;
  }

  /**
   Stops the replacement watch when one is running.
   */
  function stopReplacementWatch(): void {
    if (state.stopWatching !== NO_WATCHER) {
      state.stopWatching();
      state.stopWatching = NO_WATCHER;
    }
  }

  /**
   Ends the service once no question is open.
   */
  async function finishRetirement(): Promise<void> {
    if (state.finalized)
      return;
    state.finalized = true;
    stopReplacementWatch();
    server.closeAllConnections();
    await closeServer();
    await pool.close();
    retiredDeferred.resolve();
  }

  /**
   Begins retirement after the entry file was replaced.
   */
  function beginRetirement(): void {
    if (state.retiring)
      return;
    state.retiring = true;
    serviceLogger.info('the file this service started from was replaced; it ends when no question is open',);
    stopReplacementWatch();
    if (server.listening) {
      server.close(function closed(): void {
        if (state.activeRequests === 0)
          void finishRetirement();
      },);
      server.closeIdleConnections();
    }
    if (state.activeRequests === 0)
      void finishRetirement();
  }

  /**
   Handles one HTTP request and then ends retirement if it was the last open question.
   
   @param request - incoming request
 
   @param response - response to write
   */
  async function handleRequest({
    request,
    response,
  }: {
    readonly request: IncomingMessage;
    readonly response: ServerResponse;
  },): Promise<void> {
    state.activeRequests += 1;
    try {
      await answerRequest({
        request,
        response,
        endpoints,
        pool,
        localPort: state.localPort,
        retiring: state.retiring,
      },);
    }
    catch (error) {
      serviceLogger.warn(`request handling failed with ${errorNameOf(error,)}`,);
      sendAnswer({
        response,
        status: 500,
        body: '',
        retiring: state.retiring,
      },);
    }
    state.activeRequests -= 1;
    if (state.retiring && (state.activeRequests === 0))
      void finishRetirement();
  }

  /**
   HTTP server that validates and answers requests.
   */
  const server: Server = createServer(function onRequest(
    request,
    response,
  ): void {
    void handleRequest({
      request,
      response,
    },);
  },);

  /**
   Deferred completion of the server listen call.
   */
  const listening = Promise.withResolvers<void>();
  server.once(
    'error',
    listening.reject,
  );
  if (listenFd !== undefined) {
    server.listen(
      { fd: listenFd, },
      function onInheritedListen(): void {
        server.off(
          'error',
          listening.reject,
        );
        /**
         Bound address after listening.
         */
        const address = server.address();
        state.localPort = ((typeof address) === 'object') && (address !== null) ? address.port : 0;
        listening.resolve();
      },
    );
  }
  else {
    server.listen(
      {
        host: LOOPBACK_HOST,
        port: port ?? 0,
      },
      function onLoopbackListen(): void {
        server.off(
          'error',
          listening.reject,
        );
        /**
         Bound address after listening.
         */
        const address = server.address();
        state.localPort = ((typeof address) === 'object') && (address !== null) ? address.port : 0;
        listening.resolve();
      },
    );
  }
  await listening.promise;

  if (shouldWatchRunnerFile && (runnerFile !== undefined)) {
    try {
      state.stopWatching = await watchRunnerFile({
        path: runnerFile,
        onReplaced: beginRetirement,
      },);
    }
    catch (error) {
      serviceLogger.warn(`the runner file cannot be watched: ${errorNameOf(error,)}`,);
    }
  }

  /**
   The started service handle returned to callers.
   */
  const service: RunningHooksService = {
    port: state.localPort,
    retired: retiredDeferred.promise,
    close: async function close(): Promise<void> {
      state.retiring = true;
      stopReplacementWatch();
      server.closeAllConnections();
      await closeServer();
      await pool.close();
      state.finalized = true;
      retiredDeferred.resolve();
    },
    [Symbol.asyncDispose]: async function dispose(): Promise<void> {
      await service.close();
    },
  };
  return service;
}
