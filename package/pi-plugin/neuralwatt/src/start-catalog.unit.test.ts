/**
 Tests for the catalog a start serves: the live listing read before Pi resolves a
 model, and the recording the build wrote as its fallback.

 Every transport here is a stand-in handed to the module; no suite opens a
 connection.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  NEURALWATT_LISTING_URL,
  NeuralWattListingError,
  type NeuralWattListingEntry,
  type NeuralWattListingResponse,
} from '@monochromatic-dev/agent-harness-shared-neuralwatt-listing/ts';
import type {
  Logger,
} from '@monochromatic-dev/logger-core/ts';
import {
  readStartCatalog,
  recordingCatalog,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Discards one log message.
 */
function discardLogMessage(): void {}

/**
 Logger every case runs under, silent so a suite's output stays its own.

 @returns a logger discarding every message
 */
function fixtureLogger(): Logger {
  return {
    debug: discardLogMessage,
    error: discardLogMessage,
    fatal: discardLogMessage,
    flush: function flush(): Promise<void> {
      return Promise.resolve();
    },
    info: discardLogMessage,
    trace: discardLogMessage,
    warn: discardLogMessage,
  };
}

/**
 Listing entry a stand-in transport answers with.

 @param id - model id the entry carries

 @returns a serviceable non-reasoning listing entry carrying limits
 */
function listingEntry(id: string,): NeuralWattListingEntry {
  return {
    id,
    metadata: {
      display_name: id,
      capabilities: { vision: false, reasoning: false, },
      limits: { max_context_length: 1_000, max_output_tokens: 100, },
    },
  };
}

/**
 Transport answering with one OK listing body.

 @param data - members the listing's `data` array carries

 @returns a fetcher the tests hand to the module
 */
function listingTransport(data: readonly unknown[],) {
  return async function fetcher(): Promise<NeuralWattListingResponse> {
    return {
      ok: true,
      status: 200,
      json: async () => ({ data, }),
    };
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region Live listing

    describe({
      name: readStartCatalog.name,
      children: [
        it({
          name: 'serves the live listing when it answers with a serviceable model',
          fn: async () => {
            const catalog = await readStartCatalog({
              logger: fixtureLogger(),
              fetcher: listingTransport([listingEntry('live-model',),],),
            },);
            expect(catalog.served,).toBe('live-listing',);
            expect(catalog.fallback,).toBe(undefined,);
            expect(catalog.models.map(function idOf(model) {
              return model.id;
            },),).toEqual(['live-model',],);
          },
        }),
        it({
          name: 'collects every serviceable model from one answer, in endpoint order',
          fn: async () => {
            const catalog = await readStartCatalog({
              logger: fixtureLogger(),
              fetcher: listingTransport([
                listingEntry('first',),
                listingEntry('second',),
              ],),
            },);
            expect(catalog.models.map(function idOf(model) {
              return model.id;
            },),).toEqual(['first', 'second',],);
          },
        }),
        it({
          name: 'sizes a live model from the listing rather than from the recording',
          fn: async () => {
            const catalog = await readStartCatalog({
              logger: fixtureLogger(),
              fetcher: listingTransport([listingEntry('live-model',),],),
            },);
            const [model] = catalog.models;
            expect(model?.contextWindow,).toBe(1_000,);
            expect(model?.maxTokens,).toBe(100,);
          },
        }),
        it({
          name: 'calls the transport once, for the listing endpoint',
          fn: async () => {
            /**
             Endpoints the stand-in transport was asked for, in order.
             */
            const calls: string[] = [];
            const catalog = await readStartCatalog({
              logger: fixtureLogger(),
              fetcher: function fetcher(options) {
                calls.push(options.url,);
                return Promise.resolve({
                  ok: true,
                  status: 200,
                  json: async () => ({ data: [listingEntry('live-model',),], }),
                },);
              },
            },);
            expect(catalog.served,).toBe('live-listing',);
            expect(calls,).toEqual([NEURALWATT_LISTING_URL,],);
          },
        }),
      ],
    }),

    //endregion Live listing

    //region Fallbacks

    describe({
      name: 'fallback to the generated recording',
      children: [
        it({
          name: 'serves the recording and names the failure when the transport throws',
          fn: async () => {
            const catalog = await readStartCatalog({
              logger: fixtureLogger(),
              fetcher: async () => {
                throw new Error('connection refused',);
              },
            },);
            expect(catalog.served,).toBe('generated-recording',);
            expect(catalog.models,).toEqual(recordingCatalog(),);
            expect(catalog.fallback?.reason,).toBe('failed',);
            expect(catalog.fallback?.message,).toContain('the live listing read failed',);
            expect(catalog.fallback?.message,).toContain('connection refused',);
            expect(catalog.fallback?.message,).toContain('the catalog generated at build serves this start',);
          },
        }),
        it({
          name: 'names the bound when the read times out',
          fn: async () => {
            const catalog = await readStartCatalog({
              logger: fixtureLogger(),
              timeoutMs: 5,
              fetcher: async ({ signal, }) => new Promise(function neverAnswers(_resolve, reject) {
                signal.addEventListener(
                  'abort',
                  function onAbort() {
                    reject(new DOMException('The operation was aborted due to timeout', 'TimeoutError',),);
                  },
                  { once: true, },
                );
              }),
            },);
            expect(catalog.served,).toBe('generated-recording',);
            expect(catalog.fallback?.reason,).toBe('timed-out',);
            expect(catalog.fallback?.message,).toContain('timed out after 5 ms',);
          },
        }),
        it({
          name: 'serves the recording when the live listing maps to no serviceable model',
          fn: async () => {
            const catalog = await readStartCatalog({
              logger: fixtureLogger(),
              fetcher: listingTransport([{ metadata: {}, }, { id: 5, },],),
            },);
            expect(catalog.served,).toBe('generated-recording',);
            expect(catalog.models,).toEqual(recordingCatalog(),);
            expect(catalog.fallback?.reason,).toBe('empty',);
            expect(catalog.fallback?.message,).toContain('mapped to no serviceable model',);
          },
        }),
        it({
          name: 'serves the recording when the endpoint answers non-OK',
          fn: async () => {
            const catalog = await readStartCatalog({
              logger: fixtureLogger(),
              fetcher: async () => ({
                ok: false,
                status: 503,
                json: async () => ({}),
              }),
            },);
            expect(catalog.served,).toBe('generated-recording',);
            expect(catalog.fallback?.reason,).toBe('failed',);
            expect(catalog.fallback?.message,).toContain('HTTP 503',);
          },
        }),
        it({
          name: 'keeps the one line on one line when the caught message carries newlines',
          fn: async () => {
            const catalog = await readStartCatalog({
              logger: fixtureLogger(),
              fetcher: async () => {
                throw new NeuralWattListingError('first line\nsecond line',);
              },
            },);
            const message = catalog.fallback?.message ?? '';
            expect(message,).not.toContain('\n',);
            expect(message,).toContain('first line second line',);
          },
        }),
        it({
          name: 'projects the recording once, naming each model id once, every model sized above zero',
          fn: async () => {
            const models = recordingCatalog();
            expect(models.length,).toBeGreaterThan(0,);
            expect(new Set(models.map(function idOf(model) {
              return model.id;
            },),).size,).toBe(models.length,);
            for (const model of models) {
              expect(model.contextWindow,).toBeGreaterThan(0,);
              expect(model.maxTokens,).toBeGreaterThan(0,);
            }
          },
        }),
      ],
    }),

    //endregion Fallbacks
  ],
},);
