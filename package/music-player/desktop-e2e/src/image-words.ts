/**
 Reading the words drawn in a rectangle of a screenshot with ImageMagick and Tesseract, and reducing a text to the
 letters and digits compared between two readings.

 @example
 ```ts
 import { lettersOf, wordsDrawnIn, } from './image-words.ts';

 await wordsDrawnIn({ shot: '/work/shots/wide.png', box, },);
 ```

 @packageDocumentation
 */

import { runCommand, } from './command.ts';
import { expect, } from './errors.ts';
import type { Box, } from './image-pixels.ts';

/**
 Reads the letters and digits Tesseract draws in a rectangle of a screenshot.

 @param shot - path of the screenshot

 @param box - rectangle to read

 @returns the words read, as letters and digits only, lowercase

 @throws CheckFailureError when ImageMagick or Tesseract fails

 @example
 ```ts
 await wordsDrawnIn({ shot: '/work/shots/ffprobe.png', box: DETAILS_READING_BOX, },);
 ```
 */
export async function wordsDrawnIn(
  {
    shot,
    box,
  }: {
    readonly box: Box;
    readonly shot: string;
  },
): Promise<string> {
  /**
   The rectangle cut out and enlarged, which small text needs to be read.
   */
  const cut = `${shot}.cut.png`;
  /**
   What ImageMagick answered.
   */
  const cropped = await runCommand({
    command: 'magick',
    args: [
      shot,
      '-crop',
      `${box.width}x${box.height}+${box.x}+${box.y}`,
      '+repage',
      '-resize',
      '300%',
      cut,
    ],
  },);
  expect({
    condition: cropped.status === 0,
    message: `magick could not cut the screenshot rectangle out: ${cropped.stderr}`,
  },);
  /**
   What Tesseract read.
   */
  const read = await runCommand({
    command: 'tesseract',
    args: [
      cut,
      'stdout',
    ],
  },);
  expect({
    condition: read.status === 0,
    message: `tesseract could not read the screenshot rectangle: ${read.stderr}`,
  },);
  return lettersOf(read.stdout,);
}

/**
 Keeps the letters and digits of a text, lowercase, so wrapping and punctuation do not matter to a comparison.

 @param text - any text

 @returns the letters and digits

 @example
 ```ts
 lettersOf('Reading the file…'); // 'readingthefile'
 ```
 */
export function lettersOf(text: string,): string {
  /**
   The characters of the text, lowercase.
   */
  const characters = Array.from(text.toLowerCase(),);
  return characters
    .filter(function isLetterOrDigit(character,): boolean {
      return ((character >= 'a') && (character <= 'z')) || ((character >= '0') && (character <= '9'));
    },)
    .join('',);
}
