/**
 Records `open-code-review-issue --non-interactive` printing a redacted
 publication plan for a review with one ordinary and one security finding.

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
 Invented repository destination the stand-in GitHub answers for.
 */
const REPOSITORY = 'https://github.com/example/review-demo';

/**
 Logger fallback notice from issue 7174, correct anywhere in the start output.
 */
const LOGGER_NOTICE =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 Startup that exposes the executable TypeScript stand-in as `gh` on PATH.
 */
const HOME_BASHRC = [
  'mkdir --parents "$HOME/bin"',
  'ln --symbolic --force -- "$HOME/standin-gh.ts" "$HOME/bin/gh"',
  'chmod u+x "$HOME/standin-gh.ts"',
  'export PATH="$HOME/bin:$PATH"',
  '',
].join('\n',);

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'preview-plan',
  title: 'open-code-review-issue prints a redacted publication plan',
  columns: 100,
  rows: 26,
  knownDefectLines: [
    {
      issue: 7_174,
      text: LOGGER_NOTICE,
      maxOccurrences: 1,
      embedded: true,
    },
  ],
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: 'standin-gh.ts',
      from: 'standin-gh.ts',
    },
    {
      path: 'review.json',
      from: 'files/ocr-review.json',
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
      text: 'cat review.json',
    },
    {
      kind: 'waitFor',
      text: '"src/auth.js"',
      label: 'shown review file',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the review file',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'gh --version',
    },
    {
      kind: 'waitFor',
      text: 'gh version 2.97.0 (stand-in)',
      label: 'stand-in GitHub CLI version',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the stand-in version',
    },
    {
      kind: 'type',
      text: `open-code-review-issue --non-interactive review.json --repo ${REPOSITORY}`,
    },
    {
      kind: 'waitFor',
      text: '"outcome":"preview"',
      label: 'redacted publication plan',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the plan',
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
