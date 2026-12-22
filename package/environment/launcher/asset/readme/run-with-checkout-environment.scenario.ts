/**
 Records `environment-launcher exec` running a program with the computed
 environment after showing the input files.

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
const CHECKOUT_PROMPT = 'recorder@recording:~/Projects/demo$ ';

/**
 Logger fallback notice the launcher writes while its file sink verifies
 concurrently with the started program's output (issue 7174).
 */
const LOGGER_FALLBACK =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 Value `printenv` prints for the variable the tool environment declaration
 overrides.
 */
const MODE_VALUE = 'from-tool';

/**
 Value `printenv` prints for the repository root placeholder.
 */
const CONFIG_VALUE = '/home/recorder/Projects/demo/config/example.json';

/**
 Value `printenv` prints for the repository home placeholder.
 */
const HOME_VALUE = '/home/recorder/example-data';

/**
 Value `printenv` prints for the search path with the declared directory in
 front.
 */
const PATH_VALUE =
  '/home/recorder/Projects/demo/.cache/bin:/recording/input/bin:/usr/local/bin:/usr/bin:/bin';

/**
 Pause, in milliseconds, for a viewer to read a printed input file.
 */
const FILE_READING_PAUSE_MS = 600;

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
  rows: 22,
  sampleFiles: [
    {
      path: 'Projects/demo/.git/HEAD',
      content: 'ref: refs/heads/main\n',
    },
    {
      path: 'Projects/demo/.git/objects/keep',
      content: '',
    },
    {
      path: 'Projects/demo/.git/refs/keep',
      content: '',
    },
    {
      path: 'Projects/demo/package/environment/launcher/repository-declaration.json',
      from: 'files/invented-repository-declaration.json',
    },
    {
      path: 'Projects/demo/.cache/chromapm.env.json',
      from: 'files/invented-chromapm-environment.json',
    },
  ],
  unorderedLines: [
    LOGGER_FALLBACK,
    MODE_VALUE,
    CONFIG_VALUE,
    HOME_VALUE,
    PATH_VALUE,
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'cd Projects/demo',
    },
    {
      kind: 'waitFor',
      text: CHECKOUT_PROMPT,
      label: 'prompt inside the invented checkout',
    },
    {
      kind: 'type',
      text: 'cat package/environment/launcher/repository-declaration.json',
    },
    {
      kind: 'waitFor',
      text: '"EXAMPLE_MODE": "{{root}}/config/example.json"',
      label: 'repository declaration variables',
      readingPauseMs: FILE_READING_PAUSE_MS,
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
      readingPauseMs: FILE_READING_PAUSE_MS,
    },
    {
      kind: 'waitFor',
      text: CHECKOUT_PROMPT,
      label: 'prompt after the tool environment declaration',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'launcher exec -- printenv EXAMPLE_MODE EXAMPLE_CONFIG EXAMPLE_HOME PATH',
    },
    {
      kind: 'waitFor',
      text: PATH_VALUE,
      label: 'computed environment values from the started program',
      readingPauseMs: RESULT_READING_PAUSE_MS,
    },
    {
      kind: 'waitFor',
      text: CHECKOUT_PROMPT,
      label: 'prompt after the program finished',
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
