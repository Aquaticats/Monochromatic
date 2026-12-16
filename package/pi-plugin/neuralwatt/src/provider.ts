/**
 Hand-built pi provider for the NeuralWatt route.

 The provider serves the catalog its construction was handed, or the recording
 the build wrote when it is handed none, and replaces that catalog from the live
 listing through `refreshModels`,
 publishing only `update` so pi's model stores stay untouched
 (owner answer `persist` in `doc/planning/neuralwatt-pi-plugin.md`).
 The start read in `start-catalog.ts` decides which catalog a start serves; a
 refresh that cannot answer keeps the served catalog.

 @module
 */

import {
  NEURALWATT_BASE_URL,
  NEURALWATT_ROUTE,
  fetchNeuralWattListing,
  mapNeuralWattListing,
  neuralWattListingRecording,
  type NEURALWATT_API,
  type NeuralWattListingFetcher,
} from '@monochromatic-dev/agent-harness-shared-neuralwatt-listing/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';
import { openAICompletionsApi, } from '@earendil-works/pi-ai/api/openai-completions.lazy';
import type {
  ApiKeyAuth,
  ApiStreamOptions,
  AssistantMessageEventStream,
  Model,
  Provider,
  RefreshModelsContext,
  SimpleStreamOptions,
  TranscriptContext,
} from '@earendil-works/pi-ai';
import {
  NEURALWATT_PROVIDER_NAME,
} from './constants.ts';
import {
  projectNeuralWattModels,
  type NeuralWattPiModel,
} from './projection.ts';

//region Types

/**
 pi provider the extension registers for the NeuralWatt route.
 */
export type NeuralWattPiProvider = Provider<typeof NEURALWATT_API>;

/**
 Provider plus the teardown hook the session lifecycle drives.
 */
export type NeuralWattProviderRuntime = {
  /**
   Provider object handed to `pi.registerProvider`.
   */
  readonly provider: NeuralWattPiProvider;
  /**
   Abort any in-flight listing refresh, idempotent.
   */
  readonly abortInFlightRefresh: () => void;
};

/**
 Private catalog state one provider owns.
 A plain state object keeps the refresh loop free of root bindings while
 still carrying the catalog and the in-flight cancellation.
 */
type NeuralWattProviderState = {
  /**
   Served catalog, replaced only inside a published update callback.
   */
  models: NeuralWattPiModel[];
  /**
   Cancellation for the refresh currently running, absent when idle.
   */
  inFlight?: AbortController;
};

//endregion Types

//region Catalog state

/**
 Recording catalog the provider serves when its construction is handed none.

 @returns the projected recording the last build wrote, in listing order
 */
function recordingModels(): NeuralWattPiModel[] {
  return projectNeuralWattModels({
    facts: mapNeuralWattListing({ listing: neuralWattListingRecording, },),
  },);
}

//endregion Catalog state

//region Transport

/**
 Default listing transport: the runtime fetch against the public listing
 endpoint.

 @param options - endpoint and the fetch's own abort signal

 @returns the runtime's response promise
 */
function runtimeListingFetch(options: {
  readonly url: string;
  readonly signal: AbortSignal;
},): ReturnType<NeuralWattListingFetcher> {
  return globalThis.fetch(
    options.url,
    { signal: options.signal, },
  );
}

/**
 Compose the listing fetcher so the host's abort signal reaches the transport
 alongside the fetch's own timeout signal.

 @param fetcher - transport override, defaulting to the runtime fetch

 @param signal - cancellation this refresh owns

 @returns a fetcher whose requests die with either signal

 @example
 ```typescript
 const fetcher = composeFetcher({ signal: controller.signal });
 ```
 */
function composeFetcher({
  fetcher,
  signal,
}: {
  readonly fetcher?: NeuralWattListingFetcher;
  readonly signal: AbortSignal;
},): NeuralWattListingFetcher {
  /**
   Transport every request goes through.
   */
  const transport: NeuralWattListingFetcher = fetcher ?? runtimeListingFetch;
  return function composedNeuralWattListingFetch(options: {
    readonly url: string;
    readonly signal: AbortSignal;
  },): ReturnType<NeuralWattListingFetcher> {
    return transport({
      url: options.url,
      signal: AbortSignal.any([
        options.signal,
        signal,
      ],),
    },);
  };
}

//endregion Transport

//region Provider construction

