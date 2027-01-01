/**
 Tests for the bounded HEAD check of Worker object URLs.

 @module
 */

import { once, } from 'node:events';
import {
  createServer,
  type ServerResponse,
} from 'node:http';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  headWorkerObjectUrl,
  MARKDOWN_URL_REQUEST_TIMEOUT_MS,
} from '@monochromatic-dev/config-lfs-r2-worker';

/**
 Bound the stalled-request case injects so the real request ends fast.
 */
const REQUEST_TIMEOUT_MS = 50;

/**
 Delay before the fake Worker answers late, past the injected bound.
 */
const LATE_ANSWER_DELAY_MS = REQUEST_TIMEOUT_MS * 4;

/**
 Harness timeout for the stalled-request case: a regression that hangs fails
 here instead of stalling the suite.
 */
const CHECK_TEST_TIMEOUT_MS = 2_000;

/**
 Media type the fake Worker reports for a checked image.
 */
const IMAGE_MEDIA_TYPE = 'image/png';

/**
 Byte length the fake Worker reports for a checked object.
 */
const OBJECT_LENGTH = 320;

/**
 Loopback Worker whose HEAD answer arrives after an optional delay.
 */
type WorkerFixture = {
  /** Object URL the check requests. */
  readonly url: string;
  /** Stops the server and its pending late answers. */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Writes the fake Worker's HEAD response headers.

 @param response - server response to write
 */
function answerHead(response: ServerResponse,): void {
  response.writeHead(200, {
    'content-length': String(OBJECT_LENGTH,),
    'content-type': IMAGE_MEDIA_TYPE,
  },);
  response.end();
}

/**
 Starts a loopback Worker that answers HEAD after a delay.

 @param delayMs - milliseconds before the response headers are written

 @returns disposable Worker fixture and its object URL
 */
async function makeWorkerFixture({ delayMs, }: { readonly delayMs: number; },): Promise<WorkerFixture> {
  /**
   Late-answer timers still waiting, cleared when the fixture disposes.
   */
  const pendingTimers = new Set<ReturnType<typeof setTimeout>>();
  /**
   Server accepting HEAD requests and answering them late.
   */
  const server = createServer(function answerRequest(request, response) {
    if (request.method !== 'HEAD') {
      response.writeHead(405,);
      response.end();
      return;
    }
    if (delayMs === 0) {
      answerHead(response,);
      return;
    }
    /**
     Timer that would answer a request the bound did not abort.
     */
    const timer = setTimeout(function sendLateAnswer() {
      pendingTimers.delete(timer,);
      answerHead(response,);
    }, delayMs,);
    pendingTimers.add(timer,);
    response.on('close', function clearLateAnswer() {
      clearTimeout(timer,);
      pendingTimers.delete(timer,);
    },);
  },);
  server.listen(0, '127.0.0.1',);
  await once(server, 'listening',);
  /**
   Bound address of the loopback Worker.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('loopback Worker has no TCP port',);
  return {
    url: `http://127.0.0.1:${String(address.port,)}/object/path/image.png`,
    async [Symbol.asyncDispose](): Promise<void> {
      for (const timer of pendingTimers)
        clearTimeout(timer,);
      server.closeAllConnections();
      /**
       Settlement of the Worker shutdown before the fixture ends.
       */
      const closed = once(server, 'close',);
      server.close();
      await closed;
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: 'MARKDOWN_URL_REQUEST_TIMEOUT_MS',
      children: [
        it({
          name: 'is a positive request bound',
          fn: async () => {
            expect(MARKDOWN_URL_REQUEST_TIMEOUT_MS,).toBeGreaterThan(0,);
          },
        },),
      ],
    },),
    describe({
      name: headWorkerObjectUrl.name,
      children: [
        it({
          name: 'returns the status, content type and length from a HEAD answer',
          fn: async () => {
            await using worker = await makeWorkerFixture({ delayMs: 0, },);
            /**
             Bounded HEAD answer from the fake Worker.
             */
            const answer = await headWorkerObjectUrl({
              url: worker.url,
              fetchImpl: fetch,
            },);

            expect(answer,).toEqual({
              answered: true,
              contentLength: OBJECT_LENGTH,
              contentType: IMAGE_MEDIA_TYPE,
              status: 200,
            },);
          },
        },),
        it({
          name: 'reports a URL that does not answer within the timeout as a problem instead of rejecting',
          timeout: CHECK_TEST_TIMEOUT_MS,
          fn: async () => {
            await using worker = await makeWorkerFixture({ delayMs: LATE_ANSWER_DELAY_MS, },);
            /**
             Bounded HEAD answer from the fake Worker.
             */
            const answer = await headWorkerObjectUrl({
              url: worker.url,
              fetchImpl: fetch,
              timeoutMs: REQUEST_TIMEOUT_MS,
            },);

            expect(answer.answered,).toBe(false,);
            if (!answer.answered) {
              expect(answer.problem,).toContain(worker.url,);
              expect(answer.problem,).toContain(`no answer within ${String(REQUEST_TIMEOUT_MS,)}ms`,);
            }
          },
        },),
        it({
          name: 'reports a network failure with the URL and reason',
          fn: async () => {
            /**
             Fetch stand-in that fails at once, standing in for a connection error.
             */
            async function failingFetch(): Promise<Response> {
              throw new Error('connection refused',);
            }
            /**
             Bounded HEAD answer from the failing fetch.
             */
            const answer = await headWorkerObjectUrl({
              url: 'https://lfs.example.test/object/image.png',
              fetchImpl: failingFetch,
            },);

            expect(answer.answered,).toBe(false,);
            if (!answer.answered) {
              expect(answer.problem,).toContain('https://lfs.example.test/object/image.png',);
              expect(answer.problem,).toContain('connection refused',);
            }
          },
        },),
      ],
    },),
  ],
},);
