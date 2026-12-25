/**
 Times a built web page from navigation until a person's first use is answered, against an empty page in the same
 browser, and fails when the page takes too much of it.

 The page is loaded from its built files, so nothing goes over the network: every request outside the built folder
 (and the inline `data:` and `blob:` URLs a self-contained page may carry) is blocked and fails the test.

 The count is Chromium's own `TaskDuration` from `Performance.getMetrics`: processor time of the page's main thread,
 including parsing, script, style and layout, reported by the browser rather than the clock. It ignores the page's
 idle debounce wait and stretches far less than wall-clock time on a loaded computer. The empty page pays the same
 browser and navigation cost, and the two take turns.

 This module is Node-only and meant for a Playwright `*.browser.test.ts` run in the browser job; it launches its own
 headless Chromium so a test skipped in the other browser projects starts none there.

 @module
 */

import type {
  Browser,
  BrowserContext,
  BrowserType,
  CDPSession,
  Page,
} from '@playwright/test';
import type { TimeAgainstControl, } from '@monochromatic-dev/test-harness-core-expect/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { writeFile, } from 'node:fs/promises';
import {
  dirname,
  join,
  sep,
} from 'node:path';
import {
  fileURLToPath,
  pathToFileURL,
} from 'node:url';

import { usingTempDirectory, } from './scratch-root.ts';
import { expectWithinTimesOfControl, } from './time-against-control-with-report.ts';

//region Constants

/**
 Name of the minimal page the control loads, with the same file protocol as the built page.
 */
const EMPTY_PAGE_FILE_NAME = 'index.html';

/**
 Minimal empty HTML document: no script, no stylesheet, no request.
 */
const EMPTY_PAGE_HTML = '<!doctype html><html><head><meta charset="utf-8"></head><body></body></html>';

/**
 CDP metric carrying the page main thread's processor time in seconds.
 */
const PAGE_PROCESSOR_METRIC = 'TaskDuration';

/**
 Milliseconds in a second, since CDP reports durations in seconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 URL protocols whose resources are already inside the page or the browser and never reach the network.
 */
const IN_PAGE_PROTOCOLS: ReadonlySet<string> = new Set([
  'about:',
  'blob:',
  'data:',
],);

/**
 Logger for a file URL this system cannot decode.
 */
const loggerForPageSpeed = tagged({ tag: 'time-against-control-of-a-built-page', },);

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

//region Errors

/**
 Thrown when the page under test requested anything outside its built files, or the control requested anything at all.
 */
export class PageRequestedOutsideBuiltFilesError extends Error {
  /**
   Builds the error naming what was timed and every request made elsewhere.

   @param what - what was timed, in the words the comparison uses

   @param urls - every URL requested outside the allowed folder
   */
  constructor({
    what,
    urls,
  }: {
    readonly what: string;
    readonly urls: readonly string[];
  },) {
    super(`${what} requested something outside its built files: ${urls.join(', ',)}`,);
    this.name = 'PageRequestedOutsideBuiltFilesError';
  }
}

/**
 Thrown when Chromium's performance metrics no longer carry the main-thread processor time this comparison counts.
 */
export class MissingPageProcessorTimeError extends Error {
  /**
   Builds the error naming the metric Chromium did not report.

   @param metricName - metric Chromium was asked for
   */
  constructor({ metricName, }: { readonly metricName: string; },) {
    super(`Chromium reported no ${metricName} metric, so the page's processor time cannot be compared`,);
    this.name = 'MissingPageProcessorTimeError';
  }
}

//endregion Errors

//region Cleanup

/**
 Wraps a close method so `await using` closes the resource when the scope ends, as the repository's lint requires
 instead of `try...finally`.

 @param close - method returning the promise that closes the resource

 @returns disposable whose disposal awaits that close

 @example
 ```ts
 await using contextClosed = closeAtScopeEnd({ close: () => context.close(), });
 ```
 */
function closeAtScopeEnd({ close, }: { readonly close: () => Promise<void>; },): AsyncDisposable {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      await close();
    },
  };
}

//endregion Cleanup

//region Requests

/**
 Sentinel a file URL carries back when this system cannot decode its path.
 */
const FILE_URL_NOT_DECODABLE: unique symbol = Symbol('file URL could not be decoded',);

/**
 Turns a file URL into its path on disk, logging a URL this system cannot decode.

 @param url - file URL to decode

 @returns path on disk, or the sentinel when the URL cannot be decoded
 */
function filePathOf(url: URL,): string | typeof FILE_URL_NOT_DECODABLE {
  try {
    return fileURLToPath(url,);
  }
  catch (error) {
    loggerForPageSpeed.debug(`file URL ${url.href} could not be decoded: ${String(error,)}`,);
    return FILE_URL_NOT_DECODABLE;
  }
}

