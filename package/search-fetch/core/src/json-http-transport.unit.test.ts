/**
 Unit tests for the shared JSON HTTP provider transport.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  createDeepseekClient,
  createExaClient,
  createLinkupClient,
  type FetchLike,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 API key fixture shared by these providers.
 */
const API_KEY = 'provider-secret-key';

/**
 Exa search response fixture.
 */
const EXA_SEARCH_RESPONSE = { results: [], };

/**
 Linkup search response fixture.
 */
const LINKUP_SEARCH_RESPONSE = { results: [], };

/**
 DeepSeek search response fixture.
 */
const DEEPSEEK_SEARCH_RESPONSE = { results: [], };

/**
 Exa base URL fixture.
 */
const EXA_BASE_URL = 'https://exa.test';

/**
 Linkup base URL fixture.
 */
const LINKUP_BASE_URL = 'https://linkup.test/v1';

/**
 DeepSeek base URL fixture.
 */
const DEEPSEEK_BASE_URL = 'https://deepseek.test';

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'shared JSON HTTP transport',
      children: [
        it({
          name: 'sends Linkup credentials as a Bearer Authorization header',
          fn: async () => {
            /**
             Local value for mock.
             */
            const mock = mockFetch([{ body: LINKUP_SEARCH_RESPONSE, },],);
            /**
             Local value for client.
             */
            const client = createLinkupClient({
              apiKey: API_KEY,
              blocklist: [],
              baseUrl: LINKUP_BASE_URL,
              fetchImpl: mock.fetchImpl,
            },);

            await client.search({ input: { query: 'docs', }, },);

            expect(requestHeader(firstCall(mock,), 'Authorization',),).toBe(`Bearer ${API_KEY}`,);
            expect(hasHeader(firstCall(mock,), 'x-api-key',),).toBe(false,);
          },
        },),
        it({
          name: 'sends Exa credentials as a raw x-api-key header',
          fn: async () => {
            /**
             Local value for mock.
             */
            const mock = mockFetch([{ body: EXA_SEARCH_RESPONSE, },],);
            /**
             Local value for client.
             */
            const client = createExaClient({
              apiKey: API_KEY,
              blocklist: [],
              baseUrl: EXA_BASE_URL,
              fetchImpl: mock.fetchImpl,
            },);

            await client.search({ input: { query: 'docs', }, },);

            expect(requestHeader(firstCall(mock,), 'x-api-key',),).toBe(API_KEY,);
            expect(hasHeader(firstCall(mock,), 'Authorization',),).toBe(false,);
          },
        },),
        it({
          name: 'sends DeepSeek credentials as a Bearer Authorization header',
          fn: async () => {
            /**
             Local value for mock.
             */
            const mock = mockFetch([{ body: DEEPSEEK_SEARCH_RESPONSE, },],);
            /**
             Local value for client.
             */
            const client = createDeepseekClient({
              apiKey: API_KEY,
              baseUrl: DEEPSEEK_BASE_URL,
              fetchImpl: mock.fetchImpl,
            },);

            await client.search({ input: { query: 'docs', }, },);

            expect(requestHeader(firstCall(mock,), 'Authorization',),).toBe(`Bearer ${API_KEY}`,);
          },
        },),
        it({
          name: 'names a Linkup top-level message from a JSON error body',
          fn: async () => {
            /**
             Local value for mock.
             */
            const mock = mockFetch([{
              body: { message: 'rate limited', },
              status: 429,
              statusText: 'Too Many Requests',
            },],);
            /**
             Local value for client.
             */
            const client = createLinkupClient({
              apiKey: API_KEY,
              blocklist: [],
              baseUrl: LINKUP_BASE_URL,
              fetchImpl: mock.fetchImpl,
            },);

            /**
             Local value for caught.
             */
            let caught: unknown;
            try {
              await client.search({ input: { query: 'docs', }, },);
            }
            catch (error: unknown) {
              caught = error;
            }

            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toBe(
              'Linkup /search failed with HTTP 429 Too Many Requests: rate limited',
            );
          },
        },),
        it({
          name: 'names a Linkup nested error message from a JSON error body',
          fn: async () => {
            /**
             Local value for mock.
             */
            const mock = mockFetch([{
              body: { error: { message: 'invalid key', }, },
              status: 401,
              statusText: 'Unauthorized',
            },],);
            /**
             Local value for client.
             */
            const client = createLinkupClient({
              apiKey: API_KEY,
              blocklist: [],
              baseUrl: LINKUP_BASE_URL,
              fetchImpl: mock.fetchImpl,
            },);

            /**
             Local value for caught.
             */
            let caught: unknown;
            try {
              await client.search({ input: { query: 'docs', }, },);
            }
            catch (error: unknown) {
              caught = error;
            }

            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toBe(
              'Linkup /search failed with HTTP 401 Unauthorized: invalid key',
            );
          },
        },),
        it({
          name: 'classifies a thrown AbortError for every provider without a caller signal',
          fn: async () => {
            /**
             Error carrying the standard abort name.
             */
            const abortError = new Error('aborted by test',);
            abortError.name = 'AbortError';

            /**
             Provider clients under test.
             */
            const clients = [
              {
                label: 'Linkup /search',
                call: createLinkupClient({
                  apiKey: API_KEY,
                  blocklist: [],
                  baseUrl: LINKUP_BASE_URL,
                  fetchImpl: mockFetch([{ throws: abortError, },],).fetchImpl,
                },).search({ input: { query: 'docs', }, },),
              },
              {
                label: 'Exa /search',
                call: createExaClient({
                  apiKey: API_KEY,
                  blocklist: [],
                  baseUrl: EXA_BASE_URL,
                  fetchImpl: mockFetch([{ throws: abortError, },],).fetchImpl,
                },).search({ input: { query: 'docs', }, },),
              },
              {
                label: 'DeepSeek /v1/tools/search',
                call: createDeepseekClient({
                  apiKey: API_KEY,
                  baseUrl: DEEPSEEK_BASE_URL,
                  fetchImpl: mockFetch([{ throws: abortError, },],).fetchImpl,
                },).search({ input: { query: 'docs', }, },),
              },
            ];

            await Promise.all(clients.map(async function assertAborted(client,) {
              /**
               Rejection the provider call settled with.
               */
              const caught = await rejectionOf(client.call,);
              expect(caught,).toBeInstanceOf(Error,);
              expect((caught as Error).message,).toBe(`${client.label} request aborted`,);
            },),);
          },
        },),
        it({
          name: 'reports invalid JSON with the provider name and endpoint',
          fn: async () => {
            /**
             Provider clients under test.
             */
            const clients = [
              {
                label: 'Exa /search',
                call: createExaClient({
                  apiKey: API_KEY,
                  blocklist: [],
                  baseUrl: EXA_BASE_URL,
                  fetchImpl: mockFetch([{ text: 'not json', },],).fetchImpl,
                },).search({ input: { query: 'docs', }, },),
              },
              {
                label: 'DeepSeek /v1/tools/search',
                call: createDeepseekClient({
                  apiKey: API_KEY,
                  baseUrl: DEEPSEEK_BASE_URL,
                  fetchImpl: mockFetch([{ text: 'not json', },],).fetchImpl,
                },).search({ input: { query: 'docs', }, },),
              },
            ];

            await Promise.all(clients.map(async function assertInvalidJson(client,) {
              /**
               Rejection the provider call settled with.
               */
              const caught = await rejectionOf(client.call,);
              expect(caught,).toBeInstanceOf(Error,);
              expect((caught as Error).message,).toContain(
                `${client.label} returned invalid JSON response:`,
              );
            },),);
          },
        },),
      ],
    },),
  ],
},);

