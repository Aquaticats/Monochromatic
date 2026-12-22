/**
 Records `search-fetch search` returning stand-in sample results as JSONL.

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
  name: 'search-web',
  title: 'search-fetch search returns stand-in sample results as JSONL',
  columns: 100,
  rows: 10,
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
      text: 'search-fetch search -- deploy checklist',
    },
    {
      kind: 'waitFor',
      text: '"title":"Stand-in sample: deploy checklist"',
      label: 'first stand-in result line',
    },
    {
      kind: 'waitFor',
      text: '"title":"Stand-in sample: release notes"',
      label: 'second stand-in result line',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the search results',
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
