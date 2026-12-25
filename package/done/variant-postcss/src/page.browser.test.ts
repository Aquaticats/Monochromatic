/**
 Browser coverage for the PostCSS variant as a person uses it: the built client bundles, served by the
 variant's own server against a disposable database.

 The variant differs from `../app` in how its styles are authored: PostCSS `@apply` mixins, expanded
 into the page stylesheet at build time and into each shadow tree when the page runs. The layout and
 touch target checks read what those mixins are meant to produce in a real engine.

 Build the package first; the server serves `dist/client/`.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  join,
} from 'node:path';
import process from 'node:process';

import {
  expect,
  type Locator,
  type Page,
  test as base,
  type TestInfo,
} from '@playwright/test';
import {
  addressPrintedAfter,
} from '@monochromatic-dev/test-harness-core/ts/started-server-address-fixture-for-tests.ts';
import {
  textContrastAgainstItsBackground,
} from '@monochromatic-dev/test-harness-core/ts/text-contrast-fixture-for-browser-tests.ts';

//region Constants

/**
 Package folder the server runs in; Playwright's working folder is the repository root.
 */
const APP_DIR = join(process.cwd(), 'package', 'done', 'variant-postcss',);

/**
 Loopback address that refuses at once, so title autofill fails without an inference server.
 */
const UNREACHABLE_COMPLETIONS_URL = 'http://127.0.0.1:9/v1/chat/completions';

/**
 Longest one server may live, so a test that never tears it down leaves no process behind.
 */
const SERVER_LIFETIME_MS = 120_000;

/**
 Lowest WCAG 2 AA contrast ratio for text of normal size.
 */
const READABLE_RATIO = 4.5;

/**
 Smallest touch target in CSS pixels: `--min-touch-target` in `client/mixins.css` is three rem.
 */
const TOUCH_TARGET_PIXELS = 48;

/**
 Viewport of a phone, narrower than the breakpoint at which the sidebar stays on screen.
 */
const PHONE_VIEWPORT = { width: 390, height: 844, };

//endregion Constants

//region Server and page fixtures

const test = base.extend<{
  readonly address: string;
  readonly nothingWentWrong: undefined;
}>({
  address: async ({}, use, testInfo,) => {
    const server = spawn(
      process.execPath,
      ['src/server.ts', '--port=0', `--db=${testInfo.outputPath('done.db',)}`,],
      {
        cwd: APP_DIR,
        env: { ...process.env, CHAT_COMPLETIONS_URL: UNREACHABLE_COMPLETIONS_URL, },
        stdio: ['ignore', 'pipe', 'pipe',],
        timeout: SERVER_LIFETIME_MS,
      },
    );
    const errorOutput: string[] = [];
    server.stderr.on('data', (chunk,) => {
      errorOutput.push(String(chunk,),);
    },);
    const exited = once(server, 'exit',);
    await using stopped = {
      async [Symbol.asyncDispose](): Promise<void> {
        server.kill('SIGKILL',);
        await exited;
        // The unreachable inference address is logged on every title; show the log only for a failure.
        if (testInfo.status !== testInfo.expectedStatus)
          await testInfo.attach('server-errors', { body: errorOutput.join('',), contentType: 'text/plain', },);
      },
    };
    const { port, } = await addressPrintedAfter({ output: server.stdout, words: 'Listening on ', },);
    await use(`http://127.0.0.1:${port}`,);
  },
  nothingWentWrong: [async ({ page, }, use,) => {
    const trouble: string[] = [];
    page.on('console', (message,) => {
      if (message.type() === 'error')
        trouble.push(`console: ${message.text()}`,);
    },);
    page.on('pageerror', (error,) => {
      trouble.push(`uncaught: ${String(error,)}`,);
    },);
    page.on('response', (response,) => {
      if (!response.ok())
        trouble.push(`status ${String(response.status(),)}: ${response.url()}`,);
    },);
    await page.route('**/*', async (route,) => {
      const { hostname, href, } = new URL(route.request().url(),);
      if (hostname === '127.0.0.1') {
        await route.continue();
        return;
      }
      trouble.push(`left this machine: ${href}`,);
      await route.abort();
    },);
    await use(undefined,);
    expect(trouble,).toEqual([],);
  }, { auto: true, },],
},);

