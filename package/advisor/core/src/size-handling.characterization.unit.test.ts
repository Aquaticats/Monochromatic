/**
 Characterization tests pinning the core's size handling before the evidence-size split.

 Every expected value is built from the fixture's own lengths and the omission marker,
 so the same file passes unchanged after the split.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  CONTEXT_TRUNCATION_MARKER,
  EVIDENCE_CANNOT_BE_SHORTER,
  shrinkAdvisorEvidence,
  sizeRefusalNumbers,
  truncateContext,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Separator the host serializer puts between serialized conversation parts.
 */
const PART_SEPARATOR = '\n\n';

/**
 Characters each part of the evidence fixture holds.
 */
const PART_CHARS = 100;

/**
 Parts the evidence fixture joins, one with a larger middle part.
 */
const EVIDENCE_PARTS = [
  'A'.repeat(PART_CHARS,),
  'B'.repeat(PART_CHARS * 4,),
  'C'.repeat(PART_CHARS,),
  'D'.repeat(PART_CHARS,),
];

/**
 Serialized evidence whose largest removable middle part is the long second part.
 */
const SERIALIZED_EVIDENCE = EVIDENCE_PARTS.join(PART_SEPARATOR,);

/**
 Largest middle part length the fixture's one cut removes.
 */
const LARGEST_MIDDLE_PART_CHARS = PART_CHARS * 4;

/**
 Budget left once that middle part and its separator are removed.
 */
const BUDGET_AFTER_PART_REMOVAL = SERIALIZED_EVIDENCE.length
  - LARGEST_MIDDLE_PART_CHARS
  - PART_SEPARATOR.length;

/**
 Token limit the fixture states when it has no sent count.
 */
const STATED_LIMIT_TOKENS = SERIALIZED_EVIDENCE.length
  - PART_CHARS;

/**
 Provider count twice the estimator's count, so the stated limit scales to half the limit.
 */
const PROVIDER_SENT_TOKENS = SERIALIZED_EVIDENCE.length * 2;

/**
 Distance over the limit the fixture states alone.
 */
const STATED_EXCESS_TOKENS = PART_CHARS;

/**
 Estimate one text at its own character length, which is a stand-in for a host estimator.
 */
function estimateCharacters(text: string,): number {
  return text.length;
}

/**
 Estimate one whole request at the refused evidence's character length.

 @param text - evidence text the request carries

 @returns stand-in whole-request token count
 */
function estimateRequestCharacters(text: string,): number {
  return SERIALIZED_EVIDENCE.length + text.length;
}

/**
 Expected text a head-and-tail cut returns for one budget.

 @param text - text the cut runs on

 @param budget - character budget the cut keeps

 @returns head, marker and tail the truncated text holds
 */
function expectedTruncatedText(text: string, budget: number,): string {
  /**
   Characters left beside the marker.
   */
  const remaining = budget - CONTEXT_TRUNCATION_MARKER.length;
  /**
   Head characters, which take the ceiling of the remaining half.
   */
  const headChars = Math.ceil(remaining / 2,);
  /**
   Tail characters, which take what the head left.
   */
  const tailChars = remaining - headChars;
  return `${text.slice(0, headChars,)}${CONTEXT_TRUNCATION_MARKER}${
    tailChars === 0 ? '' : text.slice(-tailChars,)
  }`;
}

//endregion Fixtures

