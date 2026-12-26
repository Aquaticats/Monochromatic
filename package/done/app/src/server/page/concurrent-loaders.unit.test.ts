/**
 Concurrency of the page loaders' independent reads.

 Each loader is called with injected readers that gate the first read on the second
 one starting, so a sequential pair times out and a concurrent pair finishes at once.
 The artifact loaded here is the bundle the package builds.

 @module
 */

import {
  setTimeout as sleep,
} from 'node:timers/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 `DB_PATH` this test process inherited, restored once the artifact loaded.
 */
const inheritedDatabasePath = process.env.DB_PATH;

process.env.DB_PATH = ':memory:';

/**
 Page loaders and autofill handler under test, loaded from the built artifact.
 */
const {
  handleAutofillWithReaders,
  renderInboxPageWithReaders,
  searchPage,
} = await import('../../../dist/final/node/testing.mjs');

if (inheritedDatabasePath === undefined)
  delete process.env.DB_PATH;
else
  process.env.DB_PATH = inheritedDatabasePath;

/**
 Upper bound for the first read waiting on the second read's start signal.

 A sequential pair never starts the second read, so this bound expires and the order
 assertion fails instead of hanging the suite.
 */
const PAIR_START_BOUND_MS = 1_000;

/**
 Receives the gated pair and returns the response status body callers assert on.
 */
type PairInvoker = (
  readFirst: () => Promise<never[]>,
  readSecond: () => Promise<never[]>,
) => Promise<Response>;

/**
 Runs `invoke` with two readers whose first read waits for the second to start.

 @param invoke - Loader call receiving the gated readers

 @returns Observed read-start order

 @example
 ```ts
 await observeConcurrentPair(async (a, b) => inboxPage('', { readUnblocked: a, readBlocked: b }));
 ```
 */
async function observeConcurrentPair(invoke: PairInvoker,): Promise<readonly string[]> {
  /**
   Read lifecycle labels in observed order.
   */
  const order: string[] = [];
  /**
   Signal the second read raises once it starts, releasing the first read.
   */
  const secondStarted = Promise.withResolvers<void>();
  /**
   Response returned by the loader under test.
   */
  const response = await invoke(
    async function firstRead(): Promise<never[]> {
      order.push('first started',);
      await Promise.race([
        secondStarted.promise,
        sleep(PAIR_START_BOUND_MS,),
      ],);
      order.push('first finished',);
      return [];
    },
    async function secondRead(): Promise<never[]> {
      order.push('second started',);
      secondStarted.resolve();
      return [];
    },
  );
  expect(response,).toBeInstanceOf(Response,);
  return order;
}

await describe({
  name: 'concurrent page loaders',
  children: [
    it({
      name: `${renderInboxPageWithReaders.name} starts both inbox queries together`,
      fn: async () => {
        /**
         Observed read order.
         */
        const order = await observeConcurrentPair(async (readUnblocked, readBlocked) =>
          renderInboxPageWithReaders({
            basePath: '',
            readers: { readUnblocked, readBlocked, },
          },),
        );
        expect(order,).toEqual([
          'first started',
          'second started',
          'first finished',
        ],);
      },
    },),
    it({
      name: `${searchPage.name} starts search and tag queries together on the empty-query screen`,
      fn: async () => {
        /**
         Observed read order.
         */
        const order = await observeConcurrentPair(async (search, listTags) =>
          searchPage({
            url: new URL('http://localhost/search',),
            basePath: '',
            readers: { search, listTags, },
          },),
        );
        expect(order,).toEqual([
          'first started',
          'second started',
          'first finished',
        ],);
      },
    },),
    it({
      name: `${searchPage.name} reads no tags when a query asks for results`,
      fn: async () => {
        /**
         Whether the tag reader was asked for a query's results.
         */
        let tagsRead = false;
        /**
         Response to the query's search page.
         */
        const response = await searchPage({
          url: new URL('http://localhost/search?q=milk',),
          basePath: '',
          readers: {
            search: async function results() {
              return [];
            },
            listTags: async function tags() {
              tagsRead = true;
              return [];
            },
          },
        },);
        expect(response,).toBeInstanceOf(Response,);
        expect(tagsRead,).toBe(false,);
      },
    },),
    it({
      name: `${handleAutofillWithReaders.name} starts tag and location queries together`,
      fn: async () => {
        /**
         Observed read order.
         */
        const order = await observeConcurrentPair(async (readTags, readLocations) =>
          handleAutofillWithReaders({
            req: new Request(
              'http://localhost/api/ai/autofill',
              {
                method: 'POST',
                headers: { 'Content-Type': 'application/json', },
                body: JSON.stringify({ title: 'Buy milk', },),
              },
            ),
            readers: {
              readTags,
              readLocations,
              complete: async function skipCompletion() {
                return { ok: false as const, error: 'stubbed completion', };
              },
            },
          },),
        );
        expect(order,).toEqual([
          'first started',
          'second started',
          'first finished',
        ],);
      },
    },),
  ],
},);