/**
 Whether a URL reads the built files, an inline URL or an empty document rather than the network.

 @param url - URL a page requested

 @param allowedFolders - folders whose built files the page may read

 @returns true when the request stays inside the built page

 @example
 ```ts
 isInsideBuiltFiles({
   url: 'file:///work/package/wc/app/dist/final/index.html',
   allowedFolders: ['/work/package/wc/app/dist/final'],
 },);
 ```
 */
function isInsideBuiltFiles({
  url,
  allowedFolders,
}: {
  readonly url: string;
  readonly allowedFolders: readonly string[];
},): boolean {
  if (!URL.canParse(url,)) return false;
  /**
   Parsed URL, known to be valid after {@link URL.canParse}.
   */
  const parsed = new URL(url,);
  if (IN_PAGE_PROTOCOLS.has(parsed.protocol,)) return true;
  if (parsed.protocol !== 'file:') return false;
  /**
   Path on disk the file URL names.
   */
  const path = filePathOf(parsed,);
  if (path === FILE_URL_NOT_DECODABLE) return false;
  return allowedFolders.some(function holds(folder,): boolean {
    return (path === folder) || path.startsWith(`${folder}${sep}`);
  },);
}

/**
 Watches one browser context and page: blocks every request outside the built files, records it, and keeps the browser
 off the network.

 @param context - context every page of one turn is opened in

 @param page - page whose WebSocket requests are watched too

 @param allowedFolders - folders whose built files the turn may read

 @param urlsRequestedElsewhere - list every blocked URL is added to

 @throws when the context cannot be set offline or have its requests intercepted

 @example
 ```ts
 await blockRequestsElsewhere({ context, page, allowedFolders, urlsRequestedElsewhere, });
 ```
 */
async function blockRequestsElsewhere({
  context,
  page,
  allowedFolders,
  urlsRequestedElsewhere,
}: {
  readonly context: BrowserContext;
  readonly page: Page;
  readonly allowedFolders: readonly string[];
  readonly urlsRequestedElsewhere: string[];
},): Promise<void> {
  /**
   Records a request that goes anywhere the turn does not allow.

   @param url - requested URL

   @example
   ```ts
   recordRequest('https://example.com/a.js',);
   ```
   */
  function recordRequest(url: string,): void {
    if (!isInsideBuiltFiles({
      url,
      allowedFolders,
    },)) urlsRequestedElsewhere.push(url,);
  }
  context.on(
    'request',
    function collectRequest(request,): void {
      recordRequest(request.url(),);
    },
  );
  page.on(
    'websocket',
    function collectWebSocket(webSocket,): void {
      recordRequest(webSocket.url(),);
    },
  );
  await context.setOffline(true,);
  await context.route(
    '**/*',
    async function routeRequest(route,): Promise<void> {
      /**
       URL the page asked for.
       */
      const url = route.request()
        .url();
      if (isInsideBuiltFiles({
        url,
        allowedFolders,
      },)) {
        await route.continue();
        return;
      }
      await route.abort('blockedbyclient',);
    },
  );
}

//endregion Requests

//region Measure

/**
 Waits until the loaded page has had a chance to draw: its fonts settled and two animation frames taken.

 @param page - loaded page

 @throws when the page cannot run the wait script, as after a crash or a closed page

 @example
 ```ts
 await waitForFirstDraw(page,);
 ```
 */
