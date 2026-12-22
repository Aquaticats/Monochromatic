/**
 Records `page-weight` reporting a missing image and exiting with code 2.

 The probe warnings come from `fileSize` in
 `package/page-weight/cli/src/size.ts`, which warns when the optional `.zst`
 companion is absent, and the concurrent `Promise.all` calls let them arrive in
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
 Warning line printed when one file cannot be read.

 @param path - path of the file relative to the invented dist root

 @returns exact stderr line the tool prints
 */
function probeWarning(path: string,): string {
  /**
   Path probed for readability.
   */
  const file = `/home/recorder/${DIST}/${path}`;
  return `[page-weight] file readability probe failed for ${file}: ENOENT: no such file or directory, stat '${file}'`;
}

/**
 Warning line printed when the optional `.zst` companion is absent.

 @param path - path of the file relative to the invented dist root

 @returns exact stderr line the tool prints
 */
function missingCompanionWarning(path: string,): string {
  return probeWarning(`${path}.zst`,);
}

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'unresolved-reference',
  title: 'page-weight reports an unresolved asset and exits with code 2',
  columns: 110,
  rows: 26,
  sampleFiles: [
    {
      path: `${DIST}/index.html`,
      from: 'sample-broken-site/index.html',
    },
  ],
  unorderedLines: [
    missingCompanionWarning('index.html',),
    missingCompanionWarning('img/hero.png',),
    probeWarning('img/hero.png',),
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: `head -n 20 ${DIST}/index.html`,
    },
    {
      kind: 'waitFor',
      text: 'Missing hero image',
      label: 'shown input file',
    },
    {
      kind: 'type',
      text: `${PAGE_WEIGHT} ${DIST}`,
    },
    {
      kind: 'waitFor',
      text: 'unresolved references',
      label: 'unresolved reference warning',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the report',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'echo "exit=$?"',
    },
    {
      kind: 'waitFor',
      text: 'exit=2',
      label: 'exit status of the report command',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the exit status',
      readingPauseMs: 1_000,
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
