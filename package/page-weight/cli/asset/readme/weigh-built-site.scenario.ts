/**
 Records `page-weight` weighing a small invented built site, with no `.zst`
 companions beside its files.

 The probe warnings come from `fileSize` in
 `package/page-weight/cli/src/size.ts`, which warns when the optional `.zst`
 companion is absent, and the concurrent `Promise.all` calls in
 `package/page-weight/cli/src/index.ts` and `collect.ts` let them arrive in
 any order.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell.
 */
const PROMPT = 'recorder@recording:~$ ';

/**
 Built package entry staged in the invented home by the recorder manifest.
 */
const PAGE_WEIGHT =
  'node node_modules/@monochromatic-dev/page-weight-cli/dist/final/node/index.mjs';

/**
 Invented dist root inside the recorded home folder.
 */
const DIST = 'dist';

/**
 Path of the invented site's homepage inside the invented home folder.
 */
const SITE_PREFIX = 'sample-site/';

/**
 Path of the invented site's second page inside the invented home folder.
 */
const SECOND_PAGE = 'sample-site/about.html';

/**
 Warning line for one file probed without a `.zst` companion beside it.

 @param path - path of the file relative to the invented dist root

 @returns exact stderr line the tool prints
 */
function missingCompanionWarning(path: string,): string {
  /**
   Path probed for its optional `.zst` companion.
   */
  const file = `/home/recorder/${DIST}/${path}`;
  return `[page-weight] file readability probe failed for ${file}.zst: ENOENT: no such file or directory, stat '${file}.zst'`;
}

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'weigh-built-site',
  title: 'page-weight reports the weight of every page in a built site',
  columns: 110,
  rows: 37,
  sampleFiles: [
    {
      path: `${DIST}/index.html`,
      from: `${SITE_PREFIX}index.html`,
    },
    {
      path: `${DIST}/about.html`,
      from: SECOND_PAGE,
    },
    {
      path: `${DIST}/css/site.css`,
      from: `${SITE_PREFIX}css/site.css`,
    },
    {
      path: `${DIST}/img/logo.svg`,
      from: `${SITE_PREFIX}img/logo.svg`,
    },
  ],
  unorderedLines: [
    missingCompanionWarning('index.html',),
    missingCompanionWarning('about.html',),
    missingCompanionWarning('css/site.css',),
    missingCompanionWarning('img/logo.svg',),
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: `head -n 20 ${DIST}/index.html ${DIST}/about.html ${DIST}/css/* ${DIST}/img/*`,
    },
    {
      kind: 'waitFor',
      text: `==> ${DIST}/img/logo.svg <==`,
      label: 'shown input files',
    },
    {
      kind: 'type',
      text: `${PAGE_WEIGHT} ${DIST}`,
    },
    {
      kind: 'waitFor',
      text: 'median:',
      label: 'summary report',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the report',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 0,
    },
  ],
};

export default scenario;
