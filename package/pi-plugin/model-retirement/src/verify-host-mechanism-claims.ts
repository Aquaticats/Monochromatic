/**
 What the two filtering mechanisms did, asserted against the catalog the host loaded.

 Pi can re-register a provider through a configuration or by wrapping its composed
 provider, and the package picks per provider. The override claims prove a `models.json`
 value survives whichever path ran, and the wrapper claims prove the endpoint-less
 provider was filtered by wrapping, the only mechanism that can filter it.

 When the loaded catalog holds no endpoint-less provider, the wrapper claims fail by name
 with the measured reason, so no green can come from a provider that is simply absent.

 Verification-only: the package entry never imports this module.

 @module
 */

import {
  OVERRIDDEN_CONTEXT_WINDOW,
  type ProbedModel,
  type Snapshot,
} from './disposable-host.ts';
import type {
  HostTargets,
  WrappedTarget,
} from './host-verification-targets.ts';
import type { InstalledCatalog, } from './installed-catalog.ts';
import {
  check,
  modelKey,
  retirementKey,
  type Checks,
} from './verify-host-claim-support.ts';

//region Constants

/**
 Label of the claim that the endpoint-less provider was present before wrapping.
 */
const WRAPPED_PRESENT_LABEL = 'endpoint-less provider present before wrapping';

/**
 Label of the claim that wrapping filtered the provider whose models carry no endpoint.
 */
const WRAPPED_FILTERS_LABEL = 'wrapping filters a provider whose models carry no baseUrl';

/**
 Label of the claim that the endpoint-less provider kept its own family winner.
 */
const WRAPPED_KEEPS_LABEL = 'endpoint-less provider keeps its family winner';

//endregion Constants

//region Override claims

/**
 Assert that the `models.json` override reached the host and survived re-registration.

 @param checks - collector the outcomes are written to

 @param beforeModels - models the host listed before filtering

 @param afterModels - models the host listed after filtering

 @param targets - model and catalog window this run overrode

 @example
 ```typescript
 assertOverride({ checks, beforeModels, afterModels, targets });
 ```
 */
export function assertOverride(
  {
    checks,
    beforeModels,
    afterModels,
    targets,
  }: {
    readonly checks: Checks;
    readonly beforeModels: ReadonlyMap<string, ProbedModel>;
    readonly afterModels: ReadonlyMap<string, ProbedModel>;
    readonly targets: HostTargets;
  },
): void {
  /**
   Identity of the overridden model.
   */
  const key = modelKey({
    provider: targets.override
      .provider,
    api: targets.override
      .api,
    id: targets.override
      .modelId,
  },);
  /**
   The overridden model as it was listed before filtering.
   */
  const before = beforeModels.get(key,);
  /**
   The overridden model as it was listed after filtering.
   */
  const after = afterModels.get(key,);
  /**
   Window the catalog declares, which the override must read back as replaced.
   */
  const bundled = targets.override
    .bundledContextWindow;
  check({
    checks,
    label: 'models.json override applied before filtering',
    result: {
      ok: before?.contextWindow === OVERRIDDEN_CONTEXT_WINDOW,
      detail: `${key} contextWindow ${String(before?.contextWindow,)} against bundled ${String(bundled,)}`,
    },
  },);
  check({
    checks,
    label: 'models.json override survives re-registration',
    result: {
      ok: after?.contextWindow === OVERRIDDEN_CONTEXT_WINDOW,
      detail: `${key} contextWindow ${String(after?.contextWindow,)} against bundled ${String(bundled,)}`,
    },
  },);
  check({
    checks,
    label: 'thinking levels survive re-registration',
    result: {
      ok: ((after?.thinkingLevels ?? 0) > 0)
        && (after?.thinkingLevels === before?.thinkingLevels),
      detail: `${key} ${String(before?.thinkingLevels,)} -> ${String(after?.thinkingLevels,)} levels`,
    },
  },);
}

//endregion Override claims

//region Wrapper claims

/**
 Assert that the endpoint-less provider went through the wrapper and kept its winner.

 @param checks - collector the outcomes are written to

 @param before - snapshot taken before the retirement pass ran

 @param beforeModels - models the host listed before filtering

 @param afterModels - models the host listed after filtering

 @param wrapped - provider and retirement this run made the wrapper claim over

 @param catalog - catalog reading that chose it

 @example
 ```typescript
 assertWrapped({ checks, before, beforeModels, afterModels, wrapped, catalog });
 ```
 */
export function assertWrapped(
  {
    checks,
    before,
    beforeModels,
    afterModels,
    wrapped,
    catalog,
  }: {
    readonly checks: Checks;
    readonly before: Snapshot;
    readonly beforeModels: ReadonlyMap<string, ProbedModel>;
    readonly afterModels: ReadonlyMap<string, ProbedModel>;
    readonly wrapped: WrappedTarget;
    readonly catalog: InstalledCatalog;
  },
): void {
  if (wrapped.kind === 'absent') {
    for (const label of [
      WRAPPED_PRESENT_LABEL,
      WRAPPED_FILTERS_LABEL,
      WRAPPED_KEEPS_LABEL,
    ]) {
      check({
        checks,
        label,
        result: {
          ok: false,
          detail: wrapped.reason,
        },
      },);
    }
    return;
  }
  /**
   Retirement the rule decided inside the endpoint-less provider.
   */
  const { retirement, } = wrapped;
  /**
   Id the rule stops offering there.
   */
  const retired = retirementKey({
    retirement,
    modelId: retirement.retiredId,
  },);
  /**
   Family winner the wrapper must keep there.
   */
  const keeper = retirementKey({
    retirement,
    modelId: retirement.keeperId,
  },);
  /**
   Whether pi returned a configuration for the provider, which would open the other path.
   */
  const hasConfig = before.providersWithConfig
    .includes(retirement.provider,);
  /**
   How many chat models the endpoint-less provider holds.
   */
  const held = catalog.chatModels
    .filter(function onProvider(model,) {
      return model.provider === retirement.provider;
    },)
    .length;
  check({
    checks,
    label: WRAPPED_PRESENT_LABEL,
    result: {
      ok: beforeModels.has(retired,),
      detail: `${retired} present=${String(beforeModels.has(retired,))} of ${String(held,)} endpoint-less chat models`,
    },
  },);
  check({
    checks,
    label: WRAPPED_FILTERS_LABEL,
    result: {
      ok: (!afterModels.has(retired,)) && (!hasConfig),
      detail: `${retired} present=${String(afterModels.has(retired,))}, pi returned a configuration for ${retirement.provider}=${String(hasConfig,)}, every chat model of ${retirement.provider} carries an empty baseUrl`,
    },
  },);
  check({
    checks,
    label: WRAPPED_KEEPS_LABEL,
    result: {
      ok: afterModels.has(keeper,),
      detail: `${keeper} present=${String(afterModels.has(keeper,))}`,
    },
  },);
}

//endregion Wrapper claims
