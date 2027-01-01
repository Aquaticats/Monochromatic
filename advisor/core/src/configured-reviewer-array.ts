/**
 Ordered default-reviewer array resolution for Advisor default calls.

 A configured array restricts the initial reviewer and every serial fallback
 and overlap to its entries in array order. Unresolvable, duplicate, or
 capacity-ineligible entries are skipped and named in the selection reason.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { resolveAdvisorRequestedModel, } from './advisor-requested-model.ts';
import { AdvisorOutputCapacityError, } from './context-capacity-error.ts';
import type { AdvisorModelResolution, } from './ports.ts';
import type {
  AdvisorConfig,
  AdvisorContext,
  AdvisorDefaultReviewerModel,
  AdvisorModelSelection,
  EffectiveModelScope,
  ScopedAdvisorModel,
} from './types.ts';

/**
 Array-resolution module logger root.
 */
const l = tagged({ tag: 'advisor/configured-reviewer-array', },);

/**
 Sentinel returned when the configured default reviewer is not an array.
 */
export const NO_CONFIGURED_REVIEWER_ARRAY: unique symbol = Symbol('advisor/no-configured-reviewer-array');

//region Types

/**
 One configured array entry and the reason it was skipped, when skipped.

 `entry` is present when the key resolved to a scoped model, even when that
 model was later passed over for capacity.
 */
export type ConfiguredReviewerArrayEntry = {
  /**
   Raw configured entry text.
   */
  readonly key: string;
  /**
   Resolved scoped model, absent when the entry did not resolve.
   */
  readonly entry?: ScopedAdvisorModel;
  /**
   Why this entry was passed over, absent when it is a usable candidate.
   */
  readonly skipReason?: string;
};

/**
 Ordered array resolution result: every configured entry plus usable candidates.
 */
export type ConfiguredReviewerArrayResolution = {
  /**
   Every configured entry in array order, with skip reasons where passed over.
   */
  readonly entries: readonly ConfiguredReviewerArrayEntry[];
  /**
   Usable scoped models in configured array order.
   */
  readonly candidates: readonly ScopedAdvisorModel[];
};

/**
 One array candidate paired with serialized context built for its model budget.
 */
export type ConfiguredReviewerArrayContextCandidate = {
  /**
   Configured scoped model.
   */
  readonly scopedModel: ScopedAdvisorModel;
  /**
   Serialized context using this model's budget.
   */
  readonly advisorContext: AdvisorContext;
};

/**
 Array selection result paired with each usable candidate's serialized context.
 */
export type ConfiguredReviewerArrayContextSelection = {
  /**
   Selection fixing array order as both initial and fallback order.
   */
  readonly selection: AdvisorModelSelection;
  /**
   Serialized context for the selected initial reviewer.
   */
  readonly advisorContext: AdvisorContext;
  /**
   Usable candidates in configured array order with their contexts.
   */
  readonly candidates: readonly ConfiguredReviewerArrayContextCandidate[];
};

/**
 One array entry lookup result: a resolved model or a reason it did not resolve.
 */
type ConfiguredArrayEntryLookup = {
  /**
   Resolved scoped model.
   */
  readonly entry: ScopedAdvisorModel;
} | {
  /**
   Why the entry did not resolve.
   */
  readonly skipReason: string;
};

//endregion Types

//region Internal helpers

/**
 Resolve one configured array entry under accepted explicit-model forms.

 @param keyText - trimmed configured entry text

 @param scope - effective scope the default selection may use

 @param modelRegistry - model registry for explicit-slug validation

 @returns resolved scoped model or non-resolution reason
 */
function resolveConfiguredArrayEntry(
  {
    keyText,
    scope,
    modelRegistry,
  }: ForeignBorrowed<Readonly<{
    readonly keyText: string;
    readonly scope: EffectiveModelScope;
    readonly modelRegistry: AdvisorModelResolution;
  }>>,
): ConfiguredArrayEntryLookup {
  try {
    return {
      entry: resolveAdvisorRequestedModel({
        scope,
        requestedSlug: keyText,
        modelRegistry,
      },)
        .selected,
    };
  }
  catch (error) {
    return {
      skipReason: `does not resolve: ${caughtValueText(error,)}`,
    };
  }
}

//endregion Internal helpers

//region Public API

/**
 Whether a configured default reviewer value is an ordered array.

 @param value - configured default reviewer value

 @returns whether callers must use array selection semantics

 @example
 ```typescript
 isConfiguredReviewerArray(['provider/model']); // true
 ```
 */
export function isConfiguredReviewerArray(
  value: AdvisorConfig['defaultReviewerModel'] | AdvisorDefaultReviewerModel,
): value is readonly string[] {
  return Array.isArray(value,);
}

