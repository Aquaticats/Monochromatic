/**
 Tests that the Vercel Token Pass provider exposes the gateway's refusals the
 way Pi's retry classifier and `package/pi-plugin/rate-limit-fallback` read them.

 Each case drives the provider's own `streamSimple` over Pi's installed
 anthropic-messages adapter with an injected fetch, so the error text, exposed
 response status and headers come from the real producer rather than a copy.
 The response bodies are stand-ins built from the documented refusals
 (https://vercel.com/docs/ai-gateway/token-pass/models-and-routing,
 last updated 2026-12-17): no request used a real key or reached the gateway.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  normalizeContext,
  type ApiKeyAuth,
  type AssistantMessage,
} from '@earendil-works/pi-ai';
import {
  isRetryableAssistantError,
} from '@earendil-works/pi-ai/utils/retry';
import type {
  Logger,
} from '@monochromatic-dev/logger-core/ts';
import {
  createVercelTokenPassProvider,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 Retry-After seconds the stand-in 429 response carries.
 A fixture value chosen so the test can read it back unchanged.
 */
const RETRY_AFTER_SECONDS = '120';

/**
 Stand-in message for the 5-hour window refusal, from the Vercel Token Pass
 models-and-routing page's "5-hour window limit" section.
 */
const RATE_LIMIT_MESSAGE = 'Your Vercel Token Pass 5-hour limit is used up. Reset at 2026-12-20T00:00:00Z.';

/**
 Stand-in message for the monthly allowance used-up refusal, from the page's
 `no_providers_available` table.
 */
const ALLOWANCE_USED_MESSAGE = 'Your Vercel Token Pass credits are used up until your next billing cycle.';

/**
 Stand-in message for a non-featured model on a Token Pass-scoped key, from the
 same table.
 */
const NON_FEATURED_MESSAGE = 'This API key is scoped to Vercel Token Pass and can only be used with Token Pass models.';

/**
 HTTP status of a rate limit.
 */
const RATE_LIMIT_STATUS = 429;

/**
 HTTP status of a Token Pass scope or allowance refusal.
 */
const SCOPE_REFUSAL_STATUS = 403;

//endregion Constants

//region Fixtures

/**
 Discards one log message.
 */
function discardLogMessage(): void {}

/**
 Silent logger the request tests run under.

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
 Api-key auth stub; these tests pass the key directly on the stream options.

 @returns an auth object whose resolve reports nothing configured
 */
function fixtureApiKeyAuth(): NonNullable<ApiKeyAuth> {
  return {
    name: 'fixture key',
    resolve: function resolve(): Promise<undefined> {
      return Promise.resolve(undefined,);
    },
  };
}

/**
 One captured `onResponse` callback argument.
 */
type CapturedResponse = {
  readonly status: number;
  readonly headers: Readonly<Record<string, string>>;
};

/**
 Build a gateway error body in the shape the Vercel docs describe:
 `{ type: "error", error: { type, message } }`.

 @param errorType - gateway error type

 @param message - gateway error message

 @returns serialized response body

 @example
 ```typescript
 const body = gatewayErrorBody({ errorType: 'rate_limit_exceeded', message: '...' });
 ```
 */
function gatewayErrorBody({
  errorType,
  message,
}: {
  readonly errorType: string;
  readonly message: string;
},): string {
  return JSON.stringify({
    type: 'error',
    error: {
      type: errorType,
      message,
    },
  },);
}

/**
 Drain one provider request against a fixed failure response.

 @param options - status, body and headers the stand-in response carries

 @returns the terminal assistant message and the response callback records

 @example
 ```typescript
 const { message, responses } = await requestRefusal({ status: 429, body, headers });
 ```
 */
