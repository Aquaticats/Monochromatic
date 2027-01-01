/**
 Tests for stale autofill responses: an aborted older request that already
 received its response must not fill fields before the newer request runs.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { METADATA_UNSET, } from '../../../dist/final/node/index.mjs';

//region Fakes

/**
 Constructor stand-in for the DOM base class the toast component extends.
 */
function FakeHTMLElement(): void {
  // Only module registration runs; no toast instance is built here.
}

/**
 Installs the minimal page globals the shared API module needs at load.

 @returns disposal restoring the previous globals
 */
function installFakePage() {
  const originalDocument = Reflect.get(globalThis, 'document',);
  const originalHTMLElement = Reflect.get(globalThis, 'HTMLElement',);
  const originalCustomElements = Reflect.get(globalThis, 'customElements',);
  Reflect.set(globalThis, 'HTMLElement', FakeHTMLElement,);
  Reflect.set(globalThis, 'customElements', {
    define: function define(): void {
      // Registration only; the stand-in keeps no custom element registry.
    },
  },);
  Reflect.set(globalThis, 'document', {
    querySelector: function querySelector(): undefined {
      return undefined;
    },
    createElement: function createElement(tagName: string,) {
      return {
        tagName,
        attributes: new Map<string, string>(),
        setAttribute: function setAttribute(): void {
          // No toast is displayed in the success path under test.
        },
        remove: function remove(): void {
          // No toast is displayed in the success path under test.
        },
      };
    },
    body: {
      append: function append(): void {
        // No toast is displayed in the success path under test.
      },
    },
  },);
  return {
    [Symbol.dispose](): void {
      Reflect.set(globalThis, 'document', originalDocument,);
      Reflect.set(globalThis, 'HTMLElement', originalHTMLElement,);
      Reflect.set(globalThis, 'customElements', originalCustomElements,);
    },
  };
}

/**
 Promise with a resolver captured for later completion.
 */
type Deferred<T> = {
  readonly promise: Promise<T>;
  readonly resolve: (value: T,) => void;
};

/**
 Creates a promise completed through the returned resolver.

 @returns promise and its resolver

 @example
 ```ts
 const gate = deferred<void>();
 gate.resolve(undefined);
 ```
 */
function deferred<T,>(): Deferred<T> {
  const holder: { resolve?: (value: T,) => void; } = {};
  const promise = new Promise<T>(function capture(resolve,) {
    holder.resolve = resolve;
  },);
  return {
    promise,
    resolve: function resolve(value: T,): void {
      holder.resolve?.(value,);
    },
  };
}

/**
 Response fields the API wrapper reads in the success path.
 */
type FakeResponse = {
  readonly ok: boolean;
  readonly status: number;
  readonly json: () => Promise<unknown>;
};

/**
 Installs a fetch stand-in routing each request through the supplied responder.

 @param responder - answers one request by its one-based index

 @returns disposal restoring the previous fetch
 */
function installFetch(responder: (index: number,) => Promise<FakeResponse>,) {
  const originalFetch = globalThis.fetch;
  /**
   Request count held in an object so the stand-in needs no root `let`.
   */
  const calls = { count: 0, };
  globalThis.fetch = async function fakeFetch() {
    calls.count += 1;
    return await responder(calls.count,) as Response;
  };
  return {
    [Symbol.dispose](): void {
      globalThis.fetch = originalFetch;
    },
  };
}

//endregion Fakes

using page = installFakePage();
const { createAutofillController, } = await import('../../../dist/final/node/autofill.mjs');

await describe({
  name: 'createAutofillController stale responses',
  concurrency: 1,
  children: [
    it({
      name: 'ignores an older response after a newer title was requested',
      fn: async function staleResponseIgnored(): Promise<void> {
        /**
         Older response body held open until the older request is aborted.
         */
        const olderBody = deferred<unknown>();
        /**
         Newer response body held open until the newer request is parked on it.
         */
        const newerBody = deferred<unknown>();
        /**
         Resolves when the older request asks for its JSON body.
         */
        const olderJsonRequested = deferred<void>();
        /**
         Resolves when the newer request asks for its JSON body.
         */
        const newerJsonRequested = deferred<void>();
        /**
         Resolves when the newer debounced fetch begins.
         */
        const newerFetchStarted = deferred<void>();

        using _fetch = installFetch(function respond(index: number,) {
          if (index === 1) {
            return Promise.resolve({
              ok: true,
              status: 200,
              json: function olderJson(): Promise<unknown> {
                olderJsonRequested.resolve(undefined,);
                return olderBody.promise;
              },
            },);
          }
          newerFetchStarted.resolve(undefined,);
          return Promise.resolve({
            ok: true,
            status: 200,
            json: function newerJson(): Promise<unknown> {
              newerJsonRequested.resolve(undefined,);
              return newerBody.promise;
            },
          },);
        },);

        /**
         Mutable metadata state the controller reads and updates.
         */
        const state: {
          tags: readonly string[];
          locations: readonly string[];
          priority: 'low' | 'medium' | 'high' | typeof METADATA_UNSET;
          complexity: 'low' | 'medium' | 'high' | typeof METADATA_UNSET;
        } = {
          tags: [],
          locations: [],
          priority: METADATA_UNSET,
          complexity: METADATA_UNSET,
        };

        const controller = createAutofillController({
          getState: function getState() {
            return state;
          },
          setState: function setState(update,) {
            if (update.tags !== undefined)
              state.tags = update.tags;
            if (update.locations !== undefined)
              state.locations = update.locations;
            if (update.priority !== undefined)
              state.priority = update.priority;
            if (update.complexity !== undefined)
              state.complexity = update.complexity;
          },
          updateDisplay: function updateDisplay(): void {
            // The component rerenders; the test reads state directly.
          },
        },);

        controller.request('older title',);
        await olderJsonRequested.promise;
        controller.request('newer title',);
        olderBody.resolve({
          tags: ['older'],
          locations: [],
        },);
        await newerFetchStarted.promise;
        await newerJsonRequested.promise;
        newerBody.resolve({
          tags: ['newer'],
          locations: [],
        },);
        await new Promise(function settle(resolve,): void {
          setTimeout(resolve, 0,);
        },);

        expect(state.tags,).toEqual(['newer',],);
        expect(controller.loading,).toBe(false,);
      },
    },),
  ],
},);
