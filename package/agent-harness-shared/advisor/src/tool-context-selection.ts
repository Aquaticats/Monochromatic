/**
 Advisor model selection paired with model-budgeted serialized context.
 
 @module
 */

import type { ReadonlyDeep, } from 'type-fest';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import {
  buildAdvisorContext,
  maxContextCharsForAdvisorModel,
} from './context.ts';
import { AdvisorOutputCapacityError, } from './context-capacity-error.ts';
import {
  applyConfiguredInitialReviewer,
  resolveConfiguredDefaultReviewer,
  scopeAvoidingCurrentMainModel,
  scopeIncludingConfiguredReviewer,
  selectAdvisorModel,
} from './advisor-selection.ts';
import { rankDefaultAdvisorCandidates, } from './default-ranking.ts';
import type {
  AdvisorModelResolution,
  AdvisorSessionEntry,
  AdvisorTranscriptSerialization,
} from './ports.ts';
import type {
  AdvisorConfig,
  AdvisorContext,
  AdvisorModelSelection,
  CurrentMainModelIdentity,
  EffectiveModelScope,
  RankAdvisorDefaultCandidates,
  ScopedAdvisorModel,
} from './types.ts';

//region Types

/**
 Selected model paired with serialized context built for that model.
 */
export type AdvisorSelectionContext = {
  /**
   Advisor model selection.
   */
  readonly selection: AdvisorModelSelection;
  /**
   Serialized context using selected model budget.
   */
  readonly advisorContext: AdvisorContext;
  /**
   Candidate evidence snapshots used by default fallback without re-reading the session.
   */
  readonly candidates?: readonly AdvisorContextCandidate[];
};

/**
 Options for selecting model and model-budgeted context together.
 */
export type SelectAdvisorRunContextOptions = ForeignBorrowed<{
  /**
   Session branch entries from the host transcript port.
   */
  readonly branch: readonly ForeignBorrowed<AdvisorSessionEntry>[];
  /**
   Transcript serialization seam used for LLM conversion and token estimates.
   */
  readonly transcript: AdvisorTranscriptSerialization;
  /**
   Runtime Advisor configuration.
   */
  readonly config: AdvisorConfig;
  /**
   Advisor model system prompt.
   */
  readonly advisorSystemPrompt: string;
  /**
   Effective scoped model set.
   */
  readonly scope: ReadonlyDeep<EffectiveModelScope>;
  /**
   Global model registry for explicit slug validation.
   */
  readonly modelRegistry: AdvisorModelResolution;
  /**
   Active primary model to avoid for default selection when possible.
   */
  readonly currentMainModel?: CurrentMainModelIdentity;
  /**
   Optional user-requested model slug.
   */
  readonly requestedSlug?: string;
  /**
   Focused question supplied by the primary agent.
   */
  readonly question?: string;
  /**
   Current Advisor tool call id to omit.
   */
  readonly toolCallId?: string;
  /**
   External default-ranking policy; absent keeps expected-cost ranking (pi behavior).
   */
  readonly rankDefaultCandidates?: RankAdvisorDefaultCandidates;
}>;

/**
 Options for building context for one scoped Advisor model.
 */
type BuildContextForScopedModelOptions = ForeignBorrowed<Readonly<{
  /**
   Session branch entries from the host transcript port.
   */
  readonly branch: readonly AdvisorSessionEntry[];
  /**
   Transcript serialization seam used for LLM conversion and token estimates.
   */
  readonly transcript: AdvisorTranscriptSerialization;
  /**
   Runtime Advisor configuration.
   */
  readonly config: AdvisorConfig;
  /**
   Advisor model system prompt.
   */
  readonly advisorSystemPrompt: string;
  /**
   Scoped Advisor model.
   */
  readonly scopedModel: ScopedAdvisorModel;
  /**
   Focused question supplied by the primary agent.
   */
  readonly question?: string;
  /**
   Current Advisor tool call id to omit.
   */
  readonly toolCallId?: string;
}>>;

/**
 Context candidate for a scoped Advisor model.
 */
export type AdvisorContextCandidate = {
  /**
   Scoped Advisor model.
   */
  readonly scopedModel: ScopedAdvisorModel;
  /**
   Serialized context using scoped model budget.
   */
  readonly advisorContext: AdvisorContext;
};

//endregion Types

//region Candidate lookup

/**
 Return context candidate for selected canonical model slug.
 
 @param candidates - model-budgeted context candidates
 
 @param selectedSlug - selected canonical model slug
 
 @returns matching context candidate
 
 @throws when selected candidate disappeared
 
 @example
 ```typescript
 selectedContextCandidate({ candidates, selectedSlug: 'provider/model' });
 ```
 */
function selectedContextCandidate(
  {
    candidates,
    selectedSlug,
  }: {
    readonly candidates: readonly AdvisorContextCandidate[];
    readonly selectedSlug: string;
  },
): AdvisorContextCandidate {
  for (const candidate of candidates) {
    if (candidate.scopedModel
      .canonicalSlug
      === selectedSlug)
      return candidate;
  }
  throw new Error(
    `advisor: selected model ${selectedSlug} context disappeared`,
  );
}

