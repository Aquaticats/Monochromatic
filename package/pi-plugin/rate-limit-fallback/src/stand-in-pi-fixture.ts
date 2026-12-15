/**
 Test-only providers and extension API. No transport in this module can reach the network.
 @module
 */

import {
  createAssistantMessageEventStream,
  normalizeContext,
  type Api,
  type AssistantMessage,
  type AssistantMessageEvent,
  type AssistantMessageEventStream,
  type Context,
  type FetchFunction,
  type Model,
  type Provider,
  type ProviderHeaders,
  type SimpleStreamOptions,
  type TranscriptContext,
} from '@earendil-works/pi-ai';
import type {
  ExtensionVirtualModel,
  ModelRegistry,
} from '@earendil-works/pi-coding-agent';
import {
  NEURALWATT_DEEPSEEK_FLEX_MODEL,
  NEURALWATT_DEEPSEEK_STANDARD_MODEL,
  OPENCODE_GO_DEEPSEEK_MODEL,
  type PooledModel,
  QWEN_PLAN_DEEPSEEK_MODEL,
  SYNTHETIC_DEEPSEEK_MODEL,
} from '@monochromatic-dev/pi-shared-model-pool/ts';
import type builtExtension from '../dist/final/node/index.mjs';
import type { RetryWaitSettings, } from '../dist/final/node/index.mjs';

/**
 Only the host capabilities requested by the built extension.
 */
type FallbackHost = Parameters<typeof builtExtension>[0];

/**
 Session handler passed to the stand-in host.
 */
type SessionBinding = Parameters<FallbackHost['on']>[1];

//region Fixtures for real Pi shapes

/**
 Stand-in credential, intentionally different from the virtual provider's caller-supplied key.
 */
export const MEMBER_KEY = 'stand-in-member-key';

/**
 HTTP status used in both adapter and response-hook fixtures.
 */
export const RATE_LIMIT_STATUS = 429;

/**
 Independently pin each expected setup, including authenticated quota origins.
 The OpenAI entry serves the installed-adapter fixtures only: no pool has an OpenAI member.
 The Qwen origin is a stand-in, not the provider's endpoint; the real value is the builtin's
 (`package/pi-plugin/qwen-token-plan-individual/src/constants.ts:46`), and the quota tests never
 reach it because that provider has no quota endpoint.
 */
export const TARGETS: readonly (PooledModel & Readonly<{
  api: string;
  baseUrl: string
}>)[] = [
  {
    provider: 'openai',
    api: 'openai-responses',
    id: 'gpt-6.2-sol',
    baseUrl: 'https://api.openai.com/v1',
  },
  {
    ...QWEN_PLAN_DEEPSEEK_MODEL,
    api: 'openai-completions',
    baseUrl: 'https://qwen.example/v1',
  },
  {
    ...SYNTHETIC_DEEPSEEK_MODEL,
    api: 'openai-completions',
    baseUrl: 'https://api.synthetic.new/v2',
  },
  {
    ...OPENCODE_GO_DEEPSEEK_MODEL,
    api: 'openai-completions',
    baseUrl: 'https://opencode.ai/inference/go/v1',
  },
  {
    ...NEURALWATT_DEEPSEEK_STANDARD_MODEL,
    api: 'openai-completions',
    baseUrl: 'https://api.neuralwatt.com/v1',
  },
  {
    ...NEURALWATT_DEEPSEEK_FLEX_MODEL,
    api: 'openai-completions',
    baseUrl: 'https://api.neuralwatt.com/v1',
  },
];

/**
 Transcript that must survive fallback unchanged.

 Made up: the wording is this fixture's own. Boundary: the exact transcript object reaches a member
 (`doc/captures.md`, "Made-up texts").
 */
export const TRANSCRIPT: TranscriptContext = normalizeContext({
  messages: [
    {
      role: 'system',
      content: 'Fixture system instruction',
      timestamp: 0,
    },
    {
      role: 'user',
      content: 'Fixture request',
      timestamp: 0,
    },
  ],
},);

