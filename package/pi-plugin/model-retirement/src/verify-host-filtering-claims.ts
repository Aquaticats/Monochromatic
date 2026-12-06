/**
 What the retirement pass did to the catalog the host loaded.

 Every expected value comes from the catalog read at run time: the rule decides which ids
 must be gone and which keepers must stay, so a catalog that moves changes the ids and
 never the claim. Each claim is also written so an absent model or provider cannot satisfy
 it, which is why every one of them first names what it found before it reports a loss.

 Verification-only: the package entry never imports this module.

 @module
 */

import type {
  ProbedModel,
  Snapshot,
} from './disposable-host.ts';
import type { InstalledCatalog, } from './installed-catalog.ts';
import type {
  Retirement,
  RetirementDecision,
} from './retirement-rule.ts';
import {
  check,
  firstNamed,
  retirementKey,
  type Checks,
} from './verify-host-claim-support.ts';

//region Retirement claims

/**
 Assert that the rule's retired ids left and its keepers stayed.

 @param checks - collector the outcomes are written to

 @param before - snapshot taken before the retirement pass ran

 @param after - snapshot taken after the retirement pass ran

 @param beforeModels - models the host listed before filtering

 @param afterModels - models the host listed after filtering

 @param decision - retirement decision the rule made over the installed catalog

 @param catalog - catalog reading that decided those retirements

 @example
 ```typescript
 assertRetirements({ checks, before, after, beforeModels, afterModels, decision, catalog });
 ```
 */
export function assertRetirements(
  {
    checks,
    before,
    after,
    beforeModels,
    afterModels,
    decision,
    catalog,
  }: {
    readonly checks: Checks;
    readonly before: Snapshot;
    readonly after: Snapshot;
    readonly beforeModels: ReadonlyMap<string, ProbedModel>;
    readonly afterModels: ReadonlyMap<string, ProbedModel>;
    readonly decision: RetirementDecision;
    readonly catalog: InstalledCatalog;
  },
): void {
  /**
   Identities the rule stops offering.
   */
  const retiredKeys = decision.retirements
    .map(function retired(retirement: Retirement,) {
      return retirementKey({
        retirement,
        modelId: retirement.retiredId,
      },);
    },);
  /**
   Identities the rule keeps as each family's winner.
   */
  const keeperKeys = decision.retirements
    .map(function keeper(retirement: Retirement,) {
      return retirementKey({
        retirement,
        modelId: retirement.keeperId,
      },);
    },);
  /**
   Retired ids the host never listed, which would make "absent after" vacuous.
   */
  const absentBefore = retiredKeys.filter(function neverListed(key,) {
    return !beforeModels.has(key,);
  },);
  /**
   Retired ids the host still listed after filtering.
   */
  const stillListed = retiredKeys.filter(function survived(key,) {
    return afterModels.has(key,);
  },);
  /**
   Keepers filtering dropped, which would break the picker.
   */
  const lostKeepers = keeperKeys.filter(function dropped(key,) {
    return !afterModels.has(key,);
  },);
  check({
    checks,
    label: 'catalog readable before filtering',
    result: {
      ok: before.chatModels
        .length
        > 0,
      detail: `${String(before.chatModels
        .length,)} chat models, catalog stamped ${catalog.generatedAt}`,
    },
  },);
  check({
    checks,
    label: 'filtering shrank the catalog',
    result: {
      ok: after.chatModels
        .length
        < before.chatModels
          .length,
      detail: `${String(before.chatModels
        .length,)} -> ${String(after.chatModels
          .length,)} chat models`,
    },
  },);
  check({
    checks,
    label: 'every retired model present before',
    result: {
      ok: (retiredKeys.length > 0) && (absentBefore.length === 0),
      detail: `${String(retiredKeys.length - absentBefore.length,)} of ${String(retiredKeys.length,)} retired ids present before${firstNamed({ keys: absentBefore, },)}`,
    },
  },);
  check({
    checks,
    label: 'every retired model absent after',
    result: {
      ok: stillListed.length === 0,
      detail: `${String(retiredKeys.length - stillListed.length,)} of ${String(retiredKeys.length,)} retired ids gone after filtering${firstNamed({ keys: stillListed, },)}`,
    },
  },);
  check({
    checks,
    label: 'every keeper survives filtering',
    result: {
      ok: (keeperKeys.length > 0) && (lostKeepers.length === 0),
      detail: `${String(keeperKeys.length - lostKeepers.length,)} of ${String(keeperKeys.length,)} keepers still listed${firstNamed({ keys: lostKeepers, },)}`,
    },
  },);
}

//endregion Retirement claims

//region Catalog claims

/**
 Assert that re-registration kept the image and classifier models.

 @param checks - collector the outcomes are written to

 @param before - snapshot taken before the retirement pass ran

 @param after - snapshot taken after the retirement pass ran

 @example
 ```typescript
 assertOtherModelTypes({ checks, before, after });
 ```
 */
export function assertOtherModelTypes(
  {
    checks,
    before,
    after,
  }: {
    readonly checks: Checks;
    readonly before: Snapshot;
    readonly after: Snapshot;
  },
): void {
  check({
    checks,
    label: 'image models survive re-registration',
    result: {
      ok: (before.imageCount > 0) && (after.imageCount === before.imageCount),
      detail: `${String(before.imageCount,)} -> ${String(after.imageCount,)}`,
    },
  },);
  check({
    checks,
    label: 'classifier models survive re-registration',
    result: {
      ok: (before.classifierCount > 0)
        && (after.classifierCount === before.classifierCount),
      detail: `${String(before.classifierCount,)} -> ${String(after.classifierCount,)}`,
    },
  },);
}

/**
 Assert that the pass reported no provider it could not filter.

 @param checks - collector the outcomes are written to

 @param stderr - everything the host wrote to stderr

 @param catalog - catalog reading the pass ran over

 @example
 ```typescript
 assertNoProviderSkipped({ checks, stderr: run.stderr, catalog });
 ```
 */
export function assertNoProviderSkipped(
  {
    checks,
    stderr,
    catalog,
  }: {
    readonly checks: Checks;
    readonly stderr: string;
    readonly catalog: InstalledCatalog;
  },
): void {
  /**
   Whether the pass warned that it left a provider unfiltered.
   */
  const skipped = stderr.includes('skipped ',);
  check({
    checks,
    label: 'no provider was skipped',
    result: {
      ok: !skipped,
      detail: skipped
        ? 'a provider was skipped'
        : `every provider with retirements was filtered, catalog stamped ${catalog.generatedAt}`,
    },
  },);
}

//endregion Catalog claims
