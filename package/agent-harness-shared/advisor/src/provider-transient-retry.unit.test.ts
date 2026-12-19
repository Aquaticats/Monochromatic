/**
 One bounded provider-native retry per Advisor request, and pi's own reading of
 which failures that retry covers.

 The controls this file carries are issue 412's second acceptance criterion:
 provider-native retry is limited to a classified transient transport, HTTP 408,
 409, 429, or 5xx failure, and honors bounded server retry delays.

 Two kinds of evidence stand here, and each case says which it uses:

 - the retry policy Advisor hands its provider, read off the seam that receives
   the request. The provider itself is a stand-in written by this file, and no
   request leaves the machine;
 - pi's own retry decision, run through pi's own exported function
   (`retryProviderRequest`, `@earendil-works/pi-ai` `dist/utils/provider-retry.js`),
   whose request function is a stand-in that throws the status a case names.
   These cases prove the classifier the enabled retry rests on. They are green
   on `main` as well: a positive control for the probe, not the control that
   fails before the mend.

 @module
 */

import type {
  Api,
  AssistantMessage,
  Model,
  SimpleStreamOptions,
  Usage,
} from '@earendil-works/pi-ai';
import { retryProviderRequest, } from '@earendil-works/pi-ai/utils/provider-retry';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type AdvisorConfig,
  type AdvisorContext,
  type AdvisorModelResolution,
  completeAdvisor,
  type CompleteAdvisorModel,
  DEFAULT_CONFIG,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 Total operation deadline these cases configure, in milliseconds.
 */
const TIMEOUT_MS = 1_000;

/**
 Instants this file moves the wall clock to, in milliseconds from the start.

 The second is the one the recovery request is dispatched at, so the delay bound
 it carries is read from a deadline that has already been spent into.
 */
const FIRST_DISPATCH_MS = 0;
const SECOND_DISPATCH_MS = 400;

/**
 Milliseconds the shared deadline has left when the recovery request is built.
 */
const RECOVERY_REMAINING_MS = TIMEOUT_MS - SECOND_DISPATCH_MS;

/**
 Output tokens the fixture config asks for, which the endpoint publishes.
 */
const OUTPUT_TOKENS = 100;

/**
 Model window the fixture publishes, large enough to size a request.
 */
const CONTEXT_WINDOW = 100_000;

/**
 The one retry this policy allows for a single request.

 Read from the issue's own words rather than typed beside the assertion: issue
 412 asks for one transport, 408, 409, 429, or 5xx failure to be retried.
 */
const EXPECTED_PROVIDER_RETRIES = 1;

/**
 Provider calls a retried failure makes: the first request and its one retry.
 */
const RETRIED_CALL_COUNT = EXPECTED_PROVIDER_RETRIES + 1;

/**
 Provider calls a failure that is not retried makes.
 */
const UNRETRIED_CALL_COUNT = 1;

/**
 HTTP statuses pi retries once when Advisor asks for one retry.

 408, 409 and 429 are the three named statuses below 500; 500 and 503 stand for
 every 5xx for the same reason, because pi's classifier compares the range.
 */
const RETRIED_STATUSES: readonly number[] = [408, 409, 429, 500, 503,];

/**
 HTTP statuses pi fails at once, which is what keeps Advisor's own paths from
 repeating a deterministic refusal.

 413 is a request-size refusal and 402 a billing refusal: both must reach
 Advisor unchanged, so the size-refusal path and the credit exclusion can read
 them.
 */
const UNRETRIED_STATUSES: readonly number[] = [400, 401, 402, 403, 404, 413,];

/**
 Retry delay a server asks for, in seconds, in the case that proves the bound.
 */
const STATED_RETRY_DELAY_S = 5;

/**
 Bound this file gives that stated delay, in milliseconds, so it is refused.
 */
const DELAY_BOUND_MS = 1;

//endregion Constants

//region Fixtures

/** Fixture usage metadata returned by the stand-in provider. */
const usage: Usage = {
  input: 0,
  output: 0,
  cacheRead: 0,
  cacheWrite: 0,
  totalTokens: 0,
  cost: {
    input: 0,
    output: 0,
    cacheRead: 0,
    cacheWrite: 0,
    total: 0,
  },
};

