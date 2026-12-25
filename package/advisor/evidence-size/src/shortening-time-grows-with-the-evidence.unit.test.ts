/**
 Time to shorten what a refused reviewer was sent grows with what was sent,
 not with its square.

 A conversation is shortened when a reviewer refuses it as too long, so the
 input here is long by nature, and the refusal's text comes from a provider and
 is as long as the provider makes it. Each timing runs one shape at two sizes
 in turns on this thread's processor time and checks the ratio of the two,
 never an absolute time. Work in proportion to the input measures near 2 and
 work in proportion to its square near 4.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { expectLinearTimeGrowth, } from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  fitWholeMessages,
  shrinkAdvisorEvidence,
  shrinkWholeMessages,
  sizeRefusalNumbers,
} from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Ten runs of this file
 on 2026-12-24, on a 30-thread host whose load average was 72 to 88, measured
 its shapes between 1.68 and 2.26. The same shapes measured 3.90 and more when
 their code took the square of the input.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

/**
 Times one shape at two sizes, fails when the time grows faster than the
 input, and prints what was measured.

 @param shape - What the shape is, for the printed line

 @param grow - Input at a given size

 @param run - Work under test

 @param size - Size of the smaller input
 */
function expectGrowsWithInput<const Input,>({
  shape,
  grow,
  run,
  size,
}: {
  readonly shape: string;
  readonly grow: (size: number,) => Input;
  readonly run: (input: Input,) => unknown;
  readonly size: number;
},): void {
  /**
   Inputs already made, by size: making one anew for every round leaves its
   collection to land on a timed call.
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
      name: 'reads a long refusal in time that grows with it',
      fn: async () => {
        // One provider's shape is an opening and, later on the same line, a
        // closing. An opening that stands very many times with no closing
        // makes a search that starts over at each one read the rest of the
        // line once per opening.
        expectGrowsWithInput({
          shape: 'refusal',
          grow: (openings,) => 'Prompt contains 1 tokens '.repeat(openings,),
          run: sizeRefusalNumbers,
          size: 100_000,
        },);
      },
    },),

    it({
      name: 'fits a long conversation in time that grows with its messages',
      fn: async () => {
        // Very many short messages and room for about half of them: both ends
        // are taken in one message at a time, and totalling the kept ones or
        // counting the omitted ones again at each step would take the square.
        expectGrowsWithInput({
          shape: 'fit',
          grow: (messages,) => ({
            items: Array.from(
              { length: messages, },
              function messageAt(_unused, index,) {
                return { text: `message ${String(index,)}`, };
              },
            ),
            maxChars: messages * 8,
          }),
          run: fitWholeMessages,
          size: 100_000,
        },);
      },
    },),

    it({
      name: 'cuts further in time that grows with the messages it leaves out',
      fn: async () => {
        // Messages with no text between two that have some: leaving one of them
        // out shortens nothing, so the cut walks over every one before it
        // reaches a message that does.
        expectGrowsWithInput({
          shape: 'further cut',
          grow: (empty,) => {
            /**
             A first and a last message with text, and the empty ones between.
             */
            const items = [
              { text: 'a'.repeat(100,), },
              ...Array.from(
                { length: empty, },
                function emptyMessage() {
                  return { text: '', };
                },
              ),
              { text: 'b'.repeat(100,), },
            ];
            /**
             The first cut, which the timed call shortens.
             */
            const previous = fitWholeMessages({
              items,
              maxChars: 190,
            },);
            if ((typeof previous) === 'symbol') throw new Error('the shape must have a first cut to shorten',);
            return {
              items,
              previous,
            };
          },
          run: shrinkWholeMessages,
          size: 200_000,
        },);
      },
    },),

    it({
      name: 'drops the longest part of serialized evidence in time that grows with it',
      fn: async () => {
        // Very many parts and a refusal that states no size, so the parts are
        // found by splitting the text and the longest of them by walking them.
        expectGrowsWithInput({
          shape: 'serialized parts',
          grow: (parts,) => 'one part of the evidence\n\n'.repeat(parts,),
          run: (serializedText,) =>
            shrinkAdvisorEvidence({
              serializedText,
              maxChars: serializedText.length,
              estimateRequestTokens: (evidence,) => evidence.length,
              estimateEvidenceTokens: (evidence,) => evidence.length,
              numbers: {},
            },),
          size: 300_000,
        },);
      },
    },),
  ],
},);
