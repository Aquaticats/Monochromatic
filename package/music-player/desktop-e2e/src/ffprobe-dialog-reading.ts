/**
 The reading text drawn in the File details dialog, read off a screenshot with Tesseract.

 @packageDocumentation
 */

import { expect, } from './errors.ts';
import { wordsDrawnIn, } from './image-words.ts';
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
