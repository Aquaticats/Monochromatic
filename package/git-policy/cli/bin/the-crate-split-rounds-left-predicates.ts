/**
 The command's whole reading: the thirteen rounds of the crate split, in the plan's own order, taken from one tree.

 Each round is asked of the file that owns it, and each answer is a reading with its own count and its own reason. One
 predicate that cannot read the tree answers a red reading naming what it refused, so a refusal of one file never ends the
 other twelve.
 */
import {
  guarded,
  type ReadingContext,
  type RoundReading,
} from './the-crate-split-rounds-left-reading.ts';
import { readCrateSources, } from './the-crate-split-rounds-left-sources.ts';
import { roundTwo, } from './the-crate-split-rounds-left-linter-reading.ts';
import {
  roundFour,
} from './the-crate-split-rounds-left-call-and-byte-readings.ts';
import {
  roundOne,
  roundSix,
} from './the-crate-split-rounds-left-code-readings.ts';
import {
  roundNine,
  roundTen,
  roundThree,
} from './the-crate-split-rounds-left-file-readings.ts';
import { roundEleven, } from './the-crate-split-rounds-left-library-and-folder-readings.ts';
import { roundFive, } from './the-crate-split-rounds-left-round-five.ts';
import { roundSeven, } from './the-crate-split-rounds-left-round-seven.ts';
import { roundEight, } from './the-crate-split-rounds-left-round-eight.ts';
import { roundThirteen, } from './the-crate-split-rounds-left-round-thirteen.ts';
import { roundTwelve, } from './the-crate-split-rounds-left-round-twelve.ts';

/**
 How many rounds the order holds, which a count of them is taken against.
 */
export const ROUNDS_IN_THE_ORDER = 13;



/**
 Read every round of the split's order from one tree, in the order the plan gives them.

 @param context - repository root to read, and the program the linter is found by

 @returns one reading per round, numbered one to thirteen in the plan's order

 @throws Error when the crate's source tree cannot be walked, which no predicate can do without

 @example
 ```ts
 const readings = await readEveryRound({ root: '/repo' });
 ```
 */
export async function readEveryRound(context: ReadingContext,): Promise<readonly RoundReading[]> {
  /**
   The crate's sources, read once for every predicate that walks the code.
   */
  const sources = await readCrateSources(context,);
  /**
   The readings that walk the code, taken together so one refusal cannot hide another: round 6's reads the lifted
   packages beside the crate, and the other three read the crate alone.
   */
  const [
    fromTheCode1,
    fromTheCode4,
    fromTheCode6,
    fromTheCode8,
  ] = await Promise.all([
    guarded({
      number: 1,
      round: 'split-single-item-moves',
      read: function one() {
        return roundOne({ sources, },);
      },
    },),
    guarded({
      number: 4,
      round: 'split-call-changes',
      read: function four() {
        return roundFour({ sources, },);
      },
    },),
    guarded({
      number: 6,
      round: 'split-flat-re-exports',
      read: async function six() {
        return await roundSix({
          root: context.root,
          sources,
        },);
      },
    },),
    guarded({
      number: 8,
      round: 'split-byte-tests',
      read: function eight() {
        return roundEight({
          root: context.root,
          sources,
        },);
      },
    },),
  ],);
  /**
   The readings that need one file of the tree, or one map of the plan's data, each guarded the same way.
   */
  const [
    fromTheTree3,
    fromTheTree9,
    fromTheTree10,
    fromTheTree12,
    fromTheTree5,
    fromTheTree7,
    fromTheTree11,
    fromTheTree13,
  ] = await Promise.all([
    guarded({
      number: 3,
      round: 'split-loop-breaks',
      read: async function three() {
        return await roundThree(context,);
      },
    },),
    guarded({
      number: 9,
      round: 'split-folder-lists-and-links',
      read: async function nine() {
        return await roundNine(context,);
      },
    },),
    guarded({
      number: 10,
      round: 'split-test-folders-library',
      read: async function ten() {
        return await roundTen({
          root: context.root,
          sources,
        },);
      },
    },),
    guarded({
      number: 12,
      round: 'split-test-waits-<folder>',
      read: async function twelve() {
        return await roundTwelve({
          root: context.root,
          sources,
        },);
      },
    },),
    guarded({
      number: 5,
      round: 'split-libraries-stand-alone',
      read: async function five() {
        return await roundFive({
          root: context.root,
          sources,
        },);
      },
    },),
    guarded({
      number: 7,
      round: 'split-group-into-folders',
      read: async function seven() {
        return await roundSeven({
          root: context.root,
          sources,
        },);
      },
    },),
    guarded({
      number: 11,
      round: 'split-lift-<library>',
      read: async function eleven() {
        return await roundEleven({
          root: context.root,
          sources,
        },);
      },
    },),
    guarded({
      number: 13,
      round: 'split-program-leftovers',
      read: async function thirteen() {
        return await roundThirteen({
          ...context,
          sources,
        },);
      },
    },),
  ],);
  /**
   The linter's reading, which is the one predicate that starts a program.
   */
  const fromTheLinter = await guarded({
    number: 2,
    round: 'split-oversized-files',
    read: async function two() {
      return await roundTwo({
        ...context,
        sources,
      },);
    },
  },);
  return [
    fromTheCode1,
    fromTheLinter,
    fromTheTree3,
    fromTheCode4,
    fromTheTree5,
    fromTheCode6,
    fromTheTree7,
    fromTheCode8,
    fromTheTree9,
    fromTheTree10,
    fromTheTree11,
    fromTheTree12,
    fromTheTree13,
  ];
}

export type {
  CrateSources,
  ReadReading,
  RoundReading,
} from './the-crate-split-rounds-left-reading.ts';
