/**
 Browser coverage for the built player page in light and dark colour schemes
 with reduced motion on and off, plus each error state and the playback
 controls.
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
  test,
  type Page,
} from '@playwright/test';

import {
  MAX_CAST_BYTES,
} from '../dist/final/node/index.mjs';

/**
 Built static site opened straight from disk.
 */
const PAGE_URL = pathToFileURL(
  join(
    process.cwd(),
    'package/terminal-recording/player-page/dist/site/index.html',
  ),
).href;

/**
 Fixed raw URL prefix the page reads repository recordings from.
 */
const RAW_PREFIX = 'https://raw.githubusercontent.com/Aquaticats/Monochromatic/main/';

/**
 Accepted recording path used by the browser cases.
 */
const RECORDING_PATH = 'package/watch-restart/cli/asset/readme/watch.cast';

/**
 Raw URL of the fixture recording.
 */
const RECORDING_URL = `${RAW_PREFIX}${RECORDING_PATH}`;

/**
 Repository URL every error message links back to.
 */
const REPOSITORY_URL = 'https://github.com/Aquaticats/Monochromatic';

/**
 Real recording captured with asciinema 3.2.1, with only its command and env
 header fields cleaned; it ends with an exit event.
 */
const REAL_RECORDING_PATH = join(
  process.cwd(),
  'package/terminal-recording/player-page/src/fixtures/real-recording-by-asciinema-3.2.1.cast',
);

/**
 Cast with events spaced enough to prove no autoplay, pause, seek and speed.
 */
const VALID_CAST = [
  JSON.stringify({
    version: 3,
    term: { cols: 40, rows: 6, },
    timestamp: 0,
  },),
  String.raw`[0.0,"o","first line\r\n"]`,
  String.raw`[0.2,"o","second line\r\n"]`,
  String.raw`[0.8,"o","one-second line\r\n"]`,
  String.raw`[0.5,"o","middle line\r\n"]`,
  String.raw`[0.5,"o","two-second line\r\n"]`,
  String.raw`[2.0,"o","four-second line\r\n"]`,
].join('\n',);

/**
 Colour schemes and reduced-motion settings the page must handle.
 */
const SCHEMES = ['light', 'dark',] as const;

/**
 Background every dark page and terminal has, as the browser reports it.
 */
const PURE_BLACK = 'rgb(0, 0, 0)';

/**
 Player theme the page chooses in each colour scheme.
 */
const PLAYER_THEMES = {
  light: 'modus-operandi',
  dark: 'modus-vivendi',
} as const;

/**
 Reduced-motion preferences the page must handle.
 */
const MOTION_PREFERENCES = ['no-preference', 'reduce',] as const;

/**
 Browser console and page errors collected for one page.
 */
type PageErrors = {
  /**
   Console errors emitted by the page.
   */
  readonly consoleErrors: string[];
  /**
   Uncaught page errors emitted by the page.
   */
  readonly pageErrors: string[];
};

/**
 Records console errors and uncaught errors for one page.
 */
function recordPageErrors(page: Page,): PageErrors {
  const found: PageErrors = { consoleErrors: [], pageErrors: [], };
  page.on('console', (message) => {
    if (message.type() === 'error') {
      found.consoleErrors.push(message.text());
    }
  },);
  page.on('pageerror', (error) => {
    found.pageErrors.push(String(error),);
  },);
  return found;
}

/**
 Records every HTTP request URL a page starts.
 */
function recordRequests(page: Page,): string[] {
  const urls: string[] = [];
  page.on('request', (request) => {
    urls.push(request.url(),);
  },);
  return urls;
}

/**
 Installs an in-page clipboard stand-in that records copied text.
 */
async function installClipboardStandIn(page: Page,): Promise<void> {
  await page.addInitScript(() => {
    Object.defineProperty(
      globalThis.navigator,
      'clipboard',
      {
        configurable: true,
        value: {
          async writeText(text: string,) {
            (globalThis as unknown as { __copiedText?: string; }).__copiedText = text;
          },
        },
      },
    );
  },);
}

