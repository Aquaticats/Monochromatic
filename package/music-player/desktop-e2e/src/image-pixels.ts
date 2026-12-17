/**
 Loading a PNG into raw RGB pixels and reading single pixels.
 
 @module
 */

import {
  readFile,
  rm,
} from 'node:fs/promises';

import { runCommand, } from './command.ts';
import {
  CheckFailureError,
  expect,
} from './errors.ts';

/**
 Bytes per pixel in the raw RGB data that ImageMagick writes.
 */
const CHANNELS = 3;

/**
 A decoded screenshot: width, height and RGB bytes row by row, three bytes per pixel.
 */
export type Image = {
  readonly data: Uint8Array;
  readonly height: number;
  readonly width: number;
};

/**
 A rectangle of pixels.
 */
export type Box = {
  readonly height: number;
  readonly width: number;
  readonly x: number;
  readonly y: number;
};

/**
 How two screenshots differ: the number of differing pixels and, when there are any, their bounding box.
 */
export type Difference = {
  readonly box?: Box;
  readonly count: number;
};

/**
 Reads the size ImageMagick printed for an image.
 
 @param text - output of `magick identify -format %wx%h`, such as `1000x800`
 
 @returns width and height
 
 @throws CheckFailureError when the text is not two numbers joined by `x`
 
 @example
 ```ts
 parseSize('1000x800',); // { width: 1000, height: 800 }
 ```
 */
export function parseSize(text: string,): {
  readonly height: number;
  readonly width: number
} {
  /**
   The two parts around the `x`.
   */
  const [widthText = '', heightText = '',] = text.trim()
    .split('x',);

  /**
   Width as a number.
   */
  const width = Number(widthText,);

  /**
   Height as a number.
   */
  const height = Number(heightText,);
  expect({
    condition: (widthText !== '') && (heightText !== '')
      && Number.isInteger(width,)
      && Number.isInteger(height,),
    message: `the image size "${text}" is not WIDTHxHEIGHT`,
  },);
  return {
    width,
    height,
  };
}

/**
 Loads a PNG as raw RGB pixels. ImageMagick writes the pixels to a file next to the PNG, which is removed again.
 
 @param png - path of the screenshot
 
 @returns the decoded image
 
 @throws CheckFailureError when ImageMagick fails
 
 @example
 ```ts
 const image = await loadImage('/work/shots/wide-1-plain.png',);
 ```
 */
export async function loadImage(png: string,): Promise<Image> {
  /**
   Size line of the image.
   */
  const identified = await runCommand({
    command: 'magick',
    args: [
      'identify',
      '-format',
      '%wx%h',
      png,
    ],
  },);
  expect({
    condition: identified.status === 0,
    message: `magick identify failed: ${identified.stderr}`,
  },);

  /**
   File the raw pixels go to.
   */
  const rawFile = `${png}.rgb`;

  /**
   Result of the conversion.
   */
  const converted = await runCommand({
    command: 'magick',
    args: [
      png,
      '-alpha',
      'off',
      '-depth',
      '8',
      `rgb:${rawFile}`,
    ],
  },);
  expect({
    condition: converted.status === 0,
    message: `magick convert failed: ${converted.stderr}`,
  },);

  /**
   The raw pixels.
   */
  const data = await readFile(rawFile,);
  await rm(
    rawFile,
    { force: true, },
  );
  return {
    ...parseSize(identified.stdout,),
    data,
  };
}

/**
 Offset of a pixel in the raw data.
 
 @param image - the image
 
 @param x - column
 
 @param y - row
 
 @returns index of the pixel's first byte
 
 @example
 ```ts
 pixelOffset({ image, x: 0, y: 1, },);
 ```
 */
export function pixelOffset(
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
  /**
   Whether the point lies inside the image.
   */
  const inside = Number.isInteger(x,)
    && Number.isInteger(y,)
    && (x >= 0)
    && (y >= 0)
    && (x < image.width)
    && (y < image.height);
  if (!inside)
    throw new CheckFailureError(`pixel (${x}, ${y}) is outside the ${image.width}x${image.height} image`,);
  return ((y * image.width) + x) * CHANNELS;
}

/**
 Tells whether the pixel at a position differs between two images.
 
 @param a - first image
 
 @param b - second image
 
 @param x - column
 
 @param y - row
 
 @returns whether any channel differs
 
 @example
 ```ts
 pixelDiffers({ a, b, x: 3, y: 4, },);
 ```
 */
export function pixelDiffers(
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