//endregion Server and page fixtures

/**
 Time one case may take, browser and server start included. At a load average near 110 on 30 processors,
 with disk reads stalling every task a third of the time, the first case of a Firefox or WebKit worker took
 13 to 21 seconds, and in one run WebKit passed Playwright's 30 seconds before it had a page.
 */
const CASE_TIMEOUT_MS = 90_000;

test.describe.configure({ timeout: CASE_TIMEOUT_MS, },);

//region Page helpers

/**
 Clicks a control that loads a page and waits for that load.
 */
async function clickAndLoad(page: Page, control: Locator,): Promise<void> {
  await Promise.all([page.waitForEvent('load',), control.click(),],);
}

/**
 Types a title and waits for the suggestions it asks the server for.

 A person who leaves the page while that request is in flight cuts it off, and WebKit logs the
 cut-off request as an error, so the next step waits for the answer.
 */
async function fillTitle(page: Page, title: string,): Promise<void> {
  const suggested = page.waitForResponse('**/api/ai/autofill',);
  await page.getByLabel('Task title',).fill(title,);
  await (await suggested).finished();
}

/**
 Adds one task through the floating button and its dialog, the way a person does.
 */
async function addTask(page: Page, title: string,): Promise<void> {
  await page.getByRole('button', { name: 'Add task', },).click();
  await fillTitle(page, title,);
  await clickAndLoad(page, page.getByRole('button', { name: 'Create', },),);
}

/**
 Keeps a picture of what a person sees, beside the test's other output.
 */
async function picture(page: Page, testInfo: TestInfo, name: string,): Promise<void> {
  await testInfo.attach(
    name,
    {
      body: await page.screenshot({ animations: 'disabled', path: testInfo.outputPath(`${name}.png`,), },),
      contentType: 'image/png',
    },
  );
}

/**
 Expects an element to be at least as large as a finger needs.
 */
async function expectTouchTarget(control: Locator,): Promise<void> {
  const box = await control.boundingBox();
  expect(box?.width,).toBeGreaterThanOrEqual(TOUCH_TARGET_PIXELS,);
  expect(box?.height,).toBeGreaterThanOrEqual(TOUCH_TARGET_PIXELS,);
}

//endregion Page helpers

//region Cases

for (const colorScheme of ['light', 'dark',] as const) {
  test.describe(`in the ${colorScheme} scheme`, () => {
    test.use({ colorScheme, },);

    test('the inbox, the new task dialog and the task page are readable', async ({ page, address, }, testInfo,) => {
      await page.goto(address,);
      await page.getByRole('button', { name: 'Add task', },).click();
      await expect(page.getByLabel('Task title',),).toBeFocused();
      const create = await page.getByRole('button', { name: 'Create', },)
        .evaluate(textContrastAgainstItsBackground,);
      expect(create.ratio,).toBeGreaterThanOrEqual(READABLE_RATIO,);
      await picture(page, testInfo, `new-task-${colorScheme}`,);
      await page.reload();

      const title = 'Buy oat milk';
      await addTask(page, title,);
      const card = page.locator('task-card',).first();
      const inboxTexts = [
        page.getByRole('heading', { name: 'Inbox', },),
        page.getByRole('link', { name: 'In Progress', },),
        page.locator('section-heading',).first().getByText('Suggested',),
        card.getByRole('button', { name: title, exact: true, },),
        card.getByText('tracked: 0:00:00',),
      ];
      await Promise.all(inboxTexts.map(async (text,) => {
        await expect(text,).toBeVisible();
        const contrast = await text.evaluate(textContrastAgainstItsBackground,);
        expect(contrast.ratio,).toBeGreaterThanOrEqual(READABLE_RATIO,);
        expect(contrast.backgroundIsDarker,).toBe(colorScheme === 'dark',);
      },),);
      await picture(page, testInfo, `inbox-${colorScheme}`,);

      await clickAndLoad(page, card.getByRole('button', { name: title, exact: true, },),);
      await Promise.all([
        page.getByLabel('Task title',),
        page.getByRole('button', { name: 'Start', },),
        page.getByRole('button', { name: 'Complete', exact: true, },),
      ].map(async (control,) => {
        const contrast = await control.evaluate(textContrastAgainstItsBackground,);
        expect(contrast.ratio,).toBeGreaterThanOrEqual(READABLE_RATIO,);
      },),);
      await picture(page, testInfo, `task-${colorScheme}`,);
    },);
  },);
}

