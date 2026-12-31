/**
 Ember is the last model both virtual pools ask, through Vercel AI Gateway and then through OpenRouter, after
 every other member has refused, whatever the refusal was, and stays last under every allowance-expiry order.
 @module
 */

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import {
  OPENROUTER_EMBER_MODEL,
  VERCEL_AI_GATEWAY_EMBER_MODEL,
} from '@monochromatic-dev/pi-shared-model-pool/ts';
import extension from '../dist/final/node/index.mjs';
import {
  DOCUMENTED_COVERED_MODEL_LABEL,
  DOCUMENTED_DAILY_FREE_ENERGY,
  neuralwattQuotaResponse,
  neuralwattQuotaWithoutDailyFreeEnergy,
  openCodeGoUsageResponse,
} from './allowance-quota-fixture.ts';
import { emberModelsFromPiCatalog, } from './ember-model-fixture.ts';
import { labelOf, WRITER_TARGETS, } from './member-order-fixture.ts';
import {
  collect,
  fixture,
  immediate,
  PHYSICAL_MODELS,
  poolModel,
  rateLimitRefusal,
  TRANSCRIPT,
} from './stand-in-pi-fixture.ts';
import { syntheticWeeklyWindow, } from './synthetic-quota-fixture.ts';

/**
 Pi's catalog records for Ember by each route, read at run time so no window or price is typed here.
 */
const [VERCEL_EMBER, OPENROUTER_EMBER,] = emberModelsFromPiCatalog();

/**
 Ember's routes in the order the pool asks them, as labels.
 */
const EMBER_LABELS = [
  labelOf(VERCEL_AI_GATEWAY_EMBER_MODEL,),
  labelOf(OPENROUTER_EMBER_MODEL,),
];

/**
 Every stand-in member including Ember, which old suites leave unregistered so they keep their own order.
 */
const MODELS_WITH_EMBER = [
  ...PHYSICAL_MODELS,
  VERCEL_EMBER,
  OPENROUTER_EMBER,
];

/**
 Hour in milliseconds, used to set distinct future loss times.
 */
const HOUR_MS = 3_600_000;

/**
 The plan members before Ember, in today's order, as labels.
 */
const PLAN_LABELS = WRITER_TARGETS.map(function labelOfTarget(target,) {
  return labelOf(target,);
},);

/**
 Read the URL from each fetch input form without stringifying an arbitrary object.

 @param input - quota fetch destination in the fixture

 @returns URL string to compare
 */
function quotaUrl(input: Parameters<typeof globalThis.fetch>[0],): string {
  if ((typeof input) === 'string')
    return input;
  if (input instanceof URL)
    return input.href;
  return input.url;
}

/**
 Stand-in quota transport answering every provider's endpoint with no allowance at risk.

 @returns fetch transport for the fixture

 @example
 ```ts
 fetchQuota: fetchQuotaNoLoss();
 ```
 */
function fetchQuotaNoLoss(): typeof globalThis.fetch {
  const lossAt = Date.now() + HOUR_MS;
  const clauses: Readonly<Record<string, () => Response>> = {
    '/v2/quotas': function synthetic() {
      return syntheticWeeklyWindow({
        percentRemaining: 50,
        nextRegenPercent: 2,
        nextRegenAt: new Date(lossAt,).toISOString(),
      },);
    },
    '/inference/go/v1/usage': function openCode() {
      return openCodeGoUsageResponse({
        monthlyPercent: 100,
        monthlyResetsAt: lossAt,
      },);
    },
    '/v1/quota': function neuralWatt() { return neuralwattQuotaWithoutDailyFreeEnergy(); },
  };
  return async function answer(input,) {
    const url = quotaUrl(input,);
    for (const [fragment, body,] of Object.entries(clauses,)) {
      if (url.includes(fragment,))
        return body();
    }
    return new Response(null, { status: 503, },);
  };
}

/**
 Collect every member each request asks when all members refuse with a 429.

 @param fetchQuota - quota transport for the fixture

 @returns member labels in the order the pool asked them

 @example
 ```ts
 const order = await askedOrderWhenAllRefuse({ fetchQuota: fetchQuotaNoLoss() });
 ```
 */
async function askedOrderWhenAllRefuse({
  fetchQuota,
}: {
  readonly fetchQuota: typeof globalThis.fetch;
},): Promise<readonly string[]> {
  const { provider, calls, options, } = await fixture({
    extension,
    models: MODELS_WITH_EMBER,
    fetchQuota,
    play({ model, }) { return immediate({ model, errorMessage: rateLimitRefusal({ model, },), },); },
  },);
  const model = poolModel({ provider, id: 'writer-pool', },);
  await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
  return calls.map(function labelOfCall(call,) {
    return labelOf(call.model,);
  },);
}

