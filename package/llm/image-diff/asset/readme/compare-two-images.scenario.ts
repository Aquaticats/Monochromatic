/**
 Records `image-diff compare` comparing two small invented PNG images through
 the Voyage and Gemini providers and a description, against a labelled local
 stand-in service.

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
 Startup of the invented home's `.bashrc`, which writes the invented images,
 makes fresh placeholder keys, starts the labelled local stand-in service and
 routes the two paid API hosts to it before the first prompt.

 @returns `.bashrc` text for the sample file
 */
function standinSetup(): string {
  return [
    '# Stand-in setup for the recording: writes the invented PNGs, makes fresh',
    '# placeholder keys, starts the labelled local service and routes the paid API hosts to it.',
    'node "$HOME/standin/make-images.cjs" "$HOME"',
    'export IMAGE_DIFF_VOYAGE_API_KEY="$(openssl rand -hex 16)"',
    'export IMAGE_DIFF_GEMINI_API_KEY="$(openssl rand -hex 16)"',
    'export NODE_OPTIONS="--require=$HOME/standin/route.cjs"',
    '(node "$HOME/standin/server.cjs" >>"$HOME/standin/server.log" 2>&1 &)',
    'until curl --silent --output /dev/null --max-time 2 http://127.0.0.1:8787/health; do sleep 0.05; done',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'compare-two-images',
  title: 'image-diff compares two images through all providers',
  columns: 100,
  rows: 29,
  sampleFiles: [
    {
      path: 'standin/route.cjs',
      from: 'files/standin-fetch-route.txt',
    },
    {
      path: 'standin/server.cjs',
      from: 'files/standin-embedding-service.txt',
    },
    {
      path: 'standin/make-images.cjs',
      from: 'files/make-sample-images.txt',
    },
    {
      path: '.bashrc',
      content: standinSetup(),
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
      text: 'file before.png after.png',
    },
    {
      kind: 'waitFor',
      text: 'before.png: PNG image data, 8 x 8',
      label: 'before image file',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after showing the input images',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: 'image-diff compare before.png after.png > result.json',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the comparison wrote its result',
    },
    {
      kind: 'type',
      text: 'cat result.json',
    },
    {
      kind: 'waitFor',
      text: 'Stand-in description: the after image adds a red bar along the top.',
      label: 'sample description from the stand-in',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the comparison result',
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
