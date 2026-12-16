/**
 Drives `agent-browser` over one list of pages at one viewport width and one colour scheme, and
 appends one JSON line of measurements per page to a file.

 One call measures one arm, which is what the design's step 10 sketches: the sweep of a build is
 four arms of 120 pages, and `run-the-sweep-over-a-build.ts` is what serves a build and calls this
 one four times.

 Every `agent-browser` answer is read from its `--json` envelope, never from its printed lines:
 the console, the page errors and the request log are lists of records, and the page measurement
 is the value the in-page probe ({@link measurePageCallSource}) returns.

 @module
 */

import {
  appendFile,
  writeFile
} from 'node:fs/promises';

import {
  object,
  string
} from 'valibot';

import {
  runBrowserCommand,
  type BrowserCommandResult
} from './browse-with-agent-browser.ts';
import {
  measurePageCallSource,
  PROBE_LIST_LIMITS
} from './page-metrics.ts';
import {
  payloadOf,
  schemaOrMarker,
  UNREADABLE_TEXT
} from './read-an-agent-browser-answer.ts';
import {
  readLoadAnswers,
  type ConsoleEntry,
  type Measurement,
  type TrackedRequest
} from './read-the-answers-of-one-load.ts';
/**
 How long a page gets to settle after it loads and before the probe measures it.

 The survey waited for the fonts and then 150 ms; a quarter second keeps that margin while the
 webfonts of a page still arrive.
 */
export const DEFAULT_SETTLE_MILLISECONDS = 250;

/**
 The viewport height every arm asks for, which nothing in a measurement depends on.
 */
export const SWEEP_VIEWPORT_HEIGHT = 900;

/**
 The shape of an `open` answer, whose `url` says the page loaded.
 */
const LOADED_PAGE_ANSWER = object({ url: string(), },);

/**
 What one page load recorded.

 @internal
 */
export type PageRecord = {
  /**
   Path the page was opened at, as the page list names it.
   */
  readonly page: string;
  /**
   Viewport width the arm asked for.
   */
  readonly viewportWidth: number;
  /**
   Colour scheme the arm asked for.
   */
  readonly colourScheme: 'light' | 'dark';
  /**
   Whether the navigation command answered with a loaded page.
   */
  readonly navigationOk: boolean;
  /**
   The URL the navigation ended on, or the failure's text.
   */
  readonly navigationDetail: string;
  /**
   What the probe measured, or why nothing could be measured.
   */
  readonly measurement: Measurement;
  /**
   Console messages the page printed during the load.
   */
  readonly consoleMessages: readonly ConsoleEntry[];
  /**
   Uncaught page errors the browser reported during the load.
   */
  readonly pageErrors: readonly string[];
  /**
   Requests the browser tracked during the load.
   */
  readonly trackedRequests: readonly TrackedRequest[];
  /**
   Wall time from the first clear to the last answer.
   */
  readonly elapsedMilliseconds: number;
};

/**
 What one arm did.

 @internal
 */
export type SweepArmResult = {
  /**
   One record per page the arm measured, in page-list order.
   */
  readonly records: readonly PageRecord[];
  /**
   Pages the arm never reached, because its deadline passed first.
   */
  readonly notMeasuredPages: readonly string[];
  /**
   The JSONL file the records were appended to.
   */
  readonly outputPath: string;
};

/**
 What one arm needs to run.

 @internal
 */
export type SweepArmOptions = {
  /**
   Origin the pages are opened against, with or without a trailing slash.
   */
  readonly baseUrl: string;
  /**
   Paths to open, each starting with `/`.
   */
  readonly pages: readonly string[];
  /**
   Viewport width to ask the browser for.
   */
  readonly viewportWidth: number;
  /**
   Colour scheme to ask the browser for.
   */
  readonly colourScheme: 'light' | 'dark';
  /**
   Browser session to drive, so the four arms share one browser.
   */
  readonly sessionName: string;
  /**
   JSONL file to append one record per page to.
   */
  readonly outputPath: string;
  /**
   How long the page gets to settle before the probe measures it.
   */
  readonly settleMilliseconds: number;
  /**
   How long one `agent-browser` call may take.
   */
  readonly commandTimeoutMilliseconds: number;
  /**
   Epoch milliseconds after which the arm stops opening pages.
   */
  readonly deadlineAtEpochMilliseconds: number;
};

/**
 How many pages pass between two progress lines.
 */
const PROGRESS_EVERY_PAGES = 20;