await describe({
  name: sizeRefusalNumbers.name,
  children: [
    it({
      name: 'reads the sent size and limit of a documented refusal',
      fn: async () => {
        expect(
          sizeRefusalNumbers('prompt is too long: 213462 tokens > 200000 maximum',),
        ).toStrictEqual({
          sentTokens: 213_462,
          limitTokens: 200_000,
        },);
      },
    },),
    it({
      name: 'reads a comma-grouped limit with no sent size',
      fn: async () => {
        expect(
          sizeRefusalNumbers(
            'Requested token count exceeds the model\'s maximum context length of 1,048,576 tokens',
          ),
        ).toStrictEqual({ limitTokens: 1_048_576, },);
      },
    },),
    it({
      name: 'reads only the excess a refusal states',
      fn: async () => {
        expect(
          sizeRefusalNumbers('prompt too long; exceeded max context length by 1024 tokens',),
        ).toStrictEqual({ excessTokens: 1_024, },);
      },
    },),
    it({
      name: 'reports no sizes for a refusal that states none or a non-positive count',
      fn: async () => {
        expect(sizeRefusalNumbers('400 "Context limit exceeded"',),).toStrictEqual({},);
        expect(sizeRefusalNumbers('Range of input length should be [1, 0]',),).toStrictEqual({},);
        expect(sizeRefusalNumbers('',),).toStrictEqual({},);
      },
    },),
  ],
},);

await describe({
  name: truncateContext.name,
  children: [
    it({
      name: 'returns text that already fits unchanged',
      fn: async () => {
        expect(
          truncateContext({
            text: 'abcdefghij',
            maxChars: 10,
          },),
        ).toStrictEqual({
          text: 'abcdefghij',
          truncated: false,
        },);
      },
    },),
    it({
      name: 'keeps an even head and tail around the marker',
      fn: async () => {
        /**
         Text longer than the fixture's marker-fitting budget.
         */
        const text = 'abcdefghijklmnopqrstuvwxyz'.repeat(10,);
        /**
         Budget holding the marker and four characters beside it.
         */
        const maxChars = CONTEXT_TRUNCATION_MARKER.length + 4;
        expect(
          truncateContext({
            text,
            maxChars,
          },),
        ).toStrictEqual({
          text: `ab${CONTEXT_TRUNCATION_MARKER}yz`,
          truncated: true,
        },);
      },
    },),
    it({
      name: 'returns empty text when the budget cannot hold the marker',
      fn: async () => {
        expect(
          truncateContext({
            text: 'abcdefghij'.repeat(10,),
            maxChars: CONTEXT_TRUNCATION_MARKER.length - 1,
          },),
        ).toStrictEqual({
          text: '',
          truncated: true,
        },);
      },
    },),
  ],
},);

