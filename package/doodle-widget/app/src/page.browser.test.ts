/**
 Browser coverage for the built widget as a person uses it: the single `dist/final/index.html`, opened
 straight from disk, drawn on with the mouse and worked with the keyboard.

 Build the package first.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import process from 'node:process';
import {
  pathToFileURL,
} from 'node:url';

import {
  expect,
  type Page,
  test as base,
  type TestInfo,
} from '@playwright/test';
import {
  textContrastAgainstItsBackground,
} from '@monochromatic-dev/test-harness-core/ts/text-contrast-fixture-for-browser-tests.ts';

//region Constants

/**
 Built page; Playwright's working folder is the repository root.
 */
const PAGE_URL = pathToFileURL(
  join(process.cwd(), 'package', 'doodle-widget', 'app', 'dist', 'final', 'index.html',),
).href;

/**
 Lowest WCAG 2 AA contrast ratio for text of normal size.
 */
const READABLE_RATIO = 4.5;

/**
 Height, as a fraction of the sheet, of a band the first page's art leaves white.
 */
const BLANK_BAND = 0.595;

/**
 Left end of the line each drawing case drags, as a fraction of the sheet's width.
 */
const LINE_START = { x: 0.36, y: BLANK_BAND, };

/**
 Right end of that line.
 */
const LINE_END = { x: 0.62, y: BLANK_BAND, };

/**
 Middle of that line.
 */
const LINE_MIDDLE = { x: 0.49, y: BLANK_BAND, };

/**
 Point on the line's left part, which a cut through the middle leaves in place.
 */
const LINE_LEFT = { x: 0.39, y: BLANK_BAND, };

/**
 Opaque white, as red, green and blue.
 */
const WHITE = [255, 255, 255,];

/**
 Colour a case picks in place of the default.
 */
const CHOSEN_COLOUR = '#1a5fb4';

/**
 Stroke width a case picks, far enough from the default ten to show on screen.
 */
const CHOSEN_WIDTH = 30;

/**
 Pixels above the middle of a line that the default width leaves blank and the chosen width inks.
 */
const BEYOND_DEFAULT_HALF_WIDTH = 7;

/**
 Steps a screenshot's colour conversion may move one channel.
 */
const CHANNEL_ROUNDING = 2;

//endregion Constants

//region Fixtures and helpers

const test = base.extend<{ readonly nothingWentWrong: undefined; }>({
  nothingWentWrong: [async ({ page, }, use,) => {
    const trouble: string[] = [];
    page.on('console', (message,) => {
      if (message.type() === 'error')
        trouble.push(`console: ${message.text()}`,);
    },);
    page.on('pageerror', (error,) => {
      trouble.push(`uncaught: ${String(error,)}`,);
    },);
    // The page is one file; anything it asks the network for is a fault.
    await page.route((url,) => url.protocol.startsWith('http',), async (route,) => {
      trouble.push(`asked the network: ${route.request().url()}`,);
      await route.abort();
    },);
    await page.goto(PAGE_URL,);
    await use(undefined,);
    expect(trouble,).toEqual([],);
  }, { auto: true, },],
},);

/**
 Point on the screen for a point given as fractions of the sheet.
 */
async function onSheet(page: Page, at: { readonly x: number; readonly y: number; },): Promise<{ x: number; y: number; }> {
  const box = await page.locator('#draw-canvas',).boundingBox();
  if (box === null)
    throw new Error('the sheet is not on screen',);
  return { x: box.x + (box.width * at.x), y: box.y + (box.height * at.y), };
}

/**
 Drags the mouse across the sheet with the button held.
 */
async function drag(
  page: Page,
  from: { readonly x: number; readonly y: number; },
  to: { readonly x: number; readonly y: number; },
): Promise<void> {
  const start = await onSheet(page, from,);
  const end = await onSheet(page, to,);
  await page.mouse.move(start.x, start.y,);
  await page.mouse.down();
  await page.mouse.move(end.x, end.y, { steps: 10, },);
  await page.mouse.up();
}

/**
 Red, green and blue of one pixel of a PNG, at a point given as fractions of its size.
 */
async function pixelOfPng(page: Page, png: Buffer, at: { readonly x: number; readonly y: number; },): Promise<number[]> {
  return await page.evaluate(async ({ base64, x, y, },) => {
    const bytes = Uint8Array.from(atob(base64,), (character,) => character.codePointAt(0,) ?? 0,);
    const bitmap = await createImageBitmap(new Blob([bytes,], { type: 'image/png', },),);
    const canvas = new OffscreenCanvas(bitmap.width, bitmap.height,);
    const context = canvas.getContext('2d',);
    if (context === null)
      throw new Error('no 2d canvas to read the picture on',);
    context.drawImage(bitmap, 0, 0,);
    return [...context.getImageData(Math.floor(bitmap.width * x,), Math.floor(bitmap.height * y,), 1, 1,).data.subarray(0, 3,),];
  }, { base64: png.toString('base64',), x: at.x, y: at.y, },);
}

