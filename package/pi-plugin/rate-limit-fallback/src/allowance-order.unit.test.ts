/**
 Members are ordered by when their unused allowance is lost, with a failed quota read falling back to
 today's order and logging it.
 @module
 */

import { setImmediate, } from 'node:timers/promises';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import extension, { ALLOWANCE_QUOTA_REFRESH_MS, } from '../dist/final/node/index.mjs';
import {
  DOCUMENTED_COVERED_MODEL_LABEL,
  DOCUMENTED_DAILY_FREE_ENERGY,
  OTHER_MODEL_LABEL,
  neuralwattQuotaResponse,
  neuralwattQuotaWithoutDailyFreeEnergy,
  openCodeGoUsageResponse,
} from './allowance-quota-fixture.ts';
import { labelOf, WRITER_TARGETS, } from './member-order-fixture.ts';
import {
  collect,
  fixture,
  immediate,
  poolModel,
  TRANSCRIPT,
} from './stand-in-pi-fixture.ts';
import { syntheticWeeklyWindow, } from './synthetic-quota-fixture.ts';

/**
 Owner's measured Synthetic weekly body on 2026-12-19: `percentRemaining` 99.98 and
 `nextRegenPercent` 2, so the next tick would overflow the full balance.
 */
const SYNTHETIC_NEAR_FULL_PERCENT = 99.98;
const SYNTHETIC_NEXT_TICK_PERCENT = 2;

/**
 A share clearly below the full mark, so the next tick is not lost.
 */
const SYNTHETIC_BELOW_FULL_PERCENT = 50;

/**
 Hour in milliseconds, used to set distinct future loss times.
 */
const HOUR_MS = 3_600_000;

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
 Stand-in quota transport answering every provider's endpoint with the given clauses.

 @param clauses - URL fragment to response body

 @param reads - optional per-provider read counter

 @returns fetch transport for the fixture

 @example
 ```ts
 fetchQuotaByUrl({ '/v2/quotas': () => syntheticWeeklyWindow({ percentRemaining: 50, nextRegenAt: '2030-01-01T00:00:00Z' }) });
 ```
 */
function fetchQuotaByUrl(
  clauses: Readonly<Record<string, () => Response>>,
  reads?: Record<string, number>,
): typeof globalThis.fetch {
  return async function answer(input,) {
    const url = quotaUrl(input,);
    for (const [fragment, body,] of Object.entries(clauses,)) {
      if (url.includes(fragment,)) {
        if (reads !== undefined)
          reads[fragment] = (reads[fragment] ?? 0) + 1;
        return body();
      }
    }
    return new Response(null, { status: 503, },);
  };
}

/**
 Read a successful response from the provider the pool asked first.

 @param body - quota answer clauses

 @returns first called member label and its answer

 @example
 ```ts
 const first = await firstAskedBy(fetchQuotaByUrl({ ... }));
 ```
 */
async function firstAskedBy(body: Readonly<Record<string, () => Response>>,): Promise<{
  readonly first: string;
  readonly calls: number;
}> {
  const { provider, calls, options, } = await fixture({
    extension,
    fetchQuota: fetchQuotaByUrl(body,),
    play({ model, }) { return immediate({ model, },); },
  },);
  const model = poolModel({ provider, id: 'writer-pool', },);
  await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
  return {
    first: labelOf(calls[0]?.model ?? { provider: '', id: '', },),
    calls: calls.length,
  };
}

