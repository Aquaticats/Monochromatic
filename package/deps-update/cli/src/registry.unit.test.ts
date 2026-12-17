/**
 Unit tests for packument URLs and publish-time lookup, with a stubbed fetch.

 @module
 */

import { once, } from 'node:events';
import { createServer, } from 'node:http';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type FetchLike,
  fetchPublishTime,
  packumentUrl,
  PublishTimeError,
} from './registry.ts';

/**
 Spec used across lookups.
 */
const SPEC = {
  name: '@earendil-works/chord',
  version: '0.87.1',
} as const;

/**
 HTTP status for a missing packument.
 */
const NOT_FOUND = 404;

/**
 Bound the timeout case injects so the real stalled request ends fast.
 */
const REQUEST_TIMEOUT_MS = 50;

/**
 Delay before the fake registry answers late, past the injected bound.
 */
const LATE_ANSWER_DELAY_MS = REQUEST_TIMEOUT_MS * 4;

/**
 Harness timeout for the stalled-request case: a regression that hangs fails
 here instead of stalling the suite.
 */
const LOOKUP_TEST_TIMEOUT_MS = 2_000;

/**
 Loopback registry that answers only after a lookup's injected bound has elapsed.
 */
type LateAnsweringRegistry = {
  /** Registry base URL the lookup requests. */
  readonly registry: string;
  /** Stops the server and its pending late answers. */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Starts a loopback registry whose answer arrives past the lookup's bound.

 @returns disposable registry fixture and its base URL
 */
async function makeLateAnsweringRegistry(): Promise<LateAnsweringRegistry> {
  /**
   Late-answer timers still waiting, cleared when the fixture disposes.
   */
  const pendingTimers = new Set<ReturnType<typeof setTimeout>>();
  /**
   Server accepting one request and answering it after the bound.
   */
  const server = createServer(function answerLate(_request, response) {
    /**
     Timer that would answer a request the bound did not abort.
     */
    const timer = setTimeout(function sendLateAnswer() {
      pendingTimers.delete(timer,);
      response.writeHead(200, { 'content-type': 'application/json', },);
      response.end(JSON.stringify({ time: { [SPEC.version]: '2026-09-22T19:38:00.606Z', }, },),);
    }, LATE_ANSWER_DELAY_MS,);
    pendingTimers.add(timer,);
    response.on('close', function clearLateAnswer() {
      clearTimeout(timer,);
      pendingTimers.delete(timer,);
    },);
  },);
  server.listen(0, '127.0.0.1',);
  await once(server, 'listening',);
  /**
   Bound address of the loopback registry.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('loopback registry has no TCP port',);
  return {
    registry: `http://127.0.0.1:${String(address.port,)}`,
    async [Symbol.asyncDispose](): Promise<void> {
      for (const timer of pendingTimers)
        clearTimeout(timer,);
      server.closeAllConnections();
      /**
       Settlement of the registry shutdown before the fixture ends.
       */
      const closed = once(server, 'close',);
      server.close();
      await closed;
    },
  };
}

/**
 Builds a fetch stub answering every request with one response.

 @param body - JSON body to return

 @param status - HTTP status

 @returns fetch stub plus the URLs it saw

 @example
 ```ts
 const { fetchImpl, urls } = stubFetch({ body: {}, status: 200 });
 ```
 */
function stubFetch({
  body,
  status,
}: {
  readonly body: unknown;
  readonly status: number;
},): {
  readonly fetchImpl: FetchLike;
  readonly urls: readonly string[];
} {
  /**
   Requested URLs, recorded for assertions.
   */
  const urls: string[] = [];
  return {
    urls,
    fetchImpl: async function fakeFetch(url,): Promise<Response> {
      urls.push(url,);
      return Response.json(body, { status, },);
    },
  };
}

/**
 Awaits a lookup and returns its rejection.

 @param body - packument body to serve

 @param status - HTTP status to serve

 @returns rejection value, or a marker string when it resolved

 @example
 ```ts
 await rejection({ body: {}, status: 404 });
 ```
 */