/**
 What a person sees at a point of the sheet: the screen, with the art laid over the drawing.

 @param above - pixels above the point to look at instead
 */
async function seen(page: Page, at: { readonly x: number; readonly y: number; }, above = 0,): Promise<number[]> {
  const point = await onSheet(page, at,);
  const png = await page.screenshot({ clip: { x: point.x, y: point.y - above, width: 1, height: 1, }, },);
  return await pixelOfPng(page, png, { x: 0, y: 0, },);
}

/**
 Red, green and blue of a `#rrggbb` colour.
 */
function channels(colour: string,): number[] {
  return [1, 3, 5,].map((start,) => Number.parseInt(colour.slice(start, start + 2,), 16,),);
}

/**
 Expects a pixel to be a colour, within the rounding of a screenshot.
 */
function expectColour(pixel: readonly number[], colour: readonly number[],): void {
  expect(
    pixel.every((channel, index,) => Math.abs(channel - (colour[index] ?? 0)) <= CHANNEL_ROUNDING),
    `pixel ${pixel.join(', ',)} should be ${colour.join(', ',)}`,
  ).toBe(true,);
}

/**
 Picks a tool by its visible label; the radio itself is not on screen.
 */
async function pickTool(page: Page, name: string,): Promise<void> {
  await page.locator('#tool-toggle label', { hasText: name, },).click();
}

/**
 Picks a page by its visible number.
 */
async function pickPage(page: Page, pageNumber: number,): Promise<void> {
  await page.locator('#page-toggle label', { hasText: String(pageNumber,), },).click();
}

/**
 Texts of the notes on the page that is showing.
 */
async function notes(page: Page,): Promise<string[]> {
  return await page.locator('#text-layer input',).evaluateAll(
    (inputs,) => inputs.map((input,) => (input as HTMLInputElement).value,),
  );
}

/**
 Types a note at a point of the sheet and sets it with Enter.
 */
async function writeNote(page: Page, at: { readonly x: number; readonly y: number; }, note: string,): Promise<void> {
  await pickTool(page, 'Text',);
  const point = await onSheet(page, at,);
  await page.mouse.click(point.x, point.y,);
  await page.keyboard.type(note,);
  await page.keyboard.press('Enter',);
}

/**
 Keeps a picture of what a person sees, beside the test's other output.
 */
async function picture(page: Page, testInfo: TestInfo, name: string,): Promise<void> {
  await testInfo.attach(
    name,
    { body: await page.screenshot({ path: testInfo.outputPath(`${name}.png`,), },), contentType: 'image/png', },
  );
}

/**
 Chooses an export format, presses Export and reads the file the browser is handed.
 */
async function exportAs(page: Page, format: 'pdf' | 'png' | 'svg',): Promise<{ name: string; bytes: Buffer; }> {
  await page.getByLabel('Export format',).selectOption(format,);
  const [download,] = await Promise.all([
    page.waitForEvent('download',),
    page.getByRole('button', { name: 'Export', },).click(),
  ],);
  return { name: download.suggestedFilename(), bytes: await readFile(await download.path(),), };
}

//endregion Fixtures and helpers

/**
 Time one case may take, browser and server start included. At a load average near 110 on 30 processors,
 with disk reads stalling every task a third of the time, the first case of a Firefox or WebKit worker took
 13 to 21 seconds, and in one run WebKit passed Playwright's 30 seconds before it had a page.
 */
const CASE_TIMEOUT_MS = 90_000;

test.describe.configure({ timeout: CASE_TIMEOUT_MS, },);

//region Cases

for (const colorScheme of ['light', 'dark',] as const) {
  test.describe(`in the ${colorScheme} scheme`, () => {
    test.use({ colorScheme, },);

    test('shows the first page with a readable toolbar', async ({ page, }, testInfo,) => {
      await expect(page,).toHaveTitle('Doodle Widget',);
      await expect(page.locator('#svg-overlay > svg',),).toBeVisible();
      await Promise.all([
        page.getByText('Doodle', { exact: true, },),
        page.locator('#tool-toggle span', { hasText: 'Draw', },),
        page.locator('#tool-toggle span', { hasText: 'Zoom', },),
        page.getByRole('button', { name: 'Export', },),
        page.getByRole('button', { name: 'Clear', },),
        page.getByRole('link',),
      ].map(async (text,) => {
        await expect(text,).toBeVisible();
        const contrast = await text.evaluate(textContrastAgainstItsBackground,);
        expect(contrast.ratio,).toBeGreaterThanOrEqual(READABLE_RATIO,);
      },),);
      await picture(page, testInfo, `first-page-${colorScheme}`,);
    },);
  },);
}