/**
 Return the context built for an explicitly requested model.

 @param contexts - context built per canonical slug

 @param unsizedDiagnostics - capacity diagnostic per canonical slug

 @param canonicalSlug - canonical slug of the explicitly requested model

 @returns serialized context using the requested model's own budget

 @throws {@link AdvisorOutputCapacityError} when the requested model cannot size a review

 @example
 ```typescript
 contextForSelectedModel({ contexts, unsizedDiagnostics, canonicalSlug: 'provider/model' });
 ```
 */
function contextForSelectedModel(
  {
    contexts,
    unsizedDiagnostics,
    canonicalSlug,
  }: {
    readonly contexts: ReadonlyMap<string, AdvisorContext>;
    readonly unsizedDiagnostics: ReadonlyMap<string, string>;
    readonly canonicalSlug: string;
  },
): AdvisorContext {
  /**
   Context built for the requested model, absent when its cap cannot size a review.
   */
  const advisorContext = contexts.get(canonicalSlug,);
  if (advisorContext !== undefined)
    return advisorContext;
  /**
   Capacity diagnostic the requested model raised, absent when it was never sized.
   */
  const diagnostic = unsizedDiagnostics.get(canonicalSlug,);
  throw new AdvisorOutputCapacityError(
    diagnostic ?? `${canonicalSlug}: requested model has no context budget`,
  );
}

//endregion Candidate lookup

//region Public API

/**
 Select Advisor model and build context with that model's context budget.
 
 @param options - branch, config, scope, and model-selection inputs
 
 @returns selected model and serialized context
 
 
 @example
 ```typescript
 const selectionContext = selectAdvisorRunContext({ branch, config, advisorSystemPrompt, scope, modelRegistry });
 ```
 */
