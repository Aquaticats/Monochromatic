/**
 One turn of one page for the page speed comparison: opens a fresh context and page, reads Chromium's main-thread
 processor time before navigation, waits until the page is drawn and, for the built page, its first use is answered,
 then reads the processor time again and fails if anything outside the built files was requested.

 @module
 */

import type {
  Browser,
  CDPSession,
  Page,
} from '@playwright/test';
import {
  blockRequestsOutsideABuiltPage,
  PageRequestedOutsideBuiltFilesError,
} from './block-requests-outside-a-built-page.ts';
import { closeAResourceAtScopeEnd, } from './close-a-resource-at-scope-end.ts';
import type { RequestPrefixServedFromFolder, } from './serve-page-requests-from-folders.ts';
import { waitForAPageToDraw, } from './wait-for-a-page-to-draw.ts';

//region Constants

/**
 CDP metric carrying the page main thread's processor time in seconds.
 */
const PAGE_PROCESSOR_METRIC = 'TaskDuration';

/**
 Milliseconds in a second, since CDP reports durations in seconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

//region Errors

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

//region Measuring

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

 @param allowedOrigins - origins of loopback servers the turn may request

 @param answerFirstUse - for the built page, fills the first use and waits for its right answer; absent for the control

 @param what - what was timed, in the words the error uses

 @param servedFolders - remote URL prefixes whose requests a local folder answers instead of the network

 @returns milliseconds of page processor time the turn took

 @throws PageRequestedOutsideBuiltFilesError when the page requested anything outside its built files

 @example
 ```ts
 const ms = await pageTurnMs({ browser, targetUrl, allowedFolders, allowedOrigins, answerFirstUse, what, servedFolders, },);
 ```
 */
export async function pageTurnMs({
  browser,
  targetUrl,
  allowedFolders,
  allowedOrigins = [],
  answerFirstUse,
  what,
  servedFolders,
}: {
  readonly browser: Browser;
  readonly targetUrl: string;
  readonly allowedFolders: readonly string[];
  readonly allowedOrigins?: readonly string[];
  readonly answerFirstUse?: (page: Page,) => Promise<void>;
  readonly what: string;
  readonly servedFolders: readonly RequestPrefixServedFromFolder[];
},): Promise<number> {
  /**
   Context of this turn, fresh so no cache from an earlier turn hides work.
   */
  const context = await browser.newContext();
  /**
   Scope that closes the context when the turn ends, whether it answered or threw.
   */
  await using contextClosed = closeAResourceAtScopeEnd({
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
  await blockRequestsOutsideABuiltPage({
    context,
    page,
    allowedFolders,
    allowedOrigins,
    urlsRequestedElsewhere,
    servedFolders,
  },);
  /**
   CDP session of this page, carrying Chromium's own performance counters.
   */
  const session = await context.newCDPSession(page,);
  /**
   Scope that detaches the CDP session when the turn ends.
   */
  await using sessionDetached = closeAResourceAtScopeEnd({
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
  await waitForAPageToDraw(page,);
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

//endregion Measuring
