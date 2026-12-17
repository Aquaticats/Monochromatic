/**
 Browser coverage for Done's implemented task and timer user flows.

 Each case starts the built application from source against a disposable
 SQLite database outside the checkout's tracked files, drives the visible
 controls in a real browser, and removes the database when the case ends.
 The runs cover create, edit, search, timer start and stop, persistence
 across reload, completion, the create-error toast, and keyboard activation.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import {
  createServer,
} from 'node:net';
import {
  join,
} from 'node:path';
import process from 'node:process';
import {
  setTimeout as delay,
} from 'node:timers/promises';

import {
  expect,
  type Locator,
  type Page,
  type Route,
  test as base,
} from '@playwright/test';
import {
  HTTP_INTERNAL_SERVER_ERROR,
  HTTP_OK,
} from '@monochromatic-dev/const-core/ts';

//region Constants

/**
 Repository root from which the Playwright runner starts.
 */
const REPOSITORY_ROOT = process.cwd();

/**
 Done application folder whose source server serves the built client bundle.
 */
const DONE_APP_DIR = join(
  REPOSITORY_ROOT,
  'package',
  'done',
  'app',
);

/**
 Ignored cache folder that holds each case's disposable database folder.
 */
const DISPOSABLE_ROOT = join(
  REPOSITORY_ROOT,
  '.cache',
);

/**
 Sentinel port asking the operating system for an unused port.
 */
const OS_ASSIGNED_PORT = 0;

/**
 Loopback URL that refuses immediately so debounced autofill fails without
 waiting on a real inference server.
 */
const UNREACHABLE_COMPLETIONS_URL = 'http://127.0.0.1:9/v1/chat/completions';

/**
 Deadline for the source server to answer its first request.

 Sized to the slowest observed startup of the source server under host load;
 it bounds a server that failed to start rather than a measured duration.
 */
const SERVER_READY_TIMEOUT_MS = 15_000;

/**
 Deadline for one readiness probe request.
 */
const SERVER_PROBE_TIMEOUT_MS = 1_000;

/**
 Pause between readiness probes.
 */
const SERVER_PROBE_INTERVAL_MS = 100;

/**
 Deadline for the server to exit after SIGTERM before it is forced down.
 */
const SERVER_STOP_TIMEOUT_MS = 5_000;

/**
 Deadline for the in-progress tracked chip to show an elapsed second.
 */
const TIMER_CHANGE_TIMEOUT_MS = 10_000;

/**
 Message returned by the intercepted failing create request.
 */
const CREATE_FAILURE_MESSAGE = 'Task title is required';

/**
 Search term typed into the search bar and expected in the results address.
 */
const SEARCH_QUERY = 'alfalfa';

//endregion Constants

//region Server fixture

/**
 One disposable Done server process and the folder holding its database.
 */
type RunningServer = {
  /**
   Address the browser and readiness probes reach the server at.
   */
  readonly baseUrl: string;
  /**
   Spawned source server process.
   */
  readonly child: ChildProcess;
  /**
   Disposable folder removed when the case ends.
   */
  readonly scratchDirectory: string;
  /**
   Text the server printed on both streams so far.
   */
  readonly output: () => string;
};

/**
 Asks the operating system for one unused TCP port.

 @returns port number available on loopback

 @throws When the probe server cannot report its bound address
 */
function unusedPort(): Promise<number> {
  return new Promise(function askOperatingSystem(resolve, reject,) {
    const probe = createServer();
    probe.once(
      'error',
      function probeFailed(error,) {
        reject(error,);
      },
    );
    probe.listen(
      OS_ASSIGNED_PORT,
      '127.0.0.1',
      function probeBound() {
        const address = probe.address();
        if ((address === null) || ((typeof address) === 'string')) {
          probe.close();
          reject(new Error('port probe did not report a TCP address',),);
          return;
        }
        const { port, } = address;
        probe.close(
          function probeClosed(closeError,) {
            if (closeError !== undefined)
              reject(closeError,);
            else
              resolve(port,);
          },
        );
      },
    );
  },);
}

/**
 Starts the Done source server against a fresh disposable database.

 @returns running server handle with its disposable folder

 @throws When the server exits or does not answer before the deadline
 */
