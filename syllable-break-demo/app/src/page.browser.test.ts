/**
 Browser regression coverage for issue 314: the base output box used
 `overflow-wrap: break-word`, so the JS zero-width-space and CSS hyphens columns
 broke at arbitrary fallback points even when their advertised strategy produced
 no break.
 */

import { join, } from 'node:path';
import process from 'node:process';

import {
  expect,
  type Locator,
  type Page,
  test,
} from '@playwright/test';

/**
 Built self-contained page opened straight from disk.
 */
const PAGE_URL = `file://${
  join(
    process.cwd(),
    'package/syllable-break-demo/app/dist/final/index.html',
  )
}`;

/**
 Out-of-dictionary token the CSS hyphenation dictionary cannot break, so the
 CSS column must overflow rather than wrap at an arbitrary point.
 */
const OUT_OF_DICTIONARY_TOKEN = 'Ribulosebisphosphatecarboxylaseoxygenase';

/**
 Dictionary words the browser hyphenation dictionary can break, giving the CSS
 column its own wrapped layout distinct from the other two columns.
 */
const DICTIONARY_WORDS = 'extraordinary internationalization';

/**
 Zero-width space the JS strategy inserts at syllable boundaries.
 */
const ZERO_WIDTH_SPACE = '\u200B';

/**
 Output container selectors for the three strategies.
 */
const OUTPUT_SELECTORS = {
  zws: '#output-zws',
  hyphens: '#output-hyphens-auto',
  plain: '#output-plain',
} as const;

/**
 Measured layout of one output box.
 */
type OutputLayout = {
  readonly height: number;
  readonly clientWidth: number;
  readonly scrollWidth: number;
  readonly lines: number;
  readonly text: string;
};

/**
 Fills the input and waits until the client script has applied the text.

 @param page - Playwright page carrying the built demo
 @param text - text entered into the textarea

 @returns promise settling after the outputs reflect the input
 */
async function fillText(
  page: Page,
  text: string,
): Promise<void> {
  await page
    .locator('#input-text',)
    .fill(text,);
  await expect(page.locator(OUTPUT_SELECTORS.plain,)).toHaveText(text,);
}

/**
 Measures the rendered layout of one output container.

 @param locator - locator for the output container

 @returns box, line, overflow, and text metrics
 */
async function measureOutput(locator: Locator,): Promise<OutputLayout> {
  return locator.evaluate(function measure(element: Element,) {
    const rect = element.getBoundingClientRect();
    const range = document.createRange();
    range.selectNodeContents(element,);
    const lineTops = new Set(
      [...range.getClientRects(),]
        .map(function topOf(clientRect,) {
          return Math.round(clientRect.top,);
        },),
    );
    return {
      height: rect.height,
      clientWidth: element.clientWidth,
      scrollWidth: element.scrollWidth,
      lines: Math.max(
        1,
        lineTops.size,
      ),
      text: element.textContent
        ?? '',
    };
  },);
}

test.describe('syllable break demo columns', () => {
  test('wraps only the ZWS column for an out-of-dictionary token', async ({ page, },) => {
    await page.goto(PAGE_URL,);
    await fillText(
      page,
      OUT_OF_DICTIONARY_TOKEN,
    );
    const zws = await measureOutput(page.locator(OUTPUT_SELECTORS.zws,),);
    const hyphens = await measureOutput(page.locator(OUTPUT_SELECTORS.hyphens,),);
    const plain = await measureOutput(page.locator(OUTPUT_SELECTORS.plain,),);

    expect(zws.text,).toContain(ZERO_WIDTH_SPACE,);
    expect(zws.lines,).toBeGreaterThan(1,);
    expect(zws.scrollWidth,).toBeLessThanOrEqual(zws.clientWidth,);
    expect(hyphens.text,).not.toContain(ZERO_WIDTH_SPACE,);
    expect(hyphens.lines,).toBe(1,);
    expect(hyphens.scrollWidth,).toBeGreaterThan(hyphens.clientWidth,);
    expect(plain.lines,).toBe(1,);
    expect(plain.scrollWidth,).toBeGreaterThan(plain.clientWidth,);
  },);

  test('throws on a missing required element instead of silently skipping it', async ({ page, },) => {
    const pageErrors: string[] = [];
    page.on('pageerror', function recordPageError(error,) {
      pageErrors.push(error.message,);
    },);
    await page.goto(PAGE_URL,);
    await page.evaluate(function removeOutput() {
      document.querySelector<HTMLElement>('#output-zws',)?.remove();
    },);
    await page.locator('#input-text',)
      .fill(OUT_OF_DICTIONARY_TOKEN,);
    await expect.poll(function sawMissingElementError() {
      return pageErrors.some(function namesMissingSelector(message,) {
        return message.includes('does not hold')
          && message.includes('#output-zws');
      },);
    },).toBe(true,);
  },);

  test('renders three distinct layouts for dictionary words', async ({ page, browserName, },) => {
    test.skip(
      browserName === 'webkit',
      'WebKit in the Playwright container has no en-US hyphenation dictionary, so CSS hyphens: auto wraps only at spaces and the first word overflows',
    );
    await page.goto(PAGE_URL,);
    await fillText(
      page,
      DICTIONARY_WORDS,
    );
    const zws = await measureOutput(page.locator(OUTPUT_SELECTORS.zws,),);
    const hyphens = await measureOutput(page.locator(OUTPUT_SELECTORS.hyphens,),);
    const plain = await measureOutput(page.locator(OUTPUT_SELECTORS.plain,),);

    expect(zws.lines,).toBeGreaterThan(1,);
    expect(zws.scrollWidth,).toBeLessThanOrEqual(zws.clientWidth,);
    expect(hyphens.lines,).toBeGreaterThan(1,);
    expect(hyphens.scrollWidth,).toBeLessThanOrEqual(hyphens.clientWidth,);
    expect(plain.lines,).toBeGreaterThan(0,);
    expect(plain.scrollWidth,).toBeGreaterThan(plain.clientWidth,);
    expect(zws.height,).not.toBe(plain.height,);
    expect(hyphens.height,).not.toBe(plain.height,);
    expect(zws.text,).toContain(ZERO_WIDTH_SPACE,);
    expect(hyphens.text,).not.toContain(ZERO_WIDTH_SPACE,);
  },);
});