/**
 Resolve configured default-reviewer array entries against one effective scope.

 Returns {@link NO_CONFIGURED_REVIEWER_ARRAY} when the configured value is absent
 or a string, leaving string behavior unchanged. Resolvable entries keep array
 order; each accepted explicit form matches today's single-key resolution.

 @param config - runtime Advisor config

 @param scope - effective scope the default selection may use

 @param modelRegistry - model registry for explicit-slug validation

 @param capacityDiagnostics - model-specific capacity diagnostic keyed by canonical slug

 @returns ordered entries and candidates, or the non-array sentinel

 @example
 ```typescript
 resolveConfiguredReviewerArray({ config, scope, modelRegistry });
 ```
 */
export function resolveConfiguredReviewerArray(
  {
    config,
    scope,
    modelRegistry,
    capacityDiagnostics,
  }: ForeignBorrowed<Readonly<{
    readonly config: AdvisorConfig;
    readonly scope: EffectiveModelScope;
    readonly modelRegistry: AdvisorModelResolution;
    readonly capacityDiagnostics?: ReadonlyMap<string, string>;
  }>>,
): ConfiguredReviewerArrayResolution | typeof NO_CONFIGURED_REVIEWER_ARRAY {
  /**
   Configured value under inspection.
   */
  const configured = config.defaultReviewerModel;
  if (!isConfiguredReviewerArray(configured,))
    return NO_CONFIGURED_REVIEWER_ARRAY;
  /**
   Function-boundary logger for array resolution evidence.
   */
  const innerL = tagged({
    tag: resolveConfiguredReviewerArray.name,
    l,
  },);
  /**
   Every configured entry's outcome in array order.
   */
  const entries: ConfiguredReviewerArrayEntry[] = [];
  /**
   Usable candidates in configured array order.
   */
  const candidates: ScopedAdvisorModel[] = [];
  /**
   Canonical slugs already accepted so duplicates are not asked twice.
   */
  const seenSlugs = new Set<string>();
  for (const key of configured) {
    /**
     Trimmed configured key text used for accepted explicit forms.
     */
    const keyText = key.trim();
    if (keyText
      === '') {
      entries.push({
        key,
        skipReason: 'blank entry',
      },);
      innerL.debug(`defaultReviewerModel array entry ${JSON.stringify(key,)} skipped: blank entry`,);
      continue;
    }
    /**
     Entry resolution outcome under accepted explicit-model forms.
     */
    const resolved = resolveConfiguredArrayEntry({
      keyText,
      scope,
      modelRegistry,
    },);
    if ('skipReason' in resolved) {
      entries.push({
        key,
        skipReason: resolved.skipReason,
      },);
      innerL.debug(`defaultReviewerModel array entry ${JSON.stringify(key,)} skipped: ${resolved.skipReason}`,);
      continue;
    }
    /**
     Resolved scoped model for this entry.
     */
    const { entry, } = resolved;
    /**
     Canonical slug resolved for this configured entry.
     */
    const slug = entry.canonicalSlug;
    if (seenSlugs.has(slug,)) {
      /**
       Duplicate skip reason naming the slug already kept earlier in the array.
       */
      const skipReason = `duplicate of an earlier entry resolving to ${slug}`;
      entries.push({
        key,
        entry,
        skipReason,
      },);
      innerL.debug(`defaultReviewerModel array entry ${JSON.stringify(key,)} skipped: ${skipReason}`,);
      continue;
    }
    seenSlugs.add(slug,);
    /**
     Capacity diagnostic recorded when this model cannot size a review.
     */
    const capacityDiagnostic = capacityDiagnostics
      ?.get(slug,);
    if (capacityDiagnostic
      !== undefined) {
      /**
       Capacity skip reason with the model's own diagnostic.
       */
      const skipReason = `not capacity-eligible: ${capacityDiagnostic}`;
      entries.push({
        key,
        entry,
        skipReason,
      },);
      innerL.debug(`defaultReviewerModel array entry ${JSON.stringify(key,)} skipped: ${skipReason}`,);
      continue;
    }
    entries.push({
      key,
      entry,
    },);
    candidates.push(entry,);
    innerL.debug(`defaultReviewerModel array entry ${JSON.stringify(key,)} resolves as ${slug}`,);
  }
  return {
    entries,
    candidates,
  };
}

/**
 Explain a usable array selection, naming every passed-over entry and why.

 @param resolution - non-empty array resolution

 @returns selection reason naming the fixed candidate order and skipped entries

 @throws when called without a usable candidate

 @example
 ```typescript
 configuredReviewerArrayReason(resolution);
 ```
 */
