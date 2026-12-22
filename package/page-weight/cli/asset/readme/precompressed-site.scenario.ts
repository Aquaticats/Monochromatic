/**
 Records `page-weight` using the `.zst` companion sizes of an invented
 precompressed built site.

 The companion files hold short invented text, not zstd streams, because
 `wireSize` reads only their sizes; every raw asset is present so no
 readability probe warning appears.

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
 Companion of the homepage, standing in for its precompressed variant.
 */
const INDEX_COMPANION = 'invented homepage companion\n';

/**
 Companion of the linked stylesheet, standing in for its precompressed variant.
 */
const STYLESHEET_COMPANION = 'invented stylesheet companion\n';

/**
 Companion of the logo image, standing in for its precompressed variant.
 */
const LOGO_COMPANION = 'invented logo companion\n';

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'precompressed-site',
  title: 'page-weight counts each asset with its zst companion size',
  columns: 110,
  rows: 35,
  sampleFiles: [
    {
      path: `${DIST}/index.html`,
      from: `${SITE_PREFIX}index.html`,
    },
    {
      path: `${DIST}/index.html.zst`,
      content: INDEX_COMPANION,
    },
    {
      path: `${DIST}/css/site.css`,
      from: `${SITE_PREFIX}css/site.css`,
    },
    {
      path: `${DIST}/css/site.css.zst`,
      content: STYLESHEET_COMPANION,
    },
    {
      path: `${DIST}/img/logo.svg`,
      from: `${SITE_PREFIX}img/logo.svg`,
    },
    {
      path: `${DIST}/img/logo.svg.zst`,
      content: LOGO_COMPANION,
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: `head -n 20 ${DIST}/index.html ${DIST}/*.zst ${DIST}/*/*`,
    },
    {
      kind: 'waitFor',
      text: 'invented logo companion',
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