/** Fixture Advisor config. */
const advisorConfig: AdvisorConfig = {
  ...DEFAULT_CONFIG,
  timeoutMs: TIMEOUT_MS,
  maxAdvisorOutputTokens: OUTPUT_TOKENS,
  source: {
    globalPath: '/fixture/homedir/.pi/agent/extensions/pi-advisor.json',
    projectPath: '/repo/.pi/extensions/pi-advisor.json',
    globalLoaded: false,
    projectLoaded: false,
  },
};

/** Fixture Advisor context. */
const advisorContext: AdvisorContext = {
  text: 'serialized evidence',
  serializedText: 'serialized evidence',
  maxContextChars: 1_000,
  originalChars: 19,
  finalChars: 19,
  truncated: false,
  includedMessageCount: 1,
  estimatedInputTokens: 10,
};

/**
 Fixture model that advertises reasoning levels.

 A reasoning record, because the recovery request this file reads needs an empty
 successful answer first, and only a model with a lower level can be asked at one.
 Its levels are pi's default ladder: `high` is what Advisor asks first, and
 `medium` is the step below it.
 */
const fixtureModel: Model<Api> = {
  id: 'reviewer',
  name: 'Reviewer',
  api: 'faux',
  provider: 'faux-provider',
  baseUrl: 'https://example.invalid',
  reasoning: true,
  input: ['text',],
  cost: {
    input: 1,
    output: 1,
    cacheRead: 0,
    cacheWrite: 0,
  },
  contextWindow: CONTEXT_WINDOW,
  maxTokens: OUTPUT_TOKENS,
};

/** Model-resolution port fixture with successful auth. */
const modelResolution = {
  async getApiKeyAndHeaders() {
    return {
      ok: true,
      apiKey: 'test-key',
    };
  },
} as unknown as AdvisorModelResolution;

/**
 Build a terminal provider answer.
 
 @param text - review text, or the empty string for a successful answer with none
 
 @returns assistant message fixture
 */
function assistantResponse(text: string,): AssistantMessage {
  return {
    role: 'assistant',
    content: [{ type: 'text', text, },],
    api: 'faux',
    provider: fixtureModel.provider,
    model: fixtureModel.id,
    usage,
    stopReason: 'stop',
    timestamp: 0,
  };
}

/**
 Build the failure a provider transport raises, shaped the way pi's classifier
 reads one.

 `isProviderError` in `@earendil-works/pi-ai` `dist/utils/provider-retry.js`
 accepts an `Error` carrying `status` and `headers`, and reads `status` as
 absent when it is undefined.
 
 @param status - HTTP status the transport answered with, absent for a transport failure
 
 @param headers - response headers the transport reported
 
 @returns transport failure fixture
 */
function providerFailure({
  status,
  headers = {},
}: {
  readonly status?: number;
  readonly headers?: Readonly<Record<string, string>>;
},): Error {
  /**
   Failure carrying the two fields pi reads.
   */
  const error = new Error(
    status === undefined
      ? 'fixture transport failure'
      : `fixture provider answered ${String(status,)}`,
  );
  /* oxlint-disable no-restricted-syntax/no-nullish-union -- pi's isProviderError needs the property present and reads an undefined status as a transport failure carrying none, so this mirror of its shape cannot omit it. */
  const carrying = error as Error & {
    status?: number | undefined;
    headers: Headers
  };
  /* oxlint-enable no-restricted-syntax/no-nullish-union */
  carrying.status = status;
  carrying.headers = new Headers(headers,);
  return error;
}

/**
 Drive one failure through pi's own retry loop and count the requests it made.
 
 @param failure - failure every request throws
 
 @param maxRetries - retries pi is allowed, which is what Advisor asks for
 
 @param maxRetryDelayMs - bound on a delay the server states
 
 @returns provider calls and the failure that ended the loop, when one did
 */
async function retryCount({
  failure,
  maxRetries,
  maxRetryDelayMs,
}: {
  readonly failure: Error;
  readonly maxRetries: number;
  readonly maxRetryDelayMs?: number;
},): Promise<{ readonly calls: number; readonly caught?: unknown }> {
  /**
   Requests the retry loop actually made.
   */
  const calls = { count: 0, };
  try {
    await retryProviderRequest(
      async function request(): Promise<never> {
        calls.count += 1;
        throw failure;
      },
      {
        maxRetries,
        ...(maxRetryDelayMs === undefined ? {} : { maxRetryDelayMs, }),
      },
    );
  }
  catch (error) {
    return {
      calls: calls.count,
      caught: error,
    };
  }
  throw new Error('the fixture failure never reached the caller',);
}

