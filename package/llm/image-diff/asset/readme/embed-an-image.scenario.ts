/**
 Records `image-diff embed` embedding one small invented PNG image through the
 Voyage provider against a labelled local stand-in service.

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
    'node "$HOME/standin/make-images.ts" "$HOME"',
    'export IMAGE_DIFF_VOYAGE_API_KEY="$(openssl rand -hex 16)"',
    'export IMAGE_DIFF_GEMINI_API_KEY="$(openssl rand -hex 16)"',
    'export NODE_OPTIONS="--import=$HOME/standin/route.ts"',
    '(node "$HOME/standin/server.ts" >>"$HOME/standin/server.log" 2>&1 &)',
    'until curl --silent --output /dev/null --max-time 2 http://127.0.0.1:8787/health; do sleep 0.05; done',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'embed-an-image',
  title: 'image-diff embeds one image with the Voyage model',
  columns: 100,
  rows: 23,
  sampleFiles: [
    {
      path: 'standin/route.ts',
      from: 'files/standin-fetch-route.ts',
    },
    {
      path: 'standin/server.ts',
      from: 'files/standin-embedding-service.ts',
    },
    {
      path: 'standin/make-images.ts',
      from: 'files/make-sample-images.ts',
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
      text: 'file photo.png',
    },
    {
      kind: 'waitFor',
      text: 'photo.png: PNG image data, 8 x 8',
      label: 'photo image file',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after showing the input image',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: 'image-diff embed --provider voyage photo.png > result.json',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the embedding wrote its result',
    },
    {
      kind: 'type',
      text: "sed -n '1,8p' result.json",
    },
    {
      kind: 'waitFor',
      text: '"dimensions": 1024',
      label: 'dimensions of the embedding',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the embedding fields',
    },
    {
      kind: 'type',
      text: 'tail --lines=1 standin/server.log',
    },
    {
      kind: 'waitFor',
      text: 'stand-in: answered POST /v1/multimodalembeddings with 1 embedding of 1024 dimensions',
      label: 'stand-in answer line',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the stand-in answer',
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
