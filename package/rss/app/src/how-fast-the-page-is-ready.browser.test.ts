/**
 How fast the served rss page answers a person's first use, against an empty page in the same headless Chromium.

 The page is ready for a person when it has drawn and scrolling the first story out dismisses that story and leaves the
 other stories visible. Its own server runs from this package on a free loopback port, with a throwaway home, a
 disposable data folder and a stand-in feed on loopback. Chromium's own main-thread task time is compared, timed in
 turns against an empty page served over loopback HTTP, and any request outside the page's own origin fails the test.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type Server,
} from 'node:http';
import {
  join,
} from 'node:path';
import process from 'node:process';

import {
  chromium,
  expect,
  test,
  type Page,
} from '@playwright/test';
import {
  usingTempDirectory,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  addressPrintedAfter,
} from '@monochromatic-dev/test-harness-core/ts/started-server-address-fixture-for-tests.ts';
import {
  expectBuiltPageWithinTimesOfAnEmptyOne,
} from '@monochromatic-dev/test-harness-core/ts/time-against-control-of-a-built-page.ts';

//region Constants

/**
 Repository root from which the Playwright runner starts.
 */
const REPOSITORY_ROOT = process.cwd();

/**
 Package folder whose own server answers the page under test.
 */
const RSS_APP_DIR = join(
  REPOSITORY_ROOT,
  'package',
  'rss',
  'app',
);

/**
 Loopback address every server of this test listens on, so no request leaves this machine.
 */
const LOOPBACK_HOST = '127.0.0.1';

/**
 Port asking the operating system for a free one.
 */
const ANY_FREE_PORT = 0;

/**
 Address of the stand-in feed. Only the test's loopback stand-in answers it.
 */
const FEED_URL = 'http://feeds.example.test/news.xml';

/**
 Title and description of the stand-in feed.
 */
const FEED_TITLE = 'Stand-in News';

/**
 One-line description written into the stand-in feed.
 */
const FEED_DESCRIPTION = 'A local feed';

/**
 Story numbers of the stand-in feed, newest first.
 */
const STORY_NUMBERS = [1, 2, 3, 4, 5, 6,];

/**
 Story scrolled out as the first use; its number is the first of {@link STORY_NUMBERS}.
 */
const FIRST_STORY_NUMBER = 1;

/**
 Publication moment just after the newest story's.
 */
const NEWEST_PUBLICATION = Date.parse('2026-01-20T00:00:00Z',);

/**
 Milliseconds between two stories: one day.
 */
const DAY_MS = 86_400_000;

/**
 Left coordinate of the page margin where the wheel scrolls, outside any story's frame.
 */
const MARGIN_X_PX = 5;

/**
 Top coordinate of the page margin where the wheel scrolls, outside any story's frame.
 */
const MARGIN_Y_PX = 5;

/**
 Distance scrolled past the first story's bottom edge so the whole story leaves the viewport.
 */
const SCROLL_PAST_STORY_MARGIN_PX = 20;

/**
 Longest the test may take: several browser turns on a loaded runner, as the repository's speed tests allow.
 */
const TEST_TIMEOUT_MS = 300_000;

/**
 Longest one server may live, so a test that never tears it down leaves no process behind.
 */
const SERVER_LIFETIME_MS = 300_000;

/**
 Environment variable holding the directory of dismissed-story JSONL files for this server.
 */
const IGNORE_PATH_VARIABLE = 'RSS_IGNORE_PATH';

/**
 Environment variable holding the OPML sources of this server.
 */
const OPMLS_VARIABLE = 'OPMLS';

/**
 Environment variable holding the port this server listens on.
 */
const RSS_PORT_VARIABLE = 'RSS_PORT';

/**
 Environment variable that makes Node's fetch honour the loopback proxy.
 */
const NODE_USE_ENV_PROXY_VARIABLE = 'NODE_USE_ENV_PROXY';

/**
 Environment variable that makes srvx listen on loopback instead of every interface.
 */
const HOST_VARIABLE = 'HOST';

/**
 HTTP status of a successful response.
 */
const HTTP_OK = 200;