await describe({
  name: 'allowance expiry order',
  // Clock stubs and console capture share process state.
  concurrency: 1,
  children: [
    it({
      name: 'asks Synthetic first while its weekly balance is full enough to lose the next tick',
      fn: async function syntheticFull() {
        const lossAt = Date.now() + HOUR_MS;
        const result = await firstAskedBy({
          '/v2/quotas': function synthetic() {
            return syntheticWeeklyWindow({
              percentRemaining: SYNTHETIC_NEAR_FULL_PERCENT,
              nextRegenPercent: SYNTHETIC_NEXT_TICK_PERCENT,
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
        },);
        expect(result.first,).toBe(labelOf(WRITER_TARGETS[1],),);
        expect(result.calls,).toBe(1,);
      },
    },),
    it({
      name: 'keeps today\'s order while Synthetic is below the line that would lose its next tick',
      fn: async function syntheticBelow() {
        const lossAt = Date.now() + HOUR_MS;
        const result = await firstAskedBy({
          '/v2/quotas': function synthetic() {
            return syntheticWeeklyWindow({
              percentRemaining: SYNTHETIC_BELOW_FULL_PERCENT,
              nextRegenPercent: SYNTHETIC_NEXT_TICK_PERCENT,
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
        },);
        expect(result.first,).toBe(labelOf(WRITER_TARGETS[0],),);
      },
    },),
    it({
      name: 'asks NeuralWatt first while its daily free energy remains',
      fn: async function neuralwattFreeEnergy() {
        const lossAt = Date.now() + HOUR_MS;
        const result = await firstAskedBy({
          '/v2/quotas': function synthetic() {
            return syntheticWeeklyWindow({
              percentRemaining: SYNTHETIC_BELOW_FULL_PERCENT,
              nextRegenPercent: SYNTHETIC_NEXT_TICK_PERCENT,
              nextRegenAt: new Date(lossAt,).toISOString(),
            },);
          },
          '/inference/go/v1/usage': function openCode() {
            return openCodeGoUsageResponse({
              monthlyPercent: 100,
              monthlyResetsAt: lossAt,
            },);
          },
          '/v1/quota': function neuralWatt() {
            return neuralwattQuotaResponse({
              remainingKwh: DOCUMENTED_DAILY_FREE_ENERGY.kwhRemaining,
              resetAt: Date.now() + HOUR_MS,
              modelLabels: [DOCUMENTED_COVERED_MODEL_LABEL,],
            },);
          },
        },);
        expect(result.first,).toBe(labelOf(WRITER_TARGETS[3],),);
      },
    },),
    it({
      name: 'keeps today\'s order when NeuralWatt\'s covered labels name no member of the deepseek pool',
      fn: async function neuralwattUncovered() {
        const lossAt = Date.now() + HOUR_MS;
        const result = await firstAskedBy({
          '/v2/quotas': function synthetic() {
            return syntheticWeeklyWindow({
              percentRemaining: SYNTHETIC_BELOW_FULL_PERCENT,
              nextRegenPercent: SYNTHETIC_NEXT_TICK_PERCENT,
              nextRegenAt: new Date(lossAt,).toISOString(),
            },);
          },
          '/inference/go/v1/usage': function openCode() {
            return openCodeGoUsageResponse({
              monthlyPercent: 100,
              monthlyResetsAt: lossAt,
            },);
          },
          '/v1/quota': function neuralWatt() {
            return neuralwattQuotaResponse({
              remainingKwh: DOCUMENTED_DAILY_FREE_ENERGY.kwhRemaining,
              resetAt: Date.now() + HOUR_MS,
              modelLabels: [OTHER_MODEL_LABEL,],
            },);
          },
        },);
        expect(result.first,).toBe(labelOf(WRITER_TARGETS[0],),);
      },
    },),
    it({
      name: 'asks OpenCode Go first when its monthly allowance is the next one lost',
      fn: async function openCodeLoss() {
        const lossAt = Date.now() + HOUR_MS;
        const result = await firstAskedBy({
          '/v2/quotas': function synthetic() {
            return syntheticWeeklyWindow({
              percentRemaining: SYNTHETIC_BELOW_FULL_PERCENT,
              nextRegenPercent: SYNTHETIC_NEXT_TICK_PERCENT,
              nextRegenAt: new Date(lossAt + HOUR_MS,).toISOString(),
            },);
          },
          '/inference/go/v1/usage': function openCode() {
            return openCodeGoUsageResponse({
              monthlyPercent: 50,
              monthlyResetsAt: lossAt,
            },);
          },
          '/v1/quota': function neuralWatt() { return neuralwattQuotaWithoutDailyFreeEnergy(); },
        },);
        expect(result.first,).toBe(labelOf(WRITER_TARGETS[2],),);
      },
    },),
    it({
      name: 'keeps the failed member\'s place in today\'s order and logs while another has a loss',
      fn: async function quotaFailure(ctx,) {
        const warn = ctx.sinon.stub(console, 'warn',);
        const lossAt = Date.now() + HOUR_MS;
        const result = await firstAskedBy({
          '/v2/quotas': function synthetic() {
            return syntheticWeeklyWindow({
              percentRemaining: SYNTHETIC_NEAR_FULL_PERCENT,
              nextRegenPercent: SYNTHETIC_NEXT_TICK_PERCENT,
              nextRegenAt: new Date(lossAt,).toISOString(),
            },);
          },
          '/inference/go/v1/usage': function openCode() {
            return new Response(null, { status: 503, },);
          },
          '/v1/quota': function neuralWatt() { return neuralwattQuotaWithoutDailyFreeEnergy(); },
        },);
        expect(result.first,).toBe(labelOf(WRITER_TARGETS[1],),);
        const logged = warn.getCalls()
          .map(function firstArgument(call,) { return String(call.args.at(0,),); },)
          .filter(function isAllowanceFailure(line,) { return line.includes('quota read failed',); });
        expect(logged.some(function namesOpenCode(line,) {
          return line.includes(labelOf(WRITER_TARGETS[2],),);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'falls back to today\'s order and logs when every quota read fails',
      fn: async function allQuotaReadsFail(ctx,) {
        const warn = ctx.sinon.stub(console, 'warn',);
        const result = await firstAskedBy({
          '/v2/quotas': function synthetic() { return new Response(null, { status: 503, },); },
          '/inference/go/v1/usage': function openCode() { return new Response(null, { status: 503, },); },
          '/v1/quota': function neuralWatt() { return new Response(null, { status: 503, },); },
        },);
        expect(result.first,).toBe(labelOf(WRITER_TARGETS[0],),);
        const logged = warn.getCalls()
          .flatMap(function linesOf(call,) { return String(call.args.at(0,),)
            .split('\n',); },)
          .filter(function isAllowanceFailure(line,) { return line.includes('quota read failed',); });
        expect(logged,).toHaveLength(3,);
      },
    },),
    it({
      name: `re-reads every provider quota only after ${ALLOWANCE_QUOTA_REFRESH_MS} ms`,
      fn: async function boundedInterval(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const reads: Record<string, number> = {};
        const { provider, options, } = await fixture({
          extension,
          fetchQuota: fetchQuotaByUrl({
            '/v2/quotas': function synthetic() {
              return syntheticWeeklyWindow({
                percentRemaining: SYNTHETIC_BELOW_FULL_PERCENT,
                nextRegenPercent: SYNTHETIC_NEXT_TICK_PERCENT,
                nextRegenAt: new Date(clock.now + HOUR_MS,).toISOString(),
              },);
            },
            '/inference/go/v1/usage': function openCode() {
              return openCodeGoUsageResponse({
                monthlyPercent: 100,
                monthlyResetsAt: clock.now + HOUR_MS,
              },);
            },
            '/v1/quota': function neuralWatt() { return neuralwattQuotaWithoutDailyFreeEnergy(); },
          }, reads,),
          play({ model, }) { return immediate({ model, },); },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        const afterFirst = { ...reads, };
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(reads,).toEqual(afterFirst,);
        clock.now += ALLOWANCE_QUOTA_REFRESH_MS;
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(reads,).toEqual({
          '/v2/quotas': (afterFirst['/v2/quotas'] ?? 0) + 1,
          '/inference/go/v1/usage': (afterFirst['/inference/go/v1/usage'] ?? 0) + 1,
          '/v1/quota': (afterFirst['/v1/quota'] ?? 0) + 1,
        },);
      },
    },),
    it({
      name: 'serialises a pending allowance read across concurrent requests',
      fn: async function sharedPendingRead() {
        const lossAt = Date.now() + HOUR_MS;
        const gate = Promise.withResolvers<Response>();
        const reads = { count: 0, };
        const { provider, options, } = await fixture({
          extension,
          async fetchQuota(input,) {
            if (quotaUrl(input,).includes('/v2/quotas',)) {
              reads.count += 1;
              return await gate.promise;
            }
            if (quotaUrl(input,).includes('/inference/go/v1/usage',)) {
              return openCodeGoUsageResponse({
                monthlyPercent: 100,
                monthlyResetsAt: lossAt,
              },);
            }
            return neuralwattQuotaWithoutDailyFreeEnergy();
          },
          play({ model, }) { return immediate({ model, },); },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const first = collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        const second = collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        await setImmediate();
        gate.resolve(syntheticWeeklyWindow({
          percentRemaining: SYNTHETIC_NEAR_FULL_PERCENT,
          nextRegenPercent: SYNTHETIC_NEXT_TICK_PERCENT,
          nextRegenAt: new Date(lossAt,).toISOString(),
        },),);
        const [one, two,] = await Promise.all([first, second,],);
        expect(reads.count,).toBe(1,);
        expect(one.result.provider,).toBe(WRITER_TARGETS[1].provider,);
        expect(two.result.provider,).toBe(WRITER_TARGETS[1].provider,);
      },
    },),
  ],
},);
