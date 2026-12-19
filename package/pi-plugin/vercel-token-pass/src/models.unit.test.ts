/**
 Tests for the load-time Vercel Token Pass catalog projection.

 The golden comparison reads Pi's installed built-in
 `vercel-ai-gateway` provider and its exported catalog,
 so a row the built-in provider carries must arrive unchanged except for its
 provider id, and a featured id the catalog lacks must produce a loud warning
 rather than a silent drop.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type {
  Logger,
} from '@monochromatic-dev/logger-core/ts';
import {
  vercelAIGatewayProvider,
} from '@earendil-works/pi-ai/providers/vercel-ai-gateway';
import {
  VERCEL_AI_GATEWAY_MODELS,
} from '@earendil-works/pi-ai/providers/vercel-ai-gateway.models';
import {
  loadVercelTokenPassModels,
  VERCEL_TOKEN_PASS_API,
  VERCEL_TOKEN_PASS_BASE_URL,
  VERCEL_TOKEN_PASS_FEATURED_MODEL_IDS,
  VERCEL_TOKEN_PASS_PROVIDER_ID,
  type VercelAiGatewayCatalog,
  type VercelAiGatewayModelRow,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 One captured log record.
 */
type LogRecord = {
  readonly level: string;
  readonly message: string;
};

/**
 Logger capturing every message, so tests read what the loader reported.

 @returns the logger and the records it captured
 */
function capturingLogger(): {
  readonly logger: Logger;
  readonly records: LogRecord[];
} {
  /**
   Records the logger captured, in order.
   */
  const records: LogRecord[] = [];
  /**
   Capturing implementation of the logger shape.
   */
  function capture(level: string, message: string,): void {
    records.push({
      level,
      message,
    },);
  }
  return {
    logger: {
      debug: function debug(message: string,): void {
        capture('debug', message,);
      },
      error: function error(message: string,): void {
        capture('error', message,);
      },
      fatal: function fatal(message: string,): void {
        capture('fatal', message,);
      },
      flush: function flush(): Promise<void> {
        return Promise.resolve();
      },
      info: function info(message: string,): void {
        capture('info', message,);
      },
      trace: function trace(message: string,): void {
        capture('trace', message,);
      },
      warn: function warn(message: string,): void {
        capture('warn', message,);
      },
    },
    records,
  };
}

/**
 Built-in Vercel AI Gateway rows keyed by model id, read from the installed
 provider factory.

 @returns built-in rows keyed by id
 */
function builtinRowsById(): Map<string, VercelAiGatewayModelRow> {
  /**
   Provider factory of the installed Pi release.
   */
  const builtinProvider = vercelAIGatewayProvider();
  /**
   Rows the built-in provider lists.
   */
  const rows = new Map<string, VercelAiGatewayModelRow>();
  for (const row of builtinProvider.getModels())
    rows.set(
      row.id,
      row,
    );
  return rows;
}

//endregion Fixtures

//region Load-time projection