/**
 Most the page's processor time may be of an empty page's, as a multiple.

 One and a half times the highest measured ratio, rounded up to a half: 1.5 times 7.11 is 10.665, rounded up to 11.
 Measured 2026-12-25 on Google Cloud n4-highcpu-2 (2 vCPUs, 4 GiB) in asia-east2-a: five runs of five turns each in
 Chromium only, ratios 6.85, 6.88, 7.11, 6.39 and 6.94; rounds from 5.08 to 7.40; fastest turns 107.1 to 114.1 ms
 against 15.2 to 16.8 ms.
 */
const MOST_TIMES = 11;

//endregion Constants

//region Stand-in feed

/**
 Title of one stand-in story.

 @param story - story number

 @returns title the page must show for that story

 @example
 ```ts
 storyTitle(1,); // 'Story 1'
 ```
 */
function storyTitle(story: number,): string {
  return `Story ${String(story,)}`;
}

/**
 Address of one stand-in story.

 @param story - story number

 @returns absolute story link the feed carries

 @example
 ```ts
 storyUrl(1,); // 'https://news.example.test/story-1'
 ```
 */
function storyUrl(story: number,): string {
  return `https://news.example.test/story-${String(story,)}`;
}

/**
 RSS document of the stand-in feed.

 @returns feed XML with every story of {@link STORY_NUMBERS}
 */
function feedDocument(): string {
  const items = STORY_NUMBERS.map(function itemOf(story,) {
    // A lower story number is a later day.
    const published = new Date(NEWEST_PUBLICATION - (story * DAY_MS),).toUTCString();
    return `<item><title>${storyTitle(story,)}</title><link>${storyUrl(story,)}</link>`
      + `<pubDate>${published}</pubDate><description><![CDATA[<p>Body of story ${String(story,)}.</p>]]></description></item>`;
  },);
  return `<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel><title>${FEED_TITLE}</title>`
    + `<link>https://news.example.test/</link><description>${FEED_DESCRIPTION}</description>`
    + `${items.join('',)}</channel></rss>`;
}

/**
 Closes one HTTP server and every connection still open to it.

 @param server - server to close
 */
async function closeServerAndConnections(server: Server,): Promise<void> {
  const closed = once(
    server,
    'close',
  );
  server.close();
  server.closeAllConnections();
  await closed;
}

/**
 Starts a loopback server on a free port, answering every request with the stand-in feed or as its proxy, and closes
 itself when its scope ends.

 @returns the running server's proxy address and the scope that closes it
 */
async function startFeedServer(): Promise<AsyncDisposable & { readonly proxyUrl: string; }> {
  const server = createServer(function answerWithFeed(request, response,) {
    request.resume();
    response.writeHead(HTTP_OK, { 'content-type': 'application/rss+xml', },);
    response.end(feedDocument(),);
  },);
  // A proxy client may ask for a tunnel first; the tunnel ends in this same server.
  server.on('connect', function establishTunnel(_request, socket,) {
    socket.write('HTTP/1.1 200 Connection Established\r\n\r\n',);
    server.emit('connection', socket,);
  },);
  server.listen(
    ANY_FREE_PORT,
    LOOPBACK_HOST,
  );
  await once(
    server,
    'listening',
  );
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the stand-in feed server did not report a TCP address on loopback',);
  return {
    proxyUrl: `http://${LOOPBACK_HOST}:${String(address.port,)}`,
    async [Symbol.asyncDispose](): Promise<void> {
      await closeServerAndConnections(server,);
    },
  };
}

/**
 Finds one free TCP port on loopback for the rss server, which refuses port zero.

 @returns port number free on loopback
 */
async function freeLoopbackPort(): Promise<number> {
  const probe = createServer();
  probe.listen(
    ANY_FREE_PORT,
    LOOPBACK_HOST,
  );
  await once(
    probe,
    'listening',
  );
  const address = probe.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the free port probe did not report a TCP address on loopback',);
  const { port, } = address;
  await closeServerAndConnections(probe,);
  return port;
}

//endregion Stand-in feed

//region Server fixture

/**
 Options for starting one disposable rss server process.
 */
