/**
 How fast the built wc page answers a person's first use, against an empty page in the same headless Chromium.

 The page is ready for a person when it has drawn and its first input is answered with the right statistics and
 frequency rows. Chromium's own main-thread task time is compared, timed in turns against an empty page, and any
 request outside the built files fails the test.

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
  'package/wc/app/dist/final/index.html',
)}`;

/**
 First text a person pastes: three words repeated, so every count and frequency row has a value to check.
 */
const SAMPLE_TEXT = 'apple apple apple apple banana banana cherry cherry';

/**
 Words of {@link SAMPLE_TEXT}, split on its single spaces.
 */
const SAMPLE_WORDS = SAMPLE_TEXT.split(' ',);

/**
 Longest the test may take: several browser turns on a loaded runner, as the repository's speed tests allow.
 */
const TEST_TIMEOUT_MS = 300_000;

/**
 Most the page's processor time may be of an empty page's, as a multiple.

 One and a half times the highest measured ratio, rounded up to a half: 1.5 times 4.43 is 6.645, rounded up to 7.
 Measured 2026-12-25 on Google Cloud n2-standard-4 (4 vCPUs, 16 GiB): five runs of five turns each in Chromium only,
 ratios 4.26, 4.31, 4.33, 4.38 and 4.43; rounds from 4.08 to 4.59; fastest turns 69.3 to 71.9 ms against 16.1 to
 16.4 ms.
 */
const MOST_TIMES = 7;

/**
 What the page must show for {@link SAMPLE_TEXT} after its debounced recompute.
 */
type ExpectedAnswer = {
  /**
   Headline values of the six stat tiles, in page order: bytes, chars, words, lines, sentences, paragraphs.
   */
  readonly tileValues: readonly string[];
  /**
   Longest sub-stat values, in tile order for tiles that have one.
   */
  readonly subValues: readonly string[];
  /**
   Frequency rows, in display order.
   */
  readonly frequencyRows: readonly {
    readonly word: string;
    readonly count: string;
    readonly percent: string;
  }[];
};

/**
 UTF-8 byte length of a string of ASCII text.

 @param text - text the page analyzes

 @returns its byte length

 @example
 ```ts
 byteLength('apple',); // 5
 ```
 */
function byteLength(text: string,): number {
  return new TextEncoder()
    .encode(text,)
    .length;
}

/**
 widest grapheme cluster of text in UTF-8 bytes.

 @param text - text whose graphemes are measured

 @returns widest grapheme cluster's byte length

 @example
 ```ts
 widestByteLength('apple',); // 1
 ```
 */
function widestByteLength(text: string,): number {
  return Array.from(
    text,
  )
    .reduce(function widest(
      width,
      grapheme,
    ): number {
      return Math.max(
        width,
        byteLength(grapheme,),
      );
    }, 0,);
}

/**
 Length of the longest word in characters.

 @param words - words of the sample

 @returns longest word's character count

 @example
 ```ts
 longestWordLength(['a', 'abc',],); // 3
 ```
 */
function longestWordLength(words: readonly string[],): number {
  return words.reduce(function longest(
    width,
    word,
  ): number {
    return Math.max(
      width,
      word.length,
    );
  }, 0,);
}

/**
 Frequency rows a person expects from the sample: words repeated at least twice, count descending then alphabetical.

 @param words - raw words of the sample

 @returns rows as the page displays count and percentage

 @example
 ```ts
 expectedFrequencyRows(['a', 'a',],); // [{ word: 'a', count: '2', percent: '100.0%' }]
 ```
 */
function expectedFrequencyRows(words: readonly string[],): ExpectedAnswer['frequencyRows'] {
  /**
   Lowercased word to its occurrence count.
   */
  const counts = new Map<string, number>();
  for (const word of words) {
    /**
     Lowercased key of one word.
     */
    const key = word.toLowerCase();
    counts.set(
      key,
      (counts.get(key,)
        ?? 0) + 1,
    );
  }
  return [...counts.entries(),]
    .filter(function repeated([, count,],): boolean {
      return count >= 2;
    },)
    .map(function rowOf([word, count,],): {
      readonly word: string;
      readonly count: string;
      readonly percent: string;
    } {
      return {
        word,
        count: String(count,),
        percent: `${((count / words.length) * 100).toFixed(1,)}%`,
      };
    },)
    .toSorted(function byCountThenWord(
      left,
      right,
    ): number {
      return (Number(right.count,) - Number(left.count,))
        || left.word.localeCompare(right.word,);
    },);
}

/**
 Headline bytes a person expects from the sample.
 */
const EXPECTED_BYTES = byteLength(SAMPLE_TEXT,);

/**
 Widest grapheme's byte length a person expects from the sample.
 */
const EXPECTED_WIDEST_GRAPHEME_BYTES = widestByteLength(SAMPLE_TEXT,);

