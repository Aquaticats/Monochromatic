/**
 How fast the built doodle widget answers a person's first stroke against an empty page in the same headless
 Chromium.

 The page is ready for a person when it has drawn and its first stroke is on the canvas. Chromium's own main-thread
 task time is compared, timed in turns against an empty page, and any request outside the built files fails the test.

 @module
 */

import {
  chromium,
  expect,
  test,
  type Page,
} from '@playwright/test';
import { join, } from 'node:path';
import process from 'node:process';

import {
  expectBuiltPageWithinTimesOfAnEmptyOne,
} from '@monochromatic-dev/test-harness-core/ts/time-against-control-of-a-built-page.ts';

//region Fixture

/**
 Built page opened by the test; Playwright's cwd is the repository root.
 */
const PAGE_URL = `file://${join(
  process.cwd(),
  'package/doodle-widget/app/dist/final/index.html',
)}`;

/**
 Start of the first stroke, as a fraction of the canvas width and height.
 */
const STROKE_START = { x: 0.25, y: 0.5, } as const;

/**
 End of the first stroke, as a fraction of the canvas width and height.
 */
const STROKE_END = { x: 0.75, y: 0.5, } as const;

/**
 Points along the stroke, and one beside it, that the right answer samples, as fractions of the canvas.
 */
const INKED_POINTS = [
  { x: 0.35, y: 0.5, },
  { x: 0.5, y: 0.5, },
  { x: 0.65, y: 0.5, },
] as const;

/**
 Point beside the stroke, which must stay uninked.
 */
const BLANK_POINT = { x: 0.5, y: 0.2, } as const;

/**
 Opaque alpha of a pixel inked by a stroke of an opaque colour.
 */
const OPAQUE_ALPHA = 255;

/**
 Transparent alpha of an uninked canvas pixel.
 */
const TRANSPARENT_ALPHA = 0;

/**
 Longest the test may take: several browser turns on a loaded runner, as the repository's speed tests allow.
 */
const TEST_TIMEOUT_MS = 300_000;

/**
 Most the page's processor time may be of an empty page's, as a multiple.

 One and a half times the highest measured ratio, rounded up to a half: 1.5 times 5.91 is 8.865, rounded up to 9.
 Measured 2026-12-25 on Google Cloud c3-standard-4 (4 vCPUs, 16 GiB): five runs of five turns each in Chromium only,
 ratios 5.91, 5.74, 5.73, 5.71 and 5.68; rounds from 5.20 to 6.22; fastest turns 85.7 to 87.3 ms against 14.8 to
 15.2 ms. Before the PDF writer loaded on first export, ratios were 7.06, 7.03, 7.09, 7.11 and 6.95, fastest turns
 104.2 to 106.1 ms against 14.7 to 15.2 ms, on the same machine type and zone.
 */
const MOST_TIMES = 9;

/**
 What the canvas must show for the stroke gesture.
 */
type ExpectedAnswer = {
  /**
   Alpha of each sampled point along the stroke.
   */
  readonly inkedAlphas: readonly number[];
  /**
   Alpha of the point beside the stroke.
   */
  readonly blankAlpha: number;
};

/**
 Answer derived from the stroke gesture, never copied from the page's own computation.
 */
const EXPECTED_ANSWER: ExpectedAnswer = {
  inkedAlphas: INKED_POINTS.map(function opaqueAlphaOf(): number {
    return OPAQUE_ALPHA;
  },),
  blankAlpha: TRANSPARENT_ALPHA,
};

/**
 Reads the canvas alpha at each sampled point.

 @returns what the canvas displays, in the shape {@link EXPECTED_ANSWER} uses
 */
function currentAnswerInPage({
  inkedPoints,
  blankPoint,
}: {
  readonly inkedPoints: readonly { readonly x: number; readonly y: number; }[];
  readonly blankPoint: { readonly x: number; readonly y: number; };
},): ExpectedAnswer {
  /**
   Drawing canvas holding the strokes.
   */
  const canvas = document.querySelector<HTMLCanvasElement>('#draw-canvas',);
  if (canvas === null)
    throw new Error('the built page has no #draw-canvas element',);
  /**
   2D context the stroke was drawn on.
   */
  const context = canvas.getContext('2d',);
  if (context === null)
    throw new Error('the drawing canvas has no 2d context',);
  /**
   Non-null canvas handle the nested alpha reader captures.
   */
  const drawCanvas: HTMLCanvasElement = canvas;
  /**
   Non-null context handle the nested alpha reader captures.
   */
  const drawingContext: CanvasRenderingContext2D = context;
  /**
   Alpha at a point given as fractions of the canvas backing store.
   */
  function alphaAt(point: { readonly x: number; readonly y: number; },): number {
    return drawingContext.getImageData(
      Math.floor(drawCanvas.width * point.x,),
      Math.floor(drawCanvas.height * point.y,),
      1,
      1,
    ).data[3]
      ?? 0;
  }
  return {
    inkedAlphas: inkedPoints.map(function alphaOf(point,): number {
      return alphaAt(point,);
    },),
    blankAlpha: alphaAt(blankPoint,),
  };
}

