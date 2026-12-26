/**
 Time to replicate an element grows with the requested count, not with its
 square.

 The DOM engine's clone is a stand-in that hands back one fresh object per
 copy, so what is measured is this package's loop over the count and the
 fragment it fills; a browser's deep clone of one small template also costs
 one constant per copy. Each timing runs one count at two sizes in turns on
 this thread's processor time and checks the ratio of the two, never an
 absolute time. Work in proportion to the count measures near 2 and work in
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

import { replicateElementAsContentOf, } from '../dist/final/neutral/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The bound is the
 repository's usual one; three GitHub runs on 2026-12-25 measured 1.28 to 1.86
 for this shape.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Copies of the smaller size. With a million the same code measured from 1.28 to
 3.52 on GitHub's machines on 2026-12-25, a spread the bound cannot take; no
 page replicates an element that often.
 */
const COPY_COUNT = 100_000;

//endregion Bound

//region Stand-ins

/**
 One cloned node the stand-in returns for each copy.
 */
type FakeClone = {
  readonly cloned: boolean;
};

/**
 Document-fragment stand-in holding and counting the copies appended to it.
 */
type FakeFragment = {
  readonly clones: FakeClone[];
  readonly append: (clone: FakeClone) => void;
};

/**
 Template element stand-in whose clone returns one fresh object per call.
 */
type FakeTemplate = {
  readonly ownerDocument: {
    readonly createDocumentFragment: () => FakeFragment;
  };
  readonly cloneNode: (deep: boolean) => FakeClone;
};

/**
 Parent element stand-in holding the last fragment it received.
 */
type FakeParent = {
  last?: FakeFragment;
  readonly replaceChildren: (fragment: FakeFragment) => void;
};

//endregion Stand-ins

/**
 Builds one template stand-in, marked as a stand-in for the browser DOM call.

 @returns Template whose clone counts nothing but allocates one object
 */
function fakeTemplate(): FakeTemplate {
  return {
    ownerDocument: {
      createDocumentFragment: function createDocumentFragment(): FakeFragment {
        /**
         Fragment the package appends every copy to.
         */
        /**
         Copies the fragment holds.
         */
        const clones: FakeClone[] = [];
        return {
          clones,
          append: function append(clone: FakeClone,): void {
            // The real fragment stores every node handed to it, so the
            // stand-in stores and counts each copy too.
            clones.push(clone,);
          },
        };
      },
    },
    cloneNode: function cloneNode(deep: boolean,): FakeClone {
      if (!deep)
        throw new Error('the package always asks for a deep clone',);
      return { cloned: true, };
    },
  };
}

/**
 Builds one parent stand-in recording the fragment it receives.

 @returns Parent whose replaceChildren keeps the fragment
 */
function fakeParent(): FakeParent {
  /**
   Parent the package is asked to fill.
   */
  const parent: FakeParent = {
    replaceChildren: function replaceChildren(fragment: FakeFragment,): void {
      parent.last = fragment;
    },
  };
  return parent;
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

await describe({
  name: replicateElementAsContentOf.name,
  concurrency: 1,
  children: [
    it({
      name: 'replicates very many copies in time that grows with their count',
      fn: async () => {
        // Many copies collected into one fragment before one insertion:
        // appending each copy to a fresh array by copying what came before, or
        // looking through the copies already made for each new one, would take
        // the square of the count.
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (count,) => ({
            template: fakeTemplate(),
            parent: fakeParent(),
            count,
          }),
          run: ({
            template,
            parent,
            count,
          },) => {
            replicateElementAsContentOf({
              templateElement: template as unknown as HTMLElement,
              parentElement: parent as unknown as HTMLElement,
              targetCount: count,
            },);
            expect(parent.last?.clones.length,).toBe(count,);
            // Drop the copies this round made, so a collection during the
            // larger round does not scan the forever-kept round before it.
            delete parent.last;
          },
          size: COPY_COUNT,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'many copies',
          measurement,
        },);
      },
    },),
  ],
},);