//endregion Fixtures

//region Advisor's own retry policy

await describe({
  name: 'provider retry policy handed to the provider',
  children: [
    it({
      name: 'asks the provider for one native retry bounded by the operation deadline',
      fn: async function testRetryPolicyAtFirstDispatch(testContext) {
        testContext.sinon.stub(Date, 'now',)
          .returns(FIRST_DISPATCH_MS,);
        /**
         Provider options each request carried.
         */
        const requests: SimpleStreamOptions[] = [];
        /**
         Stand-in provider answering once with text, recording what it was handed.
         
         @param attempt - provider options this request carries
         
         @returns terminal answer
         */
        async function completeModel(attempt: Parameters<CompleteAdvisorModel>[0],): Promise<AssistantMessage> {
          if (attempt.providerOptions === undefined)
            throw new Error('provider options were not supplied',);
          requests.push(attempt.providerOptions,);
          return assistantResponse('advisor answer',);
        }

        await completeAdvisor({
          ctx: modelResolution,
          model: fixtureModel,
          config: advisorConfig,
          advisorContext,
          completeModel,
        },);

        // Positive control: the request this case reads was really sent.
        expect(requests,).toHaveLength(1,);
        const [request,] = requests;
        if (request === undefined)
          throw new Error('the provider received no request',);
        // One retry, and no more: the criterion allows a single transient failure.
        expect(request.maxRetries,).toBe(EXPECTED_PROVIDER_RETRIES,);
        // A server's stated delay may use whatever the operation has left and
        // nothing beyond it, so a retry cannot outlive the shared deadline.
        expect(request.maxRetryDelayMs,).toBe(TIMEOUT_MS,);
        // The same remainder is the request's own window.
        expect(request.timeoutMs,).toBe(TIMEOUT_MS,);
      },
    },),
    it({
      name: 'shrinks that bound with the shared deadline between two requests',
      fn: async function testRetryBoundFollowsDeadline(testContext) {
        /**
         Wall clock the stand-in provider moves forward before its second answer.
         */
        const clock = testContext.sinon.stub(Date, 'now',)
          .returns(FIRST_DISPATCH_MS,);
        /**
         Caller cancellation the whole operation shares.
         */
        const caller = new AbortController();
        /**
         Provider options each request carried.
         */
        const requests: SimpleStreamOptions[] = [];
        /**
         Answers in call order: an empty successful answer, then a review.
         */
        const answers = [assistantResponse('',), assistantResponse('advisor answer',),];
        /**
         Stand-in provider that spends part of the deadline before its second answer.
         
         @param attempt - provider options this request carries
         
         @returns terminal answer
         */
        async function completeModel(attempt: Parameters<CompleteAdvisorModel>[0],): Promise<AssistantMessage> {
          if (attempt.providerOptions === undefined)
            throw new Error('provider options were not supplied',);
          requests.push(attempt.providerOptions,);
          /**
           Answer selected for this request.
           */
          const answer = answers.shift();
          if (answer === undefined)
            throw new Error('the provider was asked more times than this case scripted',);
          // Time passes before the caller builds its recovery request, which is
          // what makes that request's delay bound smaller than this one's.
          if (requests.length === 1)
            clock.returns(SECOND_DISPATCH_MS,);
          return answer;
        }

        await completeAdvisor({
          ctx: modelResolution,
          model: fixtureModel,
          config: advisorConfig,
          advisorContext,
          signal: caller.signal,
          completeModel,
        },);
        caller.abort();

        // Positive control: the recovery request this case reads was really sent.
        expect(requests,).toHaveLength(2,);
        const [first, recovery,] = requests;
        if ((first === undefined) || (recovery === undefined))
          throw new Error('the provider did not send both requests',);
        expect(first.maxRetries,).toBe(EXPECTED_PROVIDER_RETRIES,);
        expect(recovery.maxRetries,).toBe(EXPECTED_PROVIDER_RETRIES,);
        expect(first.maxRetryDelayMs,).toBe(TIMEOUT_MS,);
        // What the operation has left, not a fresh window.
        expect(recovery.maxRetryDelayMs,).toBe(RECOVERY_REMAINING_MS,);
        // One deadline covers both, so neither window grows.
        expect(recovery.timeoutMs,).toBeLessThanOrEqual(first.timeoutMs ?? 0,);
        // And the caller's cancellation reaches both requests, whatever the
        // signal object each of them carries.
        expect(first.signal?.aborted,).toBe(true,);
        expect(recovery.signal?.aborted,).toBe(true,);
      },
    },),
  ],
},);

