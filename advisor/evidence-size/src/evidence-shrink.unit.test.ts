/**
 Unit tests for shortening refused evidence.

 The estimator here is a hand-written stand-in counting a fixed number of
 characters per token, so every expected budget is arithmetic over the text
 this file builds rather than a copy of a figure the code holds. The parts of
 the evidence are the serializer's own: a serialized conversation is its
 messages joined by a blank line (`@earendil-works/pi-coding-agent`
 `dist/core/compaction/utils.js`).

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { estimateAdvisorInputTokens, } from '@monochromatic-dev/agent-harness-shared-model-selection/ts';
import {
  CONTEXT_TRUNCATION_MARKER,
  EVIDENCE_CANNOT_BE_SHORTER,
  shrinkAdvisorEvidence,
  truncateContext,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Numerator of the stated limit this file's scaling case uses.

 Stand-in figure, not a producer's: the case needs a limit below what the
 provider counted, and this pair makes it three quarters of that count.
 */
const THREE_OF_FOUR = 3;

/**
 Denominator of the stated limit this file's scaling case uses.
 */
const FOUR_OF_FOUR = 4;

/**
 Parts the excess a refusal states splits the refused request into.

 Stand-in figure, not a producer's: it only has to be a distance smaller than
 the request, so the test can check the shortened request against it.
 */
const EXCESS_DIVISOR = 8;

/**
 System prompt this suite's requests carry beside the evidence.

 Stand-in text, not a producer's: it stands for the framing a host's own system
 prompt costs, and the estimator charges for it the way it charges for any text.
 */
const FRAMING_TEXT = 'review carefully and cite the conversation';

/**
 Prefix this suite's user message puts before the evidence.

 Stand-in text, not a producer's: the estimator charges for any text before the
 evidence the same way, and this suite only compares sizes the estimator returns.
 */
const USER_MESSAGE_PREFIX = 'Conversation evidence:\n\n';

/**
 One evidence part long enough to be worth removing.
 */
const LARGE_PART_CHARS = 4_000;

/**
 One evidence part shorter than the marker that replaces a cut.
 */
const SMALL_PART_CHARS = 20;

/**
 Number of small parts on either side of the large part.
 */
const SMALL_PARTS_EACH_SIDE = 2;

/**
 Build a part of the serialized conversation as the serializer labels it.

 @param label - bracketed label the serializer opens the part with

 @param chars - length the part's text fills to

 @returns one serialized part
 */
function part(label: string, chars: number,): string {
  /**
   Label and separator the serializer prints before the part's own text.
   */
  const opening = `${label}: `;
  return `${opening}${'x'.repeat(Math.max(0, chars - opening.length,),)}`;
}

/**
 Evidence whose middle part is the largest, so a cut has one part worth removing.

 @returns serialized conversation the serializer's shape describes
 */
function evidenceWithOneLargeMiddlePart(): string {
  return [
    part('[User]', SMALL_PART_CHARS,),
    ...Array.from(
      { length: SMALL_PARTS_EACH_SIDE, },
      function smallPart(_value, index) {
        return part('[Tool result]', SMALL_PART_CHARS + index,);
      },
    ),
    part('[Tool result]', LARGE_PART_CHARS,),
    part('[Assistant]', SMALL_PART_CHARS,),
    part('[User]', SMALL_PART_CHARS,),
  ].join('\n\n',);
}

/**
 Count the whole request carrying one evidence text, as a host seam counts it.

 Ranked framing is the shared text-only estimator, the same figure DSH hands in,
 so every expected size in this file is read from the estimator rather than typed.

 @param evidenceText - serialized evidence the request carries

 @returns estimated whole-request tokens
 */
function estimateRequestTokens(evidenceText: string,): number {
  return estimateAdvisorInputTokens({
    systemPrompt: FRAMING_TEXT,
    contextText: `${USER_MESSAGE_PREFIX}${evidenceText}`,
  },);
}

/**
 Count the evidence alone, which the budget search measures.

 @param evidenceText - serialized evidence

 @returns estimated evidence tokens
 */
function estimateEvidenceTokens(evidenceText: string,): number {
  return estimateAdvisorInputTokens({
    systemPrompt: '',
    contextText: evidenceText,
  },);
}

/**
 Shortest evidence growth the estimator counts as one more token.

 Measured from the estimator itself, so a maximality check reads the count in
 hand instead of a typed characters-per-token figure.

 @returns characters one more estimator token costs
 */
function estimatorStepChars(): number {
  /**
   Evidence length the probe starts from, well above the estimator's first token.
   */
  const probeChars = 32;
  /**
   Estimator's count at that length.
   */
  const base = estimateEvidenceTokens('x'.repeat(probeChars,),);
  for (let added = 1; added <= probeChars; added += 1) {
    if (estimateEvidenceTokens('x'.repeat(probeChars + added,),) > base)
      return added;
  }
  throw new Error('the stand-in estimator did not grow with the probe',);
}

