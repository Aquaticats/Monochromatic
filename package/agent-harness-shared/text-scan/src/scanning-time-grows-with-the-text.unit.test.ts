/**
 Time to scan a text grows with the text, not with its square.

 These helpers read whole replies and tool outputs in hooks, so each timing
 runs one shape of text at two sizes in turns on this thread's processor time
 and checks the ratio of the two, never an absolute time. Work in proportion to
 the text measures near 2 and work in proportion to its square near 4.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { expectLinearTimeGrowth, } from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  containsAnyOfWordBounded,
  messageContentText,
  splitWhitespace,
  stripBetweenDelims,
  stripLinesStartingWith,
} from '@monochromatic-dev/agent-harness-shared-text-scan';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Ten runs of this file
 on 2026-12-24, on a 30-thread host whose load average was 67 to 80, measured
 its shapes between 1.58 and 2.54. The same shapes measured 3.23 and more when
 their code took the square of the input.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

/**
 Times one shape at two sizes, fails when the time grows faster than the
 input, and prints what was measured.

 @param shape - What the shape is, for the printed line

 @param grow - Input at a given size

 @param run - Scan under test

 @param size - Size of the smaller input

 @param repeats - Measured rounds, more than the default for a shape whose
   time moves with the collector
 */
function expectGrowsWithInput<const Input,>({
  shape,
  grow,
  run,
  size,
  repeats,
}: {
  readonly shape: string;
  readonly grow: (size: number,) => Input;
  readonly run: (input: Input,) => unknown;
  readonly size: number;
  readonly repeats?: number;
},): void {
  /**
   Inputs already made, by size: making one anew for every round leaves its
   collection to land on a timed call, which moved the ratio of the same code
   from 1.14 to 3.72.
   */
  const made = new Map<number, Input>();
  /**
   Timings of the two sizes.
   */
  const {
    base,
    doubled,
    ratio,
  } = expectLinearTimeGrowth({
    grow: (wanted,) => {
      /**
       Input of this size, made on the first round that asks.
       */
      const input = made.get(wanted,) ?? grow(wanted,);
      made.set(
        wanted,
        input,
      );
      return input;
    },
    run,
    size,
    ...(repeats === undefined ? {} : { repeats, }),
    maxRatio: MAX_GROWTH_PER_DOUBLING,
  },);
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'strips between delimiters in time that grows with the text when the closer is far away',
      fn: async () => {
        // Many openers, one closer at the far end, and the disallowed text just
        // before it: looking for either again from each opener reads the rest
        // of the text once per opener.
        expectGrowsWithInput({
          shape: 'far closer',
          grow: (openers,) => `${'<'.repeat(openers,)}\n>`,
          run: (text,) =>
            stripBetweenDelims({
              text,
              openDelim: '<',
              closeDelim: '>',
              disallowedInside: '\n',
            },),
          size: 200_000,
        },);
      },
    },),

    it({
      name: 'strips quoted spans in time that grows with the text',
      fn: async () => {
        // Quotes that open a span on one line and close it on the next, as a
        // reply with stray quotes does: each is rejected and the next tried.
        expectGrowsWithInput({
          shape: 'quotes',
          grow: (sentences,) => 'she "said\nthat" it "was" '.repeat(sentences,),
          run: (text,) =>
            stripBetweenDelims({
              text,
              openDelim: '"',
              closeDelim: '"',
              disallowedInside: '\n',
            },),
          size: 50_000,
        },);
      },
    },),

    it({
      name: 'searches for phrases in time that grows with the text',
      fn: async () => {
        // The phrase stands in every sentence inside a longer word, so no
        // occurrence counts and the search goes on to the end.
        expectGrowsWithInput({
          shape: 'phrases',
          grow: (sentences,) => 'xnot surex and not surely '.repeat(sentences,),
          run: (haystack,) =>
            containsAnyOfWordBounded({
              haystack,
              phrases: ['not sure', 'unsure', 'probably',],
            },),
          size: 100_000,
        },);
      },
    },),

    it({
      name: 'splits words in time that grows with the text',
      fn: async () => {
        // Very many short words with runs of white space between them.
        expectGrowsWithInput({
          shape: 'words',
          grow: (words,) => 'word  \t\n'.repeat(words,),
          run: splitWhitespace,
          size: 100_000,
        },);
      },
    },),

    it({
      name: 'drops quoted lines in time that grows with the text',
      fn: async () => {
        // Very many lines, every other one dropped. Splitting them makes as many
        // strings, so more rounds keep a collection from deciding the ratio.
        expectGrowsWithInput({
          shape: 'lines',
          grow: (pairs,) => '   > quoted line\nplain line\n'.repeat(pairs,),
          run: (text,) =>
            stripLinesStartingWith({
              text,
              prefix: '>',
            },),
          size: 50_000,
          repeats: 15,
        },);
      },
    },),

    it({
      name: 'joins the text of a message in time that grows with its blocks',
      fn: async () => {
        // A message of very many blocks, whose text is joined into one.
        expectGrowsWithInput({
          shape: 'blocks',
          grow: (blocks,) =>
            Array.from(
              { length: blocks, },
              function blockAt(_unused, index,) {
                return {
                  type: 'text',
                  text: `part ${String(index,)}`,
                };
              },
            ),
          run: (content,) =>
            messageContentText({
              content,
              emptyText: 'skip',
            },),
          size: 200_000,
        },);
      },
    },),
  ],
},);
