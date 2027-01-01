/**
 Time to quote an argument for a batch file grows with the argument, not with its square.

 The quoting runs on every argument a workflow step hands a Windows batch shim, whose length this package does not
 choose. Each timing runs an argument at two sizes in turns on this thread's processor time and checks the ratio of the
 two, never an absolute time. Work in proportion to the argument measures near 2 and work in proportion to its square
 near 4.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { expectLinearTimeGrowth, } from '@monochromatic-dev/test-harness-core-expect/ts';

import { escapeWindowsBatchArgument, } from './index.ts';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The repository's usual bound: a doubling measures near 2,
 while work in proportion to the square measures near 4.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Words in the smaller argument, each holding a space so every one needs quoting and the pieces list grows with the
 argument.
 */
const ARGUMENT_WORD_COUNT = 50_000;

/**
 One word of the argument, with spaces that make the whole argument need quoting.
 */
const ARGUMENT_WORD = 'a b ';

//endregion Bound

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'quotes a long argument in time that grows with its characters',
      fn: async () => {
        /**
         Arguments already made, by word count.
         */
        const made = new Map<number, string>();
        /**
         Timings of the two sizes.
         */
        const {
          base,
          doubled,
          ratio,
        } = expectLinearTimeGrowth({
          grow: (wordCount,) => {
            /**
             Argument of this size, made on the first round that asks.
             */
            const existing = made.get(wordCount,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made argument for this size.
             */
            const created = ARGUMENT_WORD.repeat(wordCount,);
            made.set(
              wordCount,
              created,
            );
            return created;
          },
          run: (argument,) => escapeWindowsBatchArgument(argument,),
          size: ARGUMENT_WORD_COUNT,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        console.log(
          `windows batch quoting: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
            String(doubled.size,)
          } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
        );
      },
    },),
  ],
},);
