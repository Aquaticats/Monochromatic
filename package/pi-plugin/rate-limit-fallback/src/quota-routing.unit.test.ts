/**
 Exercises provider-supplied rate data, including the NeuralWatt overage exception.
 @module
 */

import { setImmediate, } from 'node:timers/promises';
import { syntheticWeeklyWindow, } from './synthetic-quota-fixture.ts';
import { createAssistantMessageEventStream, isRetryableAssistantError, lazyStream, } from '@earendil-works/pi-ai';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import extension, { headerReset, neuralWattEvidence, QUOTA_READ_INTERVAL_MS, } from '../dist/final/node/index.mjs';
import {
  assistant,
  collect,
  finish,
  fixture,
  immediate,
  MEMBER_KEY,
  PHYSICAL_MODELS,
  poolModel,
  rateLimitRefusal,
  RATE_LIMIT_STATUS,
  TRANSCRIPT,
} from './stand-in-pi-fixture.ts';
import { labelOf, REVIEWER_TARGETS, WRITER_TARGETS, } from './member-order-fixture.ts';

/**
 The recorded NeuralWatt overage refusal, verbatim: 795 characters including the adapter's own
 `429: ` prefix, recorded with its run folder and date in `doc/captures.md`.
 */
const OVERAGE_REFUSAL: string = `429: {"type":"rate_limit_error","code":"concurrent_budget_exceeded","message":"Concurrent limit reached for deepseek-ai/DeepSeek-V4.1-Flash: 6/6 slots in use. Wait for a request to complete and retry. Your subscription is in overage with auto-renew off, so pay-as-you-go limits apply until it renews. Turn auto-renew back on to restore your account level's limits: https://docs.neuralwatt.com/billing/account-levels#overage-with-auto-renew-off","retry_strategy":{"type":"concurrent_drain","suggested_initial_delay_s":1,"max_delay_s":30,"backoff":"exponential","backoff_base":2,"jitter":true},"retryable":true,"context":{"budget":6,"in_flight":6,"model":"deepseek-ai/DeepSeek-V4.1-Flash","limit_type":"concurrent","tpm_window_tokens":0,"tpm_limit":5242880,"floor":5,"burst":6,"burst_shed":false}}`;

/** Empty flex lane; a positive standard ceiling must not let it admit any requests. */
const NO_FLEX_REQUESTS = 0;

/** A quota window in the fixture clock, not a plugin cooldown. */
const WINDOW_MS = 60_000;

/** Header reset duration in seconds, matching the fixture clock window. */
const WINDOW_SECONDS = WINDOW_MS / 1_000;

/**
 Stand-in published flex ceiling for the NeuralWatt member; the real value is read from `/v1/rate_limits`
 in production, and 20 is chosen only to sit above the recorded overage cap.
 */
const PUBLISHED_CAP = 20;

/**
 Standard lane's own ceiling in the direct reading case, distinct from the flex ceiling so a reading of
 the wrong field shows.
 */
const STANDARD_LANE_CEILING = 7;

/** Concurrent slots the recorded overage refusal reports, `6/6 slots in use`. */
const OVERAGE_CAP = 6;

/**
 Reviewer's NeuralWatt member, the flex lane of the two NeuralWatt members the pools ask,
 with the full catalog record the stand-in registry returns.
 */
const NEURALWATT_FLEX = REVIEWER_TARGETS.at(-1,);
if (NEURALWATT_FLEX === undefined)
  throw new Error('Expected the reviewer pool to end with its NeuralWatt member',);

/**
 Delay the recorded overage refusal names in `retry_strategy.suggested_initial_delay_s`, one second.
 */
const RECORDED_DELAY_MS = 1_000;

/**
 Retry policy that leaves the pool no wait to take.

 The cases that read what a hold records are not about the wait: with no wait a request whose only
 member is held is answered by the pool's own failure, and the case finishes without holding the turn.
 The two cases that read the cap a refusal reports need the same, because the refusal they replay names
 a one-second hold of its own and the pool would otherwise wait it out before the case can read the cap.
 */
const NO_WAIT_SETTINGS = { retry: { maxAgentDelayMs: 0, }, } as const;

/**
 Seconds a well-formed compound reset names, `1m30s` in the duration case.
 */
const COMPOUND_SECONDS = 90;

/**
 Share of a quota window a depleted reading reports.
 */
const DEPLETED_PERCENT = 0;

/**
 Share of a quota window a full reading reports.
 */
const FULL_PERCENT = 100;