/**
 Serves one fixture body for the recording raw URL.
 */
async function serveRecording(page: Page, body: string,): Promise<void> {
  await page.route(`${RAW_PREFIX}**`, async (route) => {
    if (route.request().url() === RECORDING_URL) {
      await route.fulfill({
        status: 200,
        contentType: 'text/plain',
        body,
      },);
      return;
    }
    await route.fulfill({ status: 500, body: 'unexpected raw URL', },);
  },);
}

/**
 Serves an HTTP 404 for the recording raw URL.
 */
async function serveMissingRecording(page: Page,): Promise<void> {
  await page.route(`${RAW_PREFIX}**`, async (route) => {
    await route.fulfill({ status: 404, body: 'not found', },);
  },);
}

/**
 Opens the built page with one recording query.
 */
async function openPage(page: Page, query: string,): Promise<void> {
  await page.goto(`${PAGE_URL}${query}`,);
}

/**
 Reads the terminal text the player currently renders.
 */
async function terminalText(page: Page,): Promise<string> {
  return (await page.locator('pre.ap-term-text',).textContent()) ?? '';
}

/**
 Computes the WCAG contrast ratio between two computed CSS colours.
 */
async function contrastRatio({
  page,
  foregroundSelector,
  backgroundSelector,
}: {
  readonly page: Page;
  readonly foregroundSelector: string;
  readonly backgroundSelector: string;
},): Promise<number> {
  return await page.evaluate(
    ({
      foreground,
      background,
    }: {
      readonly foreground: string;
      readonly background: string;
    },) => {
      /**
       Parses one rgb() or rgba() colour into its three channels.
       */
      const parse = (value: string,): number[] => {
        const numbers: number[] = [];
        const state = { digits: [] as string[], };
        for (const character of value) {
          if (((character >= '0') && (character <= '9')) || (character === '.')) {
            state.digits.push(character,);
            continue;
          }
          if (state.digits.length > 0) {
            numbers.push(
              Number(state.digits.join(''),),
            );
            state.digits = [];
          }
        }
        if (state.digits.length > 0) {
          numbers.push(
            Number(state.digits.join(''),),
          );
        }
        return numbers.slice(0, 3,);
      };
      /**
       Relative luminance of one parsed colour.
       */
      const luminance = (channels: readonly number[],): number => {
        const linear = channels.map((channel) => {
          const ratio = channel / 255;
          return ratio <= 0.04045 ? ratio / 12.92 : ((ratio + 0.055) / 1.055) ** 2.4;
        },);
        return (0.2126 * (linear[0] ?? 0)) + (0.7152 * (linear[1] ?? 0)) + (0.0722 * (linear[2] ?? 0));
      };
      const foregroundElement = document.querySelector<HTMLElement>(foreground);
      const backgroundElement = document.querySelector<HTMLElement>(background);
      if ((foregroundElement === null) || (backgroundElement === null)) {
        throw new Error('A contrast selector matched no element.',);
      }
      const foregroundStyle = getComputedStyle(foregroundElement,);
      const backgroundStyle = getComputedStyle(backgroundElement,);
      const foregroundLuminance = luminance(
        parse(foregroundStyle.color || foregroundStyle.getPropertyValue('--term-color-foreground'),),
      );
      const backgroundLuminance = luminance(
        parse(
          backgroundStyle.backgroundColor
            || backgroundStyle.getPropertyValue('--term-color-background'),
        ),
      );
      return (Math.max(foregroundLuminance, backgroundLuminance) + 0.05)
        / (Math.min(foregroundLuminance, backgroundLuminance) + 0.05);
    },
    {
      foreground: foregroundSelector,
      background: backgroundSelector,
    },
  );
}

/**
 Presses Tab until the terminal text element holds keyboard focus.
 */