async function requestRefusal({
  status,
  body,
  headers,
}: {
  readonly status: number;
  readonly body: string;
  readonly headers?: Readonly<Record<string, string>>;
},): Promise<{
  readonly message: AssistantMessage;
  readonly responses: readonly CapturedResponse[];
}> {
  /**
   Provider under test with the real installed catalog.
   */
  const { provider, } = createVercelTokenPassProvider({
    logger: fixtureLogger(),
    apiKeyAuth: fixtureApiKeyAuth(),
  },);
  /**
   First featured model the provider serves.
   */
  const [model,] = provider.getModels();
  if (model === undefined)
    throw new Error('the provider listed no model for the refusal test',);
  /**
   Response callback records, in call order.
   */
  const responses: CapturedResponse[] = [];
  /**
   Normalized transcript one refusal answers.
   */
  const context = normalizeContext({
    messages: [{
      role: 'user',
      content: 'Fixture question.',
      timestamp: Date.now(),
    },],
  },);
  /**
   Terminal message the stream produced.
   */
  const message = await provider.streamSimple(
    model,
    context,
    {
      apiKey: 'fixture-key',
      fetch: function fetch(): Promise<Response> {
        return Promise.resolve(new Response(
          body,
          {
            status,
            headers: {
              'content-type': 'application/json',
              ...headers,
            },
          },
        ),);
      },
      onResponse: function onResponse(response,) {
        responses.push({
          status: response.status,
          headers: response.headers ?? {},
        },);
      },
    },
  )
    .result();
  return {
    message,
    responses,
  };
}

//endregion Fixtures

//region Refusal readings

await describe({
  name: 'provider refusals',
  children: [
    it({
      name: 'exposes a 429 with Retry-After as a retryable rate limit, keeping the header for the pool',
      fn: async () => {
        const { message, responses, } = await requestRefusal({
          status: RATE_LIMIT_STATUS,
          body: gatewayErrorBody({
            errorType: 'rate_limit_exceeded',
            message: RATE_LIMIT_MESSAGE,
          },),
          headers: { 'retry-after': RETRY_AFTER_SECONDS, },
        },);
        expect(message.stopReason,)
          .toBe('error',);
        expect(message.errorMessage?.startsWith(`${String(RATE_LIMIT_STATUS,)} `),)
          .toBe(true,);
        expect(isRetryableAssistantError(message,),)
          .toBe(true,);
        expect(responses,)
          .toHaveLength(1);
        expect(responses[0]?.status,)
          .toBe(RATE_LIMIT_STATUS);
        expect(new Headers(responses[0]?.headers,).get('retry-after',),)
          .toBe(RETRY_AFTER_SECONDS);
      },
    },),
    it({
      name: 'exposes the 403 allowance-used answer as a non-retryable quota end',
      fn: async () => {
        const { message, responses, } = await requestRefusal({
          status: SCOPE_REFUSAL_STATUS,
          body: gatewayErrorBody({
            errorType: 'no_providers_available',
            message: ALLOWANCE_USED_MESSAGE,
          },),
        },);
        expect(message.stopReason,)
          .toBe('error',);
        expect(message.errorMessage?.startsWith(`${String(SCOPE_REFUSAL_STATUS,)} `),)
          .toBe(true,);
        expect(isRetryableAssistantError(message,),)
          .toBe(false,);
        expect(responses,)
          .toHaveLength(1);
        expect(responses[0]?.status,)
          .toBe(SCOPE_REFUSAL_STATUS);
      },
    },),
    it({
      name: 'does not retry the 403 non-featured-model refusal either',
      fn: async () => {
        const { message, } = await requestRefusal({
          status: SCOPE_REFUSAL_STATUS,
          body: gatewayErrorBody({
            errorType: 'no_providers_available',
            message: NON_FEATURED_MESSAGE,
          },),
        },);
        expect(message.stopReason,)
          .toBe('error',);
        expect(message.errorMessage?.startsWith(`${String(SCOPE_REFUSAL_STATUS,)} `),)
          .toBe(true,);
        expect(isRetryableAssistantError(message,),)
          .toBe(false,);
      },
    },),
  ],
},);

//endregion Refusal readings
