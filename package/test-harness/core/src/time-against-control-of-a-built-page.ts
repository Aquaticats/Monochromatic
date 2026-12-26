/**
 Times a built or served web page from navigation until a person's first use is answered, against an empty page in the
 same browser, and fails when the page takes too much of it.

 The page is loaded from its built files or from its own loopback server, so nothing goes over the network: a folder
 named in `servedFolders` answers requests under its URL prefix from disk, and every other request outside the allowed
 folder or loopback origin (and the inline `data:` and `blob:` URLs a self-contained page may carry) is blocked and
 fails the test.

 The count is Chromium's own `TaskDuration` from `Performance.getMetrics`: processor time of the page's main thread,
 including parsing, script, style and layout, reported by the browser rather than the clock. It ignores the page's
 idle debounce wait and stretches far less than wall-clock time on a loaded computer. The empty page pays the same
 browser and navigation cost, and the two take turns. A served page's control comes from a loopback HTTP server of its
 own, so it pays for HTTP loading too.

 This module is Node-only and meant for a Playwright `*.browser.test.ts` run in the browser job; it launches its own
 headless Chromium so a test skipped in the other browser projects starts none there.

 @module
 */

import type {
  BrowserType,
  Page,
} from '@playwright/test';
import type { TimeAgainstControl, } from '@monochromatic-dev/test-harness-core-expect/ts';
import { writeFile, } from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import {
  fileURLToPath,
  pathToFileURL,
} from 'node:url';

import { closeAResourceAtScopeEnd, } from './close-a-resource-at-scope-end.ts';
import {
  EMPTY_PAGE_HTML,
  startEmptyPageServer,
} from './empty-page-on-a-loopback-server.ts';
import { usingTempDirectory, } from './scratch-root.ts';
import type { RequestPrefixServedFromFolder, } from './serve-page-requests-from-folders.ts';
import { expectWithinTimesOfControl, } from './time-against-control-with-report.ts';
import { pageTurnMs, } from './time-a-built-page-turn.ts';

export { MissingPageProcessorTimeError, } from './time-a-built-page-turn.ts';
export { PageRequestedOutsideBuiltFilesError, } from './block-requests-outside-a-built-page.ts';
export type { RequestPrefixServedFromFolder, } from './serve-page-requests-from-folders.ts';

//region Constants

/**
 Name of the minimal page the file control loads beside the built page's folder.
 */
const EMPTY_PAGE_FILE_NAME = 'index.html';

/**
 Hostnames that name this machine's loopback interface, which a served page under test must use.
 */
const LOOPBACK_HOSTNAMES: ReadonlySet<string> = new Set([
  '127.0.0.1',
  '::1',
  '[::1]',
  'localhost',
],);

//endregion Constants

//region Comparison

/**
 The empty control page and the places each side may request, held open until the comparison scope ends.
 */
type HeldComparisonPlaces = AsyncDisposable & {
  /**
   URL the empty control page is loaded from.
   */
  readonly emptyPageUrl: string;
  /**
   Folders the subject may request files from.
   */
  readonly subjectAllowedFolders: readonly string[];
  /**
   Origins the subject may request from.
   */
  readonly subjectAllowedOrigins: readonly string[];
  /**
   Folders the control may request files from.
   */
  readonly controlAllowedFolders: readonly string[];
  /**
   Origins the control may request from.
   */
  readonly controlAllowedOrigins: readonly string[];
};

/**
 Holds the empty control page open for a comparison: a loopback HTTP server for a served page, or an empty file in a
 temporary folder beside a file page's built files.

 @param pageUrl - file URL of the built page or loopback HTTP URL of the served page

 @param subjectUrl - parsed address of the page under test

 @returns the control URL and each side's allowed folders and origins, disposed when its scope ends

 @throws when the control page cannot be served or written
 */
async function holdComparisonPlaces({
  pageUrl,
  subjectUrl,
}: {
  readonly pageUrl: string;
  readonly subjectUrl: URL;
},): Promise<HeldComparisonPlaces> {
  if (subjectUrl.protocol === 'http:') {
    /**
     Loopback server of the empty control page.
     */
    const emptyPage = await startEmptyPageServer();
    return {
      emptyPageUrl: emptyPage.url,
      subjectAllowedFolders: [],
      subjectAllowedOrigins: [subjectUrl.origin,],
      controlAllowedFolders: [],
      controlAllowedOrigins: [new URL(emptyPage.url,).origin,],
      async [Symbol.asyncDispose](): Promise<void> {
        await emptyPage[Symbol.asyncDispose]();
      },
    };
  }
  /**
   Temporary folder of the file control page.
   */
  const emptyFolder = await usingTempDirectory({ prefix: 'empty-page-for-a-speed-test-', },);
  try {
    /**
     Path on disk of the built page.
     */
    const builtPagePath = fileURLToPath(pageUrl,);
    /**
     Folder whose files the built page may read.
     */
    const builtFolder = dirname(builtPagePath,);
    /**
     Path of the empty control page, in its own folder outside the checkout.
     */
    const emptyPagePath = join(
      emptyFolder.path,
      EMPTY_PAGE_FILE_NAME,
    );
    await writeFile(
      emptyPagePath,
      EMPTY_PAGE_HTML,
      'utf8',
    );
    return {
      emptyPageUrl: pathToFileURL(emptyPagePath,)
        .href,
      subjectAllowedFolders: [builtFolder,],
      subjectAllowedOrigins: [],
      controlAllowedFolders: [emptyFolder.path,],
      controlAllowedOrigins: [],
      async [Symbol.asyncDispose](): Promise<void> {
        await emptyFolder[Symbol.asyncDispose]();
      },
    };
  }
  catch (error) {
    await emptyFolder[Symbol.asyncDispose]();
    throw error;
  }
}