test('a drawn line shows on the page, and the buttons and keys take it back and forth', async ({ page, }, testInfo,) => {
  const ink = channels(await page.getByLabel('Stroke color',).inputValue(),);
  const undo = page.getByRole('button', { name: 'Undo', },);
  const redo = page.getByRole('button', { name: 'Redo', },);
  await expect(undo,).toBeDisabled();
  expectColour(await seen(page, LINE_MIDDLE,), WHITE,);

  await drag(page, LINE_START, LINE_END,);
  expectColour(await seen(page, LINE_MIDDLE,), ink,);
  await picture(page, testInfo, 'one-line',);

  await undo.click();
  expectColour(await seen(page, LINE_MIDDLE,), WHITE,);
  await redo.click();
  expectColour(await seen(page, LINE_MIDDLE,), ink,);
  await page.keyboard.press('Control+z',);
  expectColour(await seen(page, LINE_MIDDLE,), WHITE,);
  await page.keyboard.press('Control+y',);
  expectColour(await seen(page, LINE_MIDDLE,), ink,);
  await page.keyboard.press('Control+z',);
  await page.keyboard.press('Control+Shift+Z',);
  expectColour(await seen(page, LINE_MIDDLE,), ink,);

  await page.getByRole('button', { name: 'Clear', },).click();
  expectColour(await seen(page, LINE_MIDDLE,), WHITE,);
},);

test('the undo key still works after a tool, a page or the width was chosen', async ({ page, },) => {
  const ink = channels(await page.getByLabel('Stroke color',).inputValue(),);
  /**
   Uses one toolbar control, draws a line and takes it back with the key.
   */
  async function drawAndUndoAfter(choose: () => Promise<void>,): Promise<void> {
    await page.getByRole('button', { name: 'Clear', },).click();
    await choose();
    await drag(page, LINE_START, LINE_END,);
    expectColour(await seen(page, LINE_MIDDLE,), ink,);
    await page.keyboard.press('Control+z',);
    expectColour(await seen(page, LINE_MIDDLE,), WHITE,);
  }
  await drawAndUndoAfter(() => pickTool(page, 'Draw',),);
  await drawAndUndoAfter(async () => {
    await pickPage(page, 2,);
    await pickPage(page, 1,);
  },);
  await drawAndUndoAfter(() => page.getByLabel('Stroke width',).click(),);
},);

test('the undo key takes back a note once it is set, and leaves the drawing alone while a note is typed', async ({ page, },) => {
  const ink = channels(await page.getByLabel('Stroke color',).inputValue(),);
  await drag(page, LINE_START, LINE_END,);
  await pickTool(page, 'Text',);
  const point = await onSheet(page, { x: 0.3, y: 0.7, },);
  await page.mouse.click(point.x, point.y,);
  await page.keyboard.type('Ask',);
  await page.keyboard.press('Control+z',);
  expectColour(await seen(page, LINE_MIDDLE,), ink,);

  await page.keyboard.press('Escape',);
  await writeNote(page, { x: 0.3, y: 0.7, }, 'Ask a grown-up',);
  await page.keyboard.press('Control+z',);
  expect(await notes(page,),).toEqual([],);
  expectColour(await seen(page, LINE_MIDDLE,), ink,);
},);

test('Escape drops the note being typed without a trace, typed or empty', async ({ page, },) => {
  await pickTool(page, 'Text',);
  const point = await onSheet(page, { x: 0.3, y: 0.7, },);
  /**
   Starts a note, types into it and presses Escape.
   */
  async function typeAndEscape(typed: string,): Promise<void> {
    await page.mouse.click(point.x, point.y,);
    await page.keyboard.type(typed,);
    await page.keyboard.press('Escape',);
    await expect(page.locator('#text-layer input',),).toHaveCount(0,);
    await expect(page.getByRole('button', { name: 'Undo', },),).toBeDisabled();
  }
  await typeAndEscape('Never mind',);
  await typeAndEscape('',);
},);

