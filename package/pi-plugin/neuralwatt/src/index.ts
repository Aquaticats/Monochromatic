/**
 Pi extension entry point for the NeuralWatt provider.

 The factory is asynchronous and reads the provider's live listing before it
 registers anything, so Pi, which awaits an extension's asynchronous factory
 before it resolves `--model`, resolves a model against the catalog the provider
 serves now (measured 2026-11-30; `start-catalog.ts` records the measurement and
 the Pi source it matches).
 Only when that read fails, times out or maps to no serviceable model does the
 recording the build wrote serve the start, and one line on standard error says
 which of the three happened.
 The `session_start` handler refreshes the catalog from the live listing for
 startup and reload only,
 and `session_shutdown` cancels any in-flight refresh.

 @module
 */

import {
  NEURALWATT_ROUTE,
  type NeuralWattListingFetcher,
} from '@monochromatic-dev/agent-harness-shared-neuralwatt-listing/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { EnvLocalJsonEnvironment, } from '@monochromatic-dev/env-local-json-core/ts';
import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';
import type {
  ExtensionAPI,
  SessionShutdownEvent,
  SessionStartEvent,
} from '@earendil-works/pi-coding-agent';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { createNeuralWattApiKeyAuth, } from './credential.ts';
import { createNeuralWattProvider, } from './provider.ts';
import {
  readStartCatalog,
  type StartCatalog,
} from './start-catalog.ts';

export {
  hasEffortsDict,
  mapNeuralWattModelCost,
  NEURALWATT_OPENAI_COMPLETIONS_COMPAT,
  projectNeuralWattModel,
  projectNeuralWattModels,
  type NeuralWattPiModel,
} from './projection.ts';
export {
  FLEX_10_PRICE_MULTIPLIER,
  POOL_FLEX_MODEL_ID,
  withFlex10Entry,
} from './flex-10-entry-neuralwatt-serves-and-does-not-list.ts';
export {
  readStartCatalog,
  recordingCatalog,
  type StartCatalog,
  type StartCatalogFallbackReason,
} from './start-catalog.ts';
export {
  createNeuralWattApiKeyAuth,
  deriveRepoEnvLocalJsonPath,
  readNeuralWattStoreValue,
  resolveNeuralWattCredential,
  type NeuralWattCredentialResolution,
  type NeuralWattCredentialSource,
  type NeuralWattCredentialSources,
  type NeuralWattStoreRead,
} from './credential.ts';
export {
  createNeuralWattProvider,
  type NeuralWattPiProvider,
  type NeuralWattProviderRuntime,
} from './provider.ts';
export {
  CREDENTIAL_REVALIDATION_INTERVAL_MS,
  ENV_LOCAL_JSON_PATH_VARIABLE,
  NEURALWATT_COST_RATE_ZERO,
  NEURALWATT_CREDENTIAL_GUIDANCE,
  NEURALWATT_CREDENTIAL_NAME,
  NEURALWATT_PROVIDER_NAME,
  PI_SCHEMA_DEFAULT_CONTEXT_WINDOW,
  PI_SCHEMA_DEFAULT_MAX_TOKENS,
  STORE_READ_ATTEMPTS,
  STORE_READ_DEADLINE_MS,
  STORE_READ_RETRY_DELAY_MS,
} from './constants.ts';

//region Types

/**
 What the extension lets a caller override, all of it for tests: a listing
 transport so no suite opens a connection, the read's bound, and the writer the
 one fallback line goes through.

 Production passes nothing.
 */
export type NeuralWattExtensionOptions = {
  /**
   Listing transport override, so a test never opens a connection.
   */
  readonly fetcher?: NeuralWattListingFetcher;
  /**
   Bound on the start read, defaulting to the shared listing bound.
   */
  readonly timeoutMs?: number;
  /**
   Writer the one fallback line goes through, defaulting to standard error.
   */
  readonly writeStandardError?: (line: string) => void;
  /**
   Environment view the credential chain reads its last home from, defaulting to
   this process's own environment.
   */
  readonly environment?: EnvLocalJsonEnvironment;
};

//endregion Types

//region Standard error

