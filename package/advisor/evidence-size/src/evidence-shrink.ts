/**
 Shortening the evidence after a provider refused a request for its size.

 The advisor reserves nothing for a provider's own share of the window, so a
 refusal is the first size a provider states. This module turns that refusal
 into a smaller evidence budget: by the answer's own numbers where it gives
 them, and otherwise by removing room for one whole part of the serialized
 conversation, which is what that evidence is made of.

 @module
 */

import { maximumTextCharactersForTokens, } from '@monochromatic-dev/agent-harness-shared-model-selection/ts';
import { CONTEXT_TRUNCATION_MARKER, } from './constants.ts';
import { truncateContext, } from './context-truncation.ts';
import type {
  AdvisorSizeRefusalNumbers,
  AdvisorStatedSize,
} from './size-refusal-numbers.ts';

//region Types

/**
 Inputs for shortening one refused request's evidence.
 */
export type ShrinkAdvisorEvidenceOptions = {
  /**
   Serialized conversation as the host seam produced it, before truncation.
   */
  readonly serializedText: string;
  /**
   Character budget the refused request was truncated to.
   */
  readonly maxChars: number;
  /**
   Host estimator's count for the whole request carrying this evidence.
   */
  readonly estimateRequestTokens: (evidenceText: string,) => number;
  /**
   Host estimator's count for the evidence alone, which the budget search reads.

   The search asks this about a probe of a known length, so it must follow the
   evidence's own length and carry no constant framing: the request's framing is
   subtracted from the allowance before the search, not folded into every probe.
   */
  readonly estimateEvidenceTokens: (evidenceText: string,) => number;
  /**
   Sizes the refusal stated, empty when it stated none.
   */
  readonly numbers: AdvisorSizeRefusalNumbers;
};

/**
 Evidence shortened for one retry, with the budget that produced it.
 */
export type ShrunkAdvisorEvidence = {
  /**
   Shortened evidence, carrying the omission marker when anything was dropped.
   */
  readonly text: string;
  /**
   Character budget the shortened evidence was truncated to.
   */
  readonly maxChars: number;
};

//endregion Types

//region Constants

/**
 Sentinel returned when no shorter evidence can be produced.

 The refusal then stands: the evidence holds nothing more that may be dropped.
 */
export const EVIDENCE_CANNOT_BE_SHORTER: unique symbol = Symbol('advisor/no-shorter-evidence',);

/**
 Separator the host serializer puts between the serialized conversation's parts.

 `serializeConversation` joins its parts with a blank line
 (`@earendil-works/pi-coding-agent` `dist/core/compaction/utils.js`, `parts.join("\n\n")`);
 the same characters are what one removed part takes with it.
 */
const EVIDENCE_PART_SEPARATOR = '\n\n';

//endregion Constants

//region Public API

/**
 Shorten refused evidence as far as the refusal asks for.

 Where the refusal states a limit, a size it counted, or both, the budget is
 the largest one whose estimated request fits what those numbers allow, read
 through the host estimator, so the omission marker's own characters are part
 of what must fit. Where the refusal states no size at all, one whole part of
 the serialized conversation is removed.

 @param options - refused evidence, estimator, and the sizes the refusal stated

 @returns shortened evidence, or {@link EVIDENCE_CANNOT_BE_SHORTER}

 @example
 ```typescript
 const shrunk = shrinkAdvisorEvidence({ serializedText, maxChars, estimateRequestTokens, estimateEvidenceTokens, numbers });
 ```
 */
