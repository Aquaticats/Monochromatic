/**
 Records `environment-launcher shell` printing the checkout environment as
 bash assignments and loading them into the recorded shell.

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
 concurrently with the printed assignments (issue 7174).
 */
const LOGGER_FALLBACK =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 Printed bash assignment whose position relative to the logger notice can vary.
 */
const PATH_ASSIGNMENT =
  "export PATH='/home/recorder/demo/.cache/bin:/recording/input/bin:/usr/local/bin:/usr/bin:/bin'";

/**
 Printed bash assignment of the repository root placeholder.
 */
const CONFIG_ASSIGNMENT = "export EXAMPLE_CONFIG='/home/recorder/demo/config/example.json'";

/**
 Printed bash assignment of the repository home placeholder.
 */
const HOME_ASSIGNMENT = "export EXAMPLE_HOME='/home/recorder/example-data'";

/**
 Printed bash assignment the tool environment declaration overrides.
 */
const MODE_ASSIGNMENT = "export EXAMPLE_MODE='from-tool'";

/**
 Pause, in milliseconds, for a viewer to read a printed input file.
 */
const FILE_READING_PAUSE_MS = 700;

/**
 Pause, in milliseconds, for a viewer to read the printed assignments.
 */
const ASSIGNMENTS_READING_PAUSE_MS = 1_500;

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'shell-assignments-for-checkout',
  title: 'environment-launcher prints shell assignments for the checkout environment',
  columns: 126,
  rows: 28,
  sampleFiles: [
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
  ],
  unorderedLines: [
    LOGGER_FALLBACK,
    PATH_ASSIGNMENT,
    CONFIG_ASSIGNMENT,
    HOME_ASSIGNMENT,
    MODE_ASSIGNMENT,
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
      text: 'launcher shell --shell bash',
    },
    {
      kind: 'waitFor',
      text: MODE_ASSIGNMENT,
      label: 'bash assignments for the computed environment',
      readingPauseMs: ASSIGNMENTS_READING_PAUSE_MS,
    },
    {
      kind: 'waitFor',
      text: CHECKOUT_PROMPT,
      label: 'prompt after the printed assignments',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'eval "$(launcher shell --shell bash)" && printenv EXAMPLE_MODE EXAMPLE_HOME',
    },
    {
      kind: 'waitFor',
      text: 'from-tool',
      label: 'variable value in the recorded shell after eval',
      readingPauseMs: 600,
    },
    {
      kind: 'waitFor',
      text: CHECKOUT_PROMPT,
      label: 'prompt after printing the loaded variables',
      readingPauseMs: ASSIGNMENTS_READING_PAUSE_MS,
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