async function focusTerminalWithKeyboard(page: Page,): Promise<void> {
  await page.locator('h1',).click();
  await page.keyboard.press('Tab',);
  const focused = await page.evaluate(() => {
    const active = document.activeElement;
    return (active instanceof HTMLElement)
      && active.matches('pre.ap-term-text');
  },);
  expect(focused,).toBe(true,);
}

/**
 Shared checks for one normal page in a colour scheme and motion preference.
 */
async function checkNormalPage({
  page,
  colorScheme,
}: {
  readonly page: Page;
  readonly colorScheme: 'light' | 'dark';
},): Promise<void> {
  await installClipboardStandIn(page,);
  await serveRecording(page, VALID_CAST,);
  const errors = recordPageErrors(page,);
  const requests = recordRequests(page,);
  const themeClass = `asciinema-player-theme-${PLAYER_THEMES[colorScheme]}`;

  await openPage(page, `?recording=${RECORDING_PATH}`,);
  await expect(page.locator('#start',),).toBeEnabled();
  await expect(page.locator('#error-panel',),).toBeHidden();
  const playerClass = await page.locator('.ap-player',).getAttribute('class');
  expect(playerClass,).toContain(themeClass,);

  await page.waitForTimeout(800,);
  expect(await terminalText(page,),).not.toContain('second line',);
  await expect(page.locator('#start',),).toHaveText('Play recording',);
  await expect(page.locator('.ap-playback-button',),).toHaveAttribute('aria-label', 'Play',);

  const bodyContrast = await contrastRatio({
    page,
    foregroundSelector: 'body',
    backgroundSelector: 'body',
  },);
  const terminalContrast = await contrastRatio({
    page,
    foregroundSelector: 'pre.ap-term-text',
    backgroundSelector: '.ap-player',
  },);
  expect(bodyContrast,).toBeGreaterThanOrEqual(4.5,);
  expect(terminalContrast,).toBeGreaterThanOrEqual(4.5,);
  if (colorScheme === 'dark') {
    await expect(page.locator('body',),).toHaveCSS('background-color', PURE_BLACK,);
    await expect(page.locator('.ap-player',),).toHaveCSS('background-color', PURE_BLACK,);
  }

  await page.locator('#start',).click();
  await expect(page.locator('pre.ap-term-text',),).toContainText('second line',);
  await expect(page.locator('#start',),).toHaveText('Pause recording',);
  await page.locator('.ap-playback-button',).click();
  await expect(page.locator('#start',),).toHaveText('Play recording',);
  await page.waitForTimeout(900,);
  expect(await terminalText(page,),).not.toContain('one-second line',);

  await focusTerminalWithKeyboard(page,);
  // The controls fade in over the player's own transition, so the opacity is waited for, not read once.
  await expect(page.locator('.ap-control-bar',),).toHaveCSS('opacity', '1',);
  const focusOutline = await page.evaluate(() => {
    const pre = document.querySelector<HTMLElement>('pre.ap-term-text');
    return pre === null ? '' : getComputedStyle(pre,).outlineStyle;
  },);
  expect(focusOutline,).toBe('solid',);

  await page.keyboard.press('5',);
  await expect(page.locator('.ap-time-elapsed',),).not.toHaveText('00:00',);
  await expect(page.locator('pre.ap-term-text',),).toContainText('middle line',);

  await page.locator('#copy',).click();
  await expect(page.locator('#copy-status',),).toContainText('Copied',);
  const copied = await page.evaluate(() => 
    (globalThis as unknown as { __copiedText?: string; }).__copiedText ?? ''
    ,);
  expect(copied,).toContain('first line',);

  await expect(page.locator('#keyboard-shortcuts',),).toBeVisible();
  await expect(page.locator('#keyboard-shortcuts',),).toContainText('Space',);

  expect(errors.pageErrors,).toStrictEqual([],);
  expect(errors.consoleErrors,).toStrictEqual([],);
  expect(requests.filter((url) => url.includes('asciinema.org',)),).toStrictEqual([],);
  expect(requests.filter((url) => url.startsWith('https://',)),).toStrictEqual([RECORDING_URL,],);
}

