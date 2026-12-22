/**
 Records `search-fetch fetch` returning stand-in sample markdown.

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
 Loopback port the stand-in listens on as an HTTP CONNECT proxy.
 */
const STANDIN_PORT = 18_080;

/**
 Shell start-up that creates a fresh certificate and provider keys, starts the
 labelled stand-in on loopback and points Node's fetch at it.

 @returns `.bashrc` text for the sample file
 */
function standInBashrc(): string {
  return [
    '# Sample shell start-up for the recording: create a fresh certificate and',
    "# provider keys, start the labelled local stand-in and point Node's fetch at it.",
    'mkdir --parents -- "$HOME/standin"',
    'NODE_EXTRA_CA_CERTS="$HOME/standin/cert.pem"',
    `HTTPS_PROXY=http://127.0.0.1:${String(STANDIN_PORT,)}`,
    'NODE_USE_ENV_PROXY=1',
    'DEEPSEEK_API_KEY="$(openssl rand -hex 16)"',
    'EXA_API_KEY="$(openssl rand -hex 16)"',
    'LINKUP_API_KEY="$(openssl rand -hex 16)"',
    'export NODE_EXTRA_CA_CERTS HTTPS_PROXY NODE_USE_ENV_PROXY DEEPSEEK_API_KEY EXA_API_KEY LINKUP_API_KEY',
    "openssl req -x509 -newkey rsa:2048 -nodes -keyout \"$HOME/standin/key.pem\" -out \"$HOME/standin/cert.pem\" -days 1 -subj /CN=api.deepseek.com -addext 'subjectAltName=DNS:api.deepseek.com,DNS:api.exa.ai,DNS:api.linkup.so' >/dev/null 2>&1",
    '(node "$HOME/standin/server.ts" >"$HOME/standin/server.log" 2>&1 &)',
    'until [ -f "$HOME/standin/ready" ]; do sleep 0.05; done',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'fetch-page',
  title: 'search-fetch fetch prints the stand-in sample page as markdown',
  columns: 100,
  rows: 12,
  sampleFiles: [
    {
      path: '.bashrc',
      content: standInBashrc(),
    },
    {
      path: 'standin/server.ts',
      from: 'search-fetch-standin-server.ts',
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
      text: 'search-fetch fetch https://docs.example.invalid/deploy',
    },
    {
      kind: 'waitFor',
      text: '# Deploy checklist (stand-in sample)',
      label: 'fetched markdown heading',
    },
    {
      kind: 'waitFor',
      text: '3. Publish the archive.',
      label: 'last line of the fetched markdown',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the fetched page',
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