type RssServerProcessOptions = {
  readonly cwd: string;
  readonly homeDirectory: string;
  readonly ignoreDirectory: string;
  readonly opmlFile: string;
  readonly port: number;
  readonly proxyUrl: string;
};

/**
 Starts the package's own rss server process and waits for its loopback address; the scope stops the process.

 @param cwd - working folder of the server process

 @param homeDirectory - throwaway home directory of the server

 @param ignoreDirectory - disposable directory for dismissed-story JSONL files

 @param opmlFile - made-up OPML source file of the server

 @param port - free loopback port the server listens on

 @param proxyUrl - loopback stand-in feed proxy the server fetches feeds through

 @returns the page address and the scope that stops the server

 @throws when the server prints a non-loopback address or its output ends first
 */
async function startRssServerProcess({
  cwd,
  homeDirectory,
  ignoreDirectory,
  opmlFile,
  port,
  proxyUrl,
}: RssServerProcessOptions,): Promise<AsyncDisposable & { readonly pageUrl: string; }> {
  const server = spawn(
    process.execPath,
    [join(
      RSS_APP_DIR,
      'src',
      'index.ts',
    ),],
    {
      cwd,
      env: {
        ...process.env,
        HOME: homeDirectory,
        [HOST_VARIABLE]: LOOPBACK_HOST,
        [RSS_PORT_VARIABLE]: String(port,),
        [IGNORE_PATH_VARIABLE]: ignoreDirectory,
        [OPMLS_VARIABLE]: `file://${opmlFile}`,
        [NODE_USE_ENV_PROXY_VARIABLE]: '1',
        HTTP_PROXY: proxyUrl,
        http_proxy: proxyUrl,
        NO_PROXY: '',
        no_proxy: '',
      },
      stdio: ['ignore', 'pipe', 'pipe',],
      timeout: SERVER_LIFETIME_MS,
    },
  );
  const errorOutput: string[] = [];
  server.stderr.on('data', function collectError(chunk: Buffer,) {
    errorOutput.push(String(chunk,),);
  },);
  const exited = once(
    server,
    'exit',
  );
  try {
    const printed = await addressPrintedAfter({
      output: server.stdout,
      words: 'Listening on: ',
    },);
    if (printed.hostname !== LOOPBACK_HOST)
      throw new Error(`the rss server printed a non-loopback address: ${printed.href}`,);
    return {
      pageUrl: printed.href,
      async [Symbol.asyncDispose](): Promise<void> {
        server.kill('SIGKILL',);
        await exited;
      },
    };
  }
  catch (error) {
    server.kill('SIGKILL',);
    await exited;
    throw new Error(
      `${String(error,)}; rss server standard error:\n${errorOutput.join('',)}`,
      { cause: error, },
    );
  }
}

/**
 Runs one callback against a running rss server with its throwaway home, disposable data folder, made-up OPML and
 stand-in feed, and stops and removes everything when the callback settles.

 @param useServer - callback receiving the page address and the server's ignore file
 */
async function withRssServer(
  useServer: (
    server: {
      readonly pageUrl: string;
      readonly ignoreFile: string;
    },
  ) => Promise<void>,
): Promise<void> {
  await using workFolder = await usingTempDirectory({ prefix: 'rss-page-speed-test-', },);
  const homeDirectory = join(
    workFolder.path,
    'home',
  );
  const dataDirectory = join(
    workFolder.path,
    'data',
  );
  const ignoreDirectory = join(
    dataDirectory,
    'ignore',
  );
  const opmlFile = join(
    dataDirectory,
    'feeds.opml',
  );
  await mkdir(
    homeDirectory,
    { recursive: true, },
  );
  await mkdir(
    ignoreDirectory,
    { recursive: true, },
  );
  await writeFile(
    opmlFile,
    '<?xml version="1.0" encoding="UTF-8"?><opml version="2.0"><head><title>Stand-in</title></head><body>'
      + `<outline text="${FEED_TITLE}" type="rss" xmlUrl="${FEED_URL}"/></body></opml>`,
    'utf8',
  );
  await using feedServer = await startFeedServer();
  const port = await freeLoopbackPort();
  await using rssServer = await startRssServerProcess({
    cwd: workFolder.path,
    homeDirectory,
    ignoreDirectory,
    opmlFile,
    port,
    proxyUrl: feedServer.proxyUrl,
  },);
  await useServer({
    pageUrl: rssServer.pageUrl,
    ignoreFile: join(
      ignoreDirectory,
      'api.jsonl',
    ),
  },);
}

