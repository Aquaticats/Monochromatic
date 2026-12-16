/**
 Counts the changed pixels of a rectangle that are exactly one color in the second screenshot.

 A pixel the second screenshot left unchanged is not counted, even when it already has that color, as the fill of a
 focused circle inside its ring does.

 @example
 ```ts
 import { countChangedColor, } from './image-changed-color.ts';

 countChangedColor({ a: plain, b: ringed, box, color: [69, 84, 129], },);
 ```

 @packageDocumentation
 */

import {
  type Box,
  type Color,
  colorAt,
  type Image,
  sameColor,
} from './image.ts';
import { numbersBelow, } from './numbers-below.ts';

/**
 Bytes per pixel in the raw RGB data.
 */
const CHANNELS = 3;

/**
 Offset of a pixel in the raw RGB data.
 
 @param image - the image
 
 @param x - column
 
 @param y - row
 
 @returns index of the pixel's first byte
 */
function pixelOffset(
  {
    image,
    x,
    y,
  }: {
    readonly image: Image;
    readonly x: number;
    readonly y: number;
  },
): number {
  return ((y * image.width) + x) * CHANNELS;
}

/**
 Tells whether the pixel at a position differs between two images.
 
 @param a - first image
 
 @param b - second image
 
 @param x - column
 
 @param y - row
 
 @returns whether any channel differs
 */
function pixelDiffers(
  {
    a,
    b,
    x,
    y,
  }: {
    readonly a: Image;
    readonly b: Image;
    readonly x: number;
    readonly y: number;
  },
): boolean {
  /**
   Where the pixel starts in the first image.
   */
  const offsetA = pixelOffset({
    image: a,
    x,
    y,
  },);

  /**
   Where the pixel starts in the second image.
   */
  const offsetB = pixelOffset({
    image: b,
    x,
    y,
  },);
  return (a.data[offsetA] !== b.data[offsetB])
    || (a.data[offsetA + 1] !== b.data[offsetB + 1])
    || (a.data[offsetA + 2] !== b.data[offsetB + 2]);
}

/**
 Counts the pixels of a rectangle that the second image changed from the first and that are exactly one color.
 
 @param a - first image
 
 @param b - second image
 
 @param box - the rectangle to count in, which both images must contain
 
 @param color - the color the changed pixel has in the second image
 
 @returns how many changed pixels of the rectangle have exactly that color in the second image
 
 @example
 ```ts
 countChangedColor({ a: plain, b: ringed, box, color: [69, 84, 129], },);
 ```
 */
export function countChangedColor(
  {
    a,
    b,
    box,
    color,
  }: {
    readonly a: Image;
    readonly b: Image;
    readonly box: Box;
    readonly color: Color;
  },
): number {
  /**
   Running count kept in a one-slot holder.
   */
  const found = { count: 0, };
  for (const rowOffset of numbersBelow(box.height,)) {
    /**
     Row the walk is on.
     */
    const y = box.y + rowOffset;
    for (const columnOffset of numbersBelow(box.width,)) {
      /**
       Column the walk is on.
       */
      const x = box.x + columnOffset;
      if (pixelDiffers({
        a,
        b,
        x,
        y,
      },) && sameColor({
        a: colorAt({
          image: b,
          x,
          y,
        },),
        b: color,
      },))
        found.count++;
    }
  }
  return found.count;
}
