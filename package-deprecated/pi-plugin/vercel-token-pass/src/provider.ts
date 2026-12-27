/**
 Hand-built pi provider for the Vercel Token Pass route.

 The provider serves the featured Token Pass models projected at load time from
 Pi's built-in Vercel AI Gateway catalog,
 streams over the same anthropic-messages API at the same base URL as that
 built-in provider,
 and resolves its own key without reading `AI_GATEWAY_API_KEY`.
 It never persists catalog state, so Pi's model stores stay untouched.

 @module
 */

import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';
import {
  anthropicMessagesApi,
} from '@earendil-works/pi-ai/api/anthropic-messages.lazy';
import type {
  ApiKeyAuth,
  ApiStreamOptions,
  AssistantMessageEventStream,
  Model,
  Provider,
  SimpleStreamOptions,
  TranscriptContext,
} from '@earendil-works/pi-ai';
import {
  type VERCEL_TOKEN_PASS_API,
  VERCEL_TOKEN_PASS_BASE_URL,
  VERCEL_TOKEN_PASS_PROVIDER_ID,
  VERCEL_TOKEN_PASS_PROVIDER_NAME,
} from './constants.ts';
import {
  loadVercelTokenPassModels,
  type VercelAiGatewayCatalog,
  type VercelTokenPassModel,
} from './models.ts';

//region Types

/**
 pi provider the extension registers for the Vercel Token Pass route.
 */
export type VercelTokenPassProvider =
  Provider<typeof VERCEL_TOKEN_PASS_API>;

//endregion Types

//region Provider construction

/**
 Build the Vercel Token Pass provider,
 loading its model rows from Pi's built-in Vercel catalog.

 @param logger - package logger, re-tagged per entry point

 @param apiKeyAuth - credential seam pi resolves per request

 @param catalog - built-in Vercel catalog override for tests

 @param featuredModelIds - featured id list override for tests

 @returns the provider object for `pi.registerProvider`

 @example
 ```typescript
 const { provider } = createVercelTokenPassProvider({ logger, apiKeyAuth });
 ```
 */
export function createVercelTokenPassProvider({
  logger,
  apiKeyAuth,
  catalog,
  featuredModelIds,
}: {
  readonly logger: Logger;
  readonly apiKeyAuth: NonNullable<ApiKeyAuth>;
  readonly catalog?: VercelAiGatewayCatalog;
  readonly featuredModelIds?: readonly string[];
},): {
  readonly provider: VercelTokenPassProvider;
} {
  /**
   Logger tagged for this construction, so records name the provider seam.
   */
  const l = tagged({
    tag: createVercelTokenPassProvider.name,
    l: logger,
  },);
  /**
   Catalog served for the whole life of this provider,
   built from Pi's own installed Vercel rows at load time.
   */
  const models: VercelTokenPassModel[] = loadVercelTokenPassModels({
    logger: l,
    ...(catalog === undefined ? {} : { catalog, }),
    ...(featuredModelIds === undefined ? {} : { featuredModelIds, }),
  },);
  /**
   Anthropic-messages stream implementation the built-in provider uses.
   */
  const streams = anthropicMessagesApi();
  /**
   Provider object pi registers and dispatches through.
   */
  const provider: VercelTokenPassProvider = {
    id: VERCEL_TOKEN_PASS_PROVIDER_ID,
    name: VERCEL_TOKEN_PASS_PROVIDER_NAME,
    baseUrl: VERCEL_TOKEN_PASS_BASE_URL,
    auth: { apiKey: apiKeyAuth, },
    getModels: function getVercelTokenPassModels(): VercelTokenPassModel[] {
      return models;
    },
    getAllModels: function getAllVercelTokenPassModels(): VercelTokenPassModel[] {
      return models;
    },
    stream: function streamVercelTokenPass<T extends typeof VERCEL_TOKEN_PASS_API>(
      model: Model<T>,
      context: TranscriptContext,
      options?: ApiStreamOptions<T>,
    ): AssistantMessageEventStream {
      return streams.stream(
        model,
        context,
        options,
      );
    },
    streamSimple: function streamSimpleVercelTokenPass(
      model: Model<typeof VERCEL_TOKEN_PASS_API>,
      context: TranscriptContext,
      options?: SimpleStreamOptions,
    ): AssistantMessageEventStream {
      return streams.streamSimple(
        model,
        context,
        options,
      );
    },
  };
  return { provider, };
}

//endregion Provider construction
