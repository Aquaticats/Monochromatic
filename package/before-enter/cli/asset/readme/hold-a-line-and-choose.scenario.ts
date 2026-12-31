/**
 Records a held `find ... -delete` line whose question offers the rewritten
 `-print` line and the typed one, with the arrow keys moving the mark before
 Enter runs the safer line.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Lines that load the hook the way the README tells a person to, in the start
 file of each shell.
 */
const START_FILES = [
  {
    path: '.bashrc',
    content: 'eval "$(before-enter init bash)"\n',
  },
  {
    path: '.zshrc',
    content: 'eval "$(before-enter init zsh)"\n',
  },
  {
    path: '.config/fish/config.fish',
    content: 'before-enter init fish | source\n',
  },
  {
    path: '.config/powershell/Microsoft.PowerShell_profile.ps1',
    content: 'Invoke-Expression (& before-enter init pwsh | Out-String)\n',
  },
] as const;

/**
 Rule file read from the invented home.
 */
const RULE_FILE = '.config/monochromatic-dev/before-enter/delete.jsonc';

/**
 Typed line whose rule holds it and offers the listing line.
 */
const TYPED_LINE = 'find . -name "*.tmp" -delete';

/**
 Rule file text whose held rule turns `-delete` into `-print`.
 */
const DELETE_RULE = [
  '{',
  '  "rules": [',
  '    {',
  String.raw`      "name": "find-delete-lists-first", "when": "^find(?:\\s|$)",`,
  '      "rewrite": { "replace": "-delete", "with": "-print" },',
  '      "warn": "This deletes files.", "hold": true,',
  '    },',
  '  ],',
  '}',
  '',
].join('\n');

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'hold-a-line-and-choose',
  title: 'before-enter holds a find delete line and asks which line to run',
  columns: 80,
  rows: 19,
  sampleFiles: [
    ...START_FILES,
    {
      path: RULE_FILE,
      content: DELETE_RULE,
    },
    {
      path: 'notes/keep.txt',
      content: 'keep this\n',
    },
    {
      path: 'notes/old.tmp',
      content: 'temporary\n',
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: `bat ${RULE_FILE}`,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading the rule file',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'ls notes',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after listing the notes folder',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: TYPED_LINE,
    },
    {
      kind: 'waitFor',
      text: 'Enter or number run',
      label: 'question below the typed line',
      readingPauseMs: 1_500,
    },
    {
      kind: 'key',
      key: 'Down',
    },
    {
      kind: 'waitFor',
      text: `> 0  ${TYPED_LINE}`,
      label: 'mark moved to the typed line',
      readingPauseMs: 800,
    },
    {
      kind: 'key',
      key: 'Up',
    },
    {
      kind: 'waitFor',
      text: '> 1  find . -name "*.tmp" -print',
      label: 'mark back on the rewritten line',
      readingPauseMs: 500,
    },
    {
      kind: 'key',
      key: 'Enter',
    },
    {
      kind: 'waitFor',
      text: './notes/old.tmp',
      label: 'files the rewritten line lists',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after listing the matching files',
    },
    {
      kind: 'type',
      text: 'ls notes',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after showing the file is still there',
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
