/**
 Pi extension entry for rate-limit fallback between the declared writer and reviewer members.
 @module
 */

import {
  lazyStream,
  type Api,
  type ApiStreamOptions,
  type AssistantMessageEvent,
  type AssistantMessageEventStream,
  type Model,
  type Provider,
  type SimpleStreamOptions,
  type TranscriptContext,
} from '@earendil-works/pi-ai';
import type { ExtensionVirtualModel, } from '@earendil-works/pi-coding-agent';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  emptyAllowanceCache,
} from './allowance-loss-order.ts';
import {
  dispatchRequest,
} from './dispatch-request.ts';
import {
  type MemberLimitsReader,
  NO_LIMITS,
  poolModels,
  PROVIDER_ID,
} from './model-pools.ts';
import type { RoutingRegistry, } from './quota-endpoints.ts';
import { retryWaitsOf, } from './provider-window-wait.ts';
import {
  PoolDispatchError,
  type RoutingSession,
} from './routing-session.ts';
import {
  type PoolVirtualModel,
  registerVirtualModels,
} from './virtual-models.ts';

export { PROVIDER_ID, } from './model-pools.ts';

/**
 The two pools and their ordered members, exported so the built-artifact tests reach the shipped order.

 @internal
 */
export {
  type Member,
  POOL_DEFINITIONS,
  type PoolDefinition,
  poolMembers,
} from './model-pools.ts';

/**
 The native virtual models Pi selects, exported so the built-artifact tests reach the route.

 @internal
 */
export {
  PoolCatalogError,
  registerVirtualModels,
  virtualModelDefinitions,
  type PoolVirtualModel,
} from './virtual-models.ts';

/**
 Pi's own fallback window and output cap, as the build read them from the installed release, exported
 so the suites hold the pool's advertisement to what the build took rather than to a typed copy.

 @internal
 */
export {
  PI_FALLBACK_CONTEXT_WINDOW,
  PI_FALLBACK_MAX_TOKENS,
} from './pi-fallback-limits.generated.ts';

/**
 The generated module's rendering and write, exported so the built-artifact control runs two writes
 at once on one target: no shipped consumer reads either.

 @internal
 */
export {
  renderGeneratedModule,
  writeGeneratedModule,
} from './render-pi-fallback-limits-module.ts';

/**
 Response timing parsed into a reset time, exported so the built-artifact tests reach it.

 @internal
 */
export { headerReset, } from './rate-limit-evidence.ts';

/**
 How long the pool holds a member whose last request failed without naming a time, exported so the
 suites use the shipped value.

 @internal
 */
export { FAILED_REQUEST_HOLD_MS, } from './rate-limit-evidence.ts';

/**
 Pi's own retry timing, exported so the suites derive their fixtures from the shipped reading rather
 than a copy of it.

 @internal
 */
export {
  longestRetryWaitMs,
  requestWaitBudget,
  retryWaitsOf,
  waitDuration,
} from './provider-window-wait.ts';

/**
 Pi's retry settings as the pool reads them, exported so a stand-in host reports the same shape a real
 one does.

 @internal
 */
export type { RetryWaitSettings, } from './provider-window-wait.ts';

/**
 The lane reading of one NeuralWatt rate-limit response, exported because no shipped pool asks the
 standard lane since 2026-12-15 and the suites must still reach that branch.

 @internal
 */
export { neuralWattEvidence, } from './quota-endpoints.ts';

/**
 Minimum interval between two quota reads of one member, exported so the suites use the shipped
 value.

 @internal
 */
export { QUOTA_READ_INTERVAL_MS, } from './member-capacity.ts';

/**
 Bounded interval between allowance-loss quota reads, exported so the suites use the shipped value.

 @internal
 */
export { ALLOWANCE_QUOTA_REFRESH_MS, } from './allowance-loss-order.ts';

/**
 Whether a NeuralWatt model id is covered by today's daily free energy, exported so the suites drive
 the shipped reading rather than a copy of it.

 @internal
 */
export { isModelCoveredByDailyFreeEnergy, } from './neuralwatt-daily-free-energy.ts';

/**
 Parse NeuralWatt's daily free energy block, exported so the suites drive the shipped reading rather
 than a copy of it.

 @internal
 */
export { dailyFreeEnergyReading, } from './neuralwatt-daily-free-energy.ts';

/**
 Parse Synthetic's weekly block into the time its next regeneration tick would be lost, exported so
 the suites drive the shipped reading rather than a copy of it.

 @internal
 */
export { syntheticAllowanceLoss, } from './allowance-loss-quotas.ts';

/**
 Parse OpenCode Go's monthly usage meter into the time its unused allowance is lost, exported so the
 suites drive the shipped reading rather than a copy of it.

 @internal
 */