/**
 Window every stand-in member reports: large enough for a short transcript, small enough to stay a
 stand-in rather than a provider claim.

 Made up: no provider publishes this window. Boundary: the limits the pool advertises and the
 catalog case that computes them (`doc/captures.md`, "Made-up texts").
 */
const STAND_IN_CONTEXT_WINDOW = 16_000;

/**
 Output limit every stand-in member reports.
 */
const STAND_IN_MAX_TOKENS = 256;

/**
 Catalog records used by both stand-in registry and SDK fixtures.
 */
export const PHYSICAL_MODELS: readonly Model<Api>[] = TARGETS.map(function toModel(target,) {
  return {
    ...target,
    name: target.id,
    input: ['text',],
    cost: {
      input: 0,
      output: 0,
      cacheRead: 0,
      cacheWrite: 0,
    },
    reasoning: false,
    contextWindow: STAND_IN_CONTEXT_WINDOW,
    maxTokens: STAND_IN_MAX_TOKENS,
  };
},);

/**
 Model fields the fake assistant response uses, without holding a writable catalog entry.
 */
export type ModelIdentity = Pick<Readonly<Model<Api>>, 'api' | 'id' | 'provider'>;

/**
 Compose a refusal in the forms Pi's installed adapters build.

 The default body message is made up; boundary: the adapter's own formatting, which
 `src/adapter-refusal.unit.test.ts` compares byte for byte (`doc/captures.md`, "Made-up texts").

 The Responses adapter labels a failure it formats as `<Provider> API error (<status>): <body>`, with
 `OpenAI` standing in for the provider id `openai` and the bare provider id for every other provider
 (`@earendil-works/pi-ai` dist/api/openai-responses.js:177 and `formatProviderError` in
 dist/utils/error-body.js). The Completions adapter prefixes only the status.

 @param model - API selection and provider that format the refusal

 @param message - provider's error text inside the HTTP body

 @returns terminal SDK error text

 @example
 ```ts
 rateLimitRefusal({ model: { api: 'openai-responses', provider: 'neuralwatt' } });
 ```
 */
export function rateLimitRefusal({
  model,
  message = 'Too many requests',
}: {
  readonly model: Pick<ModelIdentity, 'api' | 'provider'>;
  readonly message?: string;
},): string {
  /**
   The OpenAI SDK unwraps the HTTP body's `error` field before Pi serializes it.
   */
  const body = JSON.stringify({ message, },);
  if (model.api !== 'openai-responses')
    return `${RATE_LIMIT_STATUS}: ${body}`;
  /**
   Provider label the Responses adapter prints, which spells out `OpenAI`.
   */
  const label = model.provider === 'openai' ? 'OpenAI' : model.provider;
  return `${label} API error (${RATE_LIMIT_STATUS}): ${body}`;
}

/**
 Build a physical answer using the identity from the registry, just as Pi adapters do.

 @param model - provider and model recorded on the response

 @param errorMessage - terminal refusal when supplied

 @returns physical assistant message

 @example
 ```ts
 const answer = assistant({ model });
 ```
 */
export function assistant({
  model,
  errorMessage,
}: {
  readonly model: ModelIdentity;
  readonly errorMessage?: string;
},): AssistantMessage {
  return {
    role: 'assistant',
    provider: model.provider,
    model: model.id,
    api: model.api,
    content: [],
    usage: {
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
    },
    stopReason: errorMessage === undefined ? 'stop' : 'error',
    ...(errorMessage === undefined ? {} : { errorMessage, }),
    timestamp: Date.now(),
  };
}

/**
 Finish a test stream with a normalized result.

 @param stream - destination physical stream

 @param message - result to record and expose

 @example
 ```ts
 finish({ stream, message: assistant({ model }) });
 ```
 */