/**
 Longest word's character count a person expects from the sample.
 */
const EXPECTED_LONGEST_WORD_LENGTH = longestWordLength(SAMPLE_WORDS,);

/**
 Answer derived from the sample text, never copied from the page's own computation.
 */
const EXPECTED_ANSWER: ExpectedAnswer = {
  tileValues: [
    String(EXPECTED_BYTES,),
    String(SAMPLE_TEXT.length,),
    String(SAMPLE_WORDS.length,),
    '1',
    '1',
    '1',
  ],
  subValues: [
    String(EXPECTED_WIDEST_GRAPHEME_BYTES,),
    String(EXPECTED_LONGEST_WORD_LENGTH,),
    String(SAMPLE_TEXT.length,),
    String(SAMPLE_WORDS.length,),
    '1',
  ],
  frequencyRows: expectedFrequencyRows(SAMPLE_WORDS,),
};

/**
 Reads the stat tiles and frequency rows a page currently shows.

 @returns what the page displays, in the shape {@link EXPECTED_ANSWER} uses
 */
function currentAnswerInPage(): ExpectedAnswer {
  /**
   Figure space the page pads columns with, removed before comparing numbers.
   */
  const figureSpace = '\u2007';
  return {
    tileValues: [...document.querySelectorAll<HTMLElement>('.tile-value',),]
      .map(function textOf(element,): string {
        return element.textContent
          ?.trim()
          ?? '';
      },),
    subValues: [...document.querySelectorAll<HTMLElement>('.tile-sub-value',),]
      .map(function textOf(element,): string {
        return element.textContent
          ?.trim()
          ?? '';
      },),
    frequencyRows: [...document.querySelectorAll<HTMLElement>('.frequency-body .frequency-row',),]
      .map(function rowOf(row,): {
        readonly word: string;
        readonly count: string;
        readonly percent: string;
      } {
        return {
          word: row.querySelector<HTMLElement>('.freq-word',)
            ?.textContent
            ?.trim()
            ?? '',
          count: (row.querySelector<HTMLElement>('.freq-count',)
            ?.textContent
            ?? '')
            .replaceAll(
            figureSpace,
            '',
            )
            .trim(),
          percent: (row.querySelector<HTMLElement>('.freq-pct',)
            ?.textContent
            ?? '')
            .replaceAll(
            figureSpace,
            '',
            )
            .trim(),
        };
      },),
  };
}

/**
 Pastes the sample into the page's textarea and waits until the page shows the right answer, then verifies and reports
 what it saw.

 @param page - loaded built page

 @throws when the page never shows the expected answer

 @example
 ```ts
 await answerFirstUse(page,);
 ```
 */
async function answerFirstUse(page: Page,): Promise<void> {
  await page
    .locator('.wc-input',)
    .fill(SAMPLE_TEXT,);
  await page.waitForFunction(
    function showsExpectedAnswer(expected: ExpectedAnswer,): boolean {
      /**
       Figure space the page pads columns with.
       */
      const figureSpace = '\u2007';
      /**
       What the page currently shows.
       */
      const current: ExpectedAnswer = {
        tileValues: [...document.querySelectorAll<HTMLElement>('.tile-value',),]
          .map(function textOf(element,): string {
            return element.textContent
              ?.trim()
              ?? '';
          },),
        subValues: [...document.querySelectorAll<HTMLElement>('.tile-sub-value',),]
          .map(function textOf(element,): string {
            return element.textContent
              ?.trim()
              ?? '';
          },),
        frequencyRows: [...document.querySelectorAll<HTMLElement>('.frequency-body .frequency-row',),]
          .map(function rowOf(row,): {
            readonly word: string;
            readonly count: string;
            readonly percent: string;
          } {
            return {
              word: row.querySelector<HTMLElement>('.freq-word',)
                ?.textContent
                ?.trim()
                ?? '',
              count: (row.querySelector<HTMLElement>('.freq-count',)
                ?.textContent
                ?? '')
                .replaceAll(
                figureSpace,
                '',
                )
                .trim(),
              percent: (row.querySelector<HTMLElement>('.freq-pct',)
                ?.textContent
                ?? '')
                .replaceAll(
                figureSpace,
                '',
                )
                .trim(),
            };
          },),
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
  process.stdout.write(`wc page answered its first input: ${JSON.stringify(answer,)}\n`,);
}

//endregion Fixture

test('answers its first input within a bounded multiple of an empty page', async ({ browserName, },) => {
  test.skip(browserName !== 'chromium', 'the processor-time metric comes from Chromium CDP Performance.getMetrics',);
  test.setTimeout(TEST_TIMEOUT_MS,);
  await expectBuiltPageWithinTimesOfAnEmptyOne({
    what: 'the wc page answering its first input',
    browserType: chromium,
    pageUrl: PAGE_URL,
    answerFirstUse,
    mostTimes: MOST_TIMES,
  },);
},);