export { openCodeGoAllowanceLoss, } from './allowance-loss-quotas.ts';

/**
 How large one request is before a member is asked to hold it, exported so the suites reach the
 shipped estimate.

 @internal
 */
export { estimateRequestTokens, } from './request-size.ts';

/**
 The failure a pool raises when no member can hold a request, and its wording, exported so a control
 can hold both against Pi's own overflow detector instead of a copy of its list.

 @internal
 */
export {
  OVERFLOW_WORDING,
  RequestTooLargeError,
  requestTooLargeMessage,
} from './request-too-large.ts';

/**
 Whether one refusal is the member saying the request outgrew its window, exported so the suites drive
 the shipped reading rather than a copy of it.

 @internal
 */
export { isSizeRefusal, } from './rate-limit-evidence.ts';

/**
 Whether one refusal is a member saying it could not complete the request at all, exported so the
 suites drive the shipped reading rather than a copy of it.

 @internal
 */
export { isCompletionFailure, } from './rate-limit-evidence.ts';

/**
 Whether one refusal is a member saying its own inference backend failed, exported so the suites drive
 the shipped reading rather than a copy of it.

 @internal
 */
export { isBackendFailure, } from './rate-limit-evidence.ts';

/**
 Whether one refusal is a member saying it did not begin responding in time, exported so the suites
 drive the shipped reading rather than a copy of it.

 @internal
 */
export { isNoResponseInTimeFailure, } from './rate-limit-evidence.ts';

/**
 The sentences one member answers with when its own serving fails, and the reading of each, exported so
 the suites hold every capture to the sentence the pool reads rather than to a copy of it.

 @internal
 */
export {
  answersWithSentence,
  BACKEND_FAILURE_SENTENCE,
  COMPLETION_FAILURE_SENTENCE,
  NO_RESPONSE_IN_TIME_SENTENCE,
  TRANSIENT_PROVIDER_SENTENCES,
  type SentenceReading,
  type TransientProviderSentence,
} from './transient-provider-sentences.ts';

/**
 Whether one status is a member saying its account cannot pay for the request, exported so the suites
 drive the shipped reading rather than a copy of it.

 @internal
 */
export { isSpentQuotaStatus, } from './provider-wire-text.ts';

/**
 Reads one member's limits from the session registry.

 @param registry - the session's live model registry

 @returns reader that zeroes a member the registry does not resolve
 */
function memberLimitsReader({ registry, }: { readonly registry: RoutingRegistry; },): MemberLimitsReader {
  /**
   Registry object the lookup belongs to.
   */
  const owner = registry;
  /**
   Registry lookup bound to its own object, so the reader can be called freely.
   */
  const resolve = owner
    .find
    .bind(owner,);
  return function memberLimits(
    provider: string,
    id: string,
  ): typeof NO_LIMITS {
    /**
     Catalog record Pi resolves for that member, or undefined when it has none.
     */
    const found = resolve(
      provider,
      id,
    );
    if (found === undefined)
      return NO_LIMITS;
    return {
      contextWindow: found.contextWindow,
      maxTokens: found.maxTokens,
    };
  };
}

/**
 Request-time catalog supplied by each started session.
 */
type SessionContext = {
  /**
   Registry operations needed by the pool.
   */
  readonly modelRegistry: RoutingRegistry;
};

/**
 Host capabilities used by this extension, without unrelated command or UI operations.
 */
type FallbackHost = {
  /**
   Make the pool available for model selection.
   */
  readonly registerProvider: (provider: Provider) => void;
  /**
   Make the writer and reviewer virtual models selectable.
   */
  readonly registerVirtualModel: (definition: ExtensionVirtualModel) => void;
  /**
   Bind the registry supplied by the active session.
   */
  readonly on: (
    event: 'session_start',
    handler: (
      event: unknown,
      context: SessionContext
    ) => void
  ) => () => void;
  /**
   Pi's effective settings, read for the retry timing Pi owns.

   Only the retry policy is named: the pool bounds the one wait it takes by the longest delay Pi's own
   retry sleeps between two tries, and reads no other setting.
   */
  readonly getSettings: () => { readonly retry?: { readonly maxAgentDelayMs?: number; }; };
};

//region Register the provider before startup model selection

/**
 Logger for session binding and registration, never credential or transcript data.
 */
const l = tagged({ tag: 'rate-limit-fallback', },);

/**
 Register the keyless pool provider and bind it to the current Pi session.
 Both stream entry points use provider-neutral options because the picker cannot know a member's protocol.

 @param pi - host extension API

 @example
 ```ts
 rateLimitFallbackExtension(pi); // Called by Pi's extension loader.
 ```
 */
