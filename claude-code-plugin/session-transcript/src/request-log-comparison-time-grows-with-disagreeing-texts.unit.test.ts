/**
 Time to compare a conversation with a request whose texts disagree with it grows
 with the two, not with one times the other.

 When the sides agree, each request text equals a returned one and is found at
 once. When they disagree, every text that equals none is looked for inside the
 others, and a search for each in turn reads the whole other side once for each:
 both double from one size to the other, so that measures near 4 and reading
 each side once near 2. The sizes are past the fixed amount of work that is
 still searched one text at a time.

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
  compareContextTexts,
  compareExtraTexts,
  compareRequestToolResults,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Six runs of this file
 on 2026-12-25, on a 30-thread host at load average 180 to 216, measured
 1.98 to 2.22 for the context texts, 2.01 to 2.16 for the extra texts and 2.05
 to 2.36 for the result lines. The comparisons that searched one text at a time
 measured 3.97, 4.36 and 3.26.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

//region Fixtures

/**
 Words every text repeats, so that all begin alike after their numbers.
 */
const WORDS = 'words that every one of these texts repeats';

/**
 A text that no other holds and that holds no other: its number stands before
 and after its side's name.

 @param side - Which side sends it

 @param index - Its number

 @param repeats - Times the common words follow

 @returns The text
 */
function ownText({
  side,
  index,
  repeats,
}: {
  readonly side: string;
  readonly index: number;
  readonly repeats: number;
},): string {
  return `${side} ${String(index,)} ${`${WORDS} `.repeat(repeats,)}${side} ${String(index,)}.`;
}

/**
 Texts of one side.

 @param side - Which side sends them

 @param count - Number of texts

 @param repeats - Times the common words follow each number

 @returns The texts in order
 */
function textsOf({
  side,
  count,
  repeats,
}: {
  readonly side: string;
  readonly count: number;
  readonly repeats: number;
},): readonly string[] {
  return Array.from(
    { length: count, },
    function textAt(_unused, index,): string {
      return ownText({
        side,
        index,
        repeats,
      },);
    },
  );
}

/**
 Returned model messages holding texts.

 @param texts - Texts returned

 @returns One message for each
 */
function modelMessages(texts: readonly string[],): readonly {
  readonly kind: 'model-text';
  readonly text: string;
  readonly from: 'model';
}[] {
  return texts.map(function messageOf(text,) {
    return {
      kind: 'model-text',
      text,
      from: 'model',
    } as const;
  },);
}

/**
 Makes the maker of one comparison's input, which makes each size once so a round
 times the comparison and not the garbage of making its input.

 @param inputAt - Input of a size

 @returns Input of a size, the same object every time
 */
function once<const Input,>(inputAt: (size: number,) => Input,): (size: number,) => Input {
  /**
   Inputs already made, by size.
   */
  const made = new Map<number, Input>();
  return function inputOfSize(size: number,): Input {
    /**
     Input of this size, made on the first round that asks.
     */
    const input = made.get(size,) ?? inputAt(size,);
    made.set(
      size,
      input,
    );
    return input;
  };
}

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

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'looks for request texts that equal none in time that grows with both sides',
      fn: async () => {
        /**
         Short texts, so that the number of pairs is what a search for each pays.
         */
        const inputs = once(function contextInput(count: number,) {
          return {
            requestContextTexts: textsOf({
              side: 'sent',
              count,
              repeats: 1,
            },)
              .map(function asUser(text,) {
                return {
                  role: 'user',
                  text,
                } as const;
              },),
            messages: modelMessages(textsOf({
              side: 'returned',
              count,
              repeats: 1,
            },),),
          };
        },);
        expect(compareContextTexts(inputs(4_000,),).report
          .missing,).toBe(4_000,);
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: inputs,
          run: compareContextTexts,
          size: 4_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'context texts',
          measurement,
        },);
      },
    },),

    it({
      name: 'looks for returned texts the request lacks in time that grows with both sides',
      fn: async () => {
        /**
         Longer texts, so that the request is long enough to be past the work
         searched one text at a time.
         */
        const inputs = once(function extraInput(count: number,) {
          return {
            requestTextCorpus: textsOf({
              side: 'sent',
              count,
              repeats: 14,
            },),
            messages: modelMessages(textsOf({
              side: 'returned',
              count,
              repeats: 14,
            },),),
          };
        },);
        expect(compareExtraTexts(inputs(3_000,),).report
          .total,).toBe(3_000,);
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: inputs,
          run: compareExtraTexts,
          size: 3_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'extra texts',
          measurement,
        },);
      },
    },),

    it({
      name: 'looks for the lines of differing Poll results in time that grows with both sides',
      fn: async () => {
        /**
         Poll calls whose recorded results share no line with what the request
         sent for them.
         */
        const inputs = once(function resultInput(count: number,) {
          return {
            requestResults: textsOf({
              side: 'sent',
              count,
              repeats: 1,
            },)
              .map(function resultOf(
                text,
                index,
              ) {
                return {
                  toolUseId: `toolu_${String(index,)}`,
                  kind: 'tool_result',
                  text: `${text}\n${text} twice\n${text} a third time`,
                } as const;
              },),
            messages: [
              // The lines of a Poll result are looked for in the returned texts
              // and event envelopes, which these messages make long.
              ...modelMessages(textsOf({
                side: 'returned',
                count,
                repeats: 12,
              },),),
              ...textsOf({
                side: 'recorded',
                count,
                repeats: 1,
              },)
                .map(function callOf(
                  text,
                  index,
                ) {
                  return {
                    kind: 'tool-call',
                    toolUseId: `toolu_${String(index,)}`,
                    name: 'Poll',
                    input: {},
                    result: {
                      kind: 'inline',
                      text,
                    },
                  } as const;
                },),
            ],
            harnessAddedIds: new Set<string>(),
          };
        },);
        expect(compareRequestToolResults(inputs(3_000,),).report
          .different,).toBe(3_000,);
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: inputs,
          run: compareRequestToolResults,
          size: 3_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'poll result lines',
          measurement,
        },);
      },
    },),
  ],
},);