/**
 Write one line to standard error, the channel a start's reason is read on: the
 session's own output and any protocol on standard output stay untouched.

 @param line - the line, without its newline
 */
function writeToStandardError(line: string,): void {
  process.stderr
    .write(`${line}\n`,);
}

//endregion Standard error

//region Extension entry

/**
 Build the Pi extension function for the NeuralWatt route.

 @param options - test seams; production passes nothing

 @returns the function Pi calls with its extension API

 @example
 ```typescript
 import extension from '@monochromatic-dev/pi-plugin-neuralwatt';
 await extension(pi);
 ```
 */
export function createNeuralWattPiExtension(
  options: NeuralWattExtensionOptions,
): (pi: ForeignBorrowed<ExtensionAPI>,) => Promise<void> {
  return async function neuralWattProviderExtension(
    pi: ForeignBorrowed<ExtensionAPI>,
  ): Promise<void> {
    /**
     Package logger every seam re-tags.
     */
    const l = tagged({ tag: 'pi-plugin-neuralwatt', },);
    /**
     Credential seam the provider resolves per request.
     */
    const apiKeyAuth = createNeuralWattApiKeyAuth({
      logger: l,
      ...(options.environment === undefined ? {} : { environment: options.environment, }),
    },);
    /**
     Catalog this start serves, read before anything is registered.
     */
    const start: StartCatalog = await readStartCatalog({
      logger: l,
      ...(options.fetcher === undefined ? {} : { fetcher: options.fetcher, }),
      ...(options.timeoutMs === undefined ? {} : { timeoutMs: options.timeoutMs, }),
    },);
    if (start.fallback !== undefined)
      (options.writeStandardError ?? writeToStandardError)(start.fallback
        .message,);
    /**
     Provider carrying the start catalog and its lifecycle teardown hook.
     */
    const {
      provider,
      abortInFlightRefresh,
    } = createNeuralWattProvider({
      logger: l,
      apiKeyAuth,
      initialModels: start.models,
    },);
    pi.registerProvider(provider);
    pi.on(
      'session_start',
      async function onNeuralWattSessionStart(
        event: ForeignBorrowed<SessionStartEvent>,
        ctx,
      ): Promise<void> {
        /**
         Logger tagged for this handler, so records name the entry point.
         */
        const rl = tagged({
          tag: onNeuralWattSessionStart.name,
          l,
        },);
        if ((event.reason !== 'startup')
          && (event.reason !== 'reload')) {
          rl.debug(
            `catalog refresh skipped: session start reason "${event.reason}" is not one this route refreshes on`,
          );
          return;
        }
        try {
          /**
           Registry-driven refresh, which reaches this provider's
           `refreshModels` with pi's own publication context.
           */
          const result = await ctx.modelRegistry
            .refresh({
              providers: [NEURALWATT_ROUTE],
              allowNetwork: true,
              force: true,
            },);
          for (const [failedProvider, error,] of result.errors) {
            rl.warn(
              `catalog refresh reported a failure for "${failedProvider}": ${caughtValueText(error,)}`,
            );
          }
          rl.debug(
            `catalog refresh finished for "${NEURALWATT_ROUTE}" (aborted: ${String(result.aborted,)})`,
          );
        }
        catch (error) {
          rl.warn(
            `catalog refresh failed, so the served catalog stands: ${caughtValueText(error,)}`,
          );
        }
      },
    );
    pi.on(
      'session_shutdown',
      function onNeuralWattSessionShutdown(
        _event: ForeignBorrowed<SessionShutdownEvent>,
      ): void {
        abortInFlightRefresh();
      },
    );
  };
}

/**
 The extension Pi loads: the production seams, nothing overridden.
 */
const neuralWattProviderExtension: (pi: ForeignBorrowed<ExtensionAPI>,) => Promise<void> = createNeuralWattPiExtension({},);

export default neuralWattProviderExtension;

//endregion Extension entry

//region Re-tagged logger type

/**
 Logger shape the seams accept, re-exported so consumers type their own
 injection.
 */
export type NeuralWattLogger = Logger;

//endregion Re-tagged logger type
