/**
 The reading text drawn in the File details dialog, read off a screenshot with Tesseract.

 @packageDocumentation
 */

import { runCommand, } from './command.ts';
import { expect, } from './errors.ts';
import type { Box, } from './image.ts';
import { WIDE_WINDOW, } from './layout.ts';

/**
 Width of the File details card in the wide window (`file_details.slint`, `min(840px, root.width - 32px)`).
 */
const DETAILS_CARD_WIDTH_PX = 840;

/**
 Margin around the tall File details card in the wide window (`file_details.slint`, `root.height - 32px` and `y`
 centered).
 */
const DETAILS_CARD_MARGIN_PX = 32;

/**
 Height from the top of the tall card down past the header and the reading row.
 */
const DETAILS_READING_BOX_HEIGHT_PX = 220;

/**
 The part of the wide window that holds the dialog title and the reading row.
 */
export const DETAILS_READING_BOX: Box = {
  x: (WIDE_WINDOW.width - DETAILS_CARD_WIDTH_PX) / 2,
  y: DETAILS_CARD_MARGIN_PX / 2,
  width: DETAILS_CARD_WIDTH_PX,
  height: DETAILS_READING_BOX_HEIGHT_PX,
};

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
async function wordsDrawnIn(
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
    message: `magick could not cut the reading row out: ${cropped.stderr}`,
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
    message: `tesseract could not read the reading row: ${read.stderr}`,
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
function lettersOf(text: string,): string {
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

/**
 Checks that the open File details dialog visibly says `Reading the file…`.

 @param shot - path of the screenshot of the open dialog

 @returns the words read from the dialog's reading area

 @throws CheckFailureError when the reading text is not drawn there

 @example
 ```ts
 await dialogSaysReading({ shot: '/work/shots/ffprobe.png', },);
 ```
 */
export async function dialogSaysReading(
  {
    shot,
  }: {
    readonly shot: string;
  },
): Promise<string> {
  /**
   The words drawn in the dialog's reading area.
   */
  const words = await wordsDrawnIn({
    shot,
    box: DETAILS_READING_BOX,
  },);
  expect({
    condition: words.includes('readingthefile',),
    message: `the File details dialog does not say "Reading the file…": it reads "${words}"`,
  },);
  return words;
}