async function startServer(): Promise<RunningServer> {
  await mkdir(
    DISPOSABLE_ROOT,
    { recursive: true, },
  );
  const scratchDirectory = await mkdtemp(
    join(
      DISPOSABLE_ROOT,
      'done-browser-test-',
    ),
  );
  const port = await unusedPort();
  const baseUrl = `http://127.0.0.1:${String(port,)}`;
  const databasePath = join(
    scratchDirectory,
    'done.db',
  );
  const child = spawn(
    process.execPath,
    [
      'src/server.ts',
      `--port=${String(port,)}`,
      `--db=${databasePath}`,
    ],
    {
      cwd: DONE_APP_DIR,
      env: {
        ...process.env,
        CHAT_COMPLETIONS_URL: UNREACHABLE_COMPLETIONS_URL,
      },
      stdio: ['ignore', 'pipe', 'pipe',],
    },
  );
  const state = { text: '', };
  child.stdout.on(
    'data',
    function appendStdout(chunk: Buffer,) {
      state.text += chunk.toString();
    },
  );
  child.stderr.on(
    'data',
    function appendStderr(chunk: Buffer,) {
      state.text += chunk.toString();
    },
  );
  const server: RunningServer = {
    baseUrl,
    child,
    scratchDirectory,
    output: function outputText() {
      return state.text;
    },
  };
  await waitForServer(server,);
  return server;
}

/**
 Waits until the server answers its root page, or fails naming its output.

 @param server - running server to probe

 @throws When the process exits or the deadline passes
 */
async function waitForServer(server: RunningServer,): Promise<void> {
  const deadline = Date.now()
    + SERVER_READY_TIMEOUT_MS;
  const lastFailure = { text: '', };
  while (Date.now() < deadline) {
    if ((server.child.exitCode !== null) || (server.child.signalCode !== null)) {
      throw new Error(
        `Done server exited before becoming ready (code ${String(server.child.exitCode,)}): ${server.output()}`,
      );
    }
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- One readiness probe finishes before the same server is checked again.
      const response = await fetch(
        server.baseUrl,
        { signal: AbortSignal.timeout(SERVER_PROBE_TIMEOUT_MS,), },
      );
      if (response.status === HTTP_OK)
        return;
      lastFailure.text = `status ${String(response.status,)}`;
    }
    catch (probeError: unknown) {
      lastFailure.text = String(probeError,);
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- The pause between two probes of the same server is sequential.
    await delay(SERVER_PROBE_INTERVAL_MS,);
  }
  throw new Error(
    `Done server did not answer ${server.baseUrl} in time (${lastFailure.text}): ${server.output()}`,
  );
}

/**
 Stops the server process and removes its disposable database folder.

 @param server - running server to stop and clean up
 */
async function stopServer(server: RunningServer,): Promise<void> {
  if ((server.child.exitCode === null) && (server.child.signalCode === null)) {
    server.child.kill();
    const exited = await Promise.race([
      once(
        server.child,
        'exit',
      )
        .then(function exitObserved() {
          return true;
        },),
      delay(
        SERVER_STOP_TIMEOUT_MS,
        false,
      ),
    ],);
    if (!exited)
      server.child.kill('SIGKILL',);
  }
  await rm(
    server.scratchDirectory,
    {
      recursive: true,
      force: true,
    },
  );
}

/**
 Per-test fixture that starts one server before the case and cleans it after.
 */
type ServerFixtures = {
  /**
   Server started for this one case.
   */
  readonly doneServer: RunningServer;
};

const test = base.extend<ServerFixtures>({
  doneServer: async function doneServerFixture({}, use,) {
    const server = await startServer();
    await using cleanup = {
      async [Symbol.asyncDispose](): Promise<void> {
        await stopServer(server,);
      },
    };
    await use(server,);
  },
},);

//endregion Server fixture

//region Page helpers

/**
 Clicks a control that starts a full page load and waits for that load.

 @param page - browser page driving the application

 @param locator - control whose click navigates or reloads
 */
async function clickAndWaitForLoad(
  page: Page,
  locator: Locator,
): Promise<void> {
  await Promise.all([
    page.waitForEvent('load',),
    locator.click(),
  ],);
}

