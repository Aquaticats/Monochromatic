/**
 Wrangler entry: the only module whose exports workerd inspects.

 workerd rejects a main module that exports anything other than handler
 objects and entrypoint classes ("Incorrect type for map entry"), so the
 library surface lives in `index.ts` and this module exports the handler
 alone.

 @module
 */

import {
  consoleWorkerLogger,
  createWorkerFetch,
  type ExecutionContextLike,
} from '@monochromatic-dev/config-r2-bucket-worker-support/ts';

import type { WorkerEnv, } from './env.ts';
import { handleRequest, } from './index.ts';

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
  logger: consoleWorkerLogger({ tag: 'flatpak-r2-worker', },),
  handle(
    request,
    env,
    _ctx,
    l,
  ) {
    return handleRequest({
      request,
      env,
      l,
    },);
  },
},);

export default worker;