async function rejection({
  body,
  status,
}: {
  readonly body: unknown;
  readonly status: number;
},): Promise<unknown> {
  try {
    await fetchPublishTime({
      registry: 'https://registry.example/',
      spec: SPEC,
      fetchImpl: stubFetch({ body, status, },).fetchImpl,
    },);
    return 'resolved';
  }
  catch (error) {
    return error;
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: packumentUrl.name,
      children: [
        it({
          name: 'encodes the scope slash',
          fn: async () => {
            expect(packumentUrl({ registry: 'https://registry.npmjs.org/', name: '@a/b', },),).toBe(
              'https://registry.npmjs.org/@a%2fb',
            );
          },
        },),
        it({
          name: 'adds a missing trailing slash',
          fn: async () => {
            expect(packumentUrl({ registry: 'https://registry.example', name: 'left-pad', },),).toBe(
              'https://registry.example/left-pad',
            );
          },
        },),
      ],
    },),
    describe({
      name: fetchPublishTime.name,
      children: [
        it({
          name: 'returns the publish instant for the version',
          fn: async () => {
            /**
             Stub serving one timestamp.
             */
            const stub = stubFetch({
              body: { time: { '0.87.1': '2026-09-22T19:38:00.606Z', }, },
              status: 200,
            },);
            /**
             Resolved instant.
             */
            const publishedAt = await fetchPublishTime({
              registry: 'https://registry.example/',
              spec: SPEC,
              fetchImpl: stub.fetchImpl,
            },);
            expect(publishedAt.toISOString(),).toBe('2026-09-22T19:38:00.606Z',);
            expect(stub.urls,).toEqual(['https://registry.example/@earendil-works%2fchord',],);
          },
        },),
        it({
          name: 'rejects a non-OK response',
          fn: async () => {
            expect(await rejection({ body: {}, status: NOT_FOUND, },),).toBeInstanceOf(PublishTimeError,);
          },
        },),
        it({
          name: 'rejects a packument without this version',
          fn: async () => {
            expect(await rejection({ body: { time: { '0.87.0': '2026-09-21T16:41:30.718Z', }, }, status: 200, },),)
              .toBeInstanceOf(PublishTimeError,);
          },
        },),
        it({
          name: 'rejects a packument without a time map',
          fn: async () => {
            expect(await rejection({ body: { name: 'x', }, status: 200, },),).toBeInstanceOf(PublishTimeError,);
          },
        },),
        it({
          name: 'rejects an unparseable timestamp',
          fn: async () => {
            expect(await rejection({ body: { time: { '0.87.1': 'soon', }, }, status: 200, },),)
              .toBeInstanceOf(PublishTimeError,);
          },
        },),
        it({
          name: 'names the URL when the fetch itself fails',
          fn: async () => {
            /**
             Fetch stand-in that fails at once, standing in for a connection error.
             */
            async function failingFetch(): Promise<Response> {
              throw new Error('connection refused',);
            }
            /**
             Error raised by the lookup.
             */
            let caught: unknown;
            try {
              await fetchPublishTime({
                registry: 'https://registry.example/',
                spec: SPEC,
                fetchImpl: failingFetch,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }

            expect(caught,).toBeInstanceOf(PublishTimeError,);
            expect((caught as Error).message,).toContain(
              'request to https://registry.example/@earendil-works%2fchord failed:',
            );
            expect((caught as Error).message,).toContain('connection refused',);
          },
        },),
        it({
          name: 'rejects a body that is not valid JSON with the URL named',
          fn: async () => {
            /**
             Fetch stand-in that answers 200 with text JSON cannot parse.
             */
            async function badBodyFetch(): Promise<Response> {
              return new Response('not json', { status: 200, },);
            }
            /**
             Error raised by the lookup.
             */
            let caught: unknown;
            try {
              await fetchPublishTime({
                registry: 'https://registry.example/',
                spec: SPEC,
                fetchImpl: badBodyFetch,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }

            expect(caught,).toBeInstanceOf(PublishTimeError,);
            expect((caught as Error).message,).toContain(
              'request to https://registry.example/@earendil-works%2fchord failed:',
            );
          },
        },),
        it({
          name: 'aborts a registry request that does not answer within the timeout and names the URL and bound',
          timeout: LOOKUP_TEST_TIMEOUT_MS,
          fn: async () => {
            await using stalled = await makeLateAnsweringRegistry();
            /**
             Error raised by the lookup.
             */
            let caught: unknown;
            try {
              await fetchPublishTime({
                registry: stalled.registry,
                spec: SPEC,
                fetchImpl: fetch,
                timeoutMs: REQUEST_TIMEOUT_MS,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }

            expect(caught,).toBeInstanceOf(PublishTimeError,);
            expect((caught as Error).message,).toContain(`${stalled.registry}/@earendil-works%2fchord`,);
            expect((caught as Error).message,).toContain(`within ${String(REQUEST_TIMEOUT_MS,)}ms`,);
          },
        },),
      ],
    },),
  ],
},);