await describe({
  name: shrinkAdvisorEvidence.name,
  children: [
    it({
      name: 'shortens to a stated limit read through the estimator',
      fn: async () => {
        /**
         Shortened evidence the stated limit produces.
         */
        const shrunk = shrinkAdvisorEvidence({
          serializedText: SERIALIZED_EVIDENCE,
          maxChars: SERIALIZED_EVIDENCE.length,
          estimateRequestTokens: estimateCharacters,
          estimateEvidenceTokens: estimateCharacters,
          numbers: { limitTokens: STATED_LIMIT_TOKENS, },
        },);
        expect(shrunk,).toStrictEqual({
          text: expectedTruncatedText(SERIALIZED_EVIDENCE, STATED_LIMIT_TOKENS,),
          maxChars: STATED_LIMIT_TOKENS,
        },);
      },
    },),
    it({
      name: 'scales a stated limit onto the estimator by the provider sent count',
      fn: async () => {
        /**
         Allowance the provider count maps the stated limit to on the estimator scale.
         */
        const scaledAllowance = (SERIALIZED_EVIDENCE.length * SERIALIZED_EVIDENCE.length)
          / PROVIDER_SENT_TOKENS;
        /**
         Shortened evidence the scaled limit produces.
         */
        const shrunk = shrinkAdvisorEvidence({
          serializedText: SERIALIZED_EVIDENCE,
          maxChars: SERIALIZED_EVIDENCE.length,
          estimateRequestTokens: estimateCharacters,
          estimateEvidenceTokens: estimateCharacters,
          numbers: {
            limitTokens: SERIALIZED_EVIDENCE.length,
            sentTokens: PROVIDER_SENT_TOKENS,
          },
        },);
        expect(shrunk,).toStrictEqual({
          text: expectedTruncatedText(SERIALIZED_EVIDENCE, scaledAllowance,),
          maxChars: scaledAllowance,
        },);
      },
    },),
    it({
      name: 'removes only the excess a refusal states',
      fn: async () => {
        /**
         Allowance left after the stated excess is removed from the refused request.
         */
        const excessAllowance = SERIALIZED_EVIDENCE.length - STATED_EXCESS_TOKENS;
        /**
         Shortened evidence the excess produces.
         */
        const shrunk = shrinkAdvisorEvidence({
          serializedText: SERIALIZED_EVIDENCE,
          maxChars: SERIALIZED_EVIDENCE.length,
          estimateRequestTokens: estimateCharacters,
          estimateEvidenceTokens: estimateCharacters,
          numbers: { excessTokens: STATED_EXCESS_TOKENS, },
        },);
        expect(shrunk,).toStrictEqual({
          text: expectedTruncatedText(SERIALIZED_EVIDENCE, excessAllowance,),
          maxChars: excessAllowance,
        },);
      },
    },),
    it({
      name: 'removes room for the largest removable middle part when no size is stated',
      fn: async () => {
        expect(
          shrinkAdvisorEvidence({
            serializedText: SERIALIZED_EVIDENCE,
            maxChars: SERIALIZED_EVIDENCE.length,
            estimateRequestTokens: estimateRequestCharacters,
            estimateEvidenceTokens: estimateCharacters,
            numbers: {},
          },),
        ).toStrictEqual({
          text: expectedTruncatedText(SERIALIZED_EVIDENCE, BUDGET_AFTER_PART_REMOVAL,),
          maxChars: BUDGET_AFTER_PART_REMOVAL,
        },);
      },
    },),
    it({
      name: 'falls back to shortening the ends when only two parts remain',
      fn: async () => {
        /**
         Two-part evidence, whose only removable part is its longer end.
         */
        const twoParts = [
          'A'.repeat(PART_CHARS,),
          'B'.repeat(PART_CHARS * 2,),
        ].join(PART_SEPARATOR,);
        /**
         Budget left once that longer end and its separator are removed.
         */
        const budgetAfterEndRemoval = twoParts.length
          - (PART_CHARS * 2)
          - PART_SEPARATOR.length;
        expect(
          shrinkAdvisorEvidence({
            serializedText: twoParts,
            maxChars: twoParts.length,
            estimateRequestTokens: estimateRequestCharacters,
            estimateEvidenceTokens: estimateCharacters,
            numbers: {},
          },),
        ).toStrictEqual({
          text: expectedTruncatedText(twoParts, budgetAfterEndRemoval,),
          maxChars: budgetAfterEndRemoval,
        },);
      },
    },),
    it({
      name: 'returns the sentinel when no shorter evidence can be produced',
      fn: async () => {
        expect(
          shrinkAdvisorEvidence({
            serializedText: '',
            maxChars: 0,
            estimateRequestTokens: estimateRequestCharacters,
            estimateEvidenceTokens: estimateCharacters,
            numbers: {},
          },),
        ).toBe(EVIDENCE_CANNOT_BE_SHORTER,);
        expect(
          shrinkAdvisorEvidence({
            serializedText: CONTEXT_TRUNCATION_MARKER,
            maxChars: 0,
            estimateRequestTokens: estimateRequestCharacters,
            estimateEvidenceTokens: estimateCharacters,
            numbers: {},
          },),
        ).toBe(EVIDENCE_CANNOT_BE_SHORTER,);
      },
    },),
  ],
},);

await describe({
  name: 'CONTEXT_TRUNCATION_MARKER',
  children: [
    it({
      name: 'is the omission marker the cut inserts',
      fn: async () => {
        expect(CONTEXT_TRUNCATION_MARKER,).toBe(
          '\n\n[advisor: middle of serialized conversation omitted to fit maxContextChars]\n\n',
        );
      },
    },),
  ],
},);
