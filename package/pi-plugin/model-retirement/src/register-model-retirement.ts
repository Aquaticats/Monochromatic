/**
 Registration of the retirement pass against pi's session lifecycle.

 The host probe in `doc/planning/pi-model-retirement.md` settled where this can run: an
 extension factory has no catalog read at all, and `session_start` is the earliest event
 carrying `ctx.modelRegistry`. Everything here therefore happens in that handler, which is
 after startup model resolution and after `pi --list-models` has already exited.

 @module
 */

import type {
  ExtensionAPI,
  ProviderConfig,
  SessionStartEvent,
} from '@earendil-works/pi-coding-agent';
import type {
  Api,
  ClassifierApi,
  ClassifierModel,
  ImageApi,
  ImageModel,
  Model,
  Provider,
} from '@earendil-works/pi-ai';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import {
  planProviderFilters,
  type CatalogRead,
  type ComposedProvider,
  type IncumbentConfig,
} from './provider-filter.ts';
import { isComposedProvider, } from './provider-wrapper.ts';
import type { Retirement, } from './retirement-rule.ts';
import type {
  CatalogRefresher,
  ChatModelReader,
  ClassifierModelReader,
  ComposedProviderReader,
  FailedProvider,
  ImageModelReader,
  LiveModelIdentity,
  ProviderConfigReader,
  ProviderRegistrar,
  RegisteredProvider,
  RetirementLog,
  RetirementPassSummary,
  SessionRegistry,
} from './model-retirement-types.ts';
import {
  formatFailedProvider,
  formatLiveModelWarning,
  formatPlanningSummary,
  formatRefreshFailure,
  formatRetirementLine,
  formatSkippedProvider,
} from './retirement-report.ts';

export type {
  CatalogRefresher,
  ChatModelReader,
  ClassifierModelReader,
  ComposedProviderReader,
  FailedProvider,
  ImageModelReader,
  LiveModelIdentity,
  ProviderConfigReader,
  ProviderRegistrar,
  RegisteredProvider,
  RetirementLog,
  RetirementPassSummary,
  SessionRegistry,
} from './model-retirement-types.ts';



//region Registry adaptation

/**
 Test whether an unknown value is a provider configuration this pass can spread.

 @param value - what pi returned for one provider

 @returns whether the value is an object worth layering a model list onto

 @example
 ```typescript
 isProviderConfig({ api: 'pi-messages' }); // true
 ```
 */
function isProviderConfig(value: unknown,): value is ForeignBorrowed<ProviderConfig> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Adapt pi's registry into the narrow reads the planner takes.

 @param chatReader - registry side returning chat models

 @param imageReader - registry side returning image models

 @param classifierReader - registry side returning classifier models

 @param configReader - registry side returning one provider's incumbent configuration

 @param composedReader - registry side returning one provider's composed object

 @returns reads the planner consumes

 @example
 ```typescript
 readsFromRegistry({ chatReader, imageReader, classifierReader, configReader, composedReader });
 ```
 */
export function readsFromRegistry(
  {
    chatReader,
    imageReader,
    classifierReader,
    configReader,
    composedReader,
  }: {
    readonly chatReader: ChatModelReader;
    readonly imageReader: ImageModelReader;
    readonly classifierReader: ClassifierModelReader;
    readonly configReader: ProviderConfigReader;
    readonly composedReader: ComposedProviderReader;
  },
): CatalogRead {
  return {
    readChatModels: function readChatModels(): readonly Model<Api>[] {
      return chatReader.getAll();
    },
    readImageModels: function readImageModels(provider,): readonly ImageModel<ImageApi>[] {
      return imageReader.getModelsOfType(
        'image',
        provider,
      );
    },
    readClassifierModels: function readClassifierModels(provider,): readonly ClassifierModel<ClassifierApi>[] {
      return classifierReader.getModelsOfType(
        'classifier',
        provider,
      );
    },
    readProviderConfig: function readProviderConfig(provider,): IncumbentConfig {
      /**
       Whatever pi holds for this provider.
       */
      const incumbent = configReader.getRegisteredProviderConfig(provider,);
      if (!isProviderConfig(incumbent,))
        return { kind: 'absent', };
      return {
        kind: 'present',
        config: incumbent,
      };
    },
    readComposedProvider: function readComposedProvider(provider,): ComposedProvider {
      /**
       Whatever the registry composed for this provider.
       */
      const composed = composedReader.getProvider(provider,);
      if (!isComposedProvider(composed,))
        return { kind: 'absent', };
      return {
        kind: 'present',
        provider: composed,
      };
    },
  };
}

//endregion Registry adaptation

//region Retirement pass

/**
 Run one retirement pass: plan, register, and log.

 @param read - catalog reads for this pass

 @param refresh - awaited before reading, so `models.json` overrides are applied

 @param registrar - provider re-registration side of pi

 @param liveModel - identity of the model the session is running, when it has one

 @param log - logger the pass reports through

 @returns what the pass retired, registered, skipped, and found running live

 @mutates registrar - replaces the model list of every provider that loses a model

 @example
 ```typescript
 await applyRetirements({ read, refresh, registrar, log });
 ```
 */