await describe({
  name: 'Ember is the last member',
  children: [
    it({
      name: 'answers through Vercel after every plan member has refused',
      fn: async function emberAnswers() {
        const { provider, calls, options, } = await fixture({
          extension,
          models: MODELS_WITH_EMBER,
          fetchQuota: fetchQuotaNoLoss(),
          play({ model, }) {
            return labelOf(model,) === labelOf(VERCEL_EMBER,)
              ? immediate({ model, },)
              : immediate({ model, errorMessage: rateLimitRefusal({ model, },), },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          ...PLAN_LABELS,
          labelOf(VERCEL_AI_GATEWAY_EMBER_MODEL,),
        ],);
        expect(result.provider,).toBe(VERCEL_EMBER.provider,);
        expect(result.model,).toBe(VERCEL_EMBER.id,);
        expect(result.stopReason,).toBe('stop',);
      },
    },),
    it({
      name: 'answers through OpenRouter when Vercel has refused too',
      fn: async function openRouterAnswers() {
        const { provider, calls, options, } = await fixture({
          extension,
          models: MODELS_WITH_EMBER,
          fetchQuota: fetchQuotaNoLoss(),
          play({ model, }) {
            return labelOf(model,) === labelOf(OPENROUTER_EMBER,)
              ? immediate({ model, },)
              : immediate({ model, errorMessage: rateLimitRefusal({ model, },), },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([
          ...PLAN_LABELS,
          ...EMBER_LABELS,
        ],);
        expect(result.provider,).toBe(OPENROUTER_EMBER.provider,);
        expect(result.model,).toBe(OPENROUTER_EMBER.id,);
        expect(result.stopReason,).toBe('stop',);
      },
    },),
    it({
      name: 'is never asked while an earlier member answers',
      fn: async function earlierAnswers() {
        const { provider, calls, options, } = await fixture({
          extension,
          models: MODELS_WITH_EMBER,
          fetchQuota: fetchQuotaNoLoss(),
          play({ model, }) { return immediate({ model, },); },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([PLAN_LABELS[0],],);
        expect(result.provider,).toBe(WRITER_TARGETS[0].provider,);
      },
    },),
    it({
      name: 'stays last while Synthetic is full and first by expiry',
      fn: async function syntheticExpiryOrder() {
        const lossAt = Date.now() + HOUR_MS;
        const order = await askedOrderWhenAllRefuse({
          fetchQuota: async function answer(input,) {
            const url = quotaUrl(input,);
            if (url.includes('/v2/quotas',)) {
              return syntheticWeeklyWindow({
                percentRemaining: 99.98,
                nextRegenPercent: 2,
                nextRegenAt: new Date(lossAt,).toISOString(),
              },);
            }
            if (url.includes('/inference/go/v1/usage',)) {
              return openCodeGoUsageResponse({
                monthlyPercent: 100,
                monthlyResetsAt: lossAt,
              },);
            }
            return neuralwattQuotaWithoutDailyFreeEnergy();
          },
        },);
        expect(order,).toEqual([
          labelOf(WRITER_TARGETS[1],),
          labelOf(WRITER_TARGETS[0],),
          labelOf(WRITER_TARGETS[2],),
          labelOf(WRITER_TARGETS[3],),
          ...EMBER_LABELS,
        ],);
      },
    },),
    it({
      name: 'stays last while NeuralWatt free energy is first by expiry',
      fn: async function neuralwattExpiryOrder() {
        const lossAt = Date.now() + HOUR_MS;
        const order = await askedOrderWhenAllRefuse({
          fetchQuota: async function answer(input,) {
            const url = quotaUrl(input,);
            if (url.includes('/v2/quotas',)) {
              return syntheticWeeklyWindow({
                percentRemaining: 50,
                nextRegenPercent: 2,
                nextRegenAt: new Date(lossAt,).toISOString(),
              },);
            }
            if (url.includes('/inference/go/v1/usage',)) {
              return openCodeGoUsageResponse({
                monthlyPercent: 100,
                monthlyResetsAt: lossAt,
              },);
            }
            return neuralwattQuotaResponse({
              remainingKwh: DOCUMENTED_DAILY_FREE_ENERGY.kwhRemaining,
              resetAt: Date.now() + HOUR_MS,
              modelLabels: [DOCUMENTED_COVERED_MODEL_LABEL,],
            },);
          },
        },);
        expect(order,).toEqual([
          labelOf(WRITER_TARGETS[3],),
          labelOf(WRITER_TARGETS[0],),
          labelOf(WRITER_TARGETS[1],),
          labelOf(WRITER_TARGETS[2],),
          ...EMBER_LABELS,
        ],);
      },
    },),
  ],
},);