test('draws in the chosen colour and width, and the eraser cuts the line in two', async ({ page, },) => {
  await page.getByLabel('Stroke color',).fill(CHOSEN_COLOUR,);
  await page.getByLabel('Stroke width',).fill(String(CHOSEN_WIDTH,),);
  await drag(page, LINE_START, LINE_END,);
  expectColour(await seen(page, LINE_MIDDLE,), channels(CHOSEN_COLOUR,),);
  expectColour(await seen(page, LINE_MIDDLE, BEYOND_DEFAULT_HALF_WIDTH,), channels(CHOSEN_COLOUR,),);

  await pickTool(page, 'Erase',);
  await drag(page, { x: LINE_MIDDLE.x, y: BLANK_BAND - 0.05, }, { x: LINE_MIDDLE.x, y: BLANK_BAND + 0.05, },);
  expectColour(await seen(page, LINE_MIDDLE,), WHITE,);
  expectColour(await seen(page, LINE_LEFT,), channels(CHOSEN_COLOUR,),);
},);

test('a typed note and a drawing stay with their own page', async ({ page, }, testInfo,) => {
  const ink = channels(await page.getByLabel('Stroke color',).inputValue(),);
  await drag(page, LINE_START, LINE_END,);
  await writeNote(page, { x: 0.3, y: 0.7, }, 'Ask a grown-up',);
  expect(await notes(page,),).toEqual(['Ask a grown-up',],);
  await picture(page, testInfo, 'line-and-note',);

  await pickPage(page, 2,);
  expect(await notes(page,),).toEqual([],);
  await expect(page.getByRole('button', { name: 'Undo', },),).toBeDisabled();
  await picture(page, testInfo, 'second-page',);

  await pickPage(page, 1,);
  expect(await notes(page,),).toEqual(['Ask a grown-up',],);
  await expect(page.locator('#text-layer input',),).toBeVisible();
  expectColour(await seen(page, LINE_MIDDLE,), ink,);
},);

test('the zoom tool magnifies where it is clicked, and Shift and click goes back', async ({ page, },) => {
  const art = page.locator('#svg-overlay > svg',);
  const fitted = await art.boundingBox();
  await pickTool(page, 'Zoom',);
  await expect(page.getByText('Click to zoom in',),).toBeVisible();
  const middle = await onSheet(page, { x: 0.5, y: 0.5, },);
  await page.mouse.click(middle.x, middle.y,);
  await expect.poll(async () => (await art.boundingBox())?.width,).toBeCloseTo((fitted?.width ?? 0) * 2, 0,);
  await page.keyboard.down('Shift',);
  await page.mouse.click(middle.x, middle.y,);
  await page.keyboard.up('Shift',);
  await expect.poll(async () => (await art.boundingBox())?.width,).toBeCloseTo(fitted?.width ?? 0, 0,);
},);

test('each export format hands over a file holding the drawing and the note', async ({ page, },) => {
  const colour = await page.getByLabel('Stroke color',).inputValue();
  const note = 'Ask a grown-up';
  const pageCount = await page.locator('#page-toggle input',).count();
  await drag(page, LINE_START, LINE_END,);
  await writeNote(page, { x: 0.3, y: 0.7, }, note,);

  const svg = await exportAs(page, 'svg',);
  expect(svg.name,).toBe('doodle.svg',);
  const drawing = await page.evaluate((markup,) => {
    const root = new DOMParser().parseFromString(markup, 'image/svg+xml',).documentElement;
    return {
      size: [Number(root.getAttribute('width',),), Number(root.getAttribute('height',),),],
      strokes: [...root.querySelectorAll<SVGPathElement>(':scope > path',),]
        .map((path,) => path.getAttribute('stroke',),),
      notes: [...root.querySelectorAll<SVGTextElement>(':scope > text',),].map((text,) => text.textContent,),
      art: root.querySelectorAll<SVGPathElement>(':scope > svg path',).length,
    };
  }, svg.bytes.toString('utf8',),);
  expect(drawing.strokes,).toEqual([colour,],);
  expect(drawing.notes,).toEqual([note,],);
  expect(drawing.art,).toBeGreaterThan(0,);

  const png = await exportAs(page, 'png',);
  expect(png.name,).toBe('doodle.png',);
  // Width and height are the first two numbers of a PNG's header chunk.
  expect([png.bytes.readUInt32BE(16,), png.bytes.readUInt32BE(20,),],).toEqual(drawing.size,);
  expectColour(await pixelOfPng(page, png.bytes, LINE_MIDDLE,), channels(colour,),);

  const pdf = await exportAs(page, 'pdf',);
  expect(pdf.name,).toBe('doodle.pdf',);
  const document = pdf.bytes.toString('latin1',);
  expect(document.startsWith('%PDF-',),).toBe(true,);
  expect(document,).toContain(`/Count ${String(pageCount,)}`,);
  expect(document,).toContain(`(${note}) Tj`,);
  await expect(page.getByRole('alert',),).toBeHidden();
},);

//endregion Cases
