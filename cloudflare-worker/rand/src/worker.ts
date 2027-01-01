/**
 Wrangler entry: the only module whose exports workerd inspects.

 workerd rejects a main module that exports anything other than handler
 objects and entrypoint classes ("Incorrect type for map entry"), so the
 library surface lives in `index.ts` and this module exports the handler
 alone.

 @module
 */

import {
  createWorkerFetch,
  type ExecutionContextLike,
} from '@monochromatic-dev/config-r2-bucket-worker-support/ts';
import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import type { WorkerEnv, } from './env.ts';
import { handleRequest, } from './index.ts';

//region Root logger

/**
 Root logger every request handler derives from. The default logger builds
 its sinks on the first log call, which happens inside a handler, so
 importing it here runs nothing in global scope.
 */
const l = tagged({ tag: 'cloudflare-worker-rand', },);

/**
 Return the root logger for one request.

 @returns root logger every request handler derives from
 */
function rootLogger(): Logger {
  return l;
}

//endregion Root logger

//region Worker entry

/**
 Worker entry wrangler invokes for every request.
 */
const worker: {
  readonly fetch: (
    request: Request,
    env: WorkerEnv,
    ctx: ExecutionContextLike,
  ) => Promise<Response>;
} = createWorkerFetch<WorkerEnv>({
  logger: rootLogger,
  handle(
    request,
    _env,
    _ctx,
    requestLogger,
  ) {
    return handleRequest({
      request,
      l: requestLogger,
    },);
  },
},);

export default worker;

//endregion Worker entry