/**
 Build the NeuralWatt provider with its private catalog state.

 @param logger - package logger, re-tagged per entry point

 @param apiKeyAuth - credential seam pi resolves per request

 @param initialModels - catalog the provider serves until a refresh answers,
 as the start read decided; the build's recording when absent

 @param fetcher - listing transport override for tests

 @param timeoutMs - listing fetch bound override for tests

 @returns the provider object and its in-flight teardown hook

 @example
 ```typescript
 const { provider } = createNeuralWattProvider({ logger, apiKeyAuth, initialModels });
 ```
 */
export function createNeuralWattProvider({
  logger,
  apiKeyAuth,
  initialModels,
  fetcher,
  timeoutMs,
}: {
  readonly logger: Logger;
  readonly apiKeyAuth: NonNullable<ApiKeyAuth>;
  readonly initialModels?: readonly NeuralWattPiModel[];
  readonly fetcher?: NeuralWattListingFetcher;
  readonly timeoutMs?: number;
},): NeuralWattProviderRuntime {
  /**
   Logger tagged for this construction, so records name the provider seam.
   */
  const l = tagged({
    tag: createNeuralWattProvider.name,
    l: logger,
  },);
  /**
   Private catalog state, seeded from the catalog this construction was handed
   or from the recording the build wrote.
   */
  const state: NeuralWattProviderState = {
    models: initialModels === undefined ? recordingModels() : [...initialModels,],
  };
  /**
   OpenAI-completions stream implementation the provider delegates to.
   */
  const streams = openAICompletionsApi();
  /**
   Provider object pi registers and dispatches through.
   */
  const provider: NeuralWattPiProvider = {
    id: NEURALWATT_ROUTE,
    name: NEURALWATT_PROVIDER_NAME,
    baseUrl: NEURALWATT_BASE_URL,
    auth: { apiKey: apiKeyAuth, },
    getModels: function getNeuralWattModels(): NeuralWattPiModel[] {
      return state.models;
    },
    getAllModels: function getAllNeuralWattModels(): NeuralWattPiModel[] {
      return state.models;
    },
    stream: function streamNeuralWatt<T extends typeof NEURALWATT_API>(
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
    streamSimple: function streamSimpleNeuralWatt(
      model: Model<typeof NEURALWATT_API>,
      context: TranscriptContext,
      options?: SimpleStreamOptions,
    ): AssistantMessageEventStream {
      return streams.streamSimple(
        model,
        context,
        options,
      );
    },
    refreshModels: async function refreshNeuralWattModels(
      context: RefreshModelsContext,
    ): Promise<void> {
      /**
       Logger tagged for this refresh, so records name the entry point.
       */
      const rl = tagged({
        tag: refreshNeuralWattModels.name,
        l,
      },);
      if (context.signal
        .aborted)
        return;
      if (!context.allowNetwork) {
        rl.debug(
          'refresh skipped: the host forbids network access, so the served catalog stands',
        );
        return;
      }
      /**
       Cancellation for this refresh, chained to the host's signal below.
       */
      const controller = new AbortController();
      state.inFlight
        ?.abort();
      state.inFlight = controller;
      /**
       Host-abort listener this refresh registers and then removes, declared
       before its first use.
       */
      function onHostAbort(): void {
        controller.abort();
      }
      context.signal
        .addEventListener(
        'abort',
        onHostAbort,
        { once: true, },
        );
      try {
        /**
         Live listing entries, bounded and abortable through the composed
         fetcher.
         */
        const listing = await fetchNeuralWattListing({
          fetcher: composeFetcher({
            ...(fetcher === undefined ? {} : { fetcher, }),
            signal: controller.signal,
          },),
          ...(timeoutMs === undefined ? {} : { timeoutMs, }),
        },);
        /**
         Live catalog the listing earns under the shared mapping.
         */
        const next = projectNeuralWattModels({
          facts: mapNeuralWattListing({ listing, },),
        },);
        if (next.length === 0)
          rl.warn(
            'live listing mapped to zero serviceable models, so the served catalog stands',
          );
        else {
          await context.publish({
            update: function replaceServedCatalog(): void {
              state.models = next;
            },
          },);
          rl.debug(
            `served catalog replaced with ${String(next.length,)} live models`,
          );
        }
      } catch (error) {
        rl.warn(
          `live listing refresh failed, so the served catalog stands: ${caughtValueText(error,)}`,
        );
      }
      /**
       Lifecycle cleanup runs on both the published and the failed path,
       since the guarded region above returns on neither.
       */
      context.signal
        .removeEventListener(
        'abort',
        onHostAbort,
        );
      delete state.inFlight;
    },
  };
  return {
    provider,
    abortInFlightRefresh: function abortInFlightRefresh(): void {
      state.inFlight
        ?.abort();
    },
  };
}

//endregion Provider construction
