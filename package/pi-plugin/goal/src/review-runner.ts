/**
 Goal reviewer transport orchestration over ranked authenticated pool.
 
 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { canonicalSlug, } from '@monochromatic-dev/agent-harness-shared-model-selection/ts';
import {
  ReviewUnavailableError,
  runStructuredJsonRetries,
  runStructuredToolRequest,
  type ScriptedStructuredReviewTransport,
  StructuredReviewProviderError,
  structuredReviewSignal,
} from '@monochromatic-dev/pi-shared-model-review/ts';

import {
  REVIEW_TIMEOUT_MS,
} from './constants.ts';
import type {
  GoalSettlementReview,
  GoalSettlementReviewer,
  GoalReviewerCandidate,
  GoalReviewVerdict,
} from './completion-types.ts';
import { buildGoalReviewEvidence, } from './review-context.ts';
import {
  buildGoalJsonRetryPrompt,
  GOAL_REVIEW_TOOL,
  GOAL_REVIEW_TOOL_NAME,
  parseGoalReviewVerdict,
} from './review-contract.ts';
import { ReviewerContextTooLargeError, } from './reviewer-budget-errors.ts';
import type { BudgetedGoalReviewPrompt, } from './review-prompt-types.ts';
import { nextPromptAfterRefusal, } from './review-refusal-shortening.ts';
import {
  type GoalReviewerPool,
  resolveGoalReviewerPool,
} from './review-selection.ts';

//region Logger

/**
 Reviewer orchestration logger.
 */
const reviewRunnerLogger = tagged({ tag: 'pi-goal-review-runner', },);

//endregion Logger

//region Reviewer attempts

/**
 One candidate attempt's strict verdict and whether its reviewer read cut evidence.
 */
type GoalReviewerAttempt = {
  readonly verdict: GoalReviewVerdict;
  readonly transcriptTruncated: boolean;
};

/**
 Run one candidate attempt whose evidence is shortened as often as a refusal for size needs.
 
 The loop ends by what it works on: the provider accepts a request, or the evidence is
 as short as this plugin can make it and the refusal for no room names the model and
 what the provider answered. Each shortened request is strictly smaller than the one
 refused, so the loop's steps are bounded by the evidence's own entries.
 
 @param candidate - authenticated reviewer and the prompt it first sends
 
 @param signal - complete attempt cancellation signal
 
 @param testTransport - optional deterministic data-only provider seam
 
 @returns strict reviewer verdict and whether evidence was cut for the reviewer
 
 @mutates candidate - provider consumes model and auth data
 
 @mutates signal - provider observes the shared attempt deadline
 
 @mutates testTransport - deterministic seam advances script and records snapshots
 
 @throws {@link ReviewerContextTooLargeError} when no shorter evidence is left
 
 @example
 ```ts
 await requestShorterReviewedVerdict({ candidate, signal, prompt: candidate.prompt });
 ```
 */
async function requestShorterReviewedVerdict(
  {
    candidate,
    signal,
    testTransport,
    prompt,
  }: {
    readonly candidate: ForeignBorrowed<GoalReviewerCandidate>;
    readonly signal: AbortSignal;
    readonly testTransport?: ForeignBorrowed<ScriptedStructuredReviewTransport>;
    readonly prompt: BudgetedGoalReviewPrompt;
  },
): Promise<GoalReviewerAttempt> {
  try {
    return {
      verdict: await requestReviewedVerdict({
        candidate,
        signal,
        prompt,
        ...(testTransport === undefined ? {} : { testTransport, }),
      },),
      transcriptTruncated: prompt.transcriptTruncated,
    };
  }
  catch (error) {
    if (!(error instanceof StructuredReviewProviderError))
      throw error;
    /**
     Candidate's own model record, which names the provider that answered.
     */
    const { model, } = candidate;
    /**
     What this refusal leaves worth asking again with.
     */
    const shortened = nextPromptAfterRefusal({
      prompt,
      provider: model.provider,
      error,
    },);
    if (shortened.kind === 'not-a-size-refusal')
      throw error;
    if (shortened.kind === 'cannot-shorten') {
      throw new ReviewerContextTooLargeError(
        `Reviewer ${canonicalSlug(model,)} left the evidence no shorter after the provider refused the request for its size, and the provider answered: ${shortened.providerAnswer}`,
      );
    }
    return await requestShorterReviewedVerdict({
      candidate,
      signal,
      prompt: shortened.prompt,
      ...(testTransport === undefined ? {} : { testTransport, }),
    },);
  }
}