/**
 Opens the inbox and waits for the client entry to render its controls.

 @param page - browser page driving the application

 @param server - running Done server the page belongs to
 */
async function openInbox(
  page: Page,
  server: RunningServer,
): Promise<void> {
  await page.goto(`${server.baseUrl}/`,);
  await expect(page.getByRole('button', { name: 'Add task', },),).toBeVisible();
}

/**
 Creates one task through the inbox FAB dialog and waits for the reload.

 @param page - browser page on the inbox

 @param title - task title to type and submit
 */
async function createTaskThroughDialog(
  page: Page,
  title: string,
): Promise<void> {
  await page.getByRole('button', { name: 'Add task', },)
    .click();
  await page.getByLabel('Task title',)
    .fill(title,);
  await clickAndWaitForLoad(
    page,
    page.getByRole('button', { name: 'Create', },),
  );
  await expect(page.locator('task-card',)
    .first()
    .getByRole('button', { name: title, exact: true, },),).toBeVisible();
}

/**
 Reads the first chip text of the first task card on the page.

 @param page - browser page holding a task card

 @returns chip text, or the empty string when no text is present
 */
function firstCardChipText(page: Page,): Promise<string> {
  return page.locator('task-card',)
    .first()
    .locator('.chip',)
    .first()
    .evaluate(function chipText(element,) {
      return element.textContent
        ?? '';
    },);
}

/**
 Fails a create request with the server's error shape so the client shows its toast.

 @param route - intercepted Playwright request route
 */
async function failCreateRequest(route: Route,): Promise<void> {
  if (route.request()
    .method()
    === 'POST') {
    await route.fulfill({
      status: HTTP_INTERNAL_SERVER_ERROR,
      contentType: 'application/json',
      body: JSON.stringify({ error: CREATE_FAILURE_MESSAGE, },),
    },);
    return;
  }
  await route.continue();
}

//endregion Page helpers

//region Cases

