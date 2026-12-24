#!/usr/bin/env node

/**
 Runs inside the Playwright image, started by `playwright-image-start-check.ts`, with the image's own `node`: checks
 that the image answers with the pinned bun and with `npx`, and that Chromium, Firefox and WebKit each open a page this
 program serves and read what the page's script wrote.

 The suites run `npx playwright test` in the image, which runs their web server with `node` from its TypeScript source,
 as this file is run. Each browser is launched with the library's defaults and the device of the suite's project, as
 `playwright.browser.config.ts` sets them up.

 Every check runs even when another fails, so one run names everything that is broken. Each failure is an `::error::`
 line, which the runner turns into an annotation, and the exit status is 1 when there is one. The lines are the step's
 terminal output, so no tagged logger wraps them.

 Arguments: the folder of the `playwright-core` library, then the bun version. Imports only `node:` modules and sibling
 files that do: the container holds the folder of this file and no installed package.

 @example
 ```bash
 node /work/start-check/playwright-image-start-check-inside-the-image.ts /work/playwright-core 1.5.0
 ```
 */

import { once, } from 'node:events';
import { createServer, } from 'node:http';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  annotationDataOf,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

//region The library, as far as this program uses it

/**
 The browsers the suites have projects for, each with the device that project is set up as.
 */
const BROWSERS = [
  {
    name: 'chromium',
    device: 'Desktop Chrome',
  },
  {
    name: 'firefox',
    device: 'Desktop Firefox',
  },
  {
    name: 'webkit',
    device: 'Desktop Safari',
  },
] as const;

/**
 Name of a browser in the library.
 */
type BrowserName = (typeof BROWSERS)[number]['name'];

/**
 The part of a page this program uses.
 */
type Page = {
  /**
   Opens an address and waits for its `load` event.
   */
  readonly goto: (address: string,) => Promise<unknown>;
  /**
   Finds elements of the page. What `textContent` answers is only compared, so its type is left open.
   */
  readonly locator: (selector: string,) => { readonly textContent: () => Promise<unknown>; };
};

/**
 The part of a launched browser this program uses.
 */
type Browser = {
  /**
   Makes a context set up as a device.
   */
  readonly newContext: (device: unknown,) => Promise<{ readonly newPage: () => Promise<Page>; }>;
  /**
   The browser's own version.
   */
  readonly version: () => string;
  /**
   Ends the browser.
   */
  readonly close: () => Promise<void>;
};

/**
 The part of `playwright-core` this program uses.
 */
type Library = Readonly<Record<BrowserName, { readonly launch: () => Promise<Browser>; }>> & {
  /**
   The device descriptors by name.
   */
  readonly devices: Readonly<Record<string, unknown>>;
};

/**
 Asserts that an imported module has what this program calls.

 @param value - The imported module

 @returns Nothing; it narrows the module's type

 @throws {@link Error} When a browser has no `launch` function or there are no device descriptors

 @example
 ```ts
 assertLibrary(await import(address),);
 ```
 */
function assertLibrary(value: unknown,): asserts value is Library {
  if (((typeof value) !== 'object') || (value === null))
    throw new Error('the playwright-core module exports nothing',);
  for (const { name, } of BROWSERS) {
    /**
     The browser's entry in the module.
     */
    const browser: unknown = Reflect.get(
      value,
      name,
    );
    if (((typeof browser) !== 'object') || (browser === null)
      || ((typeof Reflect.get(
        browser,
        'launch',
      )) !== 'function'))
      throw new Error(`the playwright-core module has no ${name}.launch function`,);
  }
  /**
   The device descriptors.
   */
  const devices: unknown = Reflect.get(
    value,
    'devices',
  );
  if (((typeof devices) !== 'object') || (devices === null))
    throw new Error('the playwright-core module has no device descriptors',);
}

//endregion The library, as far as this program uses it

//region The page

/**
 Title of the served page, which its script copies into the element each browser reads.
 */
const PAGE_TITLE = 'read from the Playwright image';

/**
 Id of the element the page's script fills.
 */
const FILLED_ELEMENT = 'filled-by-script';

/**
 The served page: empty until its script has run.
 */
const PAGE = `<!doctype html><meta charset="utf-8"><title>${PAGE_TITLE}</title><p id="${FILLED_ELEMENT}"></p>`
  + `<script>document.getElementById('${FILLED_ELEMENT}').textContent = document.title;</script>`;

/**
 Loopback address the page is served on, so no network is involved.
 */
const LOOPBACK = '127.0.0.1';

/**
 Status the page is served with.
 */
const HTTP_OK = 200;

//endregion The page

//region The checks

/**
 Asks a program of the image for its version.

 @param program - Name of the program, looked up on the image's `PATH`

 @returns Its answer to `--version`, without the line break

 @throws {@link Error} When it cannot be started or ends with another status than 0

 @example
 ```ts
 const version = await versionOf('bun',);
 ```
 */
async function versionOf(program: string,): Promise<string> {
  /**
   How the program ended and what it printed.
   */
  const result = await runProgram({
    file: program,
    args: ['--version',],
    cwd: process.cwd(),
    captureStdout: true,
    reportStartFailure: false,
  },);
  if (result.startErrorCode !== undefined)
    throw new Error(`${program} could not be started (${result.startErrorCode})`,);
  if (result.status !== 0)
    throw new Error(`${program} --version ended with status ${String(result.status,)}`,);
  return result.stdout
    .trim();
}

