/**
 Waits until a loaded page has had a chance to draw: its fonts settled and two animation frames taken.

 @module
 */

import type { Page, } from '@playwright/test';

//region Constants

/**
 Animation frames a page takes after its fonts settle, so a painted frame has happened before it is timed as drawn.
 */
const FRAMES_TO_DRAW = 2;

/**
 Attribute on the root element carrying the frame count while a turn waits for its first drawing.
 */
const FRAME_COUNTER_ATTRIBUTE = 'data-page-speed-draw-frames';

//endregion Constants

//region Shapes

/**
 What the page script needs to count the frames before a page counts as drawn.
 */
type DrawFrameCounting = Readonly<{
  readonly attribute: string;
  readonly frames: number;
}>;

//endregion Shapes

//region Waiting

/**
 Waits until the loaded page has had a chance to draw: its fonts settled and two animation frames taken.

 @param page - loaded page

 @throws when the page cannot run the wait script, as after a crash or a closed page

 @example
 ```ts
 await waitForAPageToDraw(page,);
 ```
 */
export async function waitForAPageToDraw(page: Page,): Promise<void> {
  await page.evaluate(async function waitForFonts(): Promise<void> {
    /**
     Font set of the page, whose loading settles before the first real drawing.
     */
    const { fonts, } = document;
    await fonts.ready;
  },);
  /**
   What the page script needs to count its animation frames.
   */
  const drawFrameCounting: DrawFrameCounting = {
    attribute: FRAME_COUNTER_ATTRIBUTE,
    frames: FRAMES_TO_DRAW,
  };
  await page.evaluate(
    function startCountingFrames({
      attribute,
      frames,
    }: DrawFrameCounting,): void {
      /**
       Root element carrying the count as an attribute so the next evaluation can read it.
       */
      const { documentElement, } = document;
      documentElement.setAttribute(
        attribute,
        '0',
      );
      /**
       Counts one animation frame and asks for the next until enough have been seen.
       */
      function countFrame(): void {
        /**
         Frames counted so far.
         */
        const seen = Number(documentElement.getAttribute(attribute,),) + 1;
        documentElement.setAttribute(
          attribute,
          String(seen,),
        );
        if (seen < frames) requestAnimationFrame(countFrame,);
      }
      requestAnimationFrame(countFrame,);
    },
    drawFrameCounting,
  );
  await page.waitForFunction(
    function twoFramesCounted({
      attribute,
      frames,
    }: DrawFrameCounting,): boolean {
      /**
       Root element whose attribute carries the frames counted so far.
       */
      const { documentElement, } = document;
      /**
       Frames counted so far.
       */
      const counted = documentElement.getAttribute(attribute,);
      return counted === String(frames,);
    },
    drawFrameCounting,
    {
      polling: 'raf',
    },
  );
}

//endregion Waiting
