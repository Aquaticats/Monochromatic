/**
 Browser coverage for the reader as a person uses it: the server run as `node src/index.ts` with its built
 client bundle, reading a feed from a stand-in server on this machine.

 Two things about the reader shape the fixture.
 It keeps its list of dismissed stories beside its own source, so each case runs a disposable copy of
 the package and touches nobody's list.
 It accepts only feed addresses with a domain name, so the stand-in is the server's HTTP proxy and the
 feed is named under `.test`, which resolves nowhere.

 Build the package first; the server serves `dist/client/client.js`.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  cp,
  readFile,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type Server,
} from 'node:http';
import type {
  AddressInfo,
} from 'node:net';
import {
  join,
} from 'node:path';
import process from 'node:process';

import {
  expect,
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
 Package folder that is copied; Playwright's working folder is the repository root.
 */
const APP_DIR = join(process.cwd(), 'package', 'rss', 'app',);

/**
 Address of the stand-in feed. Only the stand-in proxy answers it.
 */
const FEED_URL = 'http://feeds.example.test/news.xml';

/**
 Title and description of the stand-in feed.
 */
const FEED = { title: 'Stand-in News', description: 'A local feed', };

/**
 Stories the stand-in feed holds, newest first; enough that the page scrolls.
 */
const STORY_NUMBERS = [1, 2, 3, 4, 5, 6,];

/**
 Publication moment just after the newest story's.
 */
const NEWEST_PUBLICATION = Date.parse('2026-01-20T00:00:00Z',);

/**
 Milliseconds between two stories: one day.
 */
const DAY_MS = 86_400_000;

/**
 Markup of a story that tries to run a script two ways.
 */
const SCRIPTING_BODY = '<p>Kept as written.</p>'
  + '<script>document.querySelector("p").textContent = "a script ran"</script>'
  + '<img src="missing" alt="" onerror="document.querySelector(\'p\').textContent = \'a handler ran\'">';

/**
 Longest one server may live, so a test that never tears it down leaves no process behind.
 */
const SERVER_LIFETIME_MS = 120_000;

/**
 Lowest WCAG 2 AA contrast ratio for text of normal size.
 */
const READABLE_RATIO = 4.5;

//endregion Constants

//region Stand-in feed

/**
 Address of one stand-in story.
 */
function storyUrl(story: number,): string {
  return `https://news.example.test/story-${String(story,)}`;
}

/**
 RSS document of the stand-in feed.

 @param bodies - markup of a story that differs from its default one-line body, by story number
 */
function feedDocument(bodies: Readonly<Record<number, string>>,): string {
  const items = STORY_NUMBERS.map((story,) => {
    // A lower story number is a later day.
    const published = new Date(NEWEST_PUBLICATION - (story * DAY_MS),).toUTCString();
    const body = bodies[story] ?? `<p>Body of story ${String(story,)}.</p>`;
    return `<item><title>Story ${String(story,)}</title><link>${storyUrl(story,)}</link>`
      + `<pubDate>${published}</pubDate><description><![CDATA[${body}]]></description></item>`;
  },);
  return `<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel><title>${FEED.title}</title>`
    + `<link>https://news.example.test/</link><description>${FEED.description}</description>`
    + `${items.join('',)}</channel></rss>`;
}

/**
 Starts a server on a loopback port of the operating system's choosing.
 */
async function listening(server: Server,): Promise<number> {
  server.listen(0, '127.0.0.1',);
  await once(server, 'listening',);
  return (server.address() as AddressInfo).port;
}

/**
 Closes a server and whatever still hangs on it.
 */
async function closed(server: Server,): Promise<void> {
  const done = once(server, 'close',);
  server.close();
  server.closeAllConnections();
  await done;
}

//endregion Stand-in feed

//region Fixtures

/**
 One running reader, the feed requests it made and the folder it keeps its dismissed stories in.
 */
type Reader = {
  readonly address: string;
  readonly askedFeeds: readonly string[];
  readonly dismissedFile: string;
};