export function selectAdvisorRunContext(
  options: SelectAdvisorRunContextOptions,
): AdvisorSelectionContext {
  /**
   Serialized context keyed by canonical slug, built once per scoped model.
   */
  const contexts = new Map<string, AdvisorContext>();
  /**
   Capacity diagnostic keyed by canonical slug for each model that cannot size a review.
   */
  const unsizedDiagnostics = new Map<string, string>();
  /**
   Scoped entries the caller supplied.
   */
  const { entries: scopeEntries, } = options.scope;
  for (const scopedModel of scopeEntries) {
    try {
      contexts.set(
        scopedModel.canonicalSlug,
        buildContextForScopedModel({
          branch: options.branch,
          transcript: options.transcript,
          config: options.config,
          advisorSystemPrompt: options.advisorSystemPrompt,
          scopedModel,
          ...(options.question
            === undefined ? {} : { question: options.question, }),
          ...(options.toolCallId
            === undefined ? {} : { toolCallId: options.toolCallId, }),
        },),
      );
    }
    catch (error) {
      if (!(error instanceof AdvisorOutputCapacityError))
        throw error;
      unsizedDiagnostics.set(
        scopedModel.canonicalSlug,
        error.message,
      );
    }
  }
  /**
   Effective scope holding only the candidates whose own caps size a review.
   */
  const sizeableScope: ReadonlyDeep<EffectiveModelScope> = {
    ...options.scope,
    entries: scopeEntries.filter(function keepsSizeable(
      scopedModel,
    ): boolean {
      return contexts.has(scopedModel.canonicalSlug,);
    },),
  };
  if (options.requestedSlug
    !== undefined) {
    /**
     Explicit Advisor model selection within the whole scope, so a naming error stays a naming error.
     */
    const selection = selectAdvisorModel({
      scope: options.scope,
      requestedSlug: options.requestedSlug,
      config: options.config,
      estimatedInputTokens: 0,
      modelRegistry: options.modelRegistry,
      ...(options.currentMainModel
        === undefined ? {} : { currentMainModel: options.currentMainModel, }),
    },);
    return {
      selection,
      advisorContext: contextForSelectedModel({
        contexts,
        unsizedDiagnostics,
        canonicalSlug: selection.selected
          .canonicalSlug,
      },),
    };
  }
  /**
   Scoped models whose own caps size a review.
   */
  const { entries: sizeableEntries, } = sizeableScope;
  if (sizeableEntries.length === 0) {
    /**
     Every scoped model's capacity diagnostic, joined into one refusal.
     */
    const unsizedLines = [...unsizedDiagnostics.values(),];
    throw new AdvisorOutputCapacityError(
      `no scoped model sizes a review: ${unsizedLines.join('; ',)}`,
    );
  }

  /**
   Configured initial reviewer lookup, resolved before the variant ranking runs.
   */
  const configuredReviewerResolution = resolveConfiguredDefaultReviewer({
    config: options.config,
    scope: options.scope,
    modelRegistry: options.modelRegistry,
  },);
  /**
   Capacity diagnostic for a configured reviewer whose own cap cannot size a review.
   */
  const configuredReviewerDiagnostic = configuredReviewerResolution
    .entry
    === undefined
    ? undefined
    : unsizedDiagnostics.get(
      configuredReviewerResolution
        .entry
        .canonicalSlug,
    );
  /**
   Default-selection scope with current main model removed when alternatives exist.
   */
  const defaultScope = scopeAvoidingCurrentMainModel({
    scope: sizeableScope,
    ...(options.currentMainModel
      === undefined ? {} : { currentMainModel: options.currentMainModel, }),
  },);
  /**
   Ranking scope keeping the configured initial reviewer even when current-main avoidance dropped it.
   */
  const rankingScope = scopeIncludingConfiguredReviewer({
    scope: defaultScope,
    ...(configuredReviewerDiagnostic
      === undefined
      ? (configuredReviewerResolution
        .entry
        === undefined
        ? {}
        : { configuredReviewer: configuredReviewerResolution
          .entry, })
      : {}),
  },);
  /**
   Context candidates using each scoped model's effective context budget.
   */
  const candidates: AdvisorContextCandidate[] = rankingScope
    .entries
    .map(function contextCandidate(scopedModel,): AdvisorContextCandidate {
      /**
       Context built once for this scoped model.
       */
      const advisorContext = contexts.get(scopedModel.canonicalSlug,);
      if (advisorContext === undefined) {
        throw new AdvisorOutputCapacityError(
          `${scopedModel.canonicalSlug}: selected without a context budget`,
        );
      }
      return {
        scopedModel,
        advisorContext,
      };
    },);
  /**
   Input token estimates keyed by canonical scoped model slug.
   */
  const estimatedInputTokensBySlug = new Map<string, number>();
  for (const candidate of candidates) {
    estimatedInputTokensBySlug.set(
      candidate.scopedModel
        .canonicalSlug,
      candidate.advisorContext
        .estimatedInputTokens,
    );
  }
  /**
   Default Advisor model selection using each candidate's own estimate.
   */
  const defaultSelection = rankDefaultAdvisorCandidates({
    scope: rankingScope,
    estimatedInputTokensBySlug,
    maxOutputTokens: options.config
      .maxAdvisorOutputTokens,
    ...(options.rankDefaultCandidates
      === undefined ? {} : { rankDefaultCandidates: options.rankDefaultCandidates, }),
  },);
  /**
   Default selection led by the configured initial reviewer when one resolves.
   */
  const composedSelection = applyConfiguredInitialReviewer({
    defaultSelection,
    resolution: configuredReviewerDiagnostic
      === undefined
      ? configuredReviewerResolution
      : {},
  },);
  /**
   One line per candidate passed over because its own cap cannot size a review.
   */
  const passedOverLines: string[] = [];
  for (const [
    unsizedSlug,
    unsizedMessage,
  ] of unsizedDiagnostics) {
    passedOverLines.push(`${unsizedSlug} (${unsizedMessage})`,);
  }
  /**
   Selection reason carrying every candidate passed over because its own cap cannot size a review.
   */
  const selectionReason = unsizedDiagnostics.size
    === 0
    ? composedSelection.reason
    : `${composedSelection.reason}; ${
      configuredReviewerDiagnostic
        === undefined
        ? ''
        : 'configured defaultReviewerModel falls through; '
    }passed over ${passedOverLines.join('; ',)}`;
  /**
   Context candidate matching the initial default model.
   */
  const selectedCandidate = selectedContextCandidate({
    candidates,
    selectedSlug: composedSelection.selected
      .canonicalSlug,
  },);
  return {
    selection: {
      selected: composedSelection.selected,
      defaultSelection: {
        ...composedSelection,
        reason: selectionReason,
      },
    },
    advisorContext: selectedCandidate.advisorContext,
    candidates: composedSelection.ranking
      .map(function rankedCandidate(score): AdvisorContextCandidate {
        return selectedContextCandidate({
          candidates,
          selectedSlug: score.slug,
        },);
      },),
  };
}

//endregion Public API

//region Internal helpers

/**
 Build serialized Advisor context for one scoped model.
 
 @param options - branch, config, prompt, scoped model, and current tool call
 
 @returns serialized context truncated for scoped model
 */
function buildContextForScopedModel(
  options: BuildContextForScopedModelOptions,
): AdvisorContext {
  /**
   Effective serialized-context character budget for selected model.
   */
  const maxContextChars = maxContextCharsForAdvisorModel({
    transcript: options.transcript,
    config: options.config,
    model: options.scopedModel
      .model,
    advisorSystemPrompt: options.advisorSystemPrompt,
    ...(options.question === undefined ? {} : { question: options.question, }),
  },);
  return buildAdvisorContext({
    branch: options.branch,
    transcript: options.transcript,
    config: options.config,
    advisorSystemPrompt: options.advisorSystemPrompt,
    maxContextChars,
    ...(options.question === undefined ? {} : { question: options.question, }),
    ...(options.toolCallId
      === undefined ? {} : { toolCallId: options.toolCallId, }),
  },);
}

//endregion Internal helpers