/**
 Ask one candidate for its verdict over one prompt and parse it strictly.
 
 @param candidate - authenticated reviewer
 
 @param signal - complete attempt cancellation signal
 
 @param prompt - request this attempt sends
 
 @param testTransport - optional deterministic data-only provider seam
 
 @returns strict reviewer verdict
 
 @mutates candidate - provider consumes model and auth data
 
 @mutates signal - provider observes the shared attempt deadline
 
 @mutates testTransport - deterministic seam advances script and records snapshots
 
 @throws when the provider fails or the verdict breaks the contract
 
 @example
 ```ts
 await requestReviewedVerdict({ candidate, signal, prompt: candidate.prompt });
 ```
 */
async function requestReviewedVerdict(
  {
    candidate,
    signal,
    prompt,
    testTransport,
  }: {
    readonly candidate: ForeignBorrowed<GoalReviewerCandidate>;
    readonly signal: AbortSignal;
    readonly prompt: BudgetedGoalReviewPrompt;
    readonly testTransport?: ForeignBorrowed<ScriptedStructuredReviewTransport>;
  },
): Promise<GoalReviewVerdict> {
  /**
   Candidate prompt reused by initial request and retry builder.
   */
  const request = {
    systemPrompt: prompt.systemPrompt,
    userContent: prompt.userContent,
  };
  /**
   Initial forced-tool provider result.
   */
  const initial = await runStructuredToolRequest({
    model: candidate.model,
    auth: candidate.auth,
    prompt: request,
    signal,
    toolName: GOAL_REVIEW_TOOL_NAME,
    tool: GOAL_REVIEW_TOOL,
    maxOutputTokens: prompt.maxOutputTokens,
    ...(testTransport === undefined ? {} : { testTransport, }),
  },);
  if (initial.kind === 'toolCall')
    return parseGoalReviewVerdict(initial.arguments,);
  /**
   Goal-specific direct-JSON retry prompt.
   */
  const retryPrompt = buildGoalJsonRetryPrompt({
    initialPrompt: request,
    firstAttemptTextContent: initial.textContent,
  },);
  /**
   Unknown direct-JSON value retained only until strict parsing.
   */
  const value = await runStructuredJsonRetries({
    model: candidate.model,
    auth: candidate.auth,
    prompt: retryPrompt,
    signal,
    expectedToolName: GOAL_REVIEW_TOOL_NAME,
    maxOutputTokens: prompt.maxOutputTokens,
    ...(testTransport === undefined ? {} : { testTransport, }),
  },);
  return parseGoalReviewVerdict(value,);
}

/**
 Run one production structured reviewer attempt.
 
 @param candidate - authenticated reviewer and the prompt it first sends
 
 @param signal - optional tool cancellation signal
 
 @param testTransport - optional deterministic data-only provider seam
 
 @returns strict reviewer verdict and whether evidence was cut for the reviewer
 
 @mutates candidate - provider consumes model and auth data
 
 @mutates signal - composed cancellation can retain caller signal
 
 @mutates testTransport - deterministic seam advances script and records snapshots
 
 @example
 ```ts
 await runGoalReviewerAttempt({ candidate });
 ```
 */
async function runGoalReviewerAttempt(
  {
    candidate,
    signal: callerSignal,
    testTransport,
  }: {
    readonly candidate: ForeignBorrowed<GoalReviewerCandidate>;
    readonly signal?: AbortSignal;
    readonly testTransport?: ForeignBorrowed<ScriptedStructuredReviewTransport>;
  },
): Promise<GoalReviewerAttempt> {
  /**
   Complete candidate deadline shared across every request the attempt makes.
   */
  const signal = structuredReviewSignal({
    timeoutMs: REVIEW_TIMEOUT_MS,
    ...(callerSignal === undefined ? {} : { signal: callerSignal, }),
  },);
  return await requestShorterReviewedVerdict({
    candidate,
    signal,
    prompt: candidate.prompt,
    ...(testTransport === undefined ? {} : { testTransport, }),
  },);
}