/**
 Longest delay a refusal body may set, the largest `max_delay_s` the provider's documented retry
 strategies name (https://docs.neuralwatt.com/guides/rate-limits.md, "Uncached TPM Limits").
 */
const BODY_DELAY_CAP_MS = 60_000;

/**
 Delay the capped case's body names, an hour, far past that bound.
 */
const BODY_DELAY_HOUR_SECONDS = 3_600;

/**
 One concurrency slot, the stand-in ceiling a single open stream fills.
 */
const SINGLE_SLOT = 1;

/**
 The standard NeuralWatt lane's catalog record: the member the owner re-opened just before the flex lane
 on 2026-12-04 (`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`,
 "Neuralwatt's standard pool is open again, just before the flex pool").
 */
const NEURALWATT_STANDARD = PHYSICAL_MODELS.find(function isTheStandardLane(model,) {
  return (model.provider === 'neuralwatt') && (model.id === 'deepseek-v4.1-flash');
},);
if (NEURALWATT_STANDARD === undefined)
  throw new Error('Expected the stand-in catalog to hold NeuralWatt\'s standard DeepSeek record',);

/**
 Read the URL from each fetch input form without stringifying an arbitrary object.

 @param input - quota fetch destination in the fixture

 @returns URL to check against the quota contract
 */
function quotaUrl(input: Parameters<typeof globalThis.fetch>[0],): string {
  if ((typeof input) === 'string')
    return input;
  if (input instanceof URL)
    return input.href;
  return input.url;
}

/**
 Stand-in body for `GET /v1/rate_limits?model=…`, using the field names that endpoint documents:
 `models[].flex_floor` and `models[].effective_concurrency`
 (https://docs.neuralwatt.com/guides/rate-limits.md, "Checking your current limit").
 */
function rateLimitsReading({
  flex,
  effective = PUBLISHED_CAP,
}: {
  readonly flex: number;
  readonly effective?: number;
},): Response {
  return Response.json({ models: [{ effective_concurrency: effective, flex_floor: flex, },], },);
}

/**
 Stand-in body for `GET /v1/quota`, using the field names that endpoint documents:
 `subscription.in_overage`, `subscription.auto_renew` and `subscription.current_period_end`
 (https://docs.neuralwatt.com/api/quota).
 */
function quotaReading({
  inOverage,
  autoRenew = false,
  periodEnd,
}: {
  readonly inOverage: boolean;
  readonly autoRenew?: boolean;
  readonly periodEnd?: number;
},): Response {
  return Response.json({
    subscription: {
      in_overage: inOverage,
      auto_renew: autoRenew,
      ...(periodEnd === undefined ? {} : { current_period_end: new Date(periodEnd,).toISOString(), }),
    },
  },);
}

/**
 Attempts a pool makes when one member has answered or refuses: the first one it dispatches.
 */
const FIRST_ATTEMPT = 1;

/**
 Attempts a pool makes when a second member is asked as well.
 */
