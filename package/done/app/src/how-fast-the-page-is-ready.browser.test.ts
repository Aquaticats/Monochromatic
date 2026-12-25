/**
 How fast the served Done search page answers a person's first use, against an empty page in the same headless Chromium.

 The page is ready for a person when it has drawn and a typed search query is answered with the task cards of the
 matching made-up tasks. Its own server runs from this package on a free loopback port, with a throwaway home and a
 disposable database folder holding only made-up tasks. Chromium's own main-thread task time is compared, timed in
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
} from 'node:fs/promises';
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
  HTTP_CREATED,
} from '@monochromatic-dev/const-core/ts';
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
 Done application folder whose own server answers the page under test.
 */
const DONE_APP_DIR = join(
  REPOSITORY_ROOT,
  'package',
  'done',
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
 Loopback URL that refuses at once, so no inference server is needed or reached.
 */
const UNREACHABLE_COMPLETIONS_URL = 'http://127.0.0.1:9/v1/chat/completions';

/**
 Path of the served search page.
 */
const SEARCH_PATH = '/search';

/**
 Query typed as the page's first input; only one made-up task carries it.
 */
const SEARCH_QUERY = 'alfalfa';

/**
 Task title field name of the create endpoint.
 */
const TASK_CREATE_PATH = '/api/tasks';

/**
 Longest the test may take: several browser turns on a loaded runner, as the repository's speed tests allow.
 */
const TEST_TIMEOUT_MS = 300_000;

/**
 Longest one server may live, so a test that never tears it down leaves no process behind.
 */
const SERVER_LIFETIME_MS = 300_000;

/**
 Environment variable that makes srvx listen on loopback instead of every interface.
 */
const HOST_VARIABLE = 'HOST';

/**
 Environment variable holding the inference endpoint, which stays on loopback here.
 */
const COMPLETIONS_URL_VARIABLE = 'CHAT_COMPLETIONS_URL';

/**
 Made-up tasks the disposable database is seeded with before the page is timed.
 */
const MADE_UP_TASKS = [
  {
    title: 'Buy oat milk',
    description: 'Pick up milk on the way home',
    tags: ['errand',],
  },
  {
    title: 'Find the alfalfa seeds',
    description: 'Look through the garden box',
    tags: ['garden',],
  },
  {
    title: 'Write the release note',
    description: 'Summarize the day in one page',
    tags: ['work',],
  },
  {
    title: 'Water the plants',
    description: 'The fern is thirsty again',
    tags: ['garden',],
  },
] as const;

/**
 Most the page's processor time may be of an empty page's, as a multiple.

 Placeholder until measured on a rented Google Cloud machine with five runs of the test; replaced by one and a half
 times the highest ratio then.
 */
const MOST_TIMES = 100;

//endregion Constants

//region Expected answer

/**
 Task titles a person expects from the made-up tasks, derived from their own text by a rule of this test rather than
 the page's search code.

 @param query - query typed into the search bar

 @returns matching titles in no page-defined order

 @example
 ```ts
 expectedSearchTitles('alfalfa',); // ['Find the alfalfa seeds']
 ```
 */
function expectedSearchTitles(query: string,): string[] {
  const needle = query.toLowerCase();
  return MADE_UP_TASKS
    .filter(function mentionsQuery(task,): boolean {
      return [task.title, task.description, ...task.tags,]
        .some(function contains(text,): boolean {
          return text.toLowerCase()
            .includes(needle,);
        },);
    },)
    .map(function titleOf(task,): string {
      return task.title;
    },);
}

/**
 Title the search result must show for {@link SEARCH_QUERY}.
 */
const EXPECTED_SEARCH_TITLES = expectedSearchTitles(SEARCH_QUERY,);

/**
 What the search page showed after its first input.
 */
type SearchAnswer = {
  readonly query: string;
  readonly titles: readonly string[];
};

//endregion Expected answer

//region Server fixture

/**
 One running Done server with its disposable database.
 */
type RunningDoneServer = {
  /**
   Address of the search page, on loopback.
   */
  readonly pageUrl: string;
  /**
   Scope that stops the server and removes its data.
   */
  readonly stopped: AsyncDisposable;
};

/**
 Adds the made-up tasks through the server's own create endpoint.

 @param baseUrl - address of the running server

 @throws when the server refuses one made-up task

 @example
 ```ts
 await seedMadeUpTasks('http://127.0.0.1:3000',);
 ```
 */
async function seedMadeUpTasks(baseUrl: string,): Promise<void> {
  /* oxlint-disable eslint/no-await-in-loop -- the create requests share one database and run one after another so each is stored before the next. */
  for (const task of MADE_UP_TASKS) {
    const response = await fetch(
      `${baseUrl}${TASK_CREATE_PATH}`,
      {
        method: 'POST',
        headers: { 'content-type': 'application/json', },
        body: JSON.stringify(task,),
      },
    );
    if (response.status !== HTTP_CREATED)
      throw new Error(`seeding a made-up task answered ${String(response.status,)}: ${await response.text()}`,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Starts the package's own Done server on a free loopback port with a throwaway home, disposable database and made-up
 tasks.

 @returns running server and the scope that stops it
 */
async function startDoneServer(): Promise<RunningDoneServer> {
  /**
   Disposable folder holding the server's home and database.
   */
  const workFolder = await usingTempDirectory({ prefix: 'done-page-speed-test-', },);
  /**
   Throwaway home directory of the server.
   */
  const homeDirectory = join(
    workFolder.path,
    'home',
  );
  /**
   Disposable data directory holding the database file.
   */
  const dataDirectory = join(
    workFolder.path,
    'data',
  );
  try {
    await mkdir(
      homeDirectory,
      { recursive: true, },
    );
    await mkdir(
      dataDirectory,
      { recursive: true, },
    );
  }
  catch (error) {
    await workFolder[Symbol.asyncDispose]();
    throw error;
  }
  const databaseFile = join(
    dataDirectory,
    'done.db',
  );
  let server: ReturnType<typeof spawn>;
  try {
    server = spawn(
      process.execPath,
      [
        'src/server.ts',
        `--port=${String(ANY_FREE_PORT,)}`,
        `--db=${databaseFile}`,
      ],
      {
        cwd: DONE_APP_DIR,
        env: {
          ...process.env,
          HOME: homeDirectory,
          [HOST_VARIABLE]: LOOPBACK_HOST,
          [COMPLETIONS_URL_VARIABLE]: UNREACHABLE_COMPLETIONS_URL,
        },
        stdio: ['ignore', 'pipe', 'pipe',],
        timeout: SERVER_LIFETIME_MS,
      },
    );
  }
  catch (error) {
    await workFolder[Symbol.asyncDispose]();
    throw error;
  }
  const errorOutput: string[] = [];
  server.stderr.on('data', function collectError(chunk: Buffer,) {
    errorOutput.push(String(chunk,),);
  },);
  const exited = once(
    server,
    'exit',
  );
  const stopped: AsyncDisposable = {
    async [Symbol.asyncDispose](): Promise<void> {
      server.kill('SIGKILL',);
      await exited;
      await workFolder[Symbol.asyncDispose]();
    },
  };
  try {
    const printed = await addressPrintedAfter({
      output: server.stdout,
      words: 'Listening on: ',
    },);
    if (printed.hostname !== LOOPBACK_HOST)
      throw new Error(`the Done server printed a non-loopback address: ${printed.href}`,);
    const baseUrl = printed.origin;
    await seedMadeUpTasks(baseUrl,);
    return {
      pageUrl: `${baseUrl}${SEARCH_PATH}`,
      stopped,
    };
  }
  catch (error) {
    await stopped[Symbol.asyncDispose]();
    throw new Error(
      `${String(error,)}; Done server standard error:\n${errorOutput.join('',)}`,
      { cause: error, },
    );
  }
}

//endregion Server fixture

//region First use

/**
 Types the search query, waits until the served results show the matching made-up tasks, verifies the answer and
 reports what it saw.

 @param page - loaded served search page

 @throws when the page never shows the expected search results

 @example
 ```ts
 await answerFirstUse(page,);
 ```
 */
async function answerFirstUse(page: Page,): Promise<void> {
  await page.getByLabel('Search titles and tags',)
    .fill(SEARCH_QUERY,);
  await page.waitForURL(function isSearchResults(url,): boolean {
    return (url.pathname === SEARCH_PATH)
      && (url.searchParams.get('q',) === SEARCH_QUERY);
  },);
  const [expectedTitle,] = EXPECTED_SEARCH_TITLES;
  if (expectedTitle === undefined)
    throw new Error(`the made-up tasks hold no title matching ${SEARCH_QUERY}`,);
  await expect(
    page.getByRole('button', { name: expectedTitle, exact: true, },),
  ).toBeVisible();
  const titles = await page.locator('task-card',)
    .evaluateAll(function titlesOf(cards,): string[] {
      return cards.map(function titleOf(card,): string {
        return card.shadowRoot
          ?.querySelector('.title',)
          ?.textContent
          ?.trim()
          ?? '';
      },);
    },);
  const answer: SearchAnswer = {
    query: SEARCH_QUERY,
    titles,
  };
  expect(answer,).toEqual({
    query: SEARCH_QUERY,
    titles: EXPECTED_SEARCH_TITLES,
  },);
  process.stdout.write(`done page answered its first input: ${JSON.stringify(answer,)}\n`,);
}

//endregion First use

test('answers its first input within a bounded multiple of an empty page', async ({ browserName, },) => {
  test.skip(browserName !== 'chromium', 'the processor-time metric comes from Chromium CDP Performance.getMetrics',);
  test.setTimeout(TEST_TIMEOUT_MS,);
  const running = await startDoneServer();
  try {
    await expectBuiltPageWithinTimesOfAnEmptyOne({
      what: 'the done page answering its first input',
      browserType: chromium,
      pageUrl: running.pageUrl,
      answerFirstUse,
      mostTimes: MOST_TIMES,
    },);
  }
  finally {
    await running.stopped[Symbol.asyncDispose]();
  }
},);