/**
 Successful fallback paired with candidate audit metadata.
 
 @example
 ```ts
 const result: GoalFallbackSuccess = { identity: 'provider/model', verdict, transcriptTruncated: false };
 ```
 */
type GoalFallbackSuccess = {
  /**
   Canonical reviewer identity.
   */
  readonly identity: string;
  /**
   Strict reviewer verdict.
   */
  readonly verdict: GoalReviewVerdict;
  /**
   Whether the reviewer read evidence this plugin had cut.
   */
  readonly transcriptTruncated: boolean;
};

/**
 Run one concrete goal fallback attempt and record candidate-labeled failure.
 
 @param candidate - authenticated prompted reviewer
 
 @param signal - optional caller cancellation
 
 @param testTransport - optional deterministic provider script
 
 @param diagnostics - local complete failure audit
 
 @returns valid labeled verdict
 
 @mutates candidate - provider consumes model and auth data
 
 @mutates signal - composed cancellation can retain caller signal
 
 @mutates testTransport - deterministic seam advances script and records snapshots
 
 @mutates diagnostics - records normalized contender failure
 
 @example
 ```ts
 await runGoalFallbackAttempt({ candidate, diagnostics });
 ```
 */
async function runGoalFallbackAttempt(
  {
    candidate,
    signal,
    testTransport,
    diagnostics,
  }: {
    readonly candidate: ForeignBorrowed<GoalReviewerCandidate>;
    readonly signal?: AbortSignal;
    readonly testTransport?: ForeignBorrowed<ScriptedStructuredReviewTransport>;
    readonly diagnostics: string[];
  },
): Promise<GoalFallbackSuccess> {
  /**
   Canonical reviewer identity.
   */
  const identity = canonicalSlug(candidate.model,);
  reviewRunnerLogger.debug(`starting fallback goal reviewer ${identity}`,);
  try {
    return {
      identity,
      ...await runGoalReviewerAttempt({
        candidate,
        ...(signal === undefined ? {} : { signal, }),
        ...(testTransport === undefined ? {} : { testTransport, }),
      },),
    };
  }
  catch (error) {
    /**
     Candidate-labeled normalized failure.
     */
    const diagnostic = `${identity}: ${caughtValueText(error,)}`;
    diagnostics.push(diagnostic,);
    reviewRunnerLogger.error(`fallback goal reviewer failed: ${diagnostic}`,);
    throw new Error(
      diagnostic,
      { cause: error, },
    );
  }
}

//endregion Reviewer attempts

//region Reviewer pool

/**
 Run initial reviewer and distinct bounded concurrent fallbacks from one pool.
 
 @param pool - expected-cost-ranked authenticated candidates
 
 @param signal - optional tool cancellation signal
 
 @param testTransport - optional deterministic data-only provider seam
 
 @returns first valid verdict with winning reviewer audit
 
 @mutates pool - provider attempts consume candidate model and auth data
 
 @mutates signal - candidate attempt can retain caller cancellation signal
 
 @mutates testTransport - deterministic seam advances script and records snapshots
 
 @throws {@link ReviewUnavailableError} when pool is empty or every attempt fails
 
 @example
 ```ts
 await runGoalReviewerPool({ pool });
 ```
 */
