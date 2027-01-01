/**
 E2e tests for `onLoadRedirectingTo`.
 
 The match path navigates to `test/fixture/redirect-target.html` so
 `page.waitForURL` can confirm `location.replace` fired with the anchor's href.
 
 @module
 */
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  expect,
  test,
  type Page,
} from '@playwright/test';

import { loadHarness, } from './test-setup.ts';

/** Absolute file URL of the redirect target used by the match-path test. */
const TARGET_URL = pathToFileURL(
  join(import.meta.dirname, '..', 'test', 'fixture', 'redirect-target.html',),
)
  .href;

/**
 Calls `onLoadRedirectingTo` with an optional anchor markup and counts the
 timer callbacks it schedules, so a no-op is observable without a fixed sleep.
 
 @param options - Browser page and anchor HTML to insert, or null for no anchor
 
 @returns Number of timer callbacks the helper scheduled
 */
async function scheduledRedirectCount(
  {
    page,
    anchorHtml,
  }: {
    readonly anchorHtml: string;
    readonly page: Page;
  },
): Promise<number> {
  return page.evaluate(function countScheduledRedirects(anchorMarkup,) {
    /**
     Timer handlers recorded while `setTimeout` is intercepted.
     */
    const scheduled: TimerHandler[] = [];
    /**
     Real `setTimeout`, restored before returning to the test.
     */
    const originalSetTimeout = globalThis.setTimeout;
    Reflect.set(
      globalThis,
      'setTimeout',
      function captureSetTimeout(handler: TimerHandler,) {
        scheduled.push(handler,);
        return 0;
      },
    );
    if (anchorMarkup !== '')
      document.body.insertAdjacentHTML('beforeend', anchorMarkup,);
    globalThis.domCore.onLoadRedirectingTo(20,);
    Reflect.set(globalThis, 'setTimeout', originalSetTimeout,);
    return scheduled.length;
  }, anchorHtml,);
}

test.describe('onLoadRedirectingTo', () => {
  test('is a no-op when no a.redirectingTo element exists', async ({ page, },) => {
    await loadHarness({ page, },);

    const urlBefore = page.url();
    const scheduled = await scheduledRedirectCount({ page, anchorHtml: '', },);

    expect(scheduled,).toBe(0,);
    expect(page.url(),).toBe(urlBefore,);
  });

  test('is a no-op when the anchor has no href attribute', async ({ page, },) => {
    await loadHarness({ page, },);

    const urlBefore = page.url();
    const scheduled = await scheduledRedirectCount({
      page,
      anchorHtml: '<a class="redirectingTo">later</a>',
    },);

    expect(scheduled,).toBe(0,);
    expect(page.url(),).toBe(urlBefore,);
  });

  test('is a no-op when the anchor href attribute is empty', async ({ page, },) => {
    await loadHarness({ page, },);

    const urlBefore = page.url();
    const scheduled = await scheduledRedirectCount({
      page,
      anchorHtml: '<a class="redirectingTo" href="">later</a>',
    },);

    expect(scheduled,).toBe(0,);
    expect(page.url(),).toBe(urlBefore,);
  });

  test('replaces location with the anchor href after the delay', async ({ page, },) => {
    await loadHarness({ page, },);

    await page.evaluate(function seedAnchorAndCall(targetUrl,) {
      const anchor = document.createElement('a',);
      anchor.className = 'redirectingTo';
      anchor.href = targetUrl;
      anchor.textContent = 'redirecting';
      document.body.append(anchor,);
      globalThis.domCore.onLoadRedirectingTo(20,);
    }, TARGET_URL,);

    await page.waitForURL(TARGET_URL,);
    const marker = await page.locator('#marker',).textContent();
    expect(marker,).toBe('redirect-target-reached',);
  });
});
