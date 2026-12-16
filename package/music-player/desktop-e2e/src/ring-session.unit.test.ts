/**
 Tests for the ring-only check: the primary-role count covers the ring's changed pixels only, so the Play circle's own
 fill cannot satisfy the check when the ring is drawn in another color.
 
 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { CheckFailureError, } from './errors.ts';
import type {
  Box,
  Color,
  Image,
} from './image.ts';
import { numbersBelow, } from './numbers-below.ts';
import { checkRingOnly, } from './ring-session.ts';

/**
 Background color of the stand-in screenshots.
 */
const BACKGROUND: Color = [10, 20, 30];

/**
 The primary role color of the stand-in scheme, used for the Play circle's fill and a correct ring.
 */
const PRIMARY: Color = [69, 84, 129];

/**
 A color no focus ring should be drawn in.
 */
const WRONG_RING: Color = [200, 0, 0];

/**
 Width and height of the stand-in screenshots, in pixels.
 */
const SIZE = 40;

/**
 The rectangle the ring-only check walks.
 */
const AREA: Box = {
  x: 0,
  y: 0,
  width: SIZE,
  height: SIZE,
};

/**
 Outer rectangle of the stand-in ring, 20 by 20 pixels, around the element.
 */
const RING_OUTER: Box = {
  x: 10,
  y: 10,
  width: 20,
  height: 20,
};

/**
 The Play circle's own fill, 10 by 10 pixels, unchanged whether the ring is on or off.
 */
const FILL: Box = {
  x: 15,
  y: 15,
  width: 10,
  height: 10,
};

/**
 Four strips of a 2-pixel-thick ring just inside RING_OUTER.
 */
const RING_STRIPS: readonly Box[] = [
  { x: 10, y: 10, width: 20, height: 2, },
  { x: 10, y: 28, width: 20, height: 2, },
  { x: 10, y: 12, width: 2, height: 16, },
  { x: 28, y: 12, width: 2, height: 16, },
];

/**
 One painted rectangle with its color.
 */
type Paint = {
  readonly box: Box;
  readonly color: Color;
};

/**
 Builds a stand-in screenshot with the background, then each paint in order.
 
 @param paints - rectangles to paint over the background
 
 @returns the image
 
 @example
 ```ts
 const plain = painted([{ box: FILL, color: PRIMARY, },],);
 ```
 */
function painted(paints: readonly Paint[],): Image {
  const data = new Uint8Array(SIZE * SIZE * 3,);
  for (const y of numbersBelow(SIZE,)) {
    for (const x of numbersBelow(SIZE,)) {
      /**
       Color of the pixel: the last paint that covers it, else the background.
       */
      const color = paints
        .filter(function covers(paint,): boolean {
          return (x >= paint.box.x) && (x < (paint.box.x + paint.box.width))
            && (y >= paint.box.y) && (y < (paint.box.y + paint.box.height));
        },)
        .at(-1,)
        ?.color ?? BACKGROUND;
      /**
       Offset of the pixel's three bytes.
       */
      const offset = ((y * SIZE) + x) * 3;
      const [red, green, blue,] = color;
      data[offset] = red;
      data[offset + 1] = green;
      data[offset + 2] = blue;
    }
  }
  return {
    width: SIZE,
    height: SIZE,
    data,
  };
}

/**
 The stand-in screenshot with the ring off: the page and the Play circle's own primary fill.
 */
const PLAIN = painted([{ box: FILL, color: PRIMARY, },],);

/**
 The stand-in screenshot with a ring drawn in a color.
 
 @param color - color the ring is drawn in
 
 @returns the ringed screenshot
 */
function ringedIn(color: Color,): Image {
  return painted([
    { box: FILL, color: PRIMARY, },
    ...RING_STRIPS.map(function stripOf(paint,): Paint {
      return { box: paint, color, };
    },),
  ],);
}

await describe({
  name: checkRingOnly.name,
  children: [
    it({
      name: 'accepts a ring drawn in the primary role',
      fn: async ({ expect, }) => {
        const result = checkRingOnly({
          area: AREA,
          plain: PLAIN,
          ringed: ringedIn(PRIMARY,),
          primary: PRIMARY,
          radius: 20,
          what: 'the Play circle',
        },);
        expect(result,).toContain('in the primary role',);
      },
    },),
    it({
      name: 'rejects a ring drawn in another color even though the Play circle fill is primary',
      fn: async ({ expect, }) => {
        let caught: unknown;
        try {
          checkRingOnly({
            area: AREA,
            plain: PLAIN,
            ringed: ringedIn(WRONG_RING,),
            primary: PRIMARY,
            radius: 20,
            what: 'the Play circle',
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(CheckFailureError,);
        expect((caught as Error).message,).toContain('only 0 ring pixels are the primary role',);
      },
    },),
  ],
},);