test.describe(
  'light and dark schemes with reduced motion on and off',
  () => {
    for (const colorScheme of SCHEMES) {
      for (const reducedMotion of MOTION_PREFERENCES) {
        test.describe(
          `${colorScheme} scheme, reduced motion ${reducedMotion}`,
          () => {
            test.use({ colorScheme, reducedMotion, },);

            test('never autoplays and offers pause, seek, speed and copy', async ({ page, },) => {
              await checkNormalPage({ page, colorScheme, },);
            },);
          },
        );
      }
    }
  },
);

for (const colorScheme of SCHEMES) {
  test.describe(
    `${colorScheme} terminal palette`,
    () => {
      test.use({ colorScheme, },);

      test('keeps text printed in ANSI white readable', async ({ page, },) => {
        await serveRecording(page, [
          JSON.stringify({
            version: 3,
            term: { cols: 40, rows: 6, },
            timestamp: 0,
          },),
          String.raw`[0.0,"o","\u001b[37mwhite text\u001b[0m\r\n"]`,
          String.raw`[0.2,"o","end of recording\r\n"]`,
        ].join('\n',),);
        await openPage(page, `?recording=${RECORDING_PATH}`,);
        await page.locator('#start',).click();
        await expect(page.locator('pre.ap-term-text',),).toContainText('end of recording',);
        expect(
          await contrastRatio({
            page,
            foregroundSelector: 'pre.ap-term-text .ap-row span[style*="color"]',
            backgroundSelector: '.ap-player',
          },),
        )
          .toBeGreaterThanOrEqual(4.5,);
      },);
    },
  );
}

test('changes playback speed by rebuilding the player', async ({ page, },) => {
  await serveRecording(page, VALID_CAST,);
  await openPage(page, `?recording=${RECORDING_PATH}`,);
  await expect(page.locator('#start',),).toBeEnabled();
  await page.locator('button[data-speed="2"]',).click();
  await expect(page.locator('button[data-speed="2"]',),).toHaveAttribute('aria-pressed', 'true',);
  await page.locator('#start',).click();
  await expect(page.locator('pre.ap-term-text',),).toContainText('four-second line', {
    timeout: 3_500,
  },);
},);

test('plays the real asciinema 3.2.1 recording to the end', async ({ page, },) => {
  const realRecording = await readFile(REAL_RECORDING_PATH, 'utf8',);
  const errors = recordPageErrors(page,);
  await serveRecording(page, realRecording,);
  await openPage(page, `?recording=${RECORDING_PATH}`,);
  await expect(page.locator('#start',),).toBeEnabled();
  await expect(page.locator('#error-panel',),).toBeHidden();
  await page.locator('button[data-speed="2"]',).click();
  await page.locator('#start',).click();
  await expect(page.locator('pre.ap-term-text',),).toContainText('Usage:', {
    timeout: 8_000,
  },);
  await expect(page.locator('#status',),).toHaveText('Recording ended.', {
    timeout: 8_000,
  },);
  await expect(page.locator('#start',),).toHaveText('Play recording',);
  expect(errors.pageErrors,).toStrictEqual([],);
  expect(errors.consoleErrors,).toStrictEqual([],);
},);

test('shows a missing-recording message and repository link when no query is given', async ({
  page,
},) => {
  const errors = recordPageErrors(page,);
  const requests = recordRequests(page,);
  await openPage(page, '',);
  await expect(page.locator('#error-panel',),).toBeVisible();
  await expect(page.locator('#error-message',),).toContainText('No recording was named',);
  await expect(page.locator('#error-panel a',),).toHaveAttribute('href', REPOSITORY_URL,);
  await expect(page.locator('#start',),).toBeDisabled();
  expect(requests.filter((url) => url.startsWith('https://',)),).toStrictEqual([],);
  expect(errors.pageErrors,).toStrictEqual([],);
},);

