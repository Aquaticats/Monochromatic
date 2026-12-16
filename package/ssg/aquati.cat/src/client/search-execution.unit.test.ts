/**
 Tests the search executor's failure path and its handling of a late result
 from a query a newer query superseded.

 A network failure of the debounced Pagefind search used to reject the un-awaited
 execution with no status shown, and an older result whose data resolved after a
 newer search rendered over it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSearchExecutor,
  type DebouncedPagefindResponse,
  type PagefindResultData,
  type PagefindSearchApi,
  type PagefindSearchResponse,
} from '../../dist/final/node/index.mjs';

/**
 Maximum results the executor may request in these cases.
 */
const MAX_RESULTS = 8;

/**
 Debounce delay passed to Pagefind in these cases.
 */
const DEBOUNCE_MS = 200;

/**
 Localized line shown when a query matches nothing.
 */
const NO_RESULTS_LINE = 'no results line';

/**
 Localized line shown when a search or result fragment cannot be read.
 */
const FAILED_LINE = 'failed line';

/**
 Result metadata for a named query result.
 
 @param title - title used to name the result in recorded events
 
 @returns result data for that title
 */
function resultData(title: string,): PagefindResultData {
  return {
    url: `/${title}`,
    excerpt: title,
    meta: { title, },
  };
}

/**
 Records what the executor draws and returns the events in order.
 
 @returns recorder holding the event list and the view callbacks
 */
function makeView(): {
  readonly events: string[];
  readonly renderResults: (results: readonly PagefindResultData[]) => void;
  readonly showStatus: (line: string) => void;
  readonly hideResults: () => void;
  readonly warn: (message: string, error: unknown) => void;
} {
  /**
   Ordered event log shared by the callbacks.
   */
  const events: string[] = [];
  return {
    events,
    renderResults: function renderResults(results: readonly PagefindResultData[],): void {
      events.push(`render:${results.map(function title(result,) {
        return result.meta.title ?? result.url;
      },).join(',')}`,);
    },
    showStatus: function showStatus(line: string,): void {
      events.push(`status:${line}`,);
    },
    hideResults: function hideResults(): void {
      events.push('hide',);
    },
    warn: function warn(message: string,): void {
      events.push(`warn:${message}`,);
    },
  };
}

await describe({
  name: createSearchExecutor.name,
  children: [
    it({
      name: 'shows the failure line and does not reject when debouncedSearch rejects',
      fn: async function debouncedSearchRejects(): Promise<void> {
        /**
         View recorder receiving the status line and warning.
         */
        const view = makeView();
        /**
         API whose debounced search rejects like a network failure.
         */
        const api: PagefindSearchApi = {
          debouncedSearch: function rejects(): Promise<DebouncedPagefindResponse> {
            return Promise.reject(new Error('network down',),);
          },
        };
        /**
         Executor under test.
         */
        const execute = createSearchExecutor({
          maxResults: MAX_RESULTS,
          debounceMs: DEBOUNCE_MS,
          noResultsLine: NO_RESULTS_LINE,
          failedLine: FAILED_LINE,
          loadApi: function loadApi(): Promise<PagefindSearchApi> {
            return Promise.resolve(api,);
          },
          loadResultData: function loadResultData(): Promise<readonly PagefindResultData[]> {
            return Promise.resolve([],);
          },
          ...view,
        },);
        /**
         Rejection reason, absent when the executor handled the failure.
         */
        const caught = await (async function runSearch(): Promise<unknown> {
          try {
            await execute('design',);
            return undefined;
          }
          catch (error) {
            return error;
          }
        })();

        expect(caught,).toBeUndefined();
        expect(view.events.filter(function isStatus(event,) {
          return event.startsWith('status:',);
        },),).toEqual([`status:${FAILED_LINE}`,],);
        expect(view.events.some(function isWarn(event,) {
          return event.startsWith('warn:',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'does not let an older query result overwrite a newer query result',
      fn: async function olderResultDoesNotOverwrite(): Promise<void> {
        /**
         View recorder receiving render events.
         */
        const view = makeView();
        /**
         Pending response of the older query.
         */
        const oldResponse = Promise.withResolvers<DebouncedPagefindResponse>();
        /**
         Pending response of the newer query.
         */
        const newResponse = Promise.withResolvers<DebouncedPagefindResponse>();
        /**
         Pending metadata of the older query's result.
         */
        const oldData = Promise.withResolvers<PagefindResultData>();
        /**
         Pending metadata of the newer query's result.
         */
        const newData = Promise.withResolvers<PagefindResultData>();
        /**
         Resolves when the executor requests the older result's data.
         */
        const oldDataRequested = Promise.withResolvers<void>();
        /**
         Resolves when the executor requests the newer result's data.
         */
        const newDataRequested = Promise.withResolvers<void>();
        /**
         API answering each query with its own pending response and result.
         */
        const api: PagefindSearchApi = {
          debouncedSearch: function search(query: string,): Promise<DebouncedPagefindResponse> {
            if (query === 'old')
              return oldResponse.promise;
            return newResponse.promise;
          },
        };
        /**
         Executor under test.
         */
        const execute = createSearchExecutor({
          maxResults: MAX_RESULTS,
          debounceMs: DEBOUNCE_MS,
          noResultsLine: NO_RESULTS_LINE,
          failedLine: FAILED_LINE,
          loadApi: function loadApi(): Promise<PagefindSearchApi> {
            return Promise.resolve(api,);
          },
          loadResultData: function loadResultData(results,) {
            const [first,] = results;
            if (first === undefined)
              return Promise.resolve([],);
            if (first.id === 'old')
              oldDataRequested.resolve();
            else
              newDataRequested.resolve();
            return first.data()
              .then(function one(data,) {
                return [data,];
              },);
          },
          ...view,
        },);
        /**
         Older query's in-flight execution.
         */
        const oldRun = execute('old',);
        await Promise.resolve(oldResponse,);
        oldResponse.resolve({
          results: [{
            id: 'old',
            data: function oldResult(): Promise<PagefindResultData> {
              return oldData.promise;
            },
          },],
        },);
        await oldDataRequested.promise;
        /**
         Newer query's in-flight execution.
         */
        const newRun = execute('new',);
        await Promise.resolve(newResponse,);
        newResponse.resolve({
          results: [{
            id: 'new',
            data: function newResult(): Promise<PagefindResultData> {
              return newData.promise;
            },
          },],
        },);
        await newDataRequested.promise;
        newData.resolve(resultData('new',),);
        await newRun;
        oldData.resolve(resultData('old',),);
        await oldRun;

        expect(view.events,).toEqual(['render:new',],);
      },
    },),
  ],
},);