export default function rateLimitFallbackExtension(pi: FallbackHost,): void {
  /**
   Tagged logger that names the current operation without exposing credentials.
   */
  const rl = tagged({
    tag: rateLimitFallbackExtension.name,
    l,
  },);
  /**
   Registry and quota cache belonging to the current Pi session.
   */
  const binding: { session?: RoutingSession; } = {};

  /**
   Bridge Pi's synchronous stream entry to asynchronous member dispatch.

   @param model - selected pool model

   @param context - normalized transcript

   @param options - request options

   @returns stream of the eventual member, with no events from discarded attempts
   */
  function route({
    model,
    context,
    options,
  }: {
    readonly model: Model<Api>;
    readonly context: TranscriptContext;
    readonly options?: SimpleStreamOptions;
  },): AssistantMessageEventStream {
    return lazyStream(
      model,
      function prepare(): Promise<AsyncIterable<AssistantMessageEvent>> {
        if (binding.session === undefined)
          return Promise.reject(new PoolDispatchError('The rate-limit-fallback provider requires a started Pi session.',),);
        return Promise.resolve(dispatchRequest({
          session: binding.session,
          model,
          context,
          ...(options === undefined ? {} : { options, }),
        },),);
      },
      undefined,
      options?.signal,
    );
  }

  /**
   Provider object registered with the host.
   */
  const provider: Provider = {
    id: PROVIDER_ID,
    name: 'Rate limit fallback',
    auth: {
      apiKey: {
        name: 'Keyless pool',
        resolve() {
          return Promise.resolve({
            auth: {},
            source: PROVIDER_ID,
          },);
        },
      },
    },
    getModels() {
      // The head registered member's limits, so Pi compacts on the window of the member every request
      // is asked of first; a later member whose own window is smaller is passed over for a request it
      // cannot hold. model-pools' provisional limits stand in before a session binds.
      /**
       Session bound by the last session start, or undefined before one.
       */
      const { session, } = binding;
      return session === undefined
        ? poolModels()
        : poolModels({ readMemberLimits: memberLimitsReader({ registry: session.registry, },), },);
    },
    stream: function streamPool<T extends Api>(
      model: Model<T>,
      context: TranscriptContext,
      options?: ApiStreamOptions<T>,
    ): AssistantMessageEventStream {
      // API-specific controls have no meaning on a pool. Keep only shared request options.
      /**
       Neutral subset of API-specific options understood by every pool member.
       */
      const {
        signal,
        onPayload,
        onResponse,
        onProviderStreamEvent,
        maxTokens,
        fetch,
        timeoutMs,
        maxRetries,
        maxRetryDelayMs,
        sessionId,
      } = options ?? {};
      return route({
        model,
        context,
        options: {
          ...(signal === undefined ? {} : { signal, }),
          ...(onPayload === undefined ? {} : { onPayload, }),
          ...(onResponse === undefined ? {} : { onResponse, }),
          ...(onProviderStreamEvent === undefined ? {} : { onProviderStreamEvent, }),
          ...(maxTokens === undefined ? {} : { maxTokens, }),
          ...(fetch === undefined ? {} : { fetch, }),
          ...(timeoutMs === undefined ? {} : { timeoutMs, }),
          ...(maxRetries === undefined ? {} : { maxRetries, }),
          ...(maxRetryDelayMs === undefined ? {} : { maxRetryDelayMs, }),
          ...(sessionId === undefined ? {} : { sessionId, }),
        },
      },);
    },
    streamSimple(
      model,
      context,
      options,
    ) {
      return route({
        model,
        context,
        ...(options === undefined ? {} : { options, }),
      },);
    },
  };
  pi.registerProvider(provider,);
  // Pi refuses a virtual model whose id a physical model of the same provider holds, so the pools
  // live under their own ids beside the public selections (`model-pools.ts`).
  registerVirtualModels({ host: pi, },);
  rl.debug(`Registered ${PROVIDER_ID}`,);
  pi.on(
    'session_start',
    function bindRegistry(
      _event: unknown,
      context,
    ): void {
      binding.session = {
        registry: context.modelRegistry,
        members: new Map(),
        allowanceCaches: emptyAllowanceCache(),
        waits: retryWaitsOf(
          function piSettings() { return pi.getSettings(); },
        ),
      };
      // Pi composes its model snapshot from getModels() when a provider is registered, so the pool
      // registers again now that the registry is known and the catalog can carry the head registered
      // member's limits instead of the provisional ones. The virtual models carry the same limits, so
      // Pi compacts on the window of the member a request is asked of first.
      pi.registerProvider(provider,);
      registerVirtualModels({
        host: pi,
        readMemberLimits: memberLimitsReader({ registry: context.modelRegistry, },),
      },);
      rl.debug('Bound session model registry',);
    },
  );
}

//endregion Register the provider before startup model selection
