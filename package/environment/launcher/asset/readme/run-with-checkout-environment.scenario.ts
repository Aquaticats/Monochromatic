/**
 Records `environment-launcher exec` running a checkout tool with the
 computed environment after showing the input files.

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
 Prompt of the recorded shell inside the invented checkout.
 */
const CHECKOUT_PROMPT = 'recorder@recording:~/demo$ ';

/**
 Logger fallback notice the launcher writes while its file sink verifies
 concurrently with the started program's output (issue 7174).
 */
const LOGGER_FALLBACK =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 Line the example tool prints from the computed environment.
 */
const TOOL_OUTPUT =
  'mode=from-tool config=/home/recorder/demo/config/example.json home=/home/recorder/example-data';

/**
 Pause, in milliseconds, for a viewer to read a printed input file.
 */
const FILE_READING_PAUSE_MS = 700;

/**
 Pause, in milliseconds, for a viewer to read the command result.
 */
const RESULT_READING_PAUSE_MS = 2_000;

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'run-with-checkout-environment',
  title: 'environment-launcher runs a program with the checkout environment',
  columns: 126,
  rows: 23,
  sampleFiles: [
    {
      path: '.bashrc',
      from: 'files/invented-bashrc',
    },
    {
      path: 'demo/.git/HEAD',
      content: 'ref: refs/heads/main\n',
    },
    {
      path: 'demo/.git/objects/keep',
      content: '',
    },
    {
      path: 'demo/.git/refs/keep',
      content: '',
    },
    {
      path: 'demo/package/environment/launcher/repository-declaration.json',
      from: 'files/invented-repository-declaration.json',
    },
    {
      path: 'demo/.cache/chromapm.env.json',
      from: 'files/invented-chromapm-environment.json',
    },
    {
      path: 'demo/.cache/bin/example-tool',
      from: 'files/invented-example-tool',
    },
  ],
  unorderedLines: [
    LOGGER_FALLBACK,
    TOOL_OUTPUT,
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'cd demo',
    },
    {
      kind: 'waitFor',
      text: CHECKOUT_PROMPT,
      label: 'prompt inside the invented checkout',
    },
    {
      kind: 'type',
      text: 'cat .git/HEAD',
    },
    {
      kind: 'waitFor',
      text: 'ref: refs/heads/main',
      label: 'Git marker of the invented checkout',
      readingPauseMs: FILE_READING_PAUSE_MS,
    },
    {
      kind: 'waitFor',
      text: CHECKOUT_PROMPT,
      label: 'prompt after the Git marker',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'cat package/environment/launcher/repository-declaration.json',
    },
    {
      kind: 'waitFor',
      text: '"EXAMPLE_MODE": "{{root}}/config/example.json"',
      label: 'repository declaration variables',
      readingPauseMs: 600,
    },
    {
      kind: 'waitFor',
      text: CHECKOUT_PROMPT,
      label: 'prompt after the repository declaration',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'cat .cache/chromapm.env.json',
    },
    {
      kind: 'waitFor',
      text: '"EXAMPLE_MODE": "from-tool"',
      label: 'tool environment declaration',
      readingPauseMs: 600,
    },
    {
      kind: 'waitFor',
      text: CHECKOUT_PROMPT,
      label: 'prompt after the tool environment declaration',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'cat .cache/bin/example-tool',
    },
    {
      kind: 'waitFor',
      text: String.raw`printf 'mode=%s config=%s home=%s\n'`,
      label: 'the tool the launcher will run',
      readingPauseMs: 600,
    },
    {
      kind: 'waitFor',
      text: CHECKOUT_PROMPT,
      label: 'prompt after the tool source',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'launcher exec -- example-tool',
    },
    {
      kind: 'waitFor',
      text: 'mode=from-tool',
      label: 'tool output from the computed environment',
      readingPauseMs: RESULT_READING_PAUSE_MS,
    },
    {
      kind: 'waitFor',
      text: CHECKOUT_PROMPT,
      label: 'prompt after the tool finished',
      readingPauseMs: 500,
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