export function finish({
  stream,
  message,
}: {
  stream: AssistantMessageEventStream;
  message: AssistantMessage;
},): void {
  if (message.stopReason === 'pending')
    throw new Error('Test message must be terminal',);
  stream.push((message.stopReason === 'error') || (message.stopReason === 'aborted')
    ? {
      type: 'error',
      reason: message.stopReason,
      error: message,
    }
    : {
      type: 'done',
      reason: message.stopReason,
      message,
    },);
  stream.end(message,);
}

/**
 Read the events as well as the terminal result, so a hidden duplicate start is detectable.

 @param stream - stream under test

 @returns ordered events and final message

 @example
 ```ts
 const { events, result } = await collect(stream);
 ```
 */
export async function collect(stream: AssistantMessageEventStream,): Promise<{
  readonly events: AssistantMessageEvent[];
  readonly result: AssistantMessage;
}> {
  /**
   Normalized events observed by the consumer in order.
   */
  const events: AssistantMessageEvent[] = [];
  for await (const event of stream)
    events.push(event,);
  return {
    events,
    result: await stream.result(),
  };
}

//endregion Fixtures for real Pi shapes

//region Stand-in extension host

/**
 What the member received from the pool without authentication.
 */
export type MemberCall = {
  readonly model: Model<Api>;
  readonly context: TranscriptContext;
  readonly options?: SimpleStreamOptions;
};

/**
 Return the default fixture quota response when a test does not script quota data.

 @returns unavailable quota response without touching the network
 */
function quotaUnavailable(): Promise<Response> {
  return Promise.resolve(new Response(
    null,
    { status: 503, },
  ),);
}

/**
 Build a fake Pi host that exposes its live registry on session start.

 @param extension - built Pi factory

 @param play - scripted member behavior

 @param models - current registry catalog

 @param fetchQuota - scripted quota responses, defaults to unavailable

 @param resolvedBaseUrl - registry auth endpoint override

 @param resolvedHeaders - header-only registry credential when supplied

 @param resolveAuth - registry authorization override for error-path tests

 @param findModel - catalog lookup override for registry-contract tests

 @param settings - Pi's retry policy the host reports, which bounds the pool's one wait; the default
 names no policy, so the pool reads Pi's own default ceiling

 @param startSession - whether the registration has received a session binding

 @returns provider, request history and controls for the fixture

 @example
 ```ts
 const host = await fixture({ extension, play: ({ model }) => immediate({ model }) });
 ```
 */