//endregion Advisor's own retry policy

//region pi's classifier, the retry enabled above rests on

await describe({
  name: retryProviderRequest.name,
  children: [
    ...RETRIED_STATUSES.map(function mapRetriedStatus(status) {
      return it({
        name: `retries a ${String(status,)} failure once`,
        fn: async (): Promise<void> => {
          /**
           Requests pi's loop made for this status.
           */
          const { calls, } = await retryCount({
            failure: providerFailure({ status, },),
            maxRetries: EXPECTED_PROVIDER_RETRIES,
          },);
          expect(calls,).toBe(RETRIED_CALL_COUNT,);
        },
      },);
    },),
    ...UNRETRIED_STATUSES.map(function mapTerminalStatus(status) {
      return it({
        name: `fails a ${String(status,)} failure at once`,
        fn: async (): Promise<void> => {
          /**
           Requests pi's loop made for this status.
           */
          const { calls, caught, } = await retryCount({
            failure: providerFailure({ status, },),
            maxRetries: EXPECTED_PROVIDER_RETRIES,
          },);
          expect(calls,).toBe(UNRETRIED_CALL_COUNT,);
          // The failure itself reaches the caller, which is what lets the size
          // refusal and the credit exclusion read it.
          expect((caught as Error).message,).toContain(String(status,),);
        },
      },);
    },),
    it({
      name: 'retries a transport failure that carries no status',
      fn: async (): Promise<void> => {
        /**
         Requests pi's loop made for a failure with no status.
         */
        const { calls, } = await retryCount({
          failure: providerFailure({},),
          maxRetries: EXPECTED_PROVIDER_RETRIES,
        },);
        expect(calls,).toBe(RETRIED_CALL_COUNT,);
      },
    },),
    it({
      name: 'does not retry when the response says it should not',
      fn: async (): Promise<void> => {
        /**
         Requests pi's loop made for a 503 the server marked terminal.
         */
        const { calls, } = await retryCount({
          failure: providerFailure({
            status: 503,
            headers: { 'x-should-retry': 'false', },
          },),
          maxRetries: EXPECTED_PROVIDER_RETRIES,
        },);
        expect(calls,).toBe(UNRETRIED_CALL_COUNT,);
      },
    },),
    it({
      name: 'uses the delay a server states instead of its own backoff',
      fn: async (): Promise<void> => {
        /**
         Requests pi's loop made while the server stated no delay at all.
         */
        const { calls, } = await retryCount({
          failure: providerFailure({
            status: 429,
            headers: { 'retry-after-ms': '0', },
          },),
          maxRetries: EXPECTED_PROVIDER_RETRIES,
        },);
        expect(calls,).toBe(RETRIED_CALL_COUNT,);
      },
    },),
    it({
      name: 'refuses a stated delay above the bound instead of waiting past it',
      fn: async (): Promise<void> => {
        /**
         Requests pi's loop made for a delay the bound refuses.
         */
        const { calls, caught, } = await retryCount({
          failure: providerFailure({
            status: 429,
            headers: { 'retry-after': String(STATED_RETRY_DELAY_S,), },
          },),
          maxRetries: EXPECTED_PROVIDER_RETRIES,
          maxRetryDelayMs: DELAY_BOUND_MS,
        },);
        // Positive control: the header was read, and it is what ended the loop.
        expect(calls,).toBe(UNRETRIED_CALL_COUNT,);
        expect((caught as Error).message,).toContain(
          `Server requested ${String(STATED_RETRY_DELAY_S,)}s retry delay`,
        );
        expect((caught as Error).message,).toContain('(max:',);
      },
    },),
    it({
      name: 'makes no retry when it is asked for none',
      fn: async (): Promise<void> => {
        /**
         Requests pi's loop made while disabled, which is what `main` asks for.
         */
        const { calls, } = await retryCount({
          failure: providerFailure({ status: 503, },),
          maxRetries: 0,
        },);
        // The probe shows a difference: the same failure retried above is not
        // retried here, so a case that counts requests can see the policy.
        expect(calls,).toBe(UNRETRIED_CALL_COUNT,);
      },
    },),
  ],
},);

//endregion pi's classifier
