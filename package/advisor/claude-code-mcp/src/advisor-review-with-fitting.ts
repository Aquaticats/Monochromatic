/**
 Running the reviewer over one serialized conversation, cutting whole middle
 messages and sending again after each size refusal until the reviewer answers.

 @module
 */

import {
  fitWholeMessages,
  sizeRefusalNumbers,
  WHOLE_MESSAGES_CANNOT_BE_SHORTER,
  type WholeMessageFit,
} from '@monochromatic-dev/advisor-evidence-size/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import { AdvisorReviewerError, } from './reviewer-error.ts';
import { runReviewer, } from './reviewer-run.ts';
import type {
  ReviewerAnswered,
  ReviewerAttempt,
  ReviewerRunResult,
} from './reviewer-types.ts';
import { joinSerializedConversation, } from './serialized-conversation-join.ts';
import type {
  SerializedConversation,
  SerializedConversationItem,
} from './serialized-conversation-types.ts';

//region Constants

/**
 Divisor applied to the previous fit's kept characters for each next room
 after a size refusal that states no size.

 A size-less refusal costs about a second and no money, but
 `shrinkWholeMessages` leaves out one more whole message per step, so a
 conversation several times too large would need as many attempts as it has
 messages. Choosing each next room here as half the previous fit's characters
 uses `fitWholeMessages` directly and bounds attempts by the logarithm of the
 conversation's size, not by its message count. Halving only sets the room;
 `fitWholeMessages` still keeps whole messages from the head and tail around one
 omission marker.
 */
const SHRINK_ROOM_DIVISOR = 2;

/**
 Fraction of the character room a stated size refusal leaves that the next fit may use.

 Shape two of
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt`
 names both sizes as estimates: 2,219,715 characters estimated at
 `~751246 tokens (limit 200000)`. Fitting to exactly the ratio of two estimates
 could still exceed the real limit, so a tenth of that room stays unused.
 */
const STATED_ROOM_MARGIN = 0.9;

/**
 Sentinel returned when no refusal attempt reported a context window.
 */
const NO_REPORTED_WINDOW: unique symbol = Symbol(
  'advisor/no-reported-context-window',
);

/**
 Sentinel returned when a refusal does not state both a request size and a limit.
 */
const NO_STATED_ROOM: unique symbol = Symbol(
  'advisor/no-stated-size-room',
);

//endregion Constants

//region Types

/**
 Result of reviewing one serialized conversation with size retries.

 An answer carries the fit that was sent; a refusal means even the smallest
 whole-message fit could not be made shorter.
 */
export type FittedReviewOutcome =
  | Readonly<{
    /**
     The reviewer answered.
     */
    readonly kind: 'answered';
    /**
     Reviewer result naming the answering model and fallbacks.
     */
    readonly result: ReviewerAnswered;
    /**
     Fit whose joined text the reviewer answered.
     */
    readonly fit: WholeMessageFit<SerializedConversationItem>;
  }>
    | Readonly<{
    /**
     The conversation could not be cut shorter by whole messages.
     */
      readonly kind: 'too-large';
    /**
     Plain reason the next cut could not be made.
     */
      readonly reason: string;
    }>;

//endregion Types

//region Helpers

/**
 Read the model context window a refusal attempt reported, when any did.

 @param attempts - attempts of one refused reviewer run

 @returns reported context window in tokens, or {@link NO_REPORTED_WINDOW}

 @example
 ```ts
 reportedWindowOf(attempts);
 ```
 */
function reportedWindowOf(
  attempts: readonly ReviewerAttempt[],
): number | typeof NO_REPORTED_WINDOW {
  for (let index = attempts.length - 1; index >= 0; index -= 1) {
    /**
     Attempt at the current reverse index.
     */
    const attempt = attempts[index];
    if (attempt?.contextWindow !== undefined)
      return attempt.contextWindow;
  }
  return NO_REPORTED_WINDOW;
}

/**
 Read the character room a refusal's stated request size and limit leave.

 @param refusalText - refusal text the reviewer returned

 @param refusedChars - characters the refused fit occupied

 @returns character room reduced by the estimate margin, or {@link NO_STATED_ROOM}

 @example
 ```ts
 statedRoomOf({ refusalText, refusedChars: 20000 });
 ```
 */
