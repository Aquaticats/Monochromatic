/**
 How fast the built syllable break demo answers a person's first text against an empty page in the same headless
 Chromium.

 The page is ready for a person when it has drawn and its first text is broken at the right places in every output
 column. Chromium's own main-thread task time is compared, timed in turns against an empty page, and any request
 outside the built files fails the test.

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
  'package/syllable-break-demo/app/dist/final/index.html',
)}`;

/**
 Zero-width space the page inserts at syllable boundaries.
 */
const ZERO_WIDTH_SPACE = '\u200B';

/**
 Marker the page shows in place of each zero-width space in its break-point preview.
 */
const BREAK_POINT_MARKER = '\u00B7';

/**
 Syllables of the first sample word under the TeX en-US hyphenation patterns the page uses.
 */
const FIRST_WORD_SYLLABLES = [
  'ex',
  'tra',
  'or',
  'di',
  'nary',
] as const;

/**
 Syllables of the second sample word under the TeX en-US hyphenation patterns the page uses.
 */
const SECOND_WORD_SYLLABLES = [
  'in',
  'ter',
  'na',
  'tion',
  'al',
  'iza',
  'tion',
] as const;

/**
 Syllables of every sample word, in order.
 */
const SAMPLE_SYLLABLES = [
  FIRST_WORD_SYLLABLES,
  SECOND_WORD_SYLLABLES,
] as const;

/**
 First text a person types: two out-of-dictionary words whose syllables the page must separate.
 */
const SAMPLE_TEXT = SAMPLE_SYLLABLES
  .map(function wordOf(syllables,): string {
    return syllables.join('',);
  },)
  .join(' ',);

/**
 Text the zero-width-space column must show for {@link SAMPLE_TEXT}.
 */
const EXPECTED_ZERO_WIDTH_TEXT = SAMPLE_SYLLABLES
  .map(function brokenWordOf(syllables,): string {
    return syllables.join(
      ZERO_WIDTH_SPACE,
    );
  },)
  .join(' ',);

/**
 Break-point preview the page must show for {@link SAMPLE_TEXT}.
 */
const EXPECTED_BREAK_POINTS = SAMPLE_SYLLABLES
  .map(function markedWordOf(syllables,): string {
    return syllables.join(
      BREAK_POINT_MARKER,
    );
  },)
  .join(' ',);

/**
 Longest the test may take: several browser turns on a loaded runner, as the repository's speed tests allow.
 */
const TEST_TIMEOUT_MS = 300_000;

/**
 Most the page's processor time may be of an empty page's, as a multiple.

 One and a half times the highest measured ratio, rounded up to a half: 1.5 times 3.11 is 4.665, rounded up to 5.
 Measured 2026-12-25 on Google Cloud c3-standard-4 (4 vCPUs, 16 GiB): five runs of five turns each in Chromium only,
 ratios 3.04, 3.02, 3.07, 3.01 and 3.11; rounds from 2.60 to 3.21; fastest turns 45.4 to 45.8 ms against 14.7 to
 15.2 ms.
 */
const MOST_TIMES = 5;

/**
 What the page must show for {@link SAMPLE_TEXT}.
 */
type ExpectedAnswer = {
  /**
   Zero-width-space output column text.
   */
  readonly zeroWidthText: string;
  /**
   CSS hyphens output column text.
   */
  readonly hyphensText: string;
  /**
   Plain output column text.
   */
  readonly plainText: string;
  /**
   Visible break-point preview text.
   */
  readonly breakPoints: string;
};

/**
 Answer derived from the sample syllables, never copied from the page's own computation.
 */
const EXPECTED_ANSWER: ExpectedAnswer = {
  zeroWidthText: EXPECTED_ZERO_WIDTH_TEXT,
  hyphensText: SAMPLE_TEXT,
  plainText: SAMPLE_TEXT,
  breakPoints: EXPECTED_BREAK_POINTS,
};

/**
 Reads the four output fields a page currently shows.

 @returns what the page displays, in the shape {@link EXPECTED_ANSWER} uses
 */
function currentAnswerInPage(): ExpectedAnswer {
  return {
    zeroWidthText: document.querySelector<HTMLElement>('#output-zws',)
      ?.textContent
      ?? '',
    hyphensText: document.querySelector<HTMLElement>('#output-hyphens-auto',)
      ?.textContent
      ?? '',
    plainText: document.querySelector<HTMLElement>('#output-plain',)
      ?.textContent
      ?? '',
    breakPoints: document.querySelector<HTMLElement>('#processed-text',)
      ?.textContent
      ?? '',
  };
}

/**
 Types the sample into the page's textarea and waits until every column shows the right answer, then verifies and
 reports what it saw.

 @param page - loaded built page

 @throws when the page never shows the expected answer

 @example
 ```ts
 await answerFirstUse(page,);
 ```
 */
async function answerFirstUse(page: Page,): Promise<void> {
  await page
    .locator('#input-text',)
    .fill(SAMPLE_TEXT,);
  await page.waitForFunction(
    function showsExpectedAnswer(expected: ExpectedAnswer,): boolean {
      /**
       What the page currently shows.
       */
      const current: ExpectedAnswer = {
        zeroWidthText: document.querySelector<HTMLElement>('#output-zws',)
          ?.textContent
          ?? '',
        hyphensText: document.querySelector<HTMLElement>('#output-hyphens-auto',)
          ?.textContent
          ?? '',
        plainText: document.querySelector<HTMLElement>('#output-plain',)
          ?.textContent
          ?? '',
        breakPoints: document.querySelector<HTMLElement>('#processed-text',)
          ?.textContent
          ?? '',
      };
      return JSON.stringify(current,) === JSON.stringify(expected,);
    },
    EXPECTED_ANSWER,
    { polling: 'raf', },
  );
  /**
   What the page shows once its answer matched.
   */
  const answer = await page.evaluate(currentAnswerInPage,);
  expect(answer,).toEqual(EXPECTED_ANSWER,);
  process.stdout.write(`syllable break page answered its first input: ${JSON.stringify(answer,)}\n`,);
}

//endregion Fixture

test('answers its first input within a bounded multiple of an empty page', async ({ browserName, },) => {
  test.skip(browserName !== 'chromium', 'the processor-time metric comes from Chromium CDP Performance.getMetrics',);
  test.setTimeout(TEST_TIMEOUT_MS,);
  await expectBuiltPageWithinTimesOfAnEmptyOne({
    what: 'the syllable break page breaking its first text',
    browserType: chromium,
    pageUrl: PAGE_URL,
    answerFirstUse,
    mostTimes: MOST_TIMES,
  },);
},);