export function fixture({
  extension,
  play,
  models = PHYSICAL_MODELS,
  fetchQuota = quotaUnavailable,
  resolvedBaseUrl,
  resolvedHeaders,
  resolveAuth,
  findModel,
  settings = {},
  startSession = true,
}: {
  extension: typeof builtExtension;
  play: (call: MemberCall) => AssistantMessageEventStream;
  models?: readonly Model<Api>[];
  fetchQuota?: FetchFunction;
  resolvedBaseUrl?: string;
  resolvedHeaders?: ProviderHeaders;
  resolveAuth?: ModelRegistry['getApiKeyAndHeaders'];
  findModel?: ModelRegistry['find'];
  settings?: RetryWaitSettings;
  startSession?: boolean;
},): Promise<{
  readonly calls: MemberCall[];
  readonly provider: Provider;
  readonly virtualModels: ExtensionVirtualModel[];
  readonly options: SimpleStreamOptions;
}> {
  /**
   Physical requests, including discarded attempts, captured by the fixture.
   */
  const calls: MemberCall[] = [];
  /**
   Owner of registrations received from the factory.
   */
  const registration: {
    /**
     Provider captured by the fake host.
     */
    provider?: Provider;
    /**
     Handler captured for the active session.
     */
    start?: SessionBinding;
    /**
     Virtual models the extension asked Pi to list, in registration order.
     */
    readonly virtualModels: ExtensionVirtualModel[];
  } = { virtualModels: [], };
  extension({
    getSettings() {
      return settings;
    },
    registerProvider(value: Provider,) {
      registration.provider = value;
    },
    registerVirtualModel(definition: ExtensionVirtualModel,) {
      registration.virtualModels
        .push(definition,);
    },
    on(
      _event: string,
      handler: SessionBinding,
    ) {
      registration.start = handler;
      return function unsubscribe(): void {
        delete registration.start;
      };
    },
  },);
  /**
   Extension entry points required before starting the stand-in session.
   */
  const {
    provider,
    start,
  } = registration;
  if ((provider === undefined) || (start === undefined))
    throw new Error('Expected provider registration and session binding',);
  /**
   Test implementation of the extension's registry boundary.
   */
  const registry: Pick<ModelRegistry, 'find' | 'getApiKeyAndHeaders' | 'streamSimple'> = {
    find(
      providerId,
      id,
    ) {
      if (findModel !== undefined)
        return findModel(
          providerId,
          id,
        );
      for (const model of models) {
        if ((model.provider === providerId) && (model.id === id))
          return model;
      }
      return undefined;
    },
    getApiKeyAndHeaders(model,) {
      if (resolveAuth !== undefined)
        return resolveAuth(model,);
      return Promise.resolve({
        ok: true,
        ...(resolvedHeaders === undefined ? { apiKey: MEMBER_KEY, } : { headers: resolvedHeaders, }),
        ...(resolvedBaseUrl === undefined ? {} : { baseUrl: resolvedBaseUrl, }),
      },);
    },
    streamSimple(
      model: Model<Api>,
      // Pi normalizes the transcript before it reaches a provider, so the boundary
      // hands a member the branded transcript and never a raw context.
      context: TranscriptContext,
      options?: SimpleStreamOptions,
    ) {
      /**
       Captured physical request delivered to the scripted member.
       */
      const call: MemberCall = {
        model,
        ...(options === undefined ? {} : { options, }),
        context,
      };
      calls.push(call,);
      return play(call,);
    },
  };
  if (startSession)
    start(
      {
        type: 'session_start',
        reason: 'startup',
      },
      {
        modelRegistry: registry,
      },
    );
  return Promise.resolve({
    calls,
    provider,
    virtualModels: registration.virtualModels,
    options: { fetch: fetchQuota, },
  },);
}

/**
 Emit a completed response or refusal without using a network.

 @param model - physical model

 @param errorMessage - refusal text when fixture is not a success

 @returns stream with a start and a single terminal event

 @example
 ```ts
 const stream = immediate({ model, errorMessage: '429 fixture limit' });
 ```
 */
export function immediate({
  model,
  errorMessage,
}: {
  readonly model: ModelIdentity;
  readonly errorMessage?: string;
},): AssistantMessageEventStream {
  /**
   Normalized stream whose terminal event decides whether to stop or hand off.
   */
  const stream = createAssistantMessageEventStream();
  /**
   Member-attributed result sent on the fixture stream.
   */
  const message = assistant({
    model,
    ...(errorMessage === undefined ? {} : { errorMessage, }),
  },);
  stream.push({
    type: 'start',
    partial: message,
  },);
  finish({
    stream,
    message,
  },);
  return stream;
}

/**
 Select a catalog model supplied by the extension.

 @param provider - registered pool provider

 @param id - id to verify and retrieve

 @returns registered chat model

 @example
 ```ts
 const writer = poolModel({ provider, id: 'writer' });
 ```
 */
export function poolModel({
  provider,
  id,
}: {
  provider: Provider;
  id: string
},): Model<Api> {
  for (const candidate of provider.getModels()) {
    if (((candidate.type === undefined) || (candidate.type === 'chat')) && (candidate.id === id))
      return candidate;
  }
  throw new Error(`Missing pool model ${id}`,);
}

//endregion Stand-in extension host