export async function applyRetirements(
  {
    read,
    refresh,
    registrar,
    liveModel,
    log,
  }: {
    readonly read: CatalogRead;
    readonly refresh: () => Promise<void>;
    readonly registrar: ProviderRegistrar;
    readonly liveModel?: LiveModelIdentity;
    readonly log: RetirementLog;
  },
): Promise<RetirementPassSummary> {
  try {
    await refresh();
  } catch (error) {
    log.warn(formatRefreshFailure({ reason: caughtValueText(error,), },),);
  }
  /**
   Plans and retirements for the catalog as it stands now.
   */
  const planning = planProviderFilters({ read, },);
  /**
   Providers this pass filtered, with the mechanism used for each.
   */
  const registeredProviders: RegisteredProvider[] = [];
  /**
   Providers pi refused to re-register, each reported and then skipped so one bad provider
   cannot leave the rest of the catalog unfiltered.
   */
  const failedProviders: FailedProvider[] = [];
  for (const plan of planning.plans) {
    try {
      if (plan.kind === 'config')
        registrar.registerConfig({
          name: plan.provider,
          config: plan.config,
        },);
      else
        registrar.registerProviderObject({ provider: plan.wrapped, },);
      registeredProviders.push({
        provider: plan.provider,
        kind: plan.kind,
      },);
    } catch (error) {
      failedProviders.push({
        provider: plan.provider,
        reason: caughtValueText(error,),
      },);
    }
  }
  log.info(formatPlanningSummary({
    counts: {
      planCount: planning.plans
        .length,
      retirementCount: planning.retirements
        .length,
      abstentions: planning.abstentions,
    },
  },),);
  for (const retirement of planning.retirements)
    log.debug(formatRetirementLine({ retirement, },),);
  for (const skipped of planning.skippedProviders)
    log.warn(formatSkippedProvider({ skipped, },),);
  for (const failed of failedProviders)
    log.warn(formatFailedProvider({ failed, },),);
  /**
   Retirement matching the session's live model, when the session started on one.
   */
  const liveModelRetirement = liveModel === undefined
    ? undefined
    : planning.retirements
      .find(function matchesLiveModel(retirement,) {
        return (retirement.provider === liveModel.provider)
          && (retirement.retiredId === liveModel.id);
      },);
  if (liveModelRetirement !== undefined)
    log.warn(formatLiveModelWarning({ retirement: liveModelRetirement, },),);
  return {
    retirements: planning.retirements,
    registeredProviders,
    skippedProviders: planning.skippedProviders,
    failedProviders,
    ...(liveModelRetirement === undefined ? {} : { liveModelRetirement, }),
  };
}

/**
 Register the `session_start` handler that retires superseded models.

 @param pi - pi extension API

 @param logger - package logger the handler re-tags; defaults to a tag for this package

 @mutates pi - `pi.on` registers the session-start handler and the handler calls
 `pi.registerProvider`

 @example
 ```typescript
 registerModelRetirement({ pi });
 ```
 */
export function registerModelRetirement(
  {
    pi,
    logger = tagged({ tag: 'pi-model-retirement', },),
  }: {
    readonly pi: ForeignBorrowed<ExtensionAPI>;
    readonly logger?: Logger;
  },
): void {
  /**
   Both provider registration forms forwarded to pi, hoisted so their scope is the one
   holding the borrowed API handle.
   */
  const registrar: ProviderRegistrar = {
    registerConfig: function registerConfig(
      {
        name,
        config,
      }: {
        readonly name: string;
        readonly config: ProviderConfig;
      },
    ): void {
      pi.registerProvider(
        name,
        config,
      );
    },
    registerProviderObject: function registerProviderObject(
      {
        provider,
      }: {
        readonly provider: Provider;
      },
    ): void {
      pi.registerProvider(provider,);
    },
  };

  pi.on(
    'session_start',
    async function onSessionStart(
      _event: ForeignBorrowed<SessionStartEvent>,
      ctx,
    ): Promise<void> {
      /**
       Logger tagged for this handler, so records name the package and the entry point.
       */
      const scoped = tagged({
        tag: onSessionStart.name,
        l: logger,
      },);
      /**
       Registry the session started against.
       */
      const registry: SessionRegistry = ctx.modelRegistry;
      /**
       Identity of the model the session runs, absent when none is resolved yet.
       */
      const liveModel = ctx.model === undefined
        ? undefined
        : {
          provider: ctx.model
            .provider,
          id: ctx.model
            .id,
        };
      await applyRetirements({
        read: readsFromRegistry({
          chatReader: registry,
          imageReader: registry,
          classifierReader: registry,
          configReader: registry,
          composedReader: registry,
        },),
        refresh: async function refreshCatalog() {
          await registry.refresh({ allowNetwork: false, },);
        },
        registrar,
        ...(liveModel === undefined ? {} : { liveModel, }),
        log: {
          info: function reportInfo(message,) {
            scoped.info(message,);
          },
          debug: function reportDebug(message,) {
            scoped.debug(message,);
          },
          warn: function reportWarn(message,) {
            scoped.warn(message,);
          },
        },
      },);
    },
  );
}

//endregion Retirement pass