/**
 Drags one stroke across the canvas and waits until the canvas shows it, then verifies and reports what it saw.

 @param page - loaded built page

 @throws when the canvas never shows the expected stroke

 @example
 ```ts
 await answerFirstUse(page,);
 ```
 */
async function answerFirstUse(page: Page,): Promise<void> {
  /**
   Box of the drawing canvas in the viewport.
   */
  const box = await page.locator('#draw-canvas',)
    .boundingBox();
  if (box === null)
    throw new Error('the drawing canvas is not on screen',);
  await page.mouse.move(
    box.x + (box.width * STROKE_START.x),
    box.y + (box.height * STROKE_START.y),
  );
  await page.mouse.down();
  await page.mouse.move(
    box.x + (box.width * STROKE_END.x),
    box.y + (box.height * STROKE_END.y),
    { steps: 1, },
  );
  await page.mouse.up();
  /**
   Points the right answer samples on the canvas.
   */
  const sampling = {
    inkedPoints: INKED_POINTS,
    blankPoint: BLANK_POINT,
  };
  await page.waitForFunction(
    function showsExpectedStroke({
      inkedPoints,
      blankPoint,
      expected,
    }: {
      readonly inkedPoints: readonly { readonly x: number; readonly y: number; }[];
      readonly blankPoint: { readonly x: number; readonly y: number; };
      readonly expected: ExpectedAnswer;
    },): boolean {
      /**
       Drawing canvas holding the strokes.
       */
      const canvas = document.querySelector<HTMLCanvasElement>('#draw-canvas',);
      if (canvas === null)
        return false;
      /**
       2D context the stroke was drawn on.
       */
      const context = canvas.getContext('2d',);
      if (context === null)
        return false;
      /**
       Non-null canvas handle the nested alpha reader captures.
       */
      const drawCanvas: HTMLCanvasElement = canvas;
      /**
       Non-null context handle the nested alpha reader captures.
       */
      const drawingContext: CanvasRenderingContext2D = context;
      /**
       Alpha at a point given as fractions of the canvas backing store.
       */
      function alphaAt(point: { readonly x: number; readonly y: number; },): number {
        return drawingContext.getImageData(
          Math.floor(drawCanvas.width * point.x,),
          Math.floor(drawCanvas.height * point.y,),
          1,
          1,
        ).data[3]
          ?? 0;
      }
      /**
       What the canvas currently shows.
       */
      const current: ExpectedAnswer = {
        inkedAlphas: inkedPoints.map(function alphaOf(point,): number {
          return alphaAt(point,);
        },),
        blankAlpha: alphaAt(blankPoint,),
      };
      return JSON.stringify(current,) === JSON.stringify(expected,);
    },
    { ...sampling, expected: EXPECTED_ANSWER, },
    { polling: 'raf', },
  );
  /**
   What the canvas shows once its answer matched.
   */
  const answer = await page.evaluate(currentAnswerInPage, sampling,);
  expect(answer,).toEqual(EXPECTED_ANSWER,);
  process.stdout.write(`doodle page answered its first input: ${JSON.stringify(answer,)}\n`,);
}

//endregion Fixture

test('answers its first input within a bounded multiple of an empty page', async ({ browserName, },) => {
  test.skip(browserName !== 'chromium', 'the processor-time metric comes from Chromium CDP Performance.getMetrics',);
  test.setTimeout(TEST_TIMEOUT_MS,);
  await expectBuiltPageWithinTimesOfAnEmptyOne({
    what: 'the doodle page drawing its first stroke',
    browserType: chromium,
    pageUrl: PAGE_URL,
    answerFirstUse,
    mostTimes: MOST_TIMES,
  },);
},);