//endregion Server fixture

//region First use

/**
 Expected visible story titles after the first story is dismissed.
 */
const EXPECTED_VISIBLE_TITLES = STORY_NUMBERS
  .filter(function isNotFirst(story,): boolean {
    return story !== FIRST_STORY_NUMBER;
  },)
  .map(function titleOf(story,) {
    return storyTitle(story,);
  },);

/**
 What the reader page showed after its first input.
 */
type ReaderAnswer = {
  readonly hiddenTitle: string;
  readonly visibleTitles: readonly string[];
  readonly ignoredLinks: readonly string[];
};

/**
 Scrolls the first story out of the viewport, waits until the page hides it and the server stored its link, then
 verifies and reports what it saw, and clears the stored record so the next turn starts from the same page.

 @param page - loaded served reader page

 @param ignoreFile - file the server appends dismissed-story records to

 @throws when the page never hides the scrolled-out story or shows the wrong stories

 @example
 ```ts
 await answerFirstUse(page, ignoreFile,);
 ```
 */
async function answerFirstUse(page: Page, ignoreFile: string,): Promise<void> {
  const firstStory = page.locator('.feed',)
    .first();
  const firstBox = await firstStory.boundingBox();
  if (firstBox === null)
    throw new Error('the first story of the reader page is not on screen',);
  await page.mouse.move(
    MARGIN_X_PX,
    MARGIN_Y_PX,
  );
  await page.mouse.wheel(
    0,
    firstBox.y + firstBox.height + SCROLL_PAST_STORY_MARGIN_PX,
  );
  await expect(firstStory,).toBeHidden();
  await expect(page.locator('.feed:visible .feed__title',),).toHaveText(EXPECTED_VISIBLE_TITLES,);
  const ignoredRecords = (await readFile(
    ignoreFile,
    'utf8',
  ))
    .split('\n',)
    .filter(function nonEmpty(line,): boolean {
      return line.length > 0;
    },);
  const hiddenTitle = (await firstStory.locator('.feed__title',)
    .textContent())
    ?.trim()
    ?? '';
  const answer: ReaderAnswer = {
    hiddenTitle,
    visibleTitles: await page.locator('.feed:visible .feed__title',)
      .allTextContents(),
    ignoredLinks: ignoredRecords.map(function linkOf(line,): string {
      const record: unknown = JSON.parse(line,);
      if (((typeof record) !== 'object') || (record === null) || (!('link' in record)) || ((typeof record.link) !== 'string'))
        throw new Error(`stored ignore record has no link: ${line}`,);
      return record.link;
    },),
  };
  expect(answer,).toEqual({
    hiddenTitle: storyTitle(FIRST_STORY_NUMBER,),
    visibleTitles: EXPECTED_VISIBLE_TITLES,
    ignoredLinks: [storyUrl(FIRST_STORY_NUMBER,),],
  },);
  process.stdout.write(`rss page answered its first input: ${JSON.stringify(answer,)}\n`,);
  await writeFile(
    ignoreFile,
    '',
    'utf8',
  );
}

//endregion First use

test('answers its first input within a bounded multiple of an empty page', async ({ browserName, },) => {
  test.skip(browserName !== 'chromium', 'the processor-time metric comes from Chromium CDP Performance.getMetrics',);
  test.setTimeout(TEST_TIMEOUT_MS,);
  await withRssServer(async function timeRssPage(server,) {
    await expectBuiltPageWithinTimesOfAnEmptyOne({
      what: 'the rss page answering its first input',
      browserType: chromium,
      pageUrl: server.pageUrl,
      answerFirstUse: async function answerOnPage(page,) {
        await answerFirstUse(
          page,
          server.ignoreFile,
        );
      },
      mostTimes: MOST_TIMES,
    },);
  },);
},);