const test = base.extend<{
  readonly bodies: Readonly<Record<number, string>>;
  readonly reader: Reader;
  readonly trouble: string[];
}>({
  bodies: [{}, { option: true, },],
  reader: async ({ bodies, }, use, testInfo,) => {
    const askedFeeds: string[] = [];
    const feeds = createServer((request, response,) => {
      askedFeeds.push(request.url ?? '',);
      response.writeHead(200, { 'content-type': 'application/rss+xml', },);
      response.end(feedDocument(bodies,),);
    },);
    // A proxy client may ask for a tunnel first; the tunnel ends in this same server.
    feeds.on('connect', (_request, socket,) => {
      socket.write('HTTP/1.1 200 Connection Established\r\n\r\n',);
      feeds.emit('connection', socket,);
    },);
    const proxy = `http://127.0.0.1:${String(await listening(feeds,),)}`;

    const copy = testInfo.outputPath('app',);
    await cp(join(APP_DIR, 'src',), join(copy, 'src',), {
      recursive: true,
      // A copied unit test would be found and run by a later run of the unit tests.
      filter: (source,) => !source.endsWith('.test.ts',),
    },);
    await cp(join(APP_DIR, 'dist', 'client',), join(copy, 'dist', 'client',), { recursive: true, },);
    await cp(join(APP_DIR, 'package.json',), join(copy, 'package.json',),);
    await symlink(join(APP_DIR, 'node_modules',), join(copy, 'node_modules',),);
    await writeFile(
      join(copy, 'feeds.opml',),
      '<?xml version="1.0" encoding="UTF-8"?><opml version="2.0"><head><title>Stand-in</title></head><body>'
        + `<outline text="${FEED.title}" type="rss" xmlUrl="${FEED_URL}"/></body></opml>`,
    );

    // The reader takes no port of the system's choosing, so one is found for it.
    const probe = createServer();
    const port = await listening(probe,);
    await closed(probe,);

    const server = spawn(process.execPath, ['src/index.ts',], {
      cwd: copy,
      env: {
        ...process.env,
        RSS_PORT: String(port,),
        OPMLS: `file://${join(copy, 'feeds.opml',)}`,
        NODE_USE_ENV_PROXY: '1',
        HTTP_PROXY: proxy,
        http_proxy: proxy,
        NO_PROXY: '',
        no_proxy: '',
      },
      stdio: ['ignore', 'pipe', 'pipe',],
      timeout: SERVER_LIFETIME_MS,
    },);
    const errorOutput: string[] = [];
    server.stderr.on('data', (chunk,) => {
      errorOutput.push(String(chunk,),);
    },);
    const exited = once(server, 'exit',);
    await using stopped = {
      async [Symbol.asyncDispose](): Promise<void> {
        server.kill('SIGKILL',);
        await exited;
        await closed(feeds,);
        if (testInfo.status !== testInfo.expectedStatus)
          await testInfo.attach('server-errors', { body: errorOutput.join('',), contentType: 'text/plain', },);
      },
    };
    await addressPrintedAfter({ output: server.stdout, words: 'listening on ', },);
    await use({
      address: `http://127.0.0.1:${String(port,)}`,
      askedFeeds,
      dismissedFile: join(copy, 'ignore', 'api.jsonl',),
    },);
  },
  trouble: [async ({ page, }, use,) => {
    const trouble: string[] = [];
    page.on('console', (message,) => {
      if (message.type() === 'error')
        trouble.push(`console: ${message.text()}`,);
    },);
    page.on('pageerror', (error,) => {
      trouble.push(`uncaught: ${String(error,)}`,);
    },);
    await page.route((url,) => url.protocol.startsWith('http',) && (url.hostname !== '127.0.0.1'), async (route,) => {
      trouble.push(`left this machine: ${route.request().url()}`,);
      await route.abort();
    },);
    await use(trouble,);
    expect(trouble,).toEqual([],);
  }, { auto: true, },],
},);

//endregion Fixtures

/**
 Time one case may take, browser and server start included. At a load average near 110 on 30 processors,
 with disk reads stalling every task a third of the time, the first case of a Firefox or WebKit worker took
 13 to 21 seconds, and in one run WebKit passed Playwright's 30 seconds before it had a page.
 */
const CASE_TIMEOUT_MS = 90_000;