export function shrinkAdvisorEvidence(
  options: ShrinkAdvisorEvidenceOptions,
): ShrunkAdvisorEvidence | typeof EVIDENCE_CANNOT_BE_SHORTER {
  /**
   Budget the refused request actually used, which no retry may keep.
   */
  const refusedChars = Math.min(
    options.maxChars,
    options.serializedText
      .length,
  );
  /**
   Evidence the refused request carried.
   */
  const refusedText = cutTo({
    serializedText: options.serializedText,
    maxChars: refusedChars,
  },);
  /**
   Budget the answer's own numbers leave for the evidence, absent when they leave none.
   */
  const numberedBudget = budgetFromStatedSizes({
    options,
    refusedChars,
    refusedText,
  },);
  if (numberedBudget !== EVIDENCE_CANNOT_BE_SHORTER)
    return numberedBudget;
  /**
   Room one whole part of the refused evidence takes, absent when none is left.
   */
  const part = removablePartChars(refusedText,);
  if (!part.stated)
    return EVIDENCE_CANNOT_BE_SHORTER;
  /**
   Budget left after the largest removable part and its separator.
   */
  const budget = roomAfterRemoving({
    refusedChars,
    partChars: part.tokens,
  },);
  if (budget >= refusedChars)
    return EVIDENCE_CANNOT_BE_SHORTER;
  return {
    text: cutTo({
      serializedText: options.serializedText,
      maxChars: budget,
    },),
    maxChars: budget,
  };
}

/**
 Room a budget keeps after one whole part and its separator are removed.

 @param refusedChars - budget the refused request used

 @param partChars - characters the removed part filled

 @returns budget left for the shortened evidence, never below zero
 */
function roomAfterRemoving(
  {
    refusedChars,
    partChars,
  }: {
    readonly refusedChars: number;
    readonly partChars: number;
  },
): number {
  /**
   Room the refused evidence has beside the removed part and its separator.
   */
  const remaining = refusedChars
    - partChars
    - EVIDENCE_PART_SEPARATOR.length;
  return Math.max(
    0,
    remaining,
  );
}

//endregion Public API

//region Stated sizes

/**
 Budget the refusal's own numbers leave, or the sentinel when they leave none.

 @param options - the refusal, its estimator, and the evidence it refused

 @param refusedChars - budget the refused request used

 @param refusedText - evidence the refused request carried

 @returns shortened evidence, or {@link EVIDENCE_CANNOT_BE_SHORTER}
 */
function budgetFromStatedSizes(
  {
    options,
    refusedChars,
    refusedText,
  }: {
    readonly options: ShrinkAdvisorEvidenceOptions;
    readonly refusedChars: number;
    readonly refusedText: string;
  },
): ShrunkAdvisorEvidence | typeof EVIDENCE_CANNOT_BE_SHORTER {
  /**
   Token allowance the refusal's own numbers leave for the whole request.
   */
  const requestAllowance = tokenAllowance({
    numbers: options.numbers,
    requestTokens: options.estimateRequestTokens(refusedText,),
  },);
  if (!requestAllowance.stated)
    return EVIDENCE_CANNOT_BE_SHORTER;
  /**
   Token allowance left for the evidence itself, which is what the search measures.
   */
  const evidenceAllowance = requestAllowance.tokens
    - options.estimateRequestTokens('',);
  if (evidenceAllowance < 1)
    return EVIDENCE_CANNOT_BE_SHORTER;
  /**
   Largest budget whose request the estimator fits in the refusal's allowance.

   Below the marker's own length a cut sends the marker alone, so those probes
   are asked about the evidence itself: that keeps the estimator's counts rising
   with the probe, which is what the search reads, and any budget under the
   marker's length is refused below rather than sent as a request larger than
   the budget it claims.
   */
  const budget = maximumTextCharactersForTokens({
    estimateTokens: function estimatedTruncatedEvidence(probe: string,): number {
      return options.estimateEvidenceTokens(
        probe.length < CONTEXT_TRUNCATION_MARKER.length ? probe : cutTo({
          serializedText: options.serializedText,
          maxChars: probe.length,
        },),
      );
    },
    tokens: evidenceAllowance,
  },);
  if ((budget < CONTEXT_TRUNCATION_MARKER.length) || (budget >= refusedChars))
    return EVIDENCE_CANNOT_BE_SHORTER;
  /**
   Evidence cut to what the answer's numbers allow.
   */
  const shortened = cutTo({
    serializedText: options.serializedText,
    maxChars: budget,
  },);
  return {
    text: shortened,
    maxChars: budget,
  };
}