//region Helpers

/**
 Scripted provider response.
 */
type ScriptedResponse = {
  /**
   JSON response body, when the response is JSON.
   */
  readonly body?: unknown;
  /**
   Raw response text, when the response is not JSON.
   */
  readonly text?: string;
  /**
   HTTP status.
   */
  readonly status?: number;
  /**
   HTTP status text.
   */
  readonly statusText?: string;
  /**
   Error thrown by the fake fetch implementation.
   */
  readonly throws?: Error;
};

/**
 Recorded fetch call.
 */
type FetchCall = {
  /**
   Request URL.
   */
  readonly url: string;
  /**
   Request init.
   */
  readonly init: RequestInit;
};

/**
 Mock fetch harness.
 */
type FetchMock = {
  /**
   Fetch implementation passed to the client.
   */
  readonly fetchImpl: FetchLike;
  /**
   Recorded fetch calls.
   */
  readonly calls: FetchCall[];
};

/**
 Create a fetch mock returning scripted responses in call order.
 
 @param responses - scripted responses
 
 @returns mock fetch harness
 */
function mockFetch(responses: readonly ScriptedResponse[],): FetchMock {
  /**
   Recorded fetch calls.
   */
  const calls: FetchCall[] = [];
  /**
   Fetch implementation.
   */
  async function fetchImpl(input: RequestInfo | URL, init?: RequestInit,): Promise<Response> {
    calls.push({
      url: fetchInputUrl(input,),
      init: init ?? {},
    },);
    /**
     Scripted response for this call.
     */
    const response = responses[calls.length - 1];
    if (response === undefined)
      throw new Error('unexpected fetch call',);
    if (response.throws !== undefined)
      throw response.throws;
    /**
     Response status.
     */
    const status = response.status ?? 200;
    /**
     Response status text.
     */
    const statusText = response.statusText ?? 'OK';
    if (response.text !== undefined)
      return new Response(response.text, { status, statusText, },);
    return Response.json(response.body, { status, statusText, },);
  }
  return { fetchImpl, calls, };
}

/**
 Await a promise that must reject and return its rejection value.
 
 @param promise - promise expected to reject
 
 @returns rejection value
 
 @throws when the promise fulfills
 */
async function rejectionOf(promise: Promise<unknown>,): Promise<unknown> {
  try {
    await promise;
  }
  catch (error: unknown) {
    return error;
  }
  throw new Error('expected promise to reject',);
}

/**
 Return URL text for fetch input.
 
 @param input - fetch input
 
 @returns URL text
 */
function fetchInputUrl(input: RequestInfo | URL,): string {
  if ((typeof input) === 'string')
    return input;
  if (input instanceof URL)
    return input.href;
  return input.url;
}

/**
 Return the first recorded fetch call.
 
 @param mock - fetch mock harness
 
 @returns first fetch call
 */
function firstCall(mock: FetchMock,): FetchCall {
  /**
   First recorded fetch call.
   */
  const [call,] = mock.calls;
  if (call === undefined)
    throw new Error('missing fetch call',);
  return call;
}

/**
 Read one request header from a recorded fetch call.
 
 @param call - recorded fetch call
 
 @param name - header name
 
 @returns header value
 
 @throws when the header is absent
 */
function requestHeader(call: FetchCall, name: string,): string {
  /**
   Header value from the recorded request init.
   */
  const value = new Headers(call.init.headers,).get(name,);
  if (value === null)
    throw new Error(`missing request header ${name}`,);
  return value;
}

/**
 Return whether a recorded fetch call carries one request header.
 
 @param call - recorded fetch call
 
 @param name - header name
 
 @returns whether the request header is present
 */
function hasHeader(call: FetchCall, name: string,): boolean {
  return new Headers(call.init.headers,).has(name,);
}

//endregion Helpers