/**
 How many characters of a failed navigation's message a record keeps.
 */
const FAILURE_TEXT_LIMIT = 300;

/**
 Clears the three logs the driver reads after each load.

 @param sessionName - The browser session the logs belong to.
 
 @param commandTimeoutMilliseconds - How long one clear may take.
 */
async function clearLoadLogs({
  sessionName,
  commandTimeoutMilliseconds
}: {
  readonly sessionName: string;
  readonly commandTimeoutMilliseconds: number;
}): Promise<void> {
  await Promise.all([
    runBrowserCommand({
      sessionName,
      words: [
        'console',
        '--clear',
      ],
      standardInput: '',
      timeoutMilliseconds: commandTimeoutMilliseconds,
    },),
    runBrowserCommand({
      sessionName,
      words: [
        'errors',
        '--clear',
      ],
      standardInput: '',
      timeoutMilliseconds: commandTimeoutMilliseconds,
    },),
    runBrowserCommand({
      sessionName,
      words: [
        'network',
        'requests',
        '--clear',
      ],
      standardInput: '',
      timeoutMilliseconds: commandTimeoutMilliseconds,
    },),
  ],);
}

/**
 Reads whether the page loaded, from the navigation's own answer.

 @param navigation - The `open` command's answer.

 @returns The URL the load ended on, or the unreadable marker.
 */
function loadedPageOf({ navigation }: { readonly navigation: BrowserCommandResult; },): string | typeof UNREADABLE_TEXT {
  /**
   The navigation's payload, read before it is checked against its shape.
   */
  const navigated = payloadOf({
    result: navigation,
    commandName: 'open',
  },);
  if (!navigated.readable) return UNREADABLE_TEXT;
  /**
   The payload as a loaded page.
   */
  const loaded = schemaOrMarker({
    payload: navigated.value,
    schema: LOADED_PAGE_ANSWER,
    commandName: 'open',
  },);
  return loaded === UNREADABLE_TEXT ? UNREADABLE_TEXT : loaded.url;
}

/**
 Opens one page, measures it with the probe, and reads the three logs.

 @param page - The page path, as the page list names it.
 
 @param url - The absolute URL to open.
 
 @param probeSource - The probe's source text.
 
 @param viewportWidth - The width the arm asked for.
 
 @param colourScheme - The scheme the arm asked for.
 
 @param sessionName - The browser session to drive.
 
 @param commandTimeoutMilliseconds - How long one command may take.

 @returns The page's record.
 */
async function measureOnePage({
  page,
  url,
  probeSource,
  viewportWidth,
  colourScheme,
  sessionName,
  commandTimeoutMilliseconds
}: {
  readonly page: string;
  readonly url: string;
  readonly probeSource: string;
  readonly viewportWidth: number;
  readonly colourScheme: 'light' | 'dark';
  readonly sessionName: string;
  readonly commandTimeoutMilliseconds: number;
}): Promise<PageRecord> {
  /**
   When the load started, which the record's wall time is measured from.
   */
  const startedAt = Date.now();
  await clearLoadLogs({
    sessionName,
    commandTimeoutMilliseconds,
  },);
  /**
   The navigation's answer, whose status says whether the page loaded.
   */
  const navigation = await runBrowserCommand({
    sessionName,
    words: [
      'open',
      url,
    ],
    standardInput: '',
    timeoutMilliseconds: commandTimeoutMilliseconds,
  },);
  /**
   The URL the load ended on, or the unreadable marker.
   */
  const loadedPage = loadedPageOf({ navigation, },);
  /**
   The probe's answer, which is the measurement itself.
   */
  const evaluation = await runBrowserCommand({
    sessionName,
    words: [
      'eval',
      '--stdin',
    ],
    standardInput: probeSource,
    timeoutMilliseconds: commandTimeoutMilliseconds,
  },);
  /**
   Each answer read after the load: messages, errors and tracked requests.
   */
  const [consoleAnswer, errorsAnswer, requestsAnswer,] = await Promise.all([
    runBrowserCommand({
      sessionName,
      words: ['console',],
      standardInput: '',
      timeoutMilliseconds: commandTimeoutMilliseconds,
    },),
    runBrowserCommand({
      sessionName,
      words: ['errors',],
      standardInput: '',
      timeoutMilliseconds: commandTimeoutMilliseconds,
    },),
    runBrowserCommand({
      sessionName,
      words: [
        'network',
        'requests',
      ],
      standardInput: '',
      timeoutMilliseconds: commandTimeoutMilliseconds,
    },),
  ],);
  /**
   What the four answers say.
   */
  const answers = readLoadAnswers({
    answers: {
      evaluation,
      console: consoleAnswer,
      errors: errorsAnswer,
      requests: requestsAnswer,
    },
  },);
  return {
    page,
    viewportWidth,
    colourScheme,
    navigationOk: loadedPage !== UNREADABLE_TEXT,
    navigationDetail: loadedPage === UNREADABLE_TEXT
      ? navigation.stderr
        .trim()
        .slice(
        0,
        FAILURE_TEXT_LIMIT,
        )
      : loadedPage,
    measurement: answers.measurement,
    consoleMessages: answers.consoleMessages,
    pageErrors: answers.pageErrors,
    trackedRequests: answers.trackedRequests,
    elapsedMilliseconds: Date.now() - startedAt,
  };
}

