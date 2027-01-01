/**
 Records `monochromatic-lint` reporting a bare URL and a missing line break in one Markdown file.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Configuration file name in the invented home folder.
 */
const CONFIG_FILENAME = 'monochromatic-lint.config.jsonc';

/**
 Markdown file name in the invented home folder.
 */
const NOTES_FILENAME = 'notes.md';

/**
 Configuration that turns on one whitespace-fixing rule and one content-fixing rule.
 */
const CONFIG_TEXT = [
  '// monochromatic-lint.config.jsonc',
  '[',
  '  {',
  '    "files": ["**/*.md"],',
  '    "rules": {',
  '      "markdown/semantic-line-breaks": { "severity": "error" },',
  '      "markdown/no-bare-urls": { "severity": "error" }',
  '    }',
  '  }',
  ']',
  '',
].join('\n',);

/**
 Markdown file holding one bare URL and one paragraph with two sentences on one line.
 */
const NOTES_TEXT = [
  '# Notes',
  '',
  'Read the guide at https://example.com/guide for the full list of options.',
  '',
  'The linter adds a line break after a sentence. This line holds two sentences.',
  '',
].join('\n',);

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'report-findings',
  title: 'monochromatic-lint reports findings as JSON Lines',
  columns: 125,
  rows: 14,
  sampleFiles: [
    {
      path: CONFIG_FILENAME,
      content: CONFIG_TEXT,
    },
    {
      path: NOTES_FILENAME,
      content: NOTES_TEXT,
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: `bat ${NOTES_FILENAME}`,
    },
    {
      kind: 'waitFor',
      text: 'This line holds two sentences.',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading the file',
    },
    {
      kind: 'type',
      text: `monochromatic-lint ${NOTES_FILENAME}`,
    },
    {
      kind: 'waitFor',
      text: 'markdown/no-bare-urls',
    },
    {
      kind: 'waitFor',
      text: 'markdown/semantic-line-breaks',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the findings',
    },
    {
      kind: 'type',
      text: 'exit',
      inShell: {
        // Plain `exit` ends PowerShell with 0 whatever the last command returned.
        pwsh: 'exit $LASTEXITCODE',
      },
    },
    {
      kind: 'waitForExit',
      code: 1,
    },
  ],
};

export default scenario;
