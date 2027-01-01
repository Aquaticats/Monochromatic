/**
 Chooses what the gated host task looks at, from the catalog the host loads.

 The host task asserts that filtering behaved, not which models the catalog holds: a
 catalog that moves must change what the check examines and never whether it holds. So
 every provider, retired id, keeper, and overridden context window is derived here from
 the installed catalog and the package's own retirement rule, and `disposable-host.ts`
 and `verify-probe.ts` carry no catalog fact of their own.

 Two targets are chosen, because the package filters through two mechanisms. The
 retirement target is a provider whose models all carry a usable endpoint, so nothing
 about it depends on the wrapper path. The wrapped target is a provider whose models all
 carry no endpoint, which is the shape only wrapping can filter: a configuration
 registration cannot re-declare a model without one.

 @internal

 @module
 */

import type {
  InstalledCatalog,
  InstalledChatModel,
} from './installed-catalog.ts';
import type {
  Retirement,
  RetirementDecision,
} from './retirement-rule.ts';

//region Types

/**
 Provider whose models all carry no endpoint, so only wrapping can filter it.
 */
export type WrappedTarget =
  | {
    /**
     Discriminator: the loaded catalog holds such a provider.
     */
    readonly kind: 'present';
    /**
     Retirement the rule decided inside that provider.
     */
    readonly retirement: Retirement;
  }
    | {
    /**
     Discriminator: the loaded catalog holds no such provider.
     */
      readonly kind: 'absent';
    /**
     Measured reason, naming what was looked for and how many providers were examined.
     */
      readonly reason: string;
    };

/**
 Model whose `models.json` override proves overrides survive re-registration.
 */
export type OverrideTarget = {
  /**
   Provider owning the model.
   */
  readonly provider: string;
  /**
   API type the overridden model is served under.
   */
  readonly api: string;
  /**
   Id the override names, which filtering must keep.
   */
  readonly modelId: string;
  /**
   Context window the catalog declares for it, which is what the override replaces.
   */
  readonly bundledContextWindow: number;
  /**
   Thinking levels the catalog maps for it, which re-registration must keep.
   */
  readonly thinkingLevels: number;
};

/**
 Everything the gated host task needs to know before it boots a host.
 */
export type HostTargets = {
  /**
   Retirement whose retired id must disappear and whose keeper must survive.
   */
  readonly retirement: Retirement;
  /**
   Endpoint-less provider the wrapper claim is made over.
   */
  readonly wrapped: WrappedTarget;
  /**
   Model the throwaway `models.json` overrides.
   */
  readonly override: OverrideTarget;
};

/**
 Keeper that can carry the `models.json` override, with the retirement it belongs to.
 */
type OverridableRetirement = {
  /**
   Retirement whose keeper the override names.
   */
  readonly retirement: Retirement;
  /**
   Catalog reading of that keeper.
   */
  readonly keeper: InstalledChatModel;
};

/**
 Search every choice shares: the reading, the decision, and the override value.
 */
type ChoiceSearch = {
  /**
   Catalog reading the host loads.
   */
  readonly catalog: InstalledCatalog;
  /**
   Every retirement the rule decided, in catalog order.
   */
  readonly retirements: readonly Retirement[];
  /**
   Context window the throwaway `models.json` sets.
   */
  readonly overriddenContextWindow: number;
};

//endregion Types

//region Guards

/**
 Test whether a model carries an endpoint a configuration registration could re-declare.

 @param model - one model from the catalog reading

 @returns whether the catalog declares a non-empty `baseUrl`

 @example
 ```typescript
 hasUsableEndpoint({ baseUrl: 'https://api.example/v1' } as InstalledChatModel); // true
 ```
 */
function hasUsableEndpoint(model: InstalledChatModel,): boolean {
  return model.baseUrl
    .length
    > 0;
}

/**
 List the providers the rule decided a retirement in, in name order.

 @param retirements - every retirement the rule decided

 @returns provider ids without repeats, sorted by name

 @example
 ```typescript
 providersWithRetirements({ retirements: decision.retirements });
 ```
 */
