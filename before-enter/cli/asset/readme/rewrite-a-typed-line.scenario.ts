/**
 Records a rule rewriting a typed `sort numbers.txt` line when Enter is
 pressed, after showing the numbers file and the rule file it reads.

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
 File whose numbers the rule's command sorts.
 */
const NUMBERS_FILE = 'numbers.txt';

/**
 Rule file read from the invented home.
 */
const RULE_FILE = '.config/monochromatic-dev/before-enter/sort.jsonc';

/**
 Rule file text that makes `sort` sort numbers numerically.
 */
const SORT_RULE = [
  '{',
  '  "rules": [',
  '    {',
  String.raw`      "name": "sort-numeric", "when": "^sort(?:\\s|$)",`,
  '      "rewrite": { "replace": "^sort", "with": "${match[0]} --numeric-sort" },',
  '    },',
  '  ],',
  '}',
  '',
].join('\n');

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'rewrite-a-typed-line',
  title: 'before-enter rewrites a typed sort command to sort numbers numerically',
  columns: 80,
  rows: 21,
  sampleFiles: [
    ...START_FILES,
    {
      path: NUMBERS_FILE,
      content: '10\n2\n31\n',
    },
    {
      path: RULE_FILE,
      content: SORT_RULE,
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: `bat ${NUMBERS_FILE}`,
    },
    {
      kind: 'waitFor',
      text: '31',
      label: 'numbers file contents',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading the numbers file',
    },
    {
      kind: 'type',
      text: `bat ${RULE_FILE}`,
    },
    {
      kind: 'waitFor',
      text: 'sort-numeric',
      label: 'rule file contents',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading the rule file',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'sort numbers.txt',
    },
    {
      // Where the message and the rewritten line stand differs from shell to shell; the numbers come last in each.
      kind: 'waitFor',
      text: '10\r\n31',
      label: 'sorted numbers',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the rewritten command',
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