const SECOND_ATTEMPT = 2;
await describe({
  name: 'provider quota evidence',
  // These cases stub the shared clock, so one at a time keeps them from reading each other's time.
  concurrency: 1,
  children: [
    ...[false, true,].map(function retryAfterFormat(asDate,) {
      return it({
        name: `uses ${asDate ? 'HTTP-date' : 'numeric'} 429 Retry-After and resumes at the reported reset`,
        fn: async function retryWindow(ctx,) {
          const clock = { now: Date.now(), };
          ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
          const deadline = new Date(clock.now + WINDOW_MS,);
          const retryAfter = asDate ? deadline.toUTCString() : String(WINDOW_SECONDS,);
          const { provider, calls, options, } = await fixture({
            extension,
            play({ model, options: member, }) {
              if (calls.length !== FIRST_ATTEMPT)
                return immediate({ model, },);
              // Stand-in for a shape no installed adapter emits: each adapter calls `onResponse`
              // after a successful response alone, so a real 429 never reaches the plugin here.
              return lazyStream(model, async function refused() {
                await member?.onResponse?.({
                  status: RATE_LIMIT_STATUS,
                  headers: { 'Retry-After': retryAfter, },
                }, model,);
                return immediate({ model, errorMessage: rateLimitRefusal({ model, },), },);
              },);
            },
          },);
          const model = poolModel({ provider, id: 'writer-pool', },);
          const first = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          const beforeReset = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          clock.now = asDate ? Date.parse(retryAfter,) : deadline.getTime();
          const afterReset = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          /**
           Physical member each dispatch answered from, as `provider/id`.
           */
          const answered = [first, beforeReset, afterReset,].map(function member(result,) {
            return `${result.result.provider}/${result.result.model}`;
          },);
          expect(answered,).toEqual([
            `${WRITER_TARGETS[1].provider}/${WRITER_TARGETS[1].id}`,
            `${WRITER_TARGETS[1].provider}/${WRITER_TARGETS[1].id}`,
            `${WRITER_TARGETS[0].provider}/${WRITER_TARGETS[0].id}`,
          ],);
        },
      },);
    },),
    it({
      name: 'uses the later compound OpenAI reset when both zero-remaining headers are seen on success',
      // Neither pool has an OpenAI member since 2026-11-19, so this provider branch is checked
      // against the parser directly rather than through a dispatch.
      fn: async function openAiRemaining() {
        /**
         Observation time for a successful response carrying depleted windows.
         */
        const now = Date.parse('2026-11-19T00:00:00Z',);
        /**
         Later of the two depleted windows, the request-count one.
         */
        const reset = headerReset({
          provider: 'openai',
          headers: new Headers({
            'x-ratelimit-remaining-tokens': '0',
            'x-ratelimit-reset-tokens': `${WINDOW_SECONDS / 2}s`,
            'x-ratelimit-remaining-requests': '0',
            'x-ratelimit-reset-requests': '1m0s',
          },),
          now,
          status: 200,
        },);
        expect(reset - now,).toBe(WINDOW_MS,);
      },
    },),
    it({
      name: 'asks the quota endpoint only when its member refuses',
      fn: async function refusalOnlyRead(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const end = clock.now + WINDOW_MS;
        const endpoints: string[] = [];
        const { provider, calls, options, } = await fixture({
          extension,
          models: PHYSICAL_MODELS.filter(model => (model.provider === 'synthetic') || (model.provider === 'opencode-go'),),
          play({ model, }) {
            return (model.provider === 'synthetic') && (clock.now < end)
              ? immediate({ model, errorMessage: rateLimitRefusal({ model, },), },)
              : immediate({ model, },);
          },
          async fetchQuota(input, init,) {
            // Assert credentials inside the test without printing or returning them.
            if (new Headers(init?.headers,).get('authorization',) !== `Bearer ${MEMBER_KEY}`)
              throw new Error('Incorrect stand-in bearer',);
            if (init?.redirect !== 'error')
              throw new Error('Quota fetch permits redirects',);
            endpoints.push(quotaUrl(input,),);
            return syntheticWeeklyWindow({
              percentRemaining: clock.now < end ? DEPLETED_PERCENT : FULL_PERCENT,
              nextRegenAt: new Date(end,).toISOString(),
            },);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(endpoints,).toEqual(['https://api.synthetic.new/v2/quotas',],);
        clock.now = end;
        const renewed = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(renewed.result.provider,).toBe('synthetic',);
        expect(calls.map(call => call.model.provider,),).toEqual(['synthetic', 'opencode-go', 'synthetic',],);
      },
    },),
    it({
      name: 'answers a member without reading its quota endpoint',
      fn: async function noReadBeforeDispatch() {
        const reads = { count: 0, };
        const { provider, calls, options, } = await fixture({
          extension,
          models: PHYSICAL_MODELS.filter(model => model.provider === 'synthetic',),
          play({ model, }) { return immediate({ model, },); },
          async fetchQuota() {
            reads.count += 1;
            return Response.json({},);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(result.provider,).toBe('synthetic',);
        expect(result.stopReason,).toBe('stop',);
        expect(reads.count,).toBe(0,);
        expect(calls.length,).toBe(FIRST_ATTEMPT,);
      },
    },),
    it({
      name: 'holds nothing when the limits lookup returns no single row',
      fn: async function noSingleRow() {
        const { provider, calls, options, } = await fixture({
          extension,
          models: [NEURALWATT_FLEX,],
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: rateLimitRefusal({ model, },), },)
              : immediate({ model, },);
          },
          async fetchQuota(input,) {
            return quotaUrl(input,).includes('/v1/rate_limits',)
              ? Response.json({
                models: [
                  { flex_floor: NO_FLEX_REQUESTS, },
                  { flex_floor: NO_FLEX_REQUESTS, },
                ],
              },)
              : Response.json({},);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const refused = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        const afterRead = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(refused.result.stopReason,).toBe('error',);
        expect(afterRead.result.stopReason,).toBe('stop',);
        expect(calls.map(call => labelOf(call.model,),),).toEqual([labelOf(NEURALWATT_FLEX,), labelOf(NEURALWATT_FLEX,),],);
      },
    },),
    it({
      name: 'ignores a malformed compound reset duration',
      fn: async function malformedDuration() {
        /**
         Observation time both calls share.
         */
        const now = Date.parse('2026-11-19T00:00:00Z',);
        /**
         Malformed durations the endpoint's reset field can carry.

         Made up: boundary is that a partially parsed duration names no deadline
         (`doc/captures.md`, "Made-up texts").
         */
        const malformed = [
          'six minutes',
          '6w',
          '1.',
          '1m30',
        ] as const;
        for (const value of malformed) {
          expect(headerReset({
            provider: 'openai',
            headers: new Headers({
              'x-ratelimit-remaining-requests': '0',
              'x-ratelimit-reset-requests': value,
            },),
            now,
            status: 200,
          // A malformed duration leaves the deadline at the observation time, which holds nothing.
          },),).toBe(now,);
        }
        expect(headerReset({
          provider: 'openai',
          headers: new Headers({
            'x-ratelimit-remaining-requests': '0',
            'x-ratelimit-reset-requests': '1m30s',
          },),
          now,
          status: 200,
        },),).toBe(now + (COMPOUND_SECONDS * 1_000),);
      },
    },),
    it({
      name: 'does not send a credential to a quota endpoint after a registry origin override',
      fn: async function credentialsStayOnOrigin() {
        const probe = { invoked: false, };
        const { provider, options, } = await fixture({
          extension,
          models: PHYSICAL_MODELS.filter(model => model.provider === 'synthetic',),
          resolvedBaseUrl: 'https://stand-in-proxy.example/v2',
          play({ model, }) { return immediate({ model, errorMessage: rateLimitRefusal({ model, },), },); },
          async fetchQuota() {
            probe.invoked = true;
            return Response.json({});
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // The refusal asked for a read, and the origin check kept the credential home.
        expect(result.stopReason,).toBe('error',);
        expect(probe.invoked,).toBe(false,);
      },
    },),
    it({
      name: 'holds the member for the delay the refusal body names',
      fn: async function bodyDelayHold(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const { provider, calls, options, } = await fixture({
          extension,
          models: [NEURALWATT_FLEX,],
          settings: NO_WAIT_SETTINGS,
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: OVERAGE_REFUSAL, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const first = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(first.result.errorMessage,).toContain('concurrent_budget_exceeded',);
        const held = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(held.result.errorMessage,).toContain(`${labelOf(NEURALWATT_FLEX,)} is held until`,);
        expect(calls.length,).toBe(FIRST_ATTEMPT,);
        expect(held.result.errorMessage,).toContain(new Date(clock.now + RECORDED_DELAY_MS,).toISOString(),);
      },
    },),
    it({
      name: 'caps the delay a refusal body names',
      fn: async function cappedBodyDelay(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        /**
         Refusal body naming an hour, far past any delay the provider's strategies document.
         */
        const hourBody = `429: ${JSON.stringify({ retry_strategy: { suggested_initial_delay_s: BODY_DELAY_HOUR_SECONDS, }, },)}`;
        const { provider, calls, options, } = await fixture({
          extension,
          models: [NEURALWATT_FLEX,],
          settings: NO_WAIT_SETTINGS,
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: hourBody, },)
              : immediate({ model, },);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const first = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(first.result.stopReason,).toBe('error',);
        const held = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(held.result.errorMessage,).toContain(new Date(clock.now + BODY_DELAY_CAP_MS,).toISOString(),);
        expect(held.result.errorMessage,).not.toContain(new Date(clock.now + (BODY_DELAY_HOUR_SECONDS * 1_000),).toISOString(),);
        expect(calls.length,).toBe(FIRST_ATTEMPT,);
      },
    },),
    it({
      name: 'asks the rate-limit endpoint for the exact member id the pool asked for',
      fn: async function memberLaneQuery() {
        const queries: string[] = [];
        const { provider, options, } = await fixture({
          extension,
          models: [NEURALWATT_FLEX,],
          play({ model, }) { return immediate({ model, errorMessage: rateLimitRefusal({ model, },), },); },
          async fetchQuota(input,) {
            const url = new URL(quotaUrl(input,),);
            queries.push(url.searchParams.get('model',) ?? '',);
            return url.pathname === '/v1/rate_limits'
              ? rateLimitsReading({ flex: PUBLISHED_CAP, })
              : Response.json({},);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // The row names the canonical model, so the query carries the id of the member the pool reached,
        // which is the flex lane's own id rather than the standard lane's.
        expect(queries.filter(query => query !== '',),).toEqual([NEURALWATT_FLEX.id,],);
      },
    },),
    it({
      name: 'asks the standard lane\'s own model id and reads its own ceiling when the pool asks that member',
      fn: async function standardLaneQuery() {
        /**
         Model ids the quota read asked about, in the order it asked them.
         */
        const queries: string[] = [];
        const { provider, calls, options, } = await fixture({
          extension,
          models: [NEURALWATT_STANDARD,],
          play({ model, }) { return immediate({ model, errorMessage: rateLimitRefusal({ model, },), },); },
          async fetchQuota(input,) {
            const url = new URL(quotaUrl(input,),);
            if (url.pathname !== '/v1/rate_limits')
              return Response.json({},);
            queries.push(url.searchParams.get('model',) ?? '',);
            // The standard lane's row carries both fields, told apart: a reading of the flex floor beside the
            // effective ceiling would leave this member admitting requests instead of excluding it.
            return rateLimitsReading({ flex: PUBLISHED_CAP, effective: NO_FLEX_REQUESTS, },);
          },
        },);
        const model = poolModel({ provider, id: 'writer-pool', },);
        const first = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // The lane is asked under its own model id, which is the one that names no flex lane.
        expect(queries,).toEqual([NEURALWATT_STANDARD.id,],);
        expect(calls.at(0,)
          ?.model.id,).toBe(NEURALWATT_STANDARD.id,);
        expect(first.result.errorMessage,).toContain('429',);
        const second = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // The ceiling the refusal read is the row's `effective_concurrency`, and not the flex floor beside it.
        expect(calls.length,).toBe(FIRST_ATTEMPT,);
        expect(second.result.errorMessage,)
          .toContain(`${NEURALWATT_STANDARD.provider}/${NEURALWATT_STANDARD.id} has a published concurrency ceiling of zero`,);
      },
    },),
    it({
      name: 'reads the standard lane\'s ceiling for a member id that names no flex lane',
      fn: async function standardLaneKey() {
        // The field is read by the member id: an id that names no flex lane is read from `effective_concurrency`,
        // and this case holds that reading against a row that carries both fields.
        const evidence = neuralWattEvidence({
          limits: { models: [{ effective_concurrency: STANDARD_LANE_CEILING, flex_floor: NO_FLEX_REQUESTS, },], },
          quota: {},
          memberId: NEURALWATT_STANDARD.id,
        },);
        expect(evidence.concurrency,).toBe(STANDARD_LANE_CEILING,);
      },
    },),
    it({
      name: 'reports the named NeuralWatt member and a published concurrency ceiling of zero without retrying',
      fn: async function zeroFlexFloor() {
        const redirects: RequestRedirect[] = [];
        const { provider, calls, options, } = await fixture({
          extension,
          models: [NEURALWATT_FLEX,],
          play({ model, }) { return immediate({ model, errorMessage: rateLimitRefusal({ model, },), },); },
          async fetchQuota(input, init,) {
            if (init?.redirect !== undefined)
              redirects.push(init.redirect,);
            return quotaUrl(input,).includes('/v1/rate_limits',)
              ? rateLimitsReading({ flex: NO_FLEX_REQUESTS, },)
              : Response.json({});
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(calls.length,).toBe(FIRST_ATTEMPT,);
        expect(redirects,).toEqual(['error', 'error',],);
        expect(result.errorMessage,).toContain(`${NEURALWATT_FLEX.provider}/${NEURALWATT_FLEX.id} has a published concurrency ceiling of zero`,);
        expect(isRetryableAssistantError(result,),).toBe(false,);
      },
    },),
    it({
      name: 'logs the zero ceiling at info with the reading that published it, not a later failed read',
      fn: async function zeroCeilingLog(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        /**
         Time the publishing read completes at, distinct from the time that read started.
         */
        const publishTime = clock.now + WINDOW_MS;
        /**
         Time a later failing read starts at, past the shipped interval so it is allowed to run.
         */
        const laterReadTime = publishTime + QUOTA_READ_INTERVAL_MS;
        /**
         Rate-limit endpoint reads in order: the publishing one, then the failing one.
         */
        const reads: string[] = [];
        /**
         First read held open until a second attempt is admitted beside it.
         */
        const publishingRead = Promise.withResolvers<Response>();
        /**
         Second attempt's stream, finished once the first read published the zero.
         */
        const laterAttempt = createAssistantMessageEventStream();
        const { provider, calls, options, } = await fixture({
          extension,
          models: [NEURALWATT_FLEX,],
          play({ model, }) {
            return calls.length === FIRST_ATTEMPT
              ? immediate({ model, errorMessage: rateLimitRefusal({ model, },), },)
              : laterAttempt;
          },
          async fetchQuota(input,) {
            if (!quotaUrl(input,).includes('/v1/rate_limits',))
              return Response.json({});
            reads.push(clock.now.toString(),);
            return reads.length === FIRST_ATTEMPT
              ? publishingRead.promise
              : new Response(null, { status: 503, },);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const first = collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        // Admit the second attempt while the first read is still open, so it holds a seat and its
        // own refusal is the later read rather than an admission blocked by the zero.
        const second = collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        await setImmediate();
        expect(calls.length,).toBe(SECOND_ATTEMPT,);
        clock.now = publishTime;
        publishingRead.resolve(rateLimitsReading({ flex: NO_FLEX_REQUESTS, },),);
        await first;
        // A zero ceiling excludes the member, so only an attempt admitted before that publication
        // can refuse again; this is that attempt, and its read fails.
        clock.now = laterReadTime;
        finish({
          stream: laterAttempt,
          message: assistant({
            model: NEURALWATT_FLEX,
            errorMessage: rateLimitRefusal({ model: NEURALWATT_FLEX, },),
          },),
        },);
        await second;
        expect(reads.length,).toBe(SECOND_ATTEMPT,);
        const info = ctx.sinon.stub(console, 'info',);
        const { result, } = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        await setImmediate();
        /**
         Records this case's one exclusion line, ignoring the harness's own info output.
         */
        const exclusion = info.getCalls()
          .map(call => String(call.args.at(0,),),)
          .filter(line => line.includes('is excluded for the rest of this session',),);
        expect(exclusion,).toHaveLength(1,);
        const line = exclusion.at(0,) ?? '';
        // The level is what the console sink prints, so the formatted line proves it arrived at
        // info rather than at the debug level beside it.
        expect(line.startsWith('[info] ',),).toBe(true,);
        // The record's own prefix carries the logging time; the body carries the reading's time.
        const levelEnd = line.indexOf('] ',);
        const body = line.slice(line.indexOf('] ', levelEnd + 2,) + 2,);
        expect(body,).toContain(`${NEURALWATT_FLEX.provider}/${NEURALWATT_FLEX.id} is excluded`,);
        // The time is the reading that published the zero, never the start of the later read.
        expect(body,).toContain(`the reading at ${new Date(publishTime,).toISOString()}`,);
        expect(body,).not.toContain(new Date(laterReadTime,).toISOString(),);
        expect(result.errorMessage,).toContain(`${NEURALWATT_FLEX.provider}/${NEURALWATT_FLEX.id} has a published concurrency ceiling of zero`,);
        expect(calls.length,).toBe(SECOND_ATTEMPT,);
      },
    },),
    it({
      name: 'admits only the reported flex ceiling, not the standard concurrency ceiling',
      fn: async function flexCeiling(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const physical = NEURALWATT_FLEX;
        const reading = { flex: SINGLE_SLOT, };
        const ready = Promise.withResolvers<void>();
        const held = createAssistantMessageEventStream();
        const { provider, calls, options, } = await fixture({
          extension,
          models: [physical,],
          play({ model, }) {
            if (calls.length === FIRST_ATTEMPT)
              return immediate({ model, errorMessage: rateLimitRefusal({ model, },), },);
            if (calls.length === SECOND_ATTEMPT) {
              ready.resolve();
              return held;
            }
            return immediate({ model, },);
          },
          async fetchQuota(input,) {
            return quotaUrl(input,).includes('/v1/rate_limits',)
              ? rateLimitsReading({ flex: reading.flex, },)
              : Response.json({});
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        const pending = provider.streamSimple(model, TRANSCRIPT, options,);
        {
          await using cleanup: AsyncDisposable = {
            async [Symbol.asyncDispose](): Promise<void> {
              finish({ stream: held, message: assistant({ model: physical, },), },);
              await collect(pending,);
            },
          };
          await ready.promise;
          const denied = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          expect(denied.result.errorMessage,).toContain(`${physical.provider}/${physical.id} is at its local concurrency ceiling (${SINGLE_SLOT} of ${SINGLE_SLOT} in use)`,);
          expect(isRetryableAssistantError(denied.result,),).toBe(false,);
          expect(calls.length,).toBe(SECOND_ATTEMPT,);
        }
        const again = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(again.result.provider,).toBe('neuralwatt',);
      },
    },),
    it({
      name: `a NeuralWatt overage 429 overrides ${PUBLISHED_CAP} with ${OVERAGE_CAP} until the renewal its refusal read`,
      fn: async function overageCap(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const end = clock.now + WINDOW_MS;
        const endpoints: string[] = [];
        const ready = Promise.withResolvers<void>();
        const held: (() => void)[] = [];
        const { provider, calls, options, } = await fixture({
          extension,
          models: [NEURALWATT_FLEX,],
          settings: NO_WAIT_SETTINGS,
          play({ model, }) {
            if (calls.length === FIRST_ATTEMPT)
              return immediate({ model, errorMessage: OVERAGE_REFUSAL, },);
            if (clock.now >= end)
              return immediate({ model, },);
            const stream = createAssistantMessageEventStream();
            held.push(() => finish({ stream, message: assistant({ model, },), },),);
            if (held.length === OVERAGE_CAP)
              ready.resolve();
            // Deliberately complete any unexpected extra stream so a mutant fails without hanging.
            if (held.length > OVERAGE_CAP)
              finish({ stream, message: assistant({ model, },), },);
            return stream;
          },
          async fetchQuota(input,) {
            const url = new URL(quotaUrl(input,),);
            endpoints.push(url.pathname,);
            if (url.pathname === '/v1/rate_limits') {
              if (url.searchParams.get('model',) !== 'deepseek-v4.1-flash-flex')
                throw new Error('The quota query did not name the flex model',);
              return rateLimitsReading({ flex: PUBLISHED_CAP, },);
            }
            return quotaReading({
              inOverage: true,
              ...(calls.length === 0 ? {} : { periodEnd: end, }),
            },);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const first = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(first.result.errorMessage,).toContain('overage with auto-renew off',);
        // The refusal body names a one-second hold, which the member must observe before the cap runs.
        clock.now += RECORDED_DELAY_MS;
        const inFlight = Array.from({ length: OVERAGE_CAP, }, () => provider.streamSimple(model, TRANSCRIPT, options,),);
        await using cleanup: AsyncDisposable = {
          async [Symbol.asyncDispose](): Promise<void> {
            for (const release of held)
              release();
            await Promise.all(inFlight.map(function consume(stream,) {
              return collect(stream,);
            },),);
          },
        };
        await ready.promise;
        {
          const limited = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          expect(limited.result.errorMessage,).toContain(`local concurrency ceiling (${OVERAGE_CAP} of ${OVERAGE_CAP} in use)`,);
          expect(isRetryableAssistantError(limited.result,),).toBe(false,);
          expect(calls.length,).toBe(1 + OVERAGE_CAP,);
          clock.now = end;
          const renewed = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          expect(renewed.result.provider,).toBe('neuralwatt',);
          expect(renewed.result.stopReason,).toBe('stop',);
          // One read, made at the refusal, supplies the cap and the renewal that ends it.
          expect(endpoints,).toEqual(['/v1/rate_limits', '/v1/quota',],);
        }
      },
    },),
    it({
      name: `the refusal's ${OVERAGE_CAP} governs over a lower published flex ceiling of ${Math.floor(OVERAGE_CAP / 2)}`,
      fn: async function refusalCapGoverns(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        const end = clock.now + WINDOW_MS;
        /**
         Published flex ceiling, deliberately below the cap the refusal reports, so the two rules
         disagree: the owner's 2026-11-19 answer takes the refusal's own number.
         */
        const publishedBelow = Math.floor(OVERAGE_CAP / 2,);
        const held: (() => void)[] = [];
        const { provider, calls, options, } = await fixture({
          extension,
          models: [NEURALWATT_FLEX,],
          settings: NO_WAIT_SETTINGS,
          play({ model, }) {
            if (calls.length === FIRST_ATTEMPT)
              return immediate({ model, errorMessage: OVERAGE_REFUSAL, },);
            const stream = createAssistantMessageEventStream();
            held.push(() => finish({ stream, message: assistant({ model, },), },),);
            return stream;
          },
          async fetchQuota(input,) {
            return quotaUrl(input,).includes('/v1/rate_limits',)
              ? rateLimitsReading({ flex: publishedBelow, },)
              : quotaReading({ inOverage: true, periodEnd: end, },);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const first = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(first.result.errorMessage,).toContain('overage with auto-renew off',);
        // The refusal body names a one-second hold, which the member must observe first.
        clock.now += RECORDED_DELAY_MS;
        const inFlight = Array.from({ length: OVERAGE_CAP + 1, }, () => provider.streamSimple(model, TRANSCRIPT, options,),);
        await using cleanup: AsyncDisposable = {
          async [Symbol.asyncDispose](): Promise<void> {
            for (const release of held)
              release();
            await Promise.all(inFlight.map(function consume(stream,) {
              return collect(stream,);
            },),);
          },
        };
        const beyond = await collect(inFlight.at(-1,)
          ?? provider.streamSimple(model, TRANSCRIPT, options,),);
        // The published ceiling would have denied the fourth seat named here.
        expect(beyond.result.errorMessage,).toContain(`local concurrency ceiling (${OVERAGE_CAP} of ${OVERAGE_CAP} in use)`,);
        expect(held.length,).toBe(OVERAGE_CAP,);
      },
    },),
    it({
      name: 'a quota read at a later refusal removes an observed cap the exception cleared',
      fn: async function clearedOverage(ctx,) {
        const clock = { now: Date.now(), };
        ctx.sinon.stub(Date, 'now',).callsFake(() => clock.now,);
        /**
         Hand-written stand-in for the recorded refusal class with one slot, so the case needs one open
         stream; `OVERAGE_REFUSAL` is the recorded body it models, whose cap is six.
         */
        const singleSlot = rateLimitRefusal({
          model: NEURALWATT_FLEX,
          message: 'Concurrent limit reached for deepseek-ai/DeepSeek-V4.1-Flash: 1/1 slots in use. '
            + 'Your subscription is in overage with auto-renew off, so pay-as-you-go limits apply until it renews.',
        },);
        /**
         Subscription state the quota endpoint reports, flipped once the exception clears.
         */
        const subscription = { inOverage: true, };
        /**
         Reads of the rate-limit endpoint, which one refusal makes.
         */
        const reads = { count: 0, };
        /**
         Streams the case holds open, released when it finishes.
         */
        const held: (() => void)[] = [];
        const { provider, calls, options, } = await fixture({
          extension,
          models: [NEURALWATT_FLEX,],
          play({ model, }) {
            if (calls.length === FIRST_ATTEMPT)
              return immediate({ model, errorMessage: singleSlot, },);
            // The exception cleared, so this refusal is an ordinary 429 that no longer names it.
            if (calls.length === (SECOND_ATTEMPT + 1))
              return immediate({ model, errorMessage: rateLimitRefusal({ model, },), },);
            const stream = createAssistantMessageEventStream();
            held.push(() => finish({ stream, message: assistant({ model, },), },),);
            return stream;
          },
          async fetchQuota(input,) {
            if (quotaUrl(input,).includes('/v1/rate_limits',)) {
              reads.count += 1;
              return rateLimitsReading({ flex: PUBLISHED_CAP, },);
            }
            return quotaReading({ inOverage: subscription.inOverage, },);
          },
        },);
        const model = poolModel({ provider, id: 'reviewer-pool', },);
        const first = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
        expect(first.result.errorMessage,).toContain('overage with auto-renew off',);
        const inFlight = provider.streamSimple(model, TRANSCRIPT, options,);
        {
          // Every stream this case holds open is released however it ends.
          using open = {
            [Symbol.dispose](): void {
              for (const release of held)
                release();
            },
          };
          await setImmediate();
          {
            const denied = await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
            expect(denied.result.errorMessage,).toContain(`local concurrency ceiling (${SINGLE_SLOT} of ${SINGLE_SLOT} in use)`,);
          }
          // The exception cleared before this refusal, and the read made for it says so.
          subscription.inOverage = false;
          clock.now += QUOTA_READ_INTERVAL_MS;
          held[0]?.();
          await collect(inFlight,);
          await collect(provider.streamSimple(model, TRANSCRIPT, options,),);
          // With the cap gone, the published ceiling admits more than one seat at a time.
          const seatOne = provider.streamSimple(model, TRANSCRIPT, options,);
          const seatTwo = provider.streamSimple(model, TRANSCRIPT, options,);
          await setImmediate();
          expect(held.length,).toBe(3,);
          expect(calls.length,).toBe(FIRST_ATTEMPT + 4,);
          expect(reads.count,).toBe(2,);
          for (const release of held)
            release();
          await Promise.all([collect(seatOne,), collect(seatTwo,),],);
        }
      },
    },),
  ],
},);
