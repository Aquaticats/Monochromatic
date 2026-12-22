/**
 Records `open-code-review-issue --interactive` selecting the ordinary finding,
 leaving the security finding withheld, and confirming the batch before it
 creates the Issue.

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
 Logger fallback notice from issue 7174, which can land inside the prompt line
 while it redraws.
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
  name: 'select-findings-interactively',
  title: 'open-code-review-issue lets you choose findings and confirm before creating',
  columns: 100,
  rows: 28,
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
      text: `open-code-review-issue --interactive review.json --repo ${REPOSITORY}`,
    },
    {
      kind: 'waitFor',
      text: 'Select findings to create as GitHub Issues',
      label: 'ordinary finding picker',
      readingPauseMs: 1_500,
    },
    {
      kind: 'key',
      key: 'Enter',
    },
    {
      kind: 'waitFor',
      text: 'SECURITY findings: select only findings safe to disclose publicly',
      label: 'security finding picker',
      readingPauseMs: 2_000,
    },
    {
      kind: 'key',
      key: 'Enter',
    },
    {
      kind: 'waitFor',
      text: 'Withheld SECURITY findings: 1',
      label: 'batch summary with the withheld security finding',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: 'Create these public GitHub Issues? Type yes or no',
      label: 'explicit batch confirmation',
    },
    {
      kind: 'type',
      text: 'yes',
    },
    {
      kind: 'waitFor',
      text: 'Created GitHub Issues:',
      label: 'created Issue list',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: `${REPOSITORY}/issues/1`,
      label: 'created Issue URL',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after publication',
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