export function configuredReviewerArrayReason(
  resolution: ConfiguredReviewerArrayResolution,
): string {
  /**
   First usable candidate selected as the initial reviewer.
   */
  const [selected,] = resolution.candidates;
  if (selected
    === undefined)
    throw new Error('advisor: configured defaultReviewerModel array has no usable candidate',);
  /**
   Usable slug order fixing initial reviewer, fallback, and overlap.
   */
  const candidateOrder = resolution.candidates
    .map(function candidateSlug(entry,): string {
      return entry.canonicalSlug;
    },);
  /**
   Passed-over entries naming each skipped key and its reason.
   */
  const skippedLines = resolution.entries
    .filter(function skippedEntry(entry,): boolean {
      return entry.skipReason
        !== undefined;
    },)
    .map(function skippedText(entry,): string {
      return `${JSON.stringify(entry.key,)} skipped (${entry.skipReason})`;
    },);
  /**
   Base reason naming the selected initial reviewer and fixed order.
   */
  const baseReason = `configured defaultReviewerModel array selects ${selected.canonicalSlug} as initial reviewer; candidate order is fixed to the array: ${candidateOrder.join(', ',)}`;
  return skippedLines.length
    === 0 ? baseReason : `${baseReason}; ${skippedLines.join('; ',)}`;
}

/**
 Build the failure message when no configured array entry can answer.

 Every configured entry is named with why it was passed over; an empty array
 names its own refusal instead of falling back to default ranking.

 @param entries - configured entry outcomes in array order

 @returns failure message naming every entry and skip reason

 @example
 ```typescript
 configuredReviewerArrayFailureMessage(resolution.entries);
 ```
 */
export function configuredReviewerArrayFailureMessage(
  entries: readonly ConfiguredReviewerArrayEntry[],
): string {
  if (entries.length
    === 0)
    return 'advisor: configured defaultReviewerModel is an empty array; no reviewer may be asked';
  /**
   Per-entry pass-over lines naming the raw entry and its reason.
   */
  const entryLines = entries
    .map(function entryText(entry,): string {
      return `${JSON.stringify(entry.key,)} (${entry.skipReason ?? 'not selected'})`;
    },);
  return `advisor: configured defaultReviewerModel array has no usable reviewer: ${entryLines.join('; ',)}`;
}

/**
 Build an array-mode selection and candidate list using pre-built model contexts.

 @param resolution - array resolution with at least one usable candidate

 @param contexts - serialized context keyed by canonical model slug

 @returns array-ordered selection, selected context, and candidate contexts

 @throws {@link AdvisorOutputCapacityError} when no entry can answer

 @example
 ```typescript
 buildConfiguredReviewerArrayContextSelection({ resolution, contexts });
 ```
 */
export function buildConfiguredReviewerArrayContextSelection(
  {
    resolution,
    contexts,
  }: ForeignBorrowed<Readonly<{
    readonly resolution: ConfiguredReviewerArrayResolution;
    readonly contexts: ReadonlyMap<string, AdvisorContext>;
  }>>,
): ConfiguredReviewerArrayContextSelection {
  /**
   Usable array candidates in configured order with their built contexts.
   */
  const candidates: ConfiguredReviewerArrayContextCandidate[] = resolution.candidates
    .map(function configuredArrayCandidate(scopedModel,): ConfiguredReviewerArrayContextCandidate {
      /**
       Context built for this usable configured model.
       */
      const advisorContext = contexts.get(scopedModel.canonicalSlug,);
      if (advisorContext
        === undefined)
        throw new AdvisorOutputCapacityError(`${scopedModel.canonicalSlug}: selected without a context budget`,);
      return {
        scopedModel,
        advisorContext,
      };
    },);
  /**
   First usable array candidate selected as the initial reviewer.
   */
  const [selectedCandidate,] = candidates;
  if (selectedCandidate
    === undefined)
    throw new AdvisorOutputCapacityError(configuredReviewerArrayFailureMessage(resolution.entries,),);
  /**
   Fixed candidate order naming every usable array entry.
   */
  const ranking = candidates
    .map(function arrayRankingScore(candidate,): { readonly slug: string } {
      return { slug: candidate.scopedModel
        .canonicalSlug, };
    },);
  return {
    selection: {
      selected: selectedCandidate.scopedModel,
      defaultSelection: {
        selected: selectedCandidate.scopedModel,
        ranking,
        reason: configuredReviewerArrayReason(resolution,),
      },
    },
    advisorContext: selectedCandidate.advisorContext,
    candidates,
  };
}

//endregion Public API