async function runGoalReviewerPool(
  {
    pool,
    signal,
    testTransport,
  }: {
    readonly pool: ForeignBorrowed<GoalReviewerPool>;
    readonly signal?: AbortSignal;
    readonly testTransport?: ForeignBorrowed<ScriptedStructuredReviewTransport>;
  },
): Promise<GoalSettlementReview> {
  /**
   Ranked candidates and selection diagnostics.
   */
  const {
    candidates,
    diagnostics: selectionDiagnostics,
  } = pool;
  /**
   Initial and bounded fallback candidates in expected-cost order.
   */
  const [
    firstCandidate,
    firstFallback,
    secondFallback,
  ] = candidates;
  if (firstCandidate === undefined) {
    throw new ReviewUnavailableError({
      attemptedCandidateIdentities: [],
      diagnostics: selectionDiagnostics.length === 0
        ? ['No distinct authenticated reviewer is eligible.',]
        : selectionDiagnostics,
    },);
  }
  /**
   Initial reviewer identity.
   */
  const firstIdentity = canonicalSlug(firstCandidate.model,);
  /**
   Candidate identities whose transports started.
   */
  const attemptedReviewerIdentities: string[] = [firstIdentity,];
  /**
   Complete selection and transport failure audit.
   */
  const diagnostics = [...selectionDiagnostics,];
  reviewRunnerLogger.debug(
    `selected initial goal reviewer ${firstIdentity} from ${candidates.length} authenticated candidates`,
  );
  try {
    /**
     Initial attempt's verdict and evidence-cut disclosure.
     */
    const attempt = await runGoalReviewerAttempt({
      candidate: firstCandidate,
      ...(signal === undefined ? {} : { signal, }),
      ...(testTransport === undefined ? {} : { testTransport, }),
    },);
    return {
      ...attempt,
      reviewerIdentity: firstIdentity,
      attemptedReviewerIdentities,
    };
  }
  catch (error) {
    diagnostics.push(`${firstIdentity}: ${caughtValueText(error,)}`,);
    reviewRunnerLogger.error(`initial goal reviewer failed: ${diagnostics.at(-1)}`,);
  }

  if (firstFallback === undefined) {
    throw new ReviewUnavailableError({
      attemptedCandidateIdentities: attemptedReviewerIdentities,
      diagnostics: [
        ...diagnostics,
        'no distinct fallback reviewer is available',
      ],
    },);
  }
  attemptedReviewerIdentities.push(canonicalSlug(firstFallback.model,),);
  /**
   Concurrent fallback attempts started before first await.
   */
  const fallbackAttempts: Promise<GoalFallbackSuccess>[] = [
    runGoalFallbackAttempt({
      candidate: firstFallback,
      diagnostics,
      ...(signal === undefined ? {} : { signal, }),
      ...(testTransport === undefined ? {} : { testTransport, }),
    },),
  ];
  if (secondFallback !== undefined) {
    attemptedReviewerIdentities.push(canonicalSlug(secondFallback.model,),);
    fallbackAttempts.push(runGoalFallbackAttempt({
      candidate: secondFallback,
      diagnostics,
      ...(signal === undefined ? {} : { signal, }),
      ...(testTransport === undefined ? {} : { testTransport, }),
    },),);
  }
  try {
    /**
     First fulfilled strict verdict; rejected transports do not settle race.
     */
    const winner = await Promise.any(fallbackAttempts,);
    return {
      verdict: winner.verdict,
      reviewerIdentity: winner.identity,
      attemptedReviewerIdentities,
      transcriptTruncated: winner.transcriptTruncated,
    };
  }
  catch (error) {
    throw new ReviewUnavailableError({
      attemptedCandidateIdentities: attemptedReviewerIdentities,
      diagnostics,
      cause: error,
    },);
  }
}

//endregion Reviewer pool

//region Settlement review

/**
 Production settlement reviewer building active-branch evidence and scoped pool.
 
 @param request - captured active settlement
 
 @param context - current Pi extension context
 
 @param signal - optional review cancellation signal
 
 @returns first valid verdict and reviewer audit
 
 @mutates context - branch, scope resolution, and auth can change Pi-owned state
 
 @mutates signal - shared attempt cancellation can retain caller signal
 
 @throws {@link ReviewUnavailableError} when every eligible attempt fails
 
 @example
 ```ts
 await reviewGoalSettlement({ request, context });
 ```
 */
async function reviewGoalSettlement(
  {
    request,
    context,
    signal,
  }: Parameters<GoalSettlementReviewer>[0],
): Promise<GoalSettlementReview> {
  /**
   Selected active branch captured before reviewer awaits.
   */
  const branch = context.sessionManager
    .getBranch();
  /**
   Finalized post-start evidence including settled assistant output.
   */
  const evidence = buildGoalReviewEvidence({
    branch,
    request,
  },);
  /**
   Ranked authenticated reviewer pool.
   */
  const pool = await resolveGoalReviewerPool({
    context,
    evidence,
  },);
  return await runGoalReviewerPool({
    pool,
    ...(signal === undefined ? {} : { signal, }),
  },);
}

//endregion Settlement review

export {
  reviewGoalSettlement,
  runGoalReviewerAttempt,
  runGoalReviewerPool,
};
