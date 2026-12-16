/**
 The name a batch list carries, the shape of the name a caller looks one up by, and the search that finds a batch's one list by the
 batch name whatever day the list was written on.

 The days here are a test's own, chosen so two of them stand apart, and none of them is a day any command of this package types.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  batchListNameOf,
  batchListPatternOf,
  batchListsCarrying,
  batchNameOfAList,
} from '../dist/final/node/index.mjs';

/**
 One day a list of the test's own was written on.
 */
const A_DAY = '2026-12-04';

/**
 Another day, one day later, which is what makes two lists of one batch name tell apart.
 */
const A_LATER_DAY = '2026-12-05';

await describe({
  name: '',
  children: [
    describe({
      name: batchListNameOf.name,
      children: [
        it({
          name: 'names a list for the day it was written on and the batch name it carries',
          fn: async () => {
            expect(batchListNameOf({
              day: A_DAY,
              batch: 'a-round',
            },),).toBe('batch-of-2026-12-04-a-round.json',);
          },
        },),
      ],
    },),
    describe({
      name: batchListPatternOf.name,
      children: [
        it({
          name: 'names the shape every list of one batch name has, whatever day each was written on',
          fn: async () => {
            expect(batchListPatternOf({ batch: 'a-round', },),).toBe('batch-of-*-a-round.json',);
          },
        },),
      ],
    },),
    describe({
      name: batchNameOfAList.name,
      children: [
        it({
          name: 'reads the batch name a list carries, whatever day it was written on',
          fn: async () => {
            expect(batchNameOfAList({ entry: batchListNameOf({ day: A_DAY, batch: 'a-round', },), },),).toEqual({ batch: 'a-round', },);
            expect(batchNameOfAList({ entry: batchListNameOf({ day: A_LATER_DAY, batch: 'a-round', },), },),).toEqual({ batch: 'a-round', },);
          },
        },),
        it({
          name: 'answers nothing for a prompt, a unit\'s output file, a name with no day, or a name whose day is no day',
          fn: async () => {
            expect(batchNameOfAList({ entry: 'a-round-prompt.md', },),).toEqual({},);
            expect(batchNameOfAList({ entry: 'batch-of-2026-12-04-a-round.out', },),).toEqual({},);
            expect(batchNameOfAList({ entry: 'batch-of-a-round.json', },),).toEqual({},);
            expect(batchNameOfAList({ entry: 'batch-of-2026-12-04a-round.json', },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: batchListsCarrying.name,
      children: [
        it({
          name: 'finds one batch\'s list among other days and other names',
          fn: async () => {
            expect(batchListsCarrying({
              entries: [
                batchListNameOf({ day: A_DAY, batch: 'another-round', },),
                'a-round-prompt.md',
                'batch-of-2026-12-04-a-round.out',
                batchListNameOf({ day: A_LATER_DAY, batch: 'a-round', },),
              ],
              batch: 'a-round',
            },),).toEqual([batchListNameOf({ day: A_LATER_DAY, batch: 'a-round', },),],);
          },
        },),
        it({
          name: 'finds both lists when two days carry one batch name, and none for a name that is only the tail of another',
          fn: async () => {
            expect(batchListsCarrying({
              entries: [
                batchListNameOf({ day: A_DAY, batch: 'a-round', },),
                batchListNameOf({ day: A_LATER_DAY, batch: 'a-round', },),
              ],
              batch: 'a-round',
            },),).toEqual([
              batchListNameOf({ day: A_DAY, batch: 'a-round', },),
              batchListNameOf({ day: A_LATER_DAY, batch: 'a-round', },),
            ],);
            expect(batchListsCarrying({
              entries: [batchListNameOf({ day: A_DAY, batch: 'a-round', },),],
              batch: 'round',
            },),).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