/**
 What the comparison is told.
 */
export type BuiltPageAgainstEmptyPageRequest = {
  /**
   What is timed, in words that finish "<what> took 3 times an empty page".
   */
  readonly what: string;

  /**
   Chromium browser type, from `@playwright/test`, used to launch one headless browser for both pages.
   */
  readonly browserType: BrowserType;

  /**
   File URL of the built page already on disk, or HTTP loopback URL of the page the package's own server hands out.
   */
  readonly pageUrl: string;

  /**
   Loads the page's first use and waits until the right answer is shown, so the clock stops at that answer.
   */
  readonly answerFirstUse: (page: Page,) => Promise<void>;

  /**
   Most the page may take, as a multiple of an empty page's processor time; cite beside the value the ratios
   measured on unchanged code, and when.
   */
  readonly mostTimes: number;

  /**
   Counted turns of each side before the first verdict.
   */
  readonly rounds?: number;

  /**
   Remote request prefixes a local folder answers from disk instead of the network, so a page that reads a fixed
   address is timed with its fixtures on disk.
   */
  readonly servedFolders?: readonly RequestPrefixServedFromFolder[];
};

/**
 Loads a built or served page in headless Chromium, times it until its first use is answered against an empty page
 timed in turns with it, and fails when the page takes more than the bound's multiple of the empty page.

 @param what - what is timed, in words that finish "<what> took 3 times an empty page"

 @param browserType - Chromium browser type from `@playwright/test`

 @param pageUrl - file URL of the built page or loopback HTTP URL of the served page

 @param answerFirstUse - loads the first use and waits for its right answer in the page

 @param mostTimes - most the page may take as a multiple of the empty page

 @param rounds - counted turns of each side before the first verdict

 @param servedFolders - remote request prefixes a local folder answers from disk

 @returns what was measured, when the bound holds

 @throws PageRequestedOutsideBuiltFilesError when either page requests anything outside its allowed files or origin

 @throws MissingPageProcessorTimeError when Chromium reports no main-thread processor time

 @throws TimeAgainstControlError when the page stays over the bound

 @example
 ```ts
 await expectBuiltPageWithinTimesOfAnEmptyOne({
   what: 'the wc page answering its first input',
   browserType: chromium,
   pageUrl,
   answerFirstUse,
   mostTimes: 3,
 },);
 ```
 */
export async function expectBuiltPageWithinTimesOfAnEmptyOne({
  what,
  browserType,
  pageUrl,
  answerFirstUse,
  mostTimes,
  rounds,
  servedFolders,
}: BuiltPageAgainstEmptyPageRequest,): Promise<TimeAgainstControl> {
  /**
   Served folders the page may request from, empty when every request stays in its built folder or on its own server.
   */
  const pageServedFolders = servedFolders ?? [];
  /**
   Parsed address of the page under test.
   */
  const subjectUrl = new URL(pageUrl,);
  if ((subjectUrl.protocol !== 'http:') && (subjectUrl.protocol !== 'file:'))
    throw new Error(`a timed page must be a file:// URL or a loopback http:// URL, got ${pageUrl}`,);
  if ((subjectUrl.protocol === 'http:') && (!LOOPBACK_HOSTNAMES.has(subjectUrl.hostname,)))
    throw new Error(`a served timed page must be on a loopback address, got ${subjectUrl.host}`,);
  /**
   Control page and allowed places, held open until the comparison ends.
   */
  await using places = await holdComparisonPlaces({
    pageUrl,
    subjectUrl,
  },);
  /**
   Headless Chromium hosting every turn of both sides.
   */
  const server = await browserType.launchServer({ headless: true, },);
  /**
   Scope that closes the browser server after the connected browser disconnects.
   */
  await using serverClosed = closeAResourceAtScopeEnd({
    close: function closeServer(): Promise<void> {
      return server.close();
    },
  },);
  /**
   Browser connected to that server, so both pages share one browser.
   */
  const browser = await browserType.connect(server.wsEndpoint(),);
  /**
   Scope that disconnects the browser before the server closes.
   */
  await using browserClosed = closeAResourceAtScopeEnd({
    close: function closeBrowser(): Promise<void> {
      return browser.close();
    },
  },);
  return await expectWithinTimesOfControl({
    what,
    mostTimes,
    ...(rounds === undefined ? {} : { rounds, }),
    subject: async function builtPageTurn(): Promise<number> {
      return await pageTurnMs({
        browser,
        targetUrl: pageUrl,
        allowedFolders: places.subjectAllowedFolders,
        allowedOrigins: places.subjectAllowedOrigins,
        answerFirstUse,
        what,
        servedFolders: pageServedFolders,
      },);
    },
    control: async function emptyPageTurn(): Promise<number> {
      return await pageTurnMs({
        browser,
        targetUrl: places.emptyPageUrl,
        allowedFolders: places.controlAllowedFolders,
        allowedOrigins: places.controlAllowedOrigins,
        what,
        servedFolders: [],
      },);
    },
  },);
}

//endregion Comparison
