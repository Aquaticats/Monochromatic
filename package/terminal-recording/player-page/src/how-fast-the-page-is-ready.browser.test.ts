/**
 How fast the built terminal recording player page answers a person's first recording link against an empty page in
 the same headless Chromium.

 The page is ready for a person when it has drawn and pressing Play recording shows the first frame of the recording
 the link names. Chromium's own main-thread task time is compared, timed in turns against an empty page; the recording
 is served from a disposable folder and any request outside the built files fails the test.

 @module
 */

import {
  chromium,
  expect,
  test,
  type Page,
} from '@playwright/test';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import process from 'node:process';

import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  expectBuiltPageWithinTimesOfAnEmptyOne,
} from '@monochromatic-dev/test-harness-core/ts/time-against-control-of-a-built-page.ts';

//region Fixture

/**
 Built page opened by the test; Playwright's cwd is the repository root.
 */
const PAGE_PATH = join(
  process.cwd(),
  'package/terminal-recording/player-page/dist/site/index.html',
);

/**
 Fixed remote address prefix the page reads repository recordings from.
 */
const RAW_PREFIX = 'https://raw.githubusercontent.com/Aquaticats/Monochromatic/main/';

/**
 Accepted repository-relative path of the small recording the test serves.
 */
const RECORDING_PATH = 'package/watch-restart/cli/asset/readme/speed-test.cast';

/**
 Media type of the served cast file.
 */
const CAST_CONTENT_TYPE = 'text/plain; charset=utf-8';

/**
 Text of the first frame the small recording shows.
 */
const FIRST_FRAME_TEXT = 'the first frame the speed test expects';

/**
 Text of a later frame the test never waits for, so playback staying stopped is visible.
 */
const LATER_FRAME_TEXT = 'a later frame the speed test does not wait for';

/**
 Small asciicast the test serves: a header, one frame at time zero and one far later.
 */
const SMALL_RECORDING = [
  JSON.stringify({
    version: 3,
    term: {
      cols: 40,
      rows: 4,
    },
    timestamp: 0,
  },),
  JSON.stringify([
    0,
    'o',
    `${FIRST_FRAME_TEXT}\r\n`,
  ],),
  JSON.stringify([
    60,
    'o',
    `${LATER_FRAME_TEXT}\r\n`,
  ],),
].join('\n',);

/**
 Built page address naming {@link RECORDING_PATH} in its query.
 */
const PAGE_URL = `file://${PAGE_PATH}?recording=${RECORDING_PATH}`;

/**
 Selector of the terminal element the player renders its frames into.
 */
const TERMINAL_SELECTOR = 'pre.ap-term-text';

/**
 Longest the test may take: several browser turns on a loaded runner, as the repository's speed tests allow.
 */
const TEST_TIMEOUT_MS = 300_000;

/**
 Most the page's processor time may be of an empty page's, as a multiple.

 One and a half times the highest measured ratio, rounded up to a half: 1.5 times 5.32 is 7.98, rounded up to 8.
 Measured 2026-12-25 on Google Cloud n2-standard-4 (4 vCPUs, 16 GiB): five runs of five turns each in Chromium only,
 ratios 4.72, 5.19, 5.32, 5.19 and 5.10; rounds from 4.63 to 5.91; fastest turns 80.2 to 89.6 ms against 16.2 to
 17.3 ms.
 */
const MOST_TIMES = 8;

/**
 What the terminal must show for {@link SMALL_RECORDING}.
 */
type ExpectedAnswer = {
  /**
   Visible terminal text, which must hold the first frame and not the later one.
   */
  readonly terminalText: string;
};

/**
 Reads the visible terminal rows the player currently shows.

 @param terminalSelector - CSS selector of the terminal element

 @returns visible terminal text with trailing space of the last row removed
 */
function visibleTerminalTextInPage(terminalSelector: string,): string {
  /**
   Visible terminal row elements of the player's text layer.
   */
  const rows = [
    ...document.querySelectorAll<HTMLElement>(`${terminalSelector} .ap-row`,),
  ];
  return rows
    .map(function rowText(row,): string {
      return row.textContent ?? '';
    },)
    .join('\n',)
    .trimEnd();
}

/**
 Waits until the recording's first frame is shown, then verifies and reports what the page showed.

 @param page - loaded built page

 @throws when the page never shows the first frame

 @example
 ```ts
 await answerFirstUse(page,);
 ```
 */
async function answerFirstUse(page: Page,): Promise<void> {
  await page.locator('#start',)
    .click();
  await page.waitForFunction(
    function showsFirstFrame({
      terminalSelector,
      expectedText,
    }: {
      readonly terminalSelector: string;
      readonly expectedText: string;
    },): boolean {
      /**
       Terminal element carrying the rendered rows.
       */
      const terminal = document.querySelector<HTMLElement>(terminalSelector,);
      if (terminal === null)
        return false;
      return (terminal.textContent ?? '')
        .includes(expectedText,);
    },
    {
      terminalSelector: TERMINAL_SELECTOR,
      expectedText: FIRST_FRAME_TEXT,
    },
    { polling: 'raf', },
  );
  /**
   What the terminal shows once its first frame matched.
   */
  const terminalText = await page.evaluate(visibleTerminalTextInPage, TERMINAL_SELECTOR,);
  /**
   Answer checked against the small recording's first frame and its later frame.
   */
  const answer: ExpectedAnswer = { terminalText, };
  expect(answer.terminalText,).toContain(FIRST_FRAME_TEXT,);
  expect(answer.terminalText,).not.toContain(LATER_FRAME_TEXT,);
  process.stdout.write(`player page answered its first input: ${JSON.stringify(answer,)}\n`,);
}

//endregion Fixture

test('answers its first input within a bounded multiple of an empty page', async ({ browserName, },) => {
  test.skip(browserName !== 'chromium', 'the processor-time metric comes from Chromium CDP Performance.getMetrics',);
  test.setTimeout(TEST_TIMEOUT_MS,);
  await using recordingFolder = await usingTempDirectory({ prefix: 'player-page-speed-recording-', },);
  /**
   Path of the small recording inside the disposable folder.
   */
  const recordingFile = join(
    recordingFolder.path,
    RECORDING_PATH,
  );
  await mkdir(
    dirname(recordingFile,),
    { recursive: true, },
  );
  await writeFile(
    recordingFile,
    SMALL_RECORDING,
    'utf8',
  );
  await expectBuiltPageWithinTimesOfAnEmptyOne({
    what: 'the player page showing its first frame after Play',
    browserType: chromium,
    pageUrl: PAGE_URL,
    answerFirstUse,
    mostTimes: MOST_TIMES,
    servedFolders: [{
      urlPrefix: RAW_PREFIX,
      folder: recordingFolder.path,
      contentType: CAST_CONTENT_TYPE,
    },],
  },);
},);