test.describe.configure({ timeout: CASE_TIMEOUT_MS, },);

//region Page helpers

/**
 Expects the stories that are not dismissed to be these, top to bottom.
 A story far down the page is not rendered until it comes near, so its text is read from the document.
 */
async function expectStories(page: Page, stories: readonly number[],): Promise<void> {
  await expect(page.locator('.feed:visible .feed__title',),)
    .toHaveText(stories.map((story,) => `Story ${String(story,)}`),);
}

/**
 Keeps a picture of what a person sees, beside the test's other output.
 */
async function picture(page: Page, testInfo: TestInfo, name: string,): Promise<void> {
  await testInfo.attach(
    name,
    { body: await page.screenshot({ path: testInfo.outputPath(`${name}.png`,), },), contentType: 'image/png', },
  );
}

//endregion Page helpers

//region Cases

for (const colorScheme of ['light', 'dark',] as const) {
  test.describe(`in the ${colorScheme} scheme`, () => {
    test.use({ colorScheme, },);

    test('lists the stories of the feed, newest first, readably', async ({ page, reader, }, testInfo,) => {
      await page.goto(reader.address,);
      await expect(page,).toHaveTitle('RSS Reader',);
      await expectStories(page, STORY_NUMBERS,);
      expect(reader.askedFeeds,).toContain(FEED_URL,);

      const first = page.locator('.feed',).first();
      await expect(first.locator('.feed__source',),)
        .toHaveText(`${FEED.title} ${FEED.description}`, { useInnerText: true, },);
      const body = first.frameLocator('iframe',).getByText('Body of story 1.',);
      await expect(body,).toBeVisible();
      await Promise.all([
        first.getByRole('link', { name: 'Story 1', },),
        first.locator('time',),
        first.locator('.feed__source',),
        body,
      ].map(async (text,) => {
        const contrast = await text.evaluate(textContrastAgainstItsBackground,);
        expect(contrast.ratio,).toBeGreaterThanOrEqual(READABLE_RATIO,);
        expect(contrast.backgroundIsDarker,).toBe(colorScheme === 'dark',);
      },),);
      await picture(page, testInfo, `stories-${colorScheme}`,);
    },);
  },);
}

test('clicking a headline opens the story', async ({ page, reader, },) => {
  await page.route(storyUrl(2,), async (route,) => {
    await route.fulfill({ contentType: 'text/html', body: '<!doctype html><title>The story</title>', },);
  },);
  await page.goto(reader.address,);
  await page.getByRole('link', { name: 'Story 2', },).click();
  await expect(page,).toHaveURL(storyUrl(2,),);
  await expect(page,).toHaveTitle('The story',);
},);

test('a story scrolled past is dismissed and stays dismissed, the ones not passed stay', async ({ page, reader, },) => {
  await page.goto(reader.address,);
  const stories = page.locator('.feed',);
  const first = await stories.first().boundingBox();
  if (first === null)
    throw new Error('the first story is not on screen',);

  // The wheel turns over the page's margin, not over a story's own frame.
  await page.mouse.move(5, 5,);
  await page.mouse.wheel(0, first.y + first.height + 20,);
  await expect(stories.first(),).toBeHidden();
  await expect.poll(async () => (await readFile(reader.dismissedFile, 'utf8',)).split('\n',),)
    .toEqual([JSON.stringify({ link: storyUrl(1,), },),],);

  await page.reload();
  const [, ...rest] = STORY_NUMBERS;
  await expectStories(page, rest,);
},);

test.describe('with a story that carries scripts', () => {
  test.use({ bodies: { 1: SCRIPTING_BODY, }, },);

  test('neither script runs', async ({ page, reader, trouble, },) => {
    await page.goto(reader.address,);
    const frame = page.locator('.feed',).first().frameLocator('iframe',);
    await expect(frame.locator('p',),).toHaveText('Kept as written.',);
    // A browser may say on the console that it refused them; that refusal is what this case expects.
    const refusals = trouble.filter((entry,) => entry.includes('Blocked script execution',));
    for (const refusal of refusals)
      trouble.splice(trouble.indexOf(refusal,), 1,);
  },);
},);

//endregion Cases