async function waitForFirstDraw(page: Page,): Promise<void> {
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

/**
 Reads the page main thread's processor time so far, in milliseconds.

 @param session - CDP session attached to the page

 @returns milliseconds of main-thread processor time Chromium has reported

 @throws MissingPageProcessorTimeError when Chromium stops reporting the metric

 @example
 ```ts
 const beforeMs = await pageProcessorTimeMs(session,);
 ```
 */
async function pageProcessorTimeMs(session: CDPSession,): Promise<number> {
  /**
   Browser performance metrics for the page.
   */
  const { metrics, } = await session.send('Performance.getMetrics',);
  /**
   Main-thread task duration metric, present in Chromium builds.
   */
  const metric = metrics.find(function isTaskDuration(
    one: Readonly<{
      name: string;
      value: number;
    }>,
  ): boolean {
    return one.name === PAGE_PROCESSOR_METRIC;
  },);
  if (metric === undefined) throw new MissingPageProcessorTimeError({ metricName: PAGE_PROCESSOR_METRIC, },);
  return metric.value * MILLISECONDS_PER_SECOND;
}

/**
 Takes one turn of one page: opens a fresh context and page, reads the processor time before navigation, waits until
 the page is drawn and, for the built page, its first use is answered, then reads the processor time again and fails if
 anything outside the built files was requested.

 @param browser - browser both pages share

 @param targetUrl - file URL the turn loads

 @param allowedFolders - folders whose built files the turn may read

 @param answerFirstUse - for the built page, fills the first use and waits for its right answer; absent for the control

 @param what - what was timed, in the words the error uses

 @returns milliseconds of page processor time the turn took

 @throws PageRequestedOutsideBuiltFilesError when the page requested anything outside its built files

 @example
 ```ts
 const ms = await pageTurnMs({ browser, targetUrl, allowedFolders, answerFirstUse, what, },);
 ```
 */
async function pageTurnMs({
  browser,
  targetUrl,
  allowedFolders,
  answerFirstUse,
  what,
}: {
  readonly browser: Browser;
  readonly targetUrl: string;
  readonly allowedFolders: readonly string[];
  readonly answerFirstUse?: (page: Page,) => Promise<void>;
  readonly what: string;
},): Promise<number> {
  /**
   Context of this turn, fresh so no cache from an earlier turn hides work.
   */
  const context = await browser.newContext();
  /**
   Scope that closes the context when the turn ends, whether it answered or threw.
   */
  await using contextClosed = closeAtScopeEnd({
    close: function closeContext(): Promise<void> {
      return context.close();
    },
  },);
  /**
   URLs the turn requested outside its built files.
   */
  const urlsRequestedElsewhere: string[] = [];
  /**
   Page of this turn.
   */
  const page = await context.newPage();
  await blockRequestsElsewhere({
    context,
    page,
    allowedFolders,
    urlsRequestedElsewhere,
  },);
  /**
   CDP session of this page, carrying Chromium's own performance counters.
   */
  const session = await context.newCDPSession(page,);
  /**
   Scope that detaches the CDP session when the turn ends.
   */
  await using sessionDetached = closeAtScopeEnd({
    close: function detachSession(): Promise<void> {
      return session.detach();
    },
  },);
  await session.send('Performance.enable',);
  /**
   Main-thread processor time before this navigation starts.
   */
  const startedMs = await pageProcessorTimeMs(session,);
  await page.goto(targetUrl,);
  if (urlsRequestedElsewhere.length > 0) throw new PageRequestedOutsideBuiltFilesError({
    what,
    urls: [...urlsRequestedElsewhere,],
  },);
  await waitForFirstDraw(page,);
  if (answerFirstUse !== undefined) await answerFirstUse(page,);
  /**
   Main-thread processor time once the page has answered, or once the empty control is drawn.
   */
  const endedMs = await pageProcessorTimeMs(session,);
  if (urlsRequestedElsewhere.length > 0) throw new PageRequestedOutsideBuiltFilesError({
    what,
    urls: [...urlsRequestedElsewhere,],
  },);
  return endedMs - startedMs;
}

//endregion Measure

//region Comparison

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
   File URL of the built page, already built on disk.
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
};

/**
 Loads a built page in headless Chromium, times it until its first use is answered against an empty page timed in
 turns with it, and fails when the page takes more than the bound's multiple of the empty page.

 @param what - what is timed, in words that finish "<what> took 3 times an empty page"

 @param browserType - Chromium browser type from `@playwright/test`

 @param pageUrl - file URL of the built page

 @param answerFirstUse - loads the first use and waits for its right answer in the page

 @param mostTimes - most the page may take as a multiple of the empty page

 @param rounds - counted turns of each side before the first verdict

 @returns what was measured, when the bound holds

 @throws PageRequestedOutsideBuiltFilesError when either page requests anything outside its built files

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
}: BuiltPageAgainstEmptyPageRequest,): Promise<TimeAgainstControl> {
  /**
   Path on disk of the built page.
   */
  const builtPagePath = fileURLToPath(pageUrl,);
  /**
   Folder whose files the built page may read.
   */
  const builtFolder = dirname(builtPagePath,);
  /**
   Empty control page's folder, removed when the test scope ends.
   */
  await using emptyFolder = await usingTempDirectory({ prefix: 'empty-page-for-a-speed-test-', },);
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
  /**
   File URL of the empty control page.
   */
  const emptyPageUrl = pathToFileURL(emptyPagePath,)
    .href;
  /**
   Headless Chromium hosting every turn of both sides.
   */
  const server = await browserType.launchServer({ headless: true, },);
  /**
   Scope that closes the browser server after the connected browser disconnects.
   */
  await using serverClosed = closeAtScopeEnd({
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
  await using browserClosed = closeAtScopeEnd({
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
        allowedFolders: [builtFolder,],
        answerFirstUse,
        what,
      },);
    },
    control: async function emptyPageTurn(): Promise<number> {
      return await pageTurnMs({
        browser,
        targetUrl: emptyPageUrl,
        allowedFolders: [emptyFolder.path,],
        what,
      },);
    },
  },);
}

//endregion Comparison
