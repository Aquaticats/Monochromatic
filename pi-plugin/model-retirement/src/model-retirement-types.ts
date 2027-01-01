/**
 Type surface of the model-retirement pass and the pi registry sides it reads.

 @module
 */

import type { ProviderConfig, } from '@earendil-works/pi-coding-agent';
import type {
  Api,
  ClassifierApi,
  ClassifierModel,
  ImageApi,
  ImageModel,
  Model,
  Provider,
} from '@earendil-works/pi-ai';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

import type { SkippedProvider, } from './provider-filter.ts';
import type { Retirement, } from './retirement-rule.ts';

//region Types

/**
 Logger surface this extension writes to.

 Structural rather than imported so a test can fake it without a sink, while the default
 stays a tagged logger from `@monochromatic-dev/logger-core`.
 */
export type RetirementLog = {
  /**
   Report one retirement pass summary.
   */
  readonly info: (message: string,) => void;
  /**
   Report one retirement line.
   */
  readonly debug: (message: string,) => void;
  /**
   Report a provider this pass could not filter, or a session running a retired model.
   */
  readonly warn: (message: string,) => void;
};

/**
 Chat-model read side of pi's registry.
 */
export type ChatModelReader = {
  /**
   Every chat model the registry knows, in registry order.
   */
  readonly getAll: () => readonly Model<Api>[];
};

/**
 Image-model read side of pi's registry.
 */
export type ImageModelReader = {
  /**
   Image models, optionally narrowed to one provider.
   */
  readonly getModelsOfType: (
    type: 'image',
    provider?: string,
  ) => readonly ImageModel<ImageApi>[];
};

/**
 Classifier-model read side of pi's registry.
 */
export type ClassifierModelReader = {
  /**
   Classifier models, optionally narrowed to one provider.
   */
  readonly getModelsOfType: (
    type: 'classifier',
    provider?: string,
  ) => readonly ClassifierModel<ClassifierApi>[];
};

/**
 Provider-config read side of pi's registry.

 Typed as returning `unknown` because pi returns `undefined` for a provider it holds no
 configuration for, and this package models absence with a discriminant rather than a
 nullish union.
 */
export type ProviderConfigReader = {
  /**
   Configuration one extension registered for a provider, when there is one.
   */
  readonly getRegisteredProviderConfig: (name: string,) => unknown;
};

/**
 Composed-provider read side of pi's registry.

 Typed as returning `unknown` for the same reason: `getProvider` returns `undefined` for a
 provider nothing defines.
 */
export type ComposedProviderReader = {
  /**
   Composed provider object for one provider, when there is one.
   */
  readonly getProvider: (name: string,) => unknown;
};

/**
 Provider re-registration side of pi's extension API.

 Pi overloads `registerProvider` on the argument shape, so both forms are exposed: a
 configuration merges over the previous registration, while a provider object replaces the
 native registration for that id.
 */
export type ProviderRegistrar = {
  /**
   Merge one configuration over a provider's previous registration.
   */
  readonly registerConfig: (options: {
    readonly name: string;
    readonly config: ProviderConfig;
  }) => void;
  /**
   Replace one provider with a wrapped provider object.
   */
  readonly registerProviderObject: (options: {
    readonly provider: Provider;
  }) => void;
};

/**
 Catalog refresh side of pi's registry.

 Pi reloads `models.json` asynchronously and its registry documents awaiting `refresh`
 before synchronous reads, so the pass awaits an offline refresh first.
 `modelOverrides` cannot be lost either way: pi applies them after extension model
 replacement (`dist/core/provider-composer.js:337-353`), which the disposable host confirms
 by reporting the overridden 750000 both before and after filtering.
 */
export type CatalogRefresher = {
  /**
   Reload `models.json`, optionally without reaching the network.
   */
  readonly refresh: (options?: {
    readonly allowNetwork?: boolean;
  }) => Promise<unknown>;
};

/**
 Registry sides the session-start handler reads.

 An intersection of the narrow structural readers, so pi's `ModelRegistry` satisfies it
 without this package mirroring a class that carries private members.
 */
export type SessionRegistry = ChatModelReader & ImageModelReader & ClassifierModelReader
  & CatalogRefresher & ProviderConfigReader & ComposedProviderReader;

/**
 Identity of the model a session is currently running.
 */
export type LiveModelIdentity = {
  /**
   Provider serving the model.
   */
  readonly provider: string;
  /**
   Model id.
   */
  readonly id: string;
};

/**
 One provider this pass filtered, and how.
 */
export type RegisteredProvider = {
  /**
   Provider whose models were filtered.
   */
  readonly provider: string;
  /**
   Mechanism used, which decides what pi preserves.
   */
  readonly kind: 'config' | 'wrapper';
};

/**
 One provider pi refused to re-register.
 */
export type FailedProvider = {
  /**
   Provider whose registration threw.
   */
  readonly provider: string;
  /**
   Text of the caught failure.
   */
  readonly reason: string;
};

/**
 Outcome of one retirement pass, returned so tests can assert without a logger.
 */
export type RetirementPassSummary = {
  /**
   Retirements the rule decided.
   */
  readonly retirements: readonly Retirement[];
  /**
   Providers this pass filtered, with the mechanism used for each.
   */
  readonly registeredProviders: readonly RegisteredProvider[];
  /**
   Providers the rule retired models for but that cannot be filtered.
   */
  readonly skippedProviders: readonly SkippedProvider[];
  /**
   Providers pi refused to re-register.
   */
  readonly failedProviders: readonly FailedProvider[];
  /**
   Retirement matching the session's live model, when there is one.
   */
  readonly liveModelRetirement?: Retirement;
};

//endregion Types