function providersWithRetirements(
  {
    retirements,
  }: {
    readonly retirements: readonly Retirement[];
  },
): string[] {
  return [...new Set(retirements.map(function onProvider(retirement,) {
    return retirement.provider;
  },),),].toSorted();
}

/**
 Read the chat models one provider holds in the catalog reading.

 @param catalog - catalog reading to search

 @param provider - provider to collect

 @returns models in catalog order

 @example
 ```typescript
 modelsOfProvider({ catalog, provider: 'hyper' });
 ```
 */
function modelsOfProvider(
  {
    catalog,
    provider,
  }: {
    readonly catalog: InstalledCatalog;
    readonly provider: string;
  },
): InstalledChatModel[] {
  return catalog.chatModels
    .filter(function onProvider(model,) {
      return model.provider === provider;
    },);
}

/**
 Test whether no model of a provider carries an endpoint.

 @param models - every chat model that provider holds

 @returns whether the provider holds a model at all and none of them carries a `baseUrl`

 @example
 ```typescript
 isEndpointless({ models }); // true when no model of that provider carries a baseUrl
 ```
 */
function isEndpointless(
  {
    models,
  }: {
    readonly models: readonly InstalledChatModel[];
  },
): boolean {
  return (models.length > 0) && (!models.some(hasUsableEndpoint,));
}

/**
 Read the catalog record of one model.

 The rule builds every row from catalog entries, so both ids of a decision are always in
 the reading it was made over; a miss is a defect in this module rather than a state to
 handle.

 @param catalog - catalog reading to search

 @param retirement - retirement naming the model in its provider and API

 @param modelId - id to read, either the retired id or the keeper

 @returns the record

 @throws when the reading declares no such model, which cannot happen for a decided row

 @example
 ```typescript
 recordOf({ catalog, retirement, modelId: retirement.keeperId });
 ```
 */
function recordOf(
  {
    catalog,
    retirement,
    modelId,
  }: {
    readonly catalog: InstalledCatalog;
    readonly retirement: Retirement;
    readonly modelId: string;
  },
): InstalledChatModel {
  /**
   The record this reading declares, when it declares one.
   */
  const found = catalog.chatModels
    .find(function isNamed(model,) {
      return (model.provider === retirement.provider)
        && (model.api === retirement.api)
        && (model.id === modelId);
    },);
  if (found === undefined) {
    throw new Error(
      `the catalog reading declares no ${retirement.provider}/${retirement.api}/${modelId}, which the rule retired against`,
    );
  }
  return found;
}

//endregion Guards

//region Choice

/**
 Choose the endpoint-less provider the wrapper claim is made over.

 @param search - reading and retirements to search

 @param providers - providers the rule decided a retirement in, in name order

 @returns the chosen retirement, or the measured reason no provider fits

 @example
 ```typescript
 chooseWrapped({ search, providers });
 ```
 */
function chooseWrapped(
  {
    search,
    providers,
  }: {
    readonly search: ChoiceSearch;
    readonly providers: readonly string[];
  },
): WrappedTarget {
  /**
   First provider, in name order, whose models all carry no endpoint.
   */
  const endpointless = providers.find(function everyModelLacksEndpoint(provider,) {
    return isEndpointless({
      models: modelsOfProvider({
        catalog: search.catalog,
        provider,
      },),
    },);
  },);
  if (endpointless === undefined) {
    return {
      kind: 'absent',
      reason: `no provider with a decided retirement has every chat model without a baseUrl; examined ${String(providers.length,)} providers with retirements`,
    };
  }
  /**
   First retirement the rule decided inside that provider.
   */
  const retirement = search.retirements
    .find(function onProvider(candidate,) {
      return candidate.provider === endpointless;
    },);
  if (retirement === undefined) {
    throw new Error(
      `the rule decided no retirement in ${endpointless}, which the provider list it came from contradicts`,
    );
  }
  return {
    kind: 'present',
    retirement,
  };
}