function statedRoomOf(
  {
    refusalText,
    refusedChars,
  }: {
    readonly refusalText: string;
    readonly refusedChars: number;
  },
): number | typeof NO_STATED_ROOM {
  /**
   Sizes the refusal text states.
   */
  const numbers = sizeRefusalNumbers(refusalText,);
  if ((numbers.sentTokens === undefined) || (numbers.limitTokens === undefined))
    return NO_STATED_ROOM;
  /**
   Refused characters scaled by the stated limit.
   */
  const atLimit = refusedChars * numbers.limitTokens;
  /**
   Character room before the estimate margin.
   */
  const unscaledRoom = atLimit / numbers.sentTokens;
  /**
   Character room the two sizes give after the estimate margin.
   */
  const room = Math.floor(unscaledRoom * STATED_ROOM_MARGIN,);
  return Number.isFinite(room,) ? room : NO_STATED_ROOM;
}

/**
 Run one reviewer model list and collect its attempts for the ledger.

 @param text - complete serialized conversation text to send

 @param models - ordered model identifiers to ask in turn

 @param cwd - caller project folder the reviewer runs in

 @param signal - cancellation signal of the running call

 @param deadlineAtMs - shared absolute deadline for every attempt

 @param executable - optional reviewer executable override

 @param environment - server environment the reviewer environment is built from

 @param effort - optional reviewer effort level passed to every attempt

 @param attempts - array collecting every attempt for the ledger

 @returns reviewer answer or size refusal

 @throws AdvisorReviewerError when cancelled, the deadline elapses or every model fails

 @example
 ```ts
 await runReviewerCapturingAttempts({ text, models, cwd, signal, deadlineAtMs, attempts });
 ```
 */
async function runReviewerCapturingAttempts(
  {
    text,
    models,
    cwd,
    signal,
    deadlineAtMs,
    executable,
    environment,
    effort,
    attempts,
  }: {
    readonly text: string;
    readonly models: readonly string[];
    readonly cwd: string;
    readonly signal: AbortSignal;
    readonly deadlineAtMs: number;
    readonly executable?: string;
    readonly environment?: NodeJS.ProcessEnv;
    readonly effort?: string;
    readonly attempts: ReviewerAttempt[];
  },
): Promise<ReviewerRunResult> {
  try {
    /**
     Reviewer run outcome for this fit.
     */
    const result = await runReviewer({
      text,
      models,
      cwd,
      signal,
      deadlineAtMs,
      ...(executable === undefined ? {} : { executable, }),
      ...(environment === undefined ? {} : { environment, }),
      ...(effort === undefined ? {} : { effort, }),
    },);
    attempts.push(...result.attempts,);
    return result;
  }
  catch (error) {
    if (error instanceof AdvisorReviewerError)
      attempts.push(...error.attempts,);
    throw error;
  }
}

//endregion Helpers

//region Public API

/**
 Send the serialized conversation to the reviewer and cut whole messages until
 it fits or the deadline or model list ends.

 The first attempt sends the full text. After each `input-too-large` result the
 next fit comes from `fitWholeMessages`: with the room the refusal's stated
 request size and limit leave, less a margin because both are estimates, when it
 states both; otherwise with half the previous fit's characters. A model's
 reported context window in characters bounds that room when it is smaller. The
 attempt count therefore grows logarithmically with the text's size. Every
 attempt shares the one deadline, the one cancellation signal and the attempt
 list the ledger reads.

 @param serialized - serialized conversation parts before fitting

 @param initialFit - fit holding every message, used for the first attempt

 @param models - ordered model identifiers from settings

 @param projectFolder - caller project folder the reviewer runs in

 @param signal - cancellation signal of the running call

 @param deadlineAtMs - shared absolute deadline for every attempt and retry

 @param executable - optional reviewer executable override

 @param environment - server environment the reviewer environment is built from

 @param effort - optional reviewer effort level passed to every attempt

 @param attempts - array collecting every attempt for the ledger

 @returns answer with its fit, or the too-large refusal

 @throws AdvisorReviewerError when cancelled, the deadline elapses or every model fails

 @example
 ```ts
 await reviewWithFitting({ serialized, initialFit, models, projectFolder, signal, deadlineAtMs, executable, environment, effort, attempts });
 ```
 */
