/**
 Time to read reviewer text and a provider's refusal grows with the text, not
 with its square.

 A caller hands in the reviewer's output text and the provider's failure text,
 whose lengths it does not choose. Each timing runs one shape at two sizes in
 turns on this thread's processor time and checks the ratio of the two, never
 an absolute time. Work in proportion to the text measures near 2 and work in
 proportion to its square near 4.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  extractStructuredJson,
  readProviderSizeRefusal,
  StructuredReviewProviderError,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The bound is the
 repository's usual one; three GitHub runs on 2026-12-25 measured 1.91 to 2.12
 for the balanced object scan and 1.90 to 2.09 for the refusal figures.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Characters in the feedback string of the smaller timed reviewer text.
 */
const REVIEW_TEXT_LENGTH = 500_000;

/**
 Digit groups in the smaller timed provider refusal.
 */
const REFUSAL_FIGURE_COUNT = 5_000;

/**
 Prose before the JSON object, so the whole-text parse fails and the balanced
 scan reads the whole object.
 */
const REVIEW_PROSE = 'The review follows.\n';

/**
 Provider refusal opening that names the unlisted size wording.
 */
const REFUSAL_HEADER = '400 "Context limit exceeded" ';

/**
 One grouped figure in a provider refusal.
 */
const REFUSAL_FIGURE = '(265,330)';

/**
 Provider that answered the fixture refusals.
 */
const REFUSING_PROVIDER = 'synthetic';

//endregion Bound

/**
 Prints what one shape measured, so a passing run shows how far the ratio
 stands from the bound.

 @param shape - What the shape is

 @param measurement - Timings of its two sizes
 */
function printMeasurement({
  shape,
  measurement: {
    base,
    doubled,
    ratio,
  },
}: {
  readonly shape: string;
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

/**
 Reviewer output with prose before a balanced JSON object holding one long
 feedback field.

 @param characters - Characters in the feedback string

 @returns Reviewer text
 */
function reviewerTextOf({ characters, }: { readonly characters: number; },): string {
  return `${REVIEW_PROSE}${
    JSON.stringify({
      approved: true,
      feedback: 'x'.repeat(characters,),
    },)
  }`;
}

/**
 Settles the default logger's sink probes before timing, so extracting text
 measures its scan rather than the logger's startup buffer.

 @returns Nothing once a zero-delay timer has passed after a warmup call
 */
async function settleDefaultLogger(): Promise<void> {
  process.env.MONOCHROMATIC_LOG_FILE = 'off';
  extractStructuredJson('logger warmup {"ok":true}',);
  await new Promise<void>(function waitForProbes(resolve) {
    setTimeout(
      resolve,
      0,
    );
  },);
}

/**
 Provider refusal text naming the unlisted size wording and many grouped
 figures.

 @param figureCount - Grouped figures to write after the header

 @returns Provider diagnostic text
 */
function refusalTextOf({ figureCount, }: { readonly figureCount: number; },): string {
  return `${REFUSAL_HEADER}${Array.from(
    { length: figureCount, },
    function figure() {
      return REFUSAL_FIGURE;
    },
  ).join(' ',)}`;
}

await describe({
  name: 'reading review text',
  concurrency: 1,
  children: [
    it({
      name: 'extracts an object from long reviewer text in time that grows with its text',
      fn: async () => {
        await settleDefaultLogger();
        /**
         Short reviewer text, to show the prose path reaches the balanced scan.
         */
        const sample = reviewerTextOf({ characters: 16, },);
        expect(extractStructuredJson(sample,),).toEqual({
          approved: true,
          feedback: 'x'.repeat(16,),
        },);
        /**
         Reviewer texts already made, by size.
         */
        const made = new Map<number, string>();
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (characters,) => {
            /**
             Text of this size, made on the first round that asks.
             */
            const existing = made.get(characters,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made text for this size.
             */
            const created = reviewerTextOf({ characters, },);
            made.set(
              characters,
              created,
            );
            return created;
          },
          run: (text,) => {
            extractStructuredJson(text,);
          },
          size: REVIEW_TEXT_LENGTH,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'reviewer text',
          measurement,
        },);
      },
    },),
    it({
      name: 'reads a long refusal in time that grows with its text',
      fn: async () => {
        await settleDefaultLogger();
        /**
         Short refusal, to show the wording is read and its figures collected.
         */
        expect(readProviderSizeRefusal({
          error: new StructuredReviewProviderError({
            stopReason: 'error',
            errorMessage: refusalTextOf({ figureCount: 1, },),
          },),
          provider: REFUSING_PROVIDER,
        },),).toEqual({
          refusedForSize: true,
          figures: [265_330,],
        },);
        /**
         Refusals already made, by size.
         */
        const made = new Map<number, StructuredReviewProviderError>();
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (figureCount,) => {
            /**
             Refusal of this size, made on the first round that asks.
             */
            const existing = made.get(figureCount,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made refusal for this size.
             */
            const created = new StructuredReviewProviderError({
              stopReason: 'error',
              errorMessage: refusalTextOf({ figureCount, },),
            },);
            made.set(
              figureCount,
              created,
            );
            return created;
          },
          run: (error,) => {
            readProviderSizeRefusal({
              error,
              provider: REFUSING_PROVIDER,
            },);
          },
          size: REFUSAL_FIGURE_COUNT,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'refusal figures',
          measurement,
        },);
      },
    },),
  ],
},);