/**
 Checks that bun is the version `playwright.Dockerfile` pins.

 @param expected - The pinned version

 @returns The line that says what was found

 @throws {@link Error} When bun cannot be run or answers with another version

 @example
 ```ts
 const line = await checkBun('1.5.0',);
 ```
 */
async function checkBun(expected: string,): Promise<string> {
  /**
   What `bun --version` printed.
   */
  const found = await versionOf('bun',);
  if (found !== expected)
    throw new Error(`bun --version answers ${found} where playwright.Dockerfile pins ${expected}`,);
  return `bun ${found}`;
}

/**
 Checks that `npx`, which the suites start Playwright with, runs.

 @returns The line that says what was found

 @throws {@link Error} When it cannot be run

 @example
 ```ts
 const line = await checkNpx();
 ```
 */
async function checkNpx(): Promise<string> {
  return `npx ${await versionOf('npx',)}`;
}

/**
 Opens the served page in one browser and reads what its script wrote.

 @param library - The `playwright-core` module

 @param name - Which browser

 @param device - Device the suite's project of that browser is set up as

 @param address - Where the page is served

 @returns The line that says what was done

 @throws {@link Error} When the browser does not start, does not open the page or reads something else

 @example
 ```ts
 const line = await checkBrowser({ library, name: 'webkit', device: 'Desktop Safari', address, },);
 ```
 */
async function checkBrowser(
  {
    library,
    name,
    device,
    address,
  }: {
    readonly library: Library;
    readonly name: BrowserName;
    readonly device: string;
    readonly address: string;
  },
): Promise<string> {
  /**
   Closes the browser however the check ends.
   */
  await using cleanup = new AsyncDisposableStack();
  /**
   The started browser.
   */
  const browser = await library[name]
    .launch();
  cleanup.defer(async function closeBrowser() {
    await browser.close();
  },);
  /**
   A context set up as the suite's project.
   */
  const context = await browser.newContext(library.devices[device],);
  /**
   Its page.
   */
  const page = await context.newPage();
  await page.goto(address,);
  /**
   What the page's script wrote.
   */
  const text = await page
    .locator(`#${FILLED_ELEMENT}`,)
    .textContent();
  if (text !== PAGE_TITLE)
    throw new Error(`read ${JSON.stringify(text,)} where the page's script writes ${JSON.stringify(PAGE_TITLE,)}`,);
  return `${name} ${browser.version()} opened a page and read it`;
}

/**
 What one check came to: the line to print, and whether it failed.
 */
type Report = {
  /**
   What was found, or the `::error::` command that says what is broken.
   */
  readonly line: string;
  /**
   Whether the check failed.
   */
  readonly failed: boolean;
};

/**
 Waits for a check and turns its end into what is printed, so that one failure does not hide the others.

 @param subject - What the check is about

 @param outcome - The running check

 @returns The line to print and whether the check failed

 @example
 ```ts
 const report = await reportOf({ subject: 'bun', outcome: checkBun('1.5.0',), },);
 ```
 */
async function reportOf(
  {
    subject,
    outcome,
  }: {
    readonly subject: string;
    readonly outcome: Promise<string>;
  },
): Promise<Report> {
  try {
    return {
      line: await outcome,
      failed: false,
    };
  }
  catch (error) {
    return {
      line: `::error title=The image fails the ${subject} check::${annotationDataOf({ text: String(error,), },)}`,
      failed: true,
    };
  }
}

/**
 Serves the page, runs every check and reports each.

 @throws {@link StepExitError} With status 1 when a check failed

 @throws {@link Error} When the arguments are missing or the library cannot be imported

 @example
 ```ts
 await checkImage();
 ```
 */
async function checkImage(): Promise<void> {
  /**
   The library's folder and the pinned bun version.
   */
  const [
    libraryFolder,
    bunVersion,
  ] = process.argv
    .slice(2,);
  if ((libraryFolder === undefined) || (bunVersion === undefined))
    throw new Error('give the folder of the playwright-core library, then the bun version playwright.Dockerfile pins',);
  /**
   The imported library.
   */
  const library: unknown = await import(pathToFileURL(join(
    libraryFolder,
    'index.mjs',
  ),)
    .href);
  assertLibrary(library,);
  /**
   Serves the one page to all three browsers.
   */
  const server = createServer(function servePage(
    _request,
    response,
  ) {
    response.writeHead(
      HTTP_OK,
      { 'content-type': 'text/html', },
    );
    response.end(PAGE,);
  },);
  server.listen(
    0,
    LOOPBACK,
  );
  await once(
    server,
    'listening',
  );
  /**
   Where the server listens.
   */
  const bound = server.address();
  if ((bound === null) || ((typeof bound) === 'string'))
    throw new Error('the page server has no TCP port',);
  /**
   The page's address.
   */
  const address = `http://${LOOPBACK}:${String(bound.port,)}/`;
  /**
   What each check came to, in the order given here.
   */
  const reports = await Promise.all([
    reportOf({
      subject: 'bun',
      outcome: checkBun(bunVersion,),
    },),
    reportOf({
      subject: 'npx',
      outcome: checkNpx(),
    },),
    ...BROWSERS.map(async function reportBrowser({
      name,
      device,
    },) {
      return await reportOf({
        subject: name,
        outcome: checkBrowser({
          library,
          name,
          device,
          address,
        },),
      },);
    },),
  ],);
  server.closeAllConnections();
  server.close();
  for (const { line, } of reports)
    say(line,);
  if (reports.some(function isFailure(report,) {
    return report.failed;
  },))
    throw new StepExitError(1,);
}

//endregion The checks

await runStep(checkImage,);