export async function reviewWithFitting(
  {
    serialized,
    initialFit,
    models,
    projectFolder,
    signal,
    deadlineAtMs,
    executable,
    environment,
    effort,
    attempts,
  }: {
    readonly serialized: SerializedConversation;
    readonly initialFit: WholeMessageFit<SerializedConversationItem>;
    readonly models: readonly string[];
    readonly projectFolder: string;
    readonly signal: AbortSignal;
    readonly deadlineAtMs: number;
    readonly executable?: string;
    readonly environment?: NodeJS.ProcessEnv;
    readonly effort?: string;
    readonly attempts: ReviewerAttempt[];
  },
): Promise<FittedReviewOutcome> {
  /**
   Logger tagged for the fitting retry loop.
   */
  const l = tagged({
    tag: reviewWithFitting.name,
    l: diagnosticLogger,
  },);
  for (let currentFit = initialFit; ;) {
    /**
     Complete text sent for this attempt.
     */
    const text = joinSerializedConversation({
      serialized,
      fit: currentFit,
    },);
    /**
     Byte size of the text sent for this attempt.
     */
    const sentBytes = Buffer.byteLength(
      text,
      'utf8',
    );
    l.debug(`sending reviewer ${String(sentBytes,)} bytes, cut=${String(currentFit.cut,)}`,);
    /**
     Reviewer result for this fit, with this fit's attempts already collected.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- the next fit is sent only after the previous refusal returns */
    const result = await runReviewerCapturingAttempts({
      text,
      models,
      cwd: projectFolder,
      signal,
      deadlineAtMs,
      ...(executable === undefined ? {} : { executable, }),
      ...(environment === undefined ? {} : { environment, }),
      ...(effort === undefined ? {} : { effort, }),
      attempts,
    },);
    if (result.status === 'answered') {
      l.debug(`reviewer model ${result.model} answered after ${String(attempts.length,)} total attempts`,);
      return {
        kind: 'answered',
        result,
        fit: currentFit,
      };
    }
    l.warn('reviewer refused the text as too large; cutting whole middle messages for another try',);
    /**
     Half the characters the refused fit kept, so the next fit is strictly smaller.
     */
    const halvedRoom = Math.floor(
      currentFit.chars / SHRINK_ROOM_DIVISOR,
    );
    /**
     Character room the refusal's stated sizes leave, absent when it names no sizes.
     */
    const statedRoom = statedRoomOf({
      refusalText: result.reason,
      refusedChars: currentFit.chars,
    },);
    /**
     Room before any reported window applies; a stated ratio that would not make
     the fit smaller falls back to halving so attempts stay bounded.
     */
    const baseRoom = statedRoom === NO_STATED_ROOM
      ? halvedRoom
      : (statedRoom >= currentFit.chars ? halvedRoom : statedRoom);
    /**
     Model reports a context window, absent when the refusal JSON carried none.
     */
    const reportedWindow = reportedWindowOf(result.attempts,);
    /**
     Character room for the next fit; a reported token window bounds the room
     conservatively at one character per token.
     */
    const nextRoom = reportedWindow === NO_REPORTED_WINDOW
      ? baseRoom
      : Math.min(
        baseRoom,
        reportedWindow,
      );
    if (nextRoom < 1) {
      return {
        kind: 'too-large',
        reason: 'the conversation cannot be cut into whole messages any shorter',
      };
    }
    /**
     Next whole-message fit within that room, or the cannot-be-shorter sentinel.
     */
    const nextFit = fitWholeMessages({
      items: serialized.items,
      maxChars: nextRoom,
    },);
    if (nextFit === WHOLE_MESSAGES_CANNOT_BE_SHORTER) {
      return {
        kind: 'too-large',
        reason: `leaving out whole messages cannot make the conversation fit in ${String(nextRoom,)} characters`,
      };
    }
    currentFit = nextFit;
  }
}

//endregion Public API
