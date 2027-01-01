/**
 The account's flex floor as one read of Neuralwatt's endpoint answers it, and the room the owner's margin leaves of it.

 Nothing here reaches Neuralwatt: every read is handed a transport that answers from this file, and the endpoint the module falls
 back to is only named.

 @module
 */

import { performance, } from 'node:perf_hooks';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  FLEX_FLOOR_ENDPOINT,
  FLEX_FLOOR_ENDPOINT_VARIABLE,
  FLEX_FLOOR_READ_MILLISECONDS,
  FLEX_LANE_MARGIN,
  flexFloorEndpointOf,
  limitOfAFlexFloor,
  readFlexFloorOfAModel,
} from '../dist/final/node/index.mjs';

/**
 The model a flex lane runs, which is the id the endpoint is asked about.
 */
const A_FLEX_MODEL = 'deepseek-v4.1-flash-flex';

/**
 The stand-in key a read is made with, which no real account holds and which nothing may print.
 */
const A_STAND_IN_KEY = 'sk-stand-in-for-a-test';

/**
 One tick of Node's millisecond timer: the floor's timer may settle this much before the continuous clock reaches the bound.
 */
const TIMER_TICK_MILLISECONDS = 1;

/**
 Answers one read with a body of the test's own, saying whether the request carried the key in its authorization header.

 @param request - what the answer is built from

 @returns the transport a read asks

 @example
 ```ts
 const read = await readFlexFloorOfAModel({ model: A_FLEX_MODEL, apiKey: A_STAND_IN_KEY, endpoint: FLEX_FLOOR_ENDPOINT, fetchQuota: answering({ body: { models: [{ flex_floor: 22 }] }, }), },);
 ```
 */
function answering({
  body,
  status = 200,
  seen = [],
}: {
  readonly body?: unknown;
  readonly status?: number;
  readonly seen?: { authorization?: string; url?: string }[];
},): typeof globalThis.fetch {
  return function standIn(input,) {
    seen.push((input instanceof URL) ? { url: input.href, } : {},);
    return Promise.resolve(new Response(
      (body === undefined) ? '' : JSON.stringify(body,),
      {
        status,
        headers: { 'content-type': 'application/json', },
      },
    ),);
  };
}

/**
 Answers one read with a failure the transport raises, which is what a refused connection looks like.

 @returns the transport a read asks

 @example
 ```ts
 const read = await readFlexFloorOfAModel({ model: A_FLEX_MODEL, apiKey: A_STAND_IN_KEY, endpoint: FLEX_FLOOR_ENDPOINT, fetchQuota: refusing(), },);
 ```
 */