/**
 Evidence cut to one budget, which is what a request would carry.

 @param serializedText - whole serialized evidence

 @param maxChars - budget the cut keeps

 @returns truncated evidence
 */
function cutTo(serializedText: string, maxChars: number,): string {
  return truncateContext({
    text: serializedText,
    maxChars,
  },).text;
}

/**
 Token count of an evidence text of this length.

 @param requestedChars - characters of evidence the request carries

 @returns estimated whole-request tokens
 */
function requestTokensForChars(requestedChars: number,): number {
  return estimateRequestTokens('q'.repeat(requestedChars,),);
}

//endregion Fixtures

await describe({
  name: shrinkAdvisorEvidence.name,
  children: [
    //region Shortening by the refusal's own numbers

    it({
      name: 'shortens to the limit an answer states, counting the marker it inserts',
      fn: async () => {
        /**
         Evidence refused at the size it was cut to.
         */
        const serializedText = evidenceWithOneLargeMiddlePart();
        /**
         Budget the refused request used, which is the whole evidence.
         */
        const maxChars = serializedText.length;
        /**
         Tokens the provider says it will take.
         */
        const limitTokens = requestTokensForChars(maxChars,) - 1;
        /**
         Evidence shortened by that answer.
         */
        const shrunk = shrinkAdvisorEvidence({
          serializedText,
          maxChars,
          estimateRequestTokens,
          estimateEvidenceTokens,
          numbers: { limitTokens, },
        },);
        expect(shrunk,).not.toBe(EVIDENCE_CANNOT_BE_SHORTER,);
        if (shrunk === EVIDENCE_CANNOT_BE_SHORTER)
          return;
        // The shortened request fits the stated limit, marker characters included.
        expect(estimateRequestTokens(shrunk.text,),).toBeLessThanOrEqual(limitTokens,);
        // And one estimator token more would not have fitted, so the answer's own number decided it.
        expect(
          estimateRequestTokens(
            cutTo(serializedText, shrunk.maxChars + estimatorStepChars(),),
          ),
        ).toBeGreaterThan(limitTokens,);
        expect(shrunk.text,).toContain(CONTEXT_TRUNCATION_MARKER,);
      },
    },),
    it({
      name: 'scales a stated limit onto the estimator when the answer counts more than it',
      fn: async () => {
        /**
         Evidence refused at the size it was cut to.
         */
        const serializedText = evidenceWithOneLargeMiddlePart();
        /**
         Budget the refused request used.
         */
        const maxChars = serializedText.length;
        /**
         Size the refusal says the estimator's own request was counted at.
         */
        const sentTokens = requestTokensForChars(maxChars,);
        /**
         Recount of the same text by a provider counting twice as many tokens.
         */
        const providerCount = sentTokens * 2;
        /**
         Limit the provider states, three quarters of what it counted.
         */
        const limitTokens = Math.floor((providerCount * THREE_OF_FOUR) / FOUR_OF_FOUR,);
        /**
         Evidence shortened by that answer.
         */
        const shrunk = shrinkAdvisorEvidence({
          serializedText,
          maxChars,
          estimateRequestTokens,
          estimateEvidenceTokens,
          numbers: {
            limitTokens,
            sentTokens: providerCount,
          },
        },);
        expect(shrunk,).not.toBe(EVIDENCE_CANNOT_BE_SHORTER,);
        if (shrunk === EVIDENCE_CANNOT_BE_SHORTER)
          return;
        /**
         Allowance the stated limit maps to on the estimator's own scale.
         */
        const allowance = (limitTokens * sentTokens) / providerCount;
        expect(estimateRequestTokens(shrunk.text,),).toBeLessThanOrEqual(allowance,);
        // The text did shrink, and one estimator token more would not have fitted the allowance.
        expect(shrunk.text.length,).toBeLessThan(serializedText.length,);
        expect(
          estimateRequestTokens(
            cutTo(serializedText, shrunk.maxChars + estimatorStepChars(),),
          ),
        ).toBeGreaterThan(allowance,);
      },
    },),
    it({
      name: 'removes an excess an answer states, with no limit of its own',
      fn: async () => {
        /**
         Evidence refused at the size it was cut to.
         */
        const serializedText = evidenceWithOneLargeMiddlePart();
        /**
         Budget the refused request used.
         */
        const maxChars = serializedText.length;
        /**
         Tokens the answer says the request was over by.
         */
        const excessTokens = Math.ceil(
          estimateRequestTokens(serializedText,) / EXCESS_DIVISOR,
        );
        /**
         Evidence shortened by that answer.
         */
        const shrunk = shrinkAdvisorEvidence({
          serializedText,
          maxChars,
          estimateRequestTokens,
          estimateEvidenceTokens,
          numbers: { excessTokens, },
        },);
        expect(shrunk,).not.toBe(EVIDENCE_CANNOT_BE_SHORTER,);
        if (shrunk === EVIDENCE_CANNOT_BE_SHORTER)
          return;
        expect(estimateRequestTokens(shrunk.text,),).toBeLessThanOrEqual(
          requestTokensForChars(maxChars,) - excessTokens,
        );
        // One estimator token more would not have fitted what the answer left.
        expect(
          estimateRequestTokens(
            cutTo(serializedText, shrunk.maxChars + estimatorStepChars(),),
          ),
        ).toBeGreaterThan(requestTokensForChars(maxChars,) - excessTokens,);
      },
    },),

    //endregion Shortening by the refusal's own numbers

    //region Shortening by one whole part, when the answer states no size

    it({
      name: 'removes room for one whole middle part when the answer states no size',
      fn: async () => {
        /**
         Evidence refused at the size it was cut to.
         */
        const serializedText = evidenceWithOneLargeMiddlePart();
        /**
         Budget the refused request used.
         */
        const maxChars = serializedText.length;
        /**
         Evidence shortened with no size to go on.
         */
        const shrunk = shrinkAdvisorEvidence({
          serializedText,
          maxChars,
          estimateRequestTokens,
          estimateEvidenceTokens,
          numbers: {},
        },);
        expect(shrunk,).not.toBe(EVIDENCE_CANNOT_BE_SHORTER,);
        if (shrunk === EVIDENCE_CANNOT_BE_SHORTER)
          return;
        /**
         Room the removed part and its separator took.
         */
        const removedChars = maxChars - shrunk.maxChars;
        // The largest middle part is the one whose room was removed, and the marker says so.
        expect(removedChars,).toBe(LARGE_PART_CHARS + 2,);
        expect(shrunk.text,).toContain(CONTEXT_TRUNCATION_MARKER,);
        expect(shrunk.text.length,).toBeLessThanOrEqual(shrunk.maxChars,);
      },
    },),
    it({
      name: 'falls back to the head and the tail once no middle part is left',
      fn: async () => {
        /**
         Evidence of two parts, which a cut keeping both ends can only shorten from them.
         */
        const serializedText = [
          part('[User]', SMALL_PART_CHARS,),
          part('[Assistant]', LARGE_PART_CHARS,),
        ].join('\n\n',);
        /**
         Evidence shortened with no size to go on.
         */
        const shrunk = shrinkAdvisorEvidence({
          serializedText,
          maxChars: serializedText.length,
          estimateRequestTokens,
          estimateEvidenceTokens,
          numbers: {},
        },);
        expect(shrunk,).not.toBe(EVIDENCE_CANNOT_BE_SHORTER,);
        if (shrunk === EVIDENCE_CANNOT_BE_SHORTER)
          return;
        expect(serializedText.length - shrunk.maxChars,).toBe(LARGE_PART_CHARS + 2,);
      },
    },),

    //endregion Shortening by one whole part, when the answer states no size

    //region Ends

    it({
      name: 'ends when the evidence holds no part to remove',
      fn: async () => {
        expect(
          shrinkAdvisorEvidence({
            serializedText: '',
            maxChars: 0,
            estimateRequestTokens,
            estimateEvidenceTokens,
            numbers: {},
          },),
        ).toBe(EVIDENCE_CANNOT_BE_SHORTER,);
        // Evidence already cut to the marker alone holds nothing to remove either.
        expect(
          shrinkAdvisorEvidence({
            serializedText: CONTEXT_TRUNCATION_MARKER,
            maxChars: 0,
            estimateRequestTokens,
            estimateEvidenceTokens,
            numbers: {},
          },),
        ).toBe(EVIDENCE_CANNOT_BE_SHORTER,);
      },
    },),
    it({
      name: 'ends when an answer allows no room even for the framing',
      fn: async () => {
        /**
         Evidence refused at the size it was cut to.
         */
        const serializedText = evidenceWithOneLargeMiddlePart();
        /**
         A limit below what the request's own framing costs.
         */
        const limitTokens = estimateRequestTokens('',);
        /**
         Evidence shortened by that answer.
         */
        const shrunk = shrinkAdvisorEvidence({
          serializedText,
          maxChars: serializedText.length,
          estimateRequestTokens,
          estimateEvidenceTokens,
          numbers: { limitTokens, },
        },);
        // The answer's numbers buy nothing, so the answer's own rule removes one part instead of
        // pretending a smaller request fits numbers that fit nothing.
        expect(shrunk,).not.toBe(EVIDENCE_CANNOT_BE_SHORTER,);
        if (shrunk === EVIDENCE_CANNOT_BE_SHORTER)
          return;
        expect(shrunk.maxChars,).toBe(serializedText.length - LARGE_PART_CHARS - 2,);
      },
    },),

    //endregion Ends
  ],
},);
