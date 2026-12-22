/**
 Records `monochromatic-lint` fixing both findings, leaving a clean run.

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
  name: 'fix-and-clean',
  title: 'monochromatic-lint --fix and --fix-content repair findings, then a run is clean',
  columns: 125,
  rows: 21,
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
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: `monochromatic-lint --fix ${NOTES_FILENAME}`,
    },
    {
      kind: 'waitFor',
      text: 'markdown/no-bare-urls',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the whitespace fix',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: `cat ${NOTES_FILENAME}`,
    },
    {
      kind: 'waitFor',
      text: 'This line holds two sentences.',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after checking the whitespace fix',
    },
    {
      kind: 'type',
      text: `monochromatic-lint --fix-content ${NOTES_FILENAME}`,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the content fix',
    },
    {
      kind: 'type',
      text: `cat ${NOTES_FILENAME}`,
    },
    {
      kind: 'waitFor',
      text: '<https://example.com/guide>',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after checking the content fix',
    },
    {
      kind: 'type',
      text: `monochromatic-lint ${NOTES_FILENAME}`,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the clean run',
      readingPauseMs: 2_000,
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