await describe({
  name: loadVercelTokenPassModels.name,
  children: [
    it({
      name: 'copies every featured row Pi carries value for value, changing only provider',
      fn: async () => {
        /**
         Built-in provider object the rows are compared with.
         */
        const builtinProvider = vercelAIGatewayProvider();
        /**
         Built-in rows keyed by id.
         */
        const builtinRows = builtinRowsById();
        /**
         Capturing logger for the load under test.
         */
        const { logger, } = capturingLogger();
        /**
         Projected rows for the whole featured list.
         */
        const models = loadVercelTokenPassModels({ logger, },);
        /**
         Featured ids the installed built-in catalog carries.
         */
        const expectedIds = VERCEL_TOKEN_PASS_FEATURED_MODEL_IDS
          .filter(function present(id,) {
            return builtinRows.has(id,);
          },);
        expect(models.map(function toId(model,) {
          return model.id;
        },),)
          .toEqual([...expectedIds,],);
        for (const model of models) {
          /**
           Built-in row for this id.
           */
          const source = builtinRows.get(model.id,);
          if (source === undefined)
            throw new Error(`built-in row "${model.id}" disappeared during the test`,);
          expect(model,)
            .toEqual({
              ...source,
              provider: VERCEL_TOKEN_PASS_PROVIDER_ID,
            },);
          expect(Object.keys(model,)
            .toSorted(),)
            .toEqual(Object.keys(source,)
              .toSorted());
          expect(model.provider,)
            .toBe(VERCEL_TOKEN_PASS_PROVIDER_ID);
        }
        expect(models.length,)
          .toBeGreaterThan(0);
        expect(builtinProvider.baseUrl,)
          .toBe(VERCEL_TOKEN_PASS_BASE_URL);
        for (const model of models) {
          expect(model.api,)
            .toBe(VERCEL_TOKEN_PASS_API);
          expect(model.baseUrl,)
            .toBe(VERCEL_TOKEN_PASS_BASE_URL);
        }
      },
    },),
    it({
      name: 'warns once for every featured id the installed catalog lacks',
      fn: async () => {
        /**
         Built-in rows keyed by id.
         */
        const builtinRows = builtinRowsById();
        /**
         Capturing logger for the real-catalog load.
         */
        const { logger, records, } = capturingLogger();
        /**
         Projected rows loaded from the real installed catalog.
         */
        loadVercelTokenPassModels({ logger, },);
        /**
         Featured ids the installed catalog lacks.
         */
        const missingIds = VERCEL_TOKEN_PASS_FEATURED_MODEL_IDS
          .filter(function absent(id,) {
            return !builtinRows.has(id,);
          },);
        /**
         Warning records the load emitted.
         */
        const warnings = records.filter(function isWarning(record,) {
          return record.level === 'warn';
        },);
        expect(warnings,).toHaveLength(missingIds.length,);
        for (const id of missingIds)
          expect(warnings.some(function names(record,) {
            return record.message.includes(id,);
          },),)
            .toBe(true,);
      },
    },),
    it({
      name: 'warns loudly for an injected catalog missing a present featured id and lists no row for it',
      fn: async () => {
        /**
         Built-in rows keyed by id.
         */
        const builtinRows = builtinRowsById();
        /**
         A featured id the installed catalog carries.
         */
        const presentId = VERCEL_TOKEN_PASS_FEATURED_MODEL_IDS
          .find(function present(id,) {
            return builtinRows.has(id,);
          },);
        if (presentId === undefined)
          throw new Error('no featured id is present in the installed catalog',);
        /**
         Catalog missing that one featured id.
         */
        const catalogWithoutOne: VercelAiGatewayCatalog = Object.fromEntries(
          Object.entries(VERCEL_AI_GATEWAY_MODELS as VercelAiGatewayCatalog,)
            .filter(function keeps([key,],) {
              return key !== presentId;
            },),
        );
        /**
         Capturing logger for the injected catalog load.
         */
        const { logger, records, } = capturingLogger();
        /**
         Rows loaded from the catalog missing the id.
         */
        const models = loadVercelTokenPassModels({
          logger,
          catalog: catalogWithoutOne,
          featuredModelIds: [presentId,],
        },);
        expect(models,)
          .toEqual([],);
        /**
         Warning records the load emitted.
         */
        const warnings = records.filter(function isWarning(record,) {
          return record.level === 'warn';
        },);
        expect(warnings,).toHaveLength(1,);
        expect(warnings[0]?.message,)
          .toContain(presentId,);
        expect(warnings[0]?.message,)
          .toContain('vercel-ai-gateway',);
      },
    },),
    it({
      name: 'emits no warning when every requested featured id is present',
      fn: async () => {
        /**
         Built-in rows keyed by id.
         */
        const builtinRows = builtinRowsById();
        /**
         A featured id the installed catalog carries.
         */
        const presentId = VERCEL_TOKEN_PASS_FEATURED_MODEL_IDS
          .find(function present(id,) {
            return builtinRows.has(id,);
          },);
        if (presentId === undefined)
          throw new Error('no featured id is present in the installed catalog',);
        /**
         Capturing logger for the present-id load.
         */
        const { logger, records, } = capturingLogger();
        /**
         Rows loaded for that single present id.
         */
        const models = loadVercelTokenPassModels({
          logger,
          featuredModelIds: [presentId,],
        },);
        expect(models.map(function toId(model,) {
          return model.id;
        },),)
          .toEqual([presentId,],);
        expect(records.filter(function isWarning(record,) {
          return record.level === 'warn';
        },),)
          .toEqual([],);
      },
    },),
  ],
},);

//endregion Load-time projection