/**
 Read the token allowance a refusal's numbers leave for the whole request.

 The provider counted the refused request at its own figure while the host
 estimator counts the same text at its own, so a stated size sent scales the
 stated limit onto the estimator's scale: the largest request the provider
 takes, in the estimator's tokens, is the limit times the estimator's count of
 what was refused divided by the provider's count of it.

 @param numbers - sizes the refusal stated

 @param requestTokens - host estimator's count of the refused request

 @returns whole-request token allowance, or that the numbers leave none
 */
function tokenAllowance(
  {
    numbers,
    requestTokens,
  }: {
    readonly numbers: AdvisorSizeRefusalNumbers;
    readonly requestTokens: number;
  },
): AdvisorStatedSize {
  /**
   Allowance on the estimator's scale, from whichever sizes the answer states.
   */
  const allowance = statedAllowance({
    numbers,
    requestTokens,
  },);
  return (allowance.stated && (allowance.tokens >= 1)) ? allowance : { stated: false, };
}

/**
 Read the allowance from the sizes one answer states, before the positivity check.

 @param numbers - sizes the refusal stated

 @param requestTokens - host estimator's count of the refused request

 @returns allowance the sizes give, or that they give none
 */
function statedAllowance(
  {
    numbers,
    requestTokens,
  }: {
    readonly numbers: AdvisorSizeRefusalNumbers;
    readonly requestTokens: number;
  },
): AdvisorStatedSize {
  if (numbers.limitTokens === undefined) {
    if (numbers.excessTokens === undefined)
      return { stated: false, };
    return {
      stated: true,
      tokens: requestTokens
        - numbers.excessTokens,
    };
  }
  if (numbers.sentTokens === undefined)
    return {
      stated: true,
      tokens: numbers.limitTokens,
    };
  return {
    stated: true,
    tokens: (numbers.limitTokens * requestTokens) / numbers.sentTokens,
  };
}

//endregion Stated sizes

//region Parts

/**
 Length of the largest whole part of the refused evidence a cut may remove.

 The advisor's cut keeps the head and the tail of the serialized conversation,
 so the parts it can remove first are the middle ones; a refusal stating no
 size leaves the retry to remove the largest of those, one part per refusal,
 and to fall back to the head and the tail once no middle part is left.
 Parts are the serializer's own: a serialized conversation is its messages
 joined by a blank line.

 @param refusedText - evidence the refused request carried

 @returns length of the part to remove, or that the evidence has no part
 */
function removablePartChars(refusedText: string,): AdvisorStatedSize {
  /**
   Whole parts of the refused evidence, as the serializer joined them.
   */
  const parts = refusedText
    .split(EVIDENCE_PART_SEPARATOR,)
    .filter(function notEmpty(part: string,): boolean {
      return part !== '';
    },);
  if (parts.length === 0)
    return { stated: false, };
  /**
   Parts a cut keeping the head and the tail may remove.
   */
  const removable = parts.length <= 2 ? parts : parts.slice(
    1,
    -1,
  );
  /**
   Largest removable part, which buys the most room for one provider request.
   */
  const largest = removable.reduce(
    function longerPart(
      longest: number,
      part: string,
    ): number {
      return Math.max(
        longest,
        part.length,
      );
    },
    0,
  );
  return largest === 0
    ? { stated: false, }
    : {
      stated: true,
      tokens: largest,
    };
}

//endregion Parts

//region Cutting

/**
 Cut one serialized conversation to a budget.

 @param serializedText - whole serialized evidence

 @param maxChars - budget the cut keeps

 @returns evidence the request would carry
 */
function cutTo(
  {
    serializedText,
    maxChars,
  }: {
    readonly serializedText: string;
    readonly maxChars: number;
  },
): string {
  /**
   Truncated evidence, keeping the head and the tail around the omission marker.
   */
  const truncated = truncateContext({
    text: serializedText,
    maxChars,
  },);
  return truncated.text;
}

//endregion Cutting
