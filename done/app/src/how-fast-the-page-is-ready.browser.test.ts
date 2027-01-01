/**
 How fast the served Done search page answers a person's first use, against an empty page in the same headless Chromium.

 The page is ready for a person when it has drawn and a typed search query is answered with the task cards of the
 matching made-up tasks. Its own server runs from this package on a free loopback port, with a throwaway home and a
 disposable database folder holding only made-up tasks. Chromium's own main-thread task time is compared, timed in
 turns against an empty page served over loopback HTTP, and any request outside the page's own origin fails the test.

 @module
 */

import {
  join,
} from 'node:path';
import process from 'node:process';

import {
  chromium,
  test,
} from '@playwright/test';
import {
  answerDoneSearchFirstUse,
  SEARCH_PAGE_SPEED_TEST_TIMEOUT_MS,
  withDoneSearchServer,
} from '@monochromatic-dev/test-harness-core/ts/done-search-page-speed-support.ts';
import {
  expectBuiltPageWithinTimesOfAnEmptyOne,
} from '@monochromatic-dev/test-harness-core/ts/time-against-control-of-a-built-page.ts';

//region Constants

/**
 Repository root from which the Playwright runner starts.
 */
const REPOSITORY_ROOT = process.cwd();

/**
 Done application folder whose own server answers the page under test.
 */
const DONE_APP_DIR = join(
  REPOSITORY_ROOT,
  'package',
  'done',
  'app',
);

/**
 Name the page goes by in the printed answer line and the speed report.
 */
const PAGE_NAME = 'done';

/**
 Most the page's processor time may be of an empty page's, as a multiple.

 One and a half times the highest measured ratio, rounded up to a half: 1.5 times 2.40 is 3.6, rounded up to 4.
 Measured 2026-12-25 on Google Cloud n4-highcpu-2 (2 vCPUs, 4 GiB) in asia-east2-a: five runs of five turns each in
 Chromium only, ratios 2.39, 2.13, 2.18, 2.40 and 2.21; rounds from 1.74 to 2.94; fastest turns 34.9 to 39.5 ms
 against 16.0 to 17.3 ms.
 */
const MOST_TIMES = 4;

//endregion Constants

test('answers its first input within a bounded multiple of an empty page', async ({ browserName, },) => {
  test.skip(browserName !== 'chromium', 'the processor-time metric comes from Chromium CDP Performance.getMetrics',);
  test.setTimeout(SEARCH_PAGE_SPEED_TEST_TIMEOUT_MS,);
  await withDoneSearchServer({
    appDirectory: DONE_APP_DIR,
    useServer: async function timeDonePage(server,) {
      await expectBuiltPageWithinTimesOfAnEmptyOne({
        what: `the ${PAGE_NAME} page answering its first input`,
        browserType: chromium,
        pageUrl: server.pageUrl,
        answerFirstUse: async function answerDonePage(page,) {
          await answerDoneSearchFirstUse({
            page,
            pageName: PAGE_NAME,
          },);
        },
        mostTimes: MOST_TIMES,
      },);
    },
  },);
});
