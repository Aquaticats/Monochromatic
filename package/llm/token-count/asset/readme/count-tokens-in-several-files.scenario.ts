/**
 Records `token-count --model` counting the tokens in two sample files through
 a local stand-in for the Anthropic token counting API.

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
 Startup of the invented home's `.bashrc`, which makes a throwaway API key,
 starts the stand-in API on loopback and prints the stand-in's own listening
 line before the first prompt.

 @returns `.bashrc` text for the invented home folder
 */
function standinSetupBashrc(): string {
  return [
    '# Stand-in setup for the recording: makes a throwaway API key, starts the local Anthropic API stand-in on loopback and prints its listening line.',
    "export ANTHROPIC_BASE_URL='http://127.0.0.1:8787'",
    'export ANTHROPIC_API_KEY="$(openssl rand -hex 16)"',
    '(node "$HOME/standin/anthropic-api.ts" </dev/null >"$HOME/standin/server.log" 2>&1 &)',
    'for attempt in {1..100}; do',
    String.raw`  if grep --quiet 'listening' "$HOME/standin/server.log" 2>/dev/null; then break; fi`,
    '  sleep 0.05',
    'done',
    'cat "$HOME/standin/server.log"',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'count-tokens-in-several-files',
  title: 'token-count totals several files and takes a model name',
  columns: 100,
  rows: 19,
  sampleFiles: [
    {
      path: '.bashrc',
      content: standinSetupBashrc(),
    },
    {
      path: 'CLAUDE.md',
      from: 'files/workspace-CLAUDE.md',
    },
    {
      path: 'README.md',
      from: 'files/workspace-README.md',
    },
    {
      path: 'standin/anthropic-api.ts',
      from: 'standin-anthropic-api.ts',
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
      text: 'head --lines=4 CLAUDE.md README.md',
    },
    {
      kind: 'waitFor',
      text: 'A small project readme used to show the token counter.',
      label: 'sample file text',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the sample files',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'token-count --model claude-haiku-4-5 CLAUDE.md README.md',
    },
    {
      kind: 'waitFor',
      text: '59 total',
      label: 'total token count line',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the token counts',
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