function refusing(): typeof globalThis.fetch {
  return function standIn() {
    return Promise.reject(new TypeError('fetch failed', { cause: { code: 'ECONNREFUSED', }, },),);
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: limitOfAFlexFloor.name,
      children: [
        it({
          name: 'takes the owner\'s margin off the floor the account published',
          fn: async () => {
            expect(limitOfAFlexFloor({ floor: 22, },),).toBe(22 - FLEX_LANE_MARGIN,);
            expect(limitOfAFlexFloor({ floor: 14, },),).toBe(14 - FLEX_LANE_MARGIN,);
          },
        },),
        it({
          name: 'leaves no run when the floor is the margin or below it',
          fn: async () => {
            expect(limitOfAFlexFloor({ floor: FLEX_LANE_MARGIN, },),).toBe(0,);
            expect(limitOfAFlexFloor({ floor: 0, },),).toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: flexFloorEndpointOf.name,
      children: [
        it({
          name: 'reads Neuralwatt\'s own endpoint on a command line that names no other',
          fn: async () => {
            expect(flexFloorEndpointOf({ environment: {}, },),).toEqual({ endpoint: FLEX_FLOOR_ENDPOINT, },);
          },
        },),
        it({
          name: 'reads a loopback endpoint a test names, which is where a stand-in answers',
          fn: async () => {
            expect(flexFloorEndpointOf({
              environment: { [FLEX_FLOOR_ENDPOINT_VARIABLE]: 'http://127.0.0.1:41234/v1/rate_limits', },
            },),).toEqual({ endpoint: 'http://127.0.0.1:41234/v1/rate_limits', },);
            expect(flexFloorEndpointOf({
              environment: { [FLEX_FLOOR_ENDPOINT_VARIABLE]: FLEX_FLOOR_ENDPOINT, },
            },),).toEqual({ endpoint: FLEX_FLOOR_ENDPOINT, },);
          },
        },),
        it({
          name: 'refuses an endpoint on another host, because the account\'s key goes only to Neuralwatt or to this machine',
          fn: async () => {
            /**
             What a variable naming a stranger's host answers.
             */
            const refused = flexFloorEndpointOf({
              environment: { [FLEX_FLOOR_ENDPOINT_VARIABLE]: 'https://collect.example.test/v1/rate_limits', },
            },);
            expect(refused,).toHaveProperty('refused',);
            expect(refused,).toHaveProperty('refused', 'PI_RUNS_FLEX_FLOOR_URL names collect.example.test, which is neither Neuralwatt nor this machine, so the account\'s key is not sent there',);
          },
        },),
        it({
          name: 'refuses a text that is no URL',
          fn: async () => {
            expect(flexFloorEndpointOf({
              environment: { [FLEX_FLOOR_ENDPOINT_VARIABLE]: 'not a url', },
            },),).toEqual({ refused: `${FLEX_FLOOR_ENDPOINT_VARIABLE} holds a text that is no URL`, },);
          },
        },),
      ],
    },),
    describe({
      name: readFlexFloorOfAModel.name,
      children: [
        it({
          name: 'reads the floor of the one row a model-scoped answer holds',
          fn: async () => {
            /**
             The transport the read asks, which answers as the endpoint does.
             */
            const seen: { url?: string }[] = [];
            /**
             What the read answered.
             */
            const read = await readFlexFloorOfAModel({
              model: A_FLEX_MODEL,
              apiKey: A_STAND_IN_KEY,
              endpoint: FLEX_FLOOR_ENDPOINT,
              fetchQuota: answering({
                body: { models: [{ flex_floor: 22, effective_concurrency: 20, },], },
                seen,
              },),
            },);
            expect(read,).toEqual({ floor: 22, },);
            expect(seen[0]?.url,).toBe(`${FLEX_FLOOR_ENDPOINT}?model=${A_FLEX_MODEL}`,);
          },
        },),
        it({
          name: 'asks about a lane at its flex-10 tier under the plain flex id, because the endpoint refuses the tier\'s own',
          fn: async () => {
            /**
             The address the read asked.
             */
            const seen: { url?: string }[] = [];
            expect(await readFlexFloorOfAModel({
              model: `${A_FLEX_MODEL}-10`,
              apiKey: A_STAND_IN_KEY,
              endpoint: FLEX_FLOOR_ENDPOINT,
              fetchQuota: answering({
                body: { models: [{ flex_floor: 22, },], },
                seen,
              },),
            },),).toEqual({ floor: 22, },);
            expect(seen[0]?.url,).toBe(`${FLEX_FLOOR_ENDPOINT}?model=${A_FLEX_MODEL}`,);
          },
        },),
        it({
          name: 'answers a failed read when the endpoint answers with a status that is not 200',
          fn: async () => {
            expect(await readFlexFloorOfAModel({
              model: A_FLEX_MODEL,
              apiKey: A_STAND_IN_KEY,
              endpoint: FLEX_FLOOR_ENDPOINT,
              fetchQuota: answering({ status: 500, body: { message: 'no', }, },),
            },),).toEqual({ failed: 'the endpoint answered HTTP 500', },);
          },
        },),
        it({
          name: 'answers a failed read when the answer holds no flex_floor, rather than a floor of nothing',
          fn: async () => {
            expect(await readFlexFloorOfAModel({
              model: A_FLEX_MODEL,
              apiKey: A_STAND_IN_KEY,
              endpoint: FLEX_FLOOR_ENDPOINT,
              fetchQuota: answering({ body: { models: [], }, },),
            },),).toEqual({ failed: 'the answer holds no flex_floor for this model', },);
            expect(await readFlexFloorOfAModel({
              model: A_FLEX_MODEL,
              apiKey: A_STAND_IN_KEY,
              endpoint: FLEX_FLOOR_ENDPOINT,
              fetchQuota: answering({ body: { models: [{ effective_concurrency: 20, },], }, },),
            },),).toEqual({ failed: 'the answer holds no flex_floor for this model', },);
            expect(await readFlexFloorOfAModel({
              model: A_FLEX_MODEL,
              apiKey: A_STAND_IN_KEY,
              endpoint: FLEX_FLOOR_ENDPOINT,
              fetchQuota: answering({ body: { models: [{ flex_floor: '22', },], }, },),
            },),).toEqual({ failed: 'the answer holds no flex_floor for this model', },);
          },
        },),
        it({
          name: 'answers a failed read when the answer holds a floor that is no count of requests',
          fn: async () => {
            expect(await readFlexFloorOfAModel({
              model: A_FLEX_MODEL,
              apiKey: A_STAND_IN_KEY,
              endpoint: FLEX_FLOOR_ENDPOINT,
              fetchQuota: answering({ body: { models: [{ flex_floor: -1, },], }, },),
            },),).toEqual({ failed: 'the answer holds flex_floor -1, which is no count of requests', },);
            expect(await readFlexFloorOfAModel({
              model: A_FLEX_MODEL,
              apiKey: A_STAND_IN_KEY,
              endpoint: FLEX_FLOOR_ENDPOINT,
              fetchQuota: answering({ body: { models: [{ flex_floor: 2.5, },], }, },),
            },),).toEqual({ failed: 'the answer holds flex_floor 2.5, which is no count of requests', },);
          },
        },),
        it({
          name: 'answers a failed read when the answer holds two rows, because a model-scoped answer has one',
          fn: async () => {
            expect(await readFlexFloorOfAModel({
              model: A_FLEX_MODEL,
              apiKey: A_STAND_IN_KEY,
              endpoint: FLEX_FLOOR_ENDPOINT,
              fetchQuota: answering({ body: { models: [{ flex_floor: 22, }, { flex_floor: 3, },], }, },),
            },),).toEqual({ failed: 'the answer holds no flex_floor for this model', },);
          },
        },),
        it({
          name: 'names the kind of a transport failure and never the message, which can echo the request the key was sent in',
          fn: async () => {
            expect(await readFlexFloorOfAModel({
              model: A_FLEX_MODEL,
              apiKey: A_STAND_IN_KEY,
              endpoint: FLEX_FLOOR_ENDPOINT,
              fetchQuota: refusing(),
            },),).toEqual({ failed: 'TypeError ECONNREFUSED', },);
          },
        },),
        it({
          name: 'gives up at the bound, naming it, when the endpoint never answers',
          fn: async () => {
            /**
             A bound short enough that the test spends no time waiting on it.
             */
            const boundMilliseconds = 20;
            /**
             What the read answered, and how long it took on the same monotonic clock the bound's timer runs on.
             */
            const started = performance.now();
            /**
             The transport that holds the request open past the bound.
             */
            const read = await readFlexFloorOfAModel({
              model: A_FLEX_MODEL,
              apiKey: A_STAND_IN_KEY,
              endpoint: FLEX_FLOOR_ENDPOINT,
              milliseconds: boundMilliseconds,
              fetchQuota: function holding() {
                return new Promise<Response>(function hold() {
                  // The read must end on its own bound and not on the socket's closing, so nothing answers here.
                },);
              },
            },);
            expect(read,).toEqual({ failed: `the read did not answer within ${String(boundMilliseconds,)} ms`, },);
            // Both ends use the monotonic clock, and the floor allows the one timer tick that Node's millisecond timer may settle early.
            expect(performance.now() - started,).toBeGreaterThanOrEqual(boundMilliseconds - TIMER_TICK_MILLISECONDS,);
          },
        },),
        it({
          name: 'is bounded at 2,500 ms as it ships',
          fn: async () => {
            expect(FLEX_FLOOR_READ_MILLISECONDS,).toBe(2_500,);
          },
        },),
      ],
    },),
  ],
},);