/**
 Choose the retirement whose keeper can carry the `models.json` override.

 A provider is eligible when every model it holds carries a usable endpoint, which keeps
 this target independent of the wrapper path the endpoint-less provider exercises, and
 the keeper must map thinking levels and declare a window other than the override's, so
 neither claim can pass on a value that was already there.

 @param search - reading, retirements, and the override value to search

 @param providers - providers the rule decided a retirement in, in name order

 @param wrapped - endpoint-less provider already chosen, whose retirement is left out

 @returns the chosen retirement with its keeper's catalog reading

 @throws when no provider offers such a keeper, which leaves the task nothing to assert

 @example
 ```typescript
 chooseOverridableRetirement({ search, providers, wrapped });
 ```
 */
function chooseOverridableRetirement(
  {
    search,
    providers,
    wrapped,
  }: {
    readonly search: ChoiceSearch;
    readonly providers: readonly string[];
    readonly wrapped: WrappedTarget;
  },
): OverridableRetirement {
  for (const provider of providers) {
    if ((wrapped.kind === 'present') && (provider
      === wrapped.retirement
        .provider))
      continue;
    /**
     Every chat model this provider holds.
     */
    const models = modelsOfProvider({
      catalog: search.catalog,
      provider,
    },);
    if ((models.length === 0) || (!models.every(hasUsableEndpoint,)))
      continue;
    for (const retirement of search.retirements) {
      if (retirement.provider !== provider)
        continue;
      /**
       Catalog reading of this retirement's keeper.
       */
      const keeper = recordOf({
        catalog: search.catalog,
        retirement,
        modelId: retirement.keeperId,
      },);
      if (keeper.thinkingLevels === 0)
        continue;
      if (keeper.contextWindow === search.overriddenContextWindow)
        continue;
      return {
        retirement,
        keeper,
      };
    }
  }
  throw new Error(
    `no provider with a decided retirement holds only models with a usable baseUrl and a keeper that maps thinking levels and declares a context window other than ${String(search.overriddenContextWindow,)}; examined ${String(providers.length,)} providers with retirements`,
  );
}

/**
 Choose every target the gated host task reads.

 @param catalog - catalog reading the host loads

 @param decision - retirement decision the rule made over that catalog

 @param overriddenContextWindow - context window the throwaway `models.json` sets

 @returns the retirement target, the wrapper target, and the override target

 @throws when no eligible provider carries a keeper that can prove the override survives

 @example
 ```typescript
 chooseHostTargets({ catalog, decision, overriddenContextWindow: OVERRIDDEN_CONTEXT_WINDOW });
 ```
 */
export function chooseHostTargets(
  {
    catalog,
    decision,
    overriddenContextWindow,
  }: {
    readonly catalog: InstalledCatalog;
    readonly decision: RetirementDecision;
    readonly overriddenContextWindow: number;
  },
): HostTargets {
  /**
   Everything the two searches share.
   */
  const search: ChoiceSearch = {
    catalog,
    retirements: decision.retirements,
    overriddenContextWindow,
  };
  /**
   Providers the rule decided a retirement in, in name order.
   */
  const providers = providersWithRetirements({ retirements: decision.retirements, },);
  /**
   Endpoint-less provider, or the reason the loaded catalog holds none.
   */
  const wrapped = chooseWrapped({
    search,
    providers,
  },);
  /**
   Retirement whose keeper can carry the override.
   */
  const chosen = chooseOverridableRetirement({
    search,
    providers,
    wrapped,
  },);
  return {
    retirement: chosen.retirement,
    wrapped,
    override: {
      provider: chosen.keeper
        .provider,
      api: chosen.keeper
        .api,
      modelId: chosen.keeper
        .id,
      bundledContextWindow: chosen.keeper
        .contextWindow,
      thinkingLevels: chosen.keeper
        .thinkingLevels,
    },
  };
}

//endregion Choice
