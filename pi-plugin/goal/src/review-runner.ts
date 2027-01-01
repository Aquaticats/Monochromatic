/**
 Goal reviewer transport orchestration over ranked authenticated pool.
 
 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { canonicalSlug, } from '@monochromatic-dev/agent-harness-shared-model-selection/ts';
import {
  ReviewUnavailableError,
  type ScriptedStructuredReviewTransport,
} from '@monochromatic-dev/pi-shared-model-review/ts';

import type {
  GoalSettlementReview,
  GoalSettlementReviewer,
  GoalReviewerCandidate,
  GoalReviewVerdict,
} from './completion-types.ts';
import { buildGoalReviewEvidence, } from './review-context.ts';
import {
  type GoalFallbackSuccess,
  reviewRunnerLogger,
  runGoalFallbackAttempt,
  runGoalReviewerAttempt as runGoalAttempt,
} from './review-attempts.ts';
import {
  type GoalReviewerPool,
  resolveGoalReviewerPool,
} from './review-selection.ts';

export { runGoalReviewerAttempt, } from './review-attempts.ts';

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
    const attempt = await runGoalAttempt({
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
  runGoalReviewerPool,
};