test.describe('Done task and timer user flows', () => {
  test('creates a task through the dialog, keeps it across reload, and completes it from its card', async ({ page, doneServer, },) => {
    await openInbox(
      page,
      doneServer,
    );
    const title = 'Buy oat milk';
    await createTaskThroughDialog(
      page,
      title,
    );
    await page.reload();
    const card = page.locator('task-card',)
      .first();
    await expect(card.getByRole('button', { name: title, exact: true, },),).toBeVisible();
    await expect(card.getByText('tracked: 0:00:00',),).toBeVisible();
    await clickAndWaitForLoad(
      page,
      card.getByRole('button', { name: 'Complete task', },),
    );
    await expect(page.getByRole('button', { name: title, exact: true, },),).toHaveCount(0,);
  },);

  test('edits a task title and description from its detail page and keeps them across reload', async ({ page, doneServer, },) => {
    await openInbox(
      page,
      doneServer,
    );
    const originalTitle = 'Call the dentist';
    const updatedTitle = 'Book the dentist appointment';
    const description = 'Prefer a morning slot';
    await createTaskThroughDialog(
      page,
      originalTitle,
    );
    await clickAndWaitForLoad(
      page,
      page.locator('task-card',)
        .first()
        .getByRole('button', { name: originalTitle, exact: true, },),
    );
    await expect(page.getByLabel('Task title',),).toHaveValue(originalTitle,);
    await page.getByLabel('Task title',)
      .fill(updatedTitle,);
    await page.getByLabel('Task description',)
      .fill(description,);
    await clickAndWaitForLoad(
      page,
      page.locator('task-detail',)
        .getByRole('button', { name: 'Save', },),
    );
    await expect(page.getByLabel('Task title',),).toHaveValue(updatedTitle,);
    await expect(page.getByLabel('Task description',),).toHaveValue(description,);
    await page.reload();
    await expect(page.getByLabel('Task title',),).toHaveValue(updatedTitle,);
    await expect(page.getByLabel('Task description',),).toHaveValue(description,);
  },);

  test('finds a task through the search bar', async ({ page, doneServer, },) => {
    await openInbox(
      page,
      doneServer,
    );
    const title = 'Find the alfalfa seeds';
    await createTaskThroughDialog(
      page,
      title,
    );
    await clickAndWaitForLoad(
      page,
      page.locator('top-nav',)
        .getByRole('link', { name: 'Search', },),
    );
    const searchInput = page.getByLabel('Search titles and tags',);
    await searchInput.fill(SEARCH_QUERY,);
    await page.waitForURL(function reachedSearchResults(url,) {
      return (url.pathname === '/search')
        && (url.searchParams.get('q',) === SEARCH_QUERY);
    },);
    await expect(page.locator('task-card',)
      .first()
      .getByRole('button', { name: title, exact: true, },),).toBeVisible();
  },);

  test('starts and stops a timer and keeps tracked time across In Progress and Inbox', async ({ page, doneServer, },) => {
    await openInbox(
      page,
      doneServer,
    );
    const title = 'Write the release note';
    await createTaskThroughDialog(
      page,
      title,
    );
    await clickAndWaitForLoad(
      page,
      page.locator('task-card',)
        .first()
        .getByRole('button', { name: title, exact: true, },),
    );
    await clickAndWaitForLoad(
      page,
      page.locator('task-detail',)
        .getByRole('button', { name: 'Start', },),
    );
    await expect(page.locator('task-detail',)
      .getByRole('button', { name: 'Start', },),).toBeDisabled();
    await expect(page.locator('task-detail',)
      .getByRole('button', { name: 'Stop', },),).toBeEnabled();
    await clickAndWaitForLoad(
      page,
      page.locator('side-drawer',)
        .getByRole('link', { name: 'In Progress', },)
        .first(),
    );
    await expect(page.locator('task-card',)
      .first()
      .getByRole('button', { name: title, exact: true, },),).toBeVisible();
    const runningChip = await firstCardChipText(page,);
    await expect.poll(
      function trackedChipChanged() {
        return firstCardChipText(page,);
      },
      {
        timeout: TIMER_CHANGE_TIMEOUT_MS,
      },
    )
      .not.toBe(runningChip,);
    await clickAndWaitForLoad(
      page,
      page.locator('task-card',)
        .first()
        .getByRole('button', { name: title, exact: true, },),
    );
    await clickAndWaitForLoad(
      page,
      page.locator('task-detail',)
        .getByRole('button', { name: 'Stop', },),
    );
    await expect(page.locator('task-detail',)
      .getByRole('button', { name: 'Stop', },),).toBeDisabled();
    await expect(page.locator('task-detail',)
      .getByRole('button', { name: 'Start', },),).toBeEnabled();
    await clickAndWaitForLoad(
      page,
      page.locator('side-drawer',)
        .getByRole('link', { name: 'In Progress', },)
        .first(),
    );
    await expect(page.getByText('No active timers.',),).toBeVisible();
    await clickAndWaitForLoad(
      page,
      page.locator('side-drawer',)
        .getByRole('link', { name: 'Inbox', },)
        .first(),
    );
    const storedChip = await firstCardChipText(page,);
    expect(storedChip,).not.toBe('tracked: 0:00:00',);
  },);

  test('opens a card with the keyboard and shows the create-error toast', async ({ page, doneServer, },) => {
    await openInbox(
      page,
      doneServer,
    );
    const title = 'Water the plants';
    await createTaskThroughDialog(
      page,
      title,
    );
    const titleButton = page.locator('task-card',)
      .first()
      .getByRole('button', { name: title, exact: true, },);
    await titleButton.focus();
    await Promise.all([
      page.waitForEvent('load',),
      page.keyboard.press('Enter',),
    ],);
    await expect(page.getByLabel('Task title',),).toHaveValue(title,);

    await page.goto(`${doneServer.baseUrl}/`,);
    await page.route(
      '**/api/tasks',
      failCreateRequest,
    );
    await page.getByRole('button', { name: 'Add task', },)
      .click();
    await page.getByLabel('Task title',)
      .fill('This create will fail',);
    await page.getByRole('button', { name: 'Create', },)
      .click();
    await expect(page.locator('toast-message',),).toHaveAttribute(
      'message',
      CREATE_FAILURE_MESSAGE,
    );
    await page.unroute(
      '**/api/tasks',
      failCreateRequest,
    );
  },);
});

//endregion Cases