test('a wide screen keeps the sidebar and the top bar, with room for a finger on the search link', async ({ page, address, },) => {
  await page.goto(address,);
  await expect(page.getByRole('link', { name: 'Inbox', },),).toBeVisible();
  await expect(page.getByRole('button', { name: 'Open menu', },),).toBeHidden();
  await expect(page.locator('top-nav',),).toHaveCSS('position', 'sticky',);
  await expectTouchTarget(page.getByRole('link', { name: 'Search', },),);
},);

test.describe('on a phone', () => {
  test.use({ viewport: PHONE_VIEWPORT, },);

  test('the menu button opens the drawer, which closes by its button, a tap beside it and a link', async ({ page, address, }, testInfo,) => {
    await page.goto(address,);
    const menu = page.getByRole('button', { name: 'Open menu', },);
    const close = page.getByRole('button', { name: 'Close menu', },);
    const inProgress = page.getByRole('link', { name: 'In Progress', },);
    await expect(inProgress,).toBeHidden();
    await expectTouchTarget(menu,);

    await menu.click();
    await expect(inProgress,).toBeVisible();
    await expectTouchTarget(close,);
    await picture(page, testInfo, 'drawer-phone',);
    await close.click();
    await expect(inProgress,).toBeHidden();

    await menu.focus();
    await page.keyboard.press('Enter',);
    await expect(inProgress,).toBeVisible();
    await page.mouse.click(PHONE_VIEWPORT.width - 1, PHONE_VIEWPORT.height / 2,);
    await expect(inProgress,).toBeHidden();

    await menu.click();
    await clickAndLoad(page, inProgress,);
    await expect(page.getByText('No active timers.',),).toBeVisible();
  },);
},);

test('a task is added, opened with the keyboard, saved, timed and completed', async ({ page, address, },) => {
  await page.goto(address,);
  const title = 'Call the dentist';
  const renamed = 'Book the dentist';
  await addTask(page, title,);
  await page.reload();

  await page.locator('task-card',).first().getByRole('button', { name: title, exact: true, },).focus();
  await Promise.all([page.waitForEvent('load',), page.keyboard.press('Enter',),],);
  await expect(page.getByLabel('Task title',),).toHaveValue(title,);

  await page.getByLabel('Task description',).fill('A morning slot',);
  await fillTitle(page, renamed,);
  await clickAndLoad(page, page.getByRole('button', { name: 'Save', },),);
  await expect(page.getByLabel('Task title',),).toHaveValue(renamed,);
  await expect(page.getByLabel('Task description',),).toHaveValue('A morning slot',);

  const start = page.getByRole('button', { name: 'Start', },);
  const stop = page.getByRole('button', { name: 'Stop', },);
  await expect(stop,).toBeDisabled();
  await clickAndLoad(page, start,);
  await expect(start,).toBeDisabled();
  await clickAndLoad(page, stop,);
  await expect(start,).toBeEnabled();

  await page.goto(address,);
  const card = page.locator('task-card',).first();
  await expect(card.getByRole('button', { name: renamed, exact: true, },),).toBeVisible();
  await clickAndLoad(page, card.getByRole('button', { name: 'Complete task', },),);
  await expect(page.getByRole('button', { name: renamed, exact: true, },),).toHaveCount(0,);
},);

test('the search link finds a task by its title and says when nothing matches', async ({ page, address, },) => {
  await page.goto(address,);
  const title = 'Sow the alfalfa';
  await addTask(page, title,);
  await clickAndLoad(page, page.getByRole('link', { name: 'Search', },),);
  const search = page.getByLabel('Search titles and tags',);
  await search.fill('alfalfa',);
  await expect(page.getByRole('button', { name: title, exact: true, },),).toBeVisible();
  await search.fill('turnip',);
  await expect(page.getByText('No matching tasks.',),).toBeVisible();
},);

//endregion Cases
