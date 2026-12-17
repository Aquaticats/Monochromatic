/**
 Tests for the focus-ring movement proof: only the two ring areas may satisfy it, not an unrelated redraw elsewhere.
 
 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { CheckFailureError, } from './errors.ts';
import type {
  Box,
  Image,
} from './image.ts';
import { numbersBelow, } from './numbers-below.ts';
import { ringMoveDetail, } from './wide-focus.ts';

/**
 The first ring area of the test images.
 */
const FIRST_AREA: Box = {
  x: 10,
  y: 10,
  width: 80,
  height: 60,
};

/**
 The second ring area of the test images.
 */
const SECOND_AREA: Box = {
  x: 150,
  y: 80,
  width: 80,
  height: 60,
};

/**
 An area outside both ring areas, where an unrelated redraw lands in the failing case.
 */
const UNRELATED_AREA: Box = {
  x: 250,
  y: 10,
  width: 30,
  height: 30,
};

/**
 A solid image.
 
 @param fill - byte value of every channel
 
 @returns the image
 */
function solid(fill: number,): Image {
  return {
    width: 300,
    height: 200,
    data: new Uint8Array(300 * 200 * 3,).fill(fill,),
  };
}

/**
 Copies an image with every pixel of a rectangle changed to another channel value.
 
 @param image - source image
 
 @param area - rectangle to change
 
 @returns the changed copy
 */
function changedIn(image: Image, area: Box,): Image {
  const data = new Uint8Array(image.data,);
  for (const rowOffset of numbersBelow(area.height,))
    for (const columnOffset of numbersBelow(area.width,)) {
      const y = area.y + rowOffset;
      const x = area.x + columnOffset;
      data[(((y * image.width) + x) * 3) + 1] = 200;
    }
  return { ...image, data, };
}

/**
 Tells whether calling the proof with two images throws a check failure.
 
 @param first - first image
 
 @param second - second image
 
 @returns the caught error, or undefined when the proof accepted the pair
 */
function failureOf(first: Image, second: Image,): unknown {
  try {
    ringMoveDetail({
      first,
      second,
      areas: [FIRST_AREA, SECOND_AREA,],
    },);
  }
  catch (error: unknown) {
    return error;
  }
  return undefined;
}

await describe({
  name: ringMoveDetail.name,
  children: [
    it({
      name: 'accepts a change in both ring areas',
      fn: async ({ expect, }) => {
        const base = solid(10,);
        const first = changedIn(base, FIRST_AREA,);
        const second = changedIn(base, SECOND_AREA,);
        const detail = ringMoveDetail({
          first,
          second,
          areas: [FIRST_AREA, SECOND_AREA,],
        },);
        expect(detail,).toContain('pixels differ',);
      },
    },),
    it({
      name: 'rejects an unrelated redraw outside both ring areas when neither ring moved',
      fn: async ({ expect, }) => {
        const base = solid(10,);
        const unrelated = changedIn(base, UNRELATED_AREA,);
        const caught = failureOf(base, unrelated,);
        expect(caught,).toBeInstanceOf(CheckFailureError,);
      },
    },),
    it({
      name: 'rejects a change in only one ring area, where a ring left but drew nowhere',
      fn: async ({ expect, }) => {
        const base = solid(10,);
        const first = changedIn(base, FIRST_AREA,);
        const caught = failureOf(first, base,);
        expect(caught,).toBeInstanceOf(CheckFailureError,);
      },
    },),
  ],
},);