/**
 Measures one arm: one page list, one viewport width, one colour scheme.

 @param options - The arm's pages, browser shape, output file and deadline.

 @returns The records it wrote and the pages its deadline left unmeasured.

 @example
 ```ts
 const arm = await runSweepArm({
   baseUrl: 'http://127.0.0.1:4477',
   pages: ['/', '/en'],
   viewportWidth: 320,
   colourScheme: 'light',
   sessionName: 'aquati-cat-sweep',
   outputPath: 'sweep-report/page-measurements-width-320-scheme-light.jsonl',
   settleMilliseconds: 250,
   commandTimeoutMilliseconds: 90_000,
   deadlineAtEpochMilliseconds: Date.now() + 240_000,
 });
 ```
 */
export async function runSweepArm(options: SweepArmOptions,): Promise<SweepArmResult> {
  /**
   Origin without a trailing slash, so one page path joins it once.
   */
  const baseUrl = options.baseUrl
    .endsWith('/',) ? options.baseUrl
      .slice(
      0,
      -1,
      ) : options.baseUrl;
  /**
   The probe's source text, built once for every page of the arm.
   */
  const probeSource = measurePageCallSource({
    settleMilliseconds: options.settleMilliseconds,
    listLimits: PROBE_LIST_LIMITS,
  },);
  await writeFile(
    options.outputPath,
    '',
  );
  await runBrowserCommand({
    sessionName: options.sessionName,
    words: [
      'set',
      'viewport',
      String(options.viewportWidth,),
      String(SWEEP_VIEWPORT_HEIGHT,),
    ],
    standardInput: '',
    timeoutMilliseconds: options.commandTimeoutMilliseconds,
  },);
  await runBrowserCommand({
    sessionName: options.sessionName,
    words: [
      'set',
      'media',
      options.colourScheme,
    ],
    standardInput: '',
    timeoutMilliseconds: options.commandTimeoutMilliseconds,
  },);

  /**
   The pages this arm measured, in page-list order.
   */
  const records: PageRecord[] = [];
  /**
   The pages the arm's deadline left unmeasured.
   */
  const notMeasuredPages: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- one browser session measures one page at a time: a load, its four answers and its record line each finish before the next page is opened, and the deadline is read between them */
  for (const [index, page,] of options.pages
    .entries()) {
    if (Date.now() >= options.deadlineAtEpochMilliseconds) {
      notMeasuredPages.push(...options.pages
        .slice(index,),);
      break;
    }
    /**
     The page's measurements, written as one JSON line below.
     */
    const record = await measureOnePage({
      page,
      url: `${baseUrl}${page}`,
      probeSource,
      viewportWidth: options.viewportWidth,
      colourScheme: options.colourScheme,
      sessionName: options.sessionName,
      commandTimeoutMilliseconds: options.commandTimeoutMilliseconds,
    },);
    records.push(record,);
    await appendFile(
      options.outputPath,
      `${JSON.stringify(record,)}\n`,
    );
    if ((records.length % PROGRESS_EVERY_PAGES) === 0) {
      process.stderr
        .write(
        `${records.length}/${options.pages
          .length} ${options.viewportWidth} ${options.colourScheme}\n`,
        );
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  process.stderr
    .write(
    `measured ${records.length} of ${options.pages
      .length} pages at ${options.viewportWidth}px`
      + ` in the ${options.colourScheme} scheme -> ${options.outputPath}\n`,
    );
  return {
    records,
    notMeasuredPages,
    outputPath: options.outputPath,
  };
}