test('refuses an encoded separator before any request', async ({ page, },) => {
  const errors = recordPageErrors(page,);
  const requests = recordRequests(page,);
  await openPage(
    page,
    '?recording=package%2Fwatch-restart%2Fcli%2Fasset%2Freadme%2Fwatch.cast',
  );
  await expect(page.locator('#error-panel',),).toBeVisible();
  await expect(page.locator('#error-message',),).toContainText('percent escapes',);
  await expect(page.locator('#error-panel a',),).toHaveAttribute('href', REPOSITORY_URL,);
  await expect(page.locator('#start',),).toBeDisabled();
  expect(requests.filter((url) => url.startsWith('https://',)),).toStrictEqual([],);
  expect(errors.pageErrors,).toStrictEqual([],);
},);

test('refuses a scheme path and links back to the repository', async ({ page, },) => {
  const errors = recordPageErrors(page,);
  const requests = recordRequests(page,);
  await openPage(page, '?recording=https://evil.example/watch.cast',);
  await expect(page.locator('#error-panel',),).toBeVisible();
  await expect(page.locator('#error-message',),).toContainText('https://evil.example/watch.cast',);
  await expect(page.locator('#error-message',),).toContainText('cannot be loaded',);
  await expect(page.locator('#error-panel a',),).toHaveAttribute('href', REPOSITORY_URL,);
  expect(requests.filter((url) => url.startsWith('https://',)),).toStrictEqual([],);
  expect(errors.pageErrors,).toStrictEqual([],);
},);

test('shows a missing-file message for a 404 response', async ({ page, },) => {
  const errors = recordPageErrors(page,);
  await serveMissingRecording(page,);
  await openPage(page, `?recording=${RECORDING_PATH}`,);
  await expect(page.locator('#error-panel',),).toBeVisible();
  await expect(page.locator('#error-message',),).toContainText('missing',);
  await expect(page.locator('#error-message',),).toContainText(RECORDING_PATH,);
  await expect(page.locator('#error-panel a',),).toHaveAttribute('href', REPOSITORY_URL,);
  await expect(page.locator('#start',),).toBeDisabled();
  expect(errors.pageErrors,).toStrictEqual([],);
},);

test('shows a malformed message for an invalid cast before the player opens it', async ({
  page,
},) => {
  const errors = recordPageErrors(page,);
  await serveRecording(
    page,
    '{"version":3,"term":{"cols":80,"rows":24}}\nnot json\n',
  );
  await openPage(page, `?recording=${RECORDING_PATH}`,);
  await expect(page.locator('#error-panel',),).toBeVisible();
  await expect(page.locator('#error-message',),).toContainText('malformed',);
  await expect(page.locator('#error-message',),).toContainText('not valid JSON',);
  await expect(page.locator('#error-panel a',),).toHaveAttribute('href', REPOSITORY_URL,);
  await expect(page.locator('#player .ap-wrapper',),).toHaveCount(0,);
  expect(errors.pageErrors,).toStrictEqual([],);
},);

test('shows a too-large message for an oversized cast', async ({ page, },) => {
  const errors = recordPageErrors(page,);
  await serveRecording(
    page,
    `${JSON.stringify({ version: 3, term: { cols: 80, rows: 24, }, },)}\n${
      JSON.stringify([0, 'o', 'x'.repeat(MAX_CAST_BYTES + 1,),],)
    }\n`,
  );
  await openPage(page, `?recording=${RECORDING_PATH}`,);
  await expect(page.locator('#error-panel',),).toBeVisible();
  await expect(page.locator('#error-message',),).toContainText('too large',);
  await expect(page.locator('#error-message',),).toContainText('byte limit',);
  await expect(page.locator('#error-panel a',),).toHaveAttribute('href', REPOSITORY_URL,);
  await expect(page.locator('#start',),).toBeDisabled();
  expect(errors.pageErrors,).toStrictEqual([],);
},);
