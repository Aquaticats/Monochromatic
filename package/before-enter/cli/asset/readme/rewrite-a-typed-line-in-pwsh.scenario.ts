/**
 Records a rule rewriting a typed `sort numbers.txt` line in PowerShell 7 when
 Enter is pressed, after showing the numbers file and the rule file it reads.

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
 Line that loads the hook the way the README tells a person to.
 */
const PWSH_PROFILE = 'Invoke-Expression (& before-enter init pwsh | Out-String)\n';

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
].join('\n',);

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'rewrite-a-typed-line-in-pwsh',
  title: 'before-enter rewrites a typed sort command in PowerShell to sort numbers numerically',
  shell: 'pwsh',
  columns: 80,
  rows: 21,
  sampleFiles: [
    {
      path: '.config/powershell/Microsoft.PowerShell_profile.ps1',
      content: PWSH_PROFILE,
    },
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
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: `Get-Content ${NUMBERS_FILE}`,
    },
    {
      kind: 'waitFor',
      text: '31',
      label: 'numbers file contents',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after reading the numbers file',
    },
    {
      kind: 'type',
      text: `Get-Content ${RULE_FILE}`,
    },
    {
      kind: 'waitFor',
      text: 'sort-numeric',
      label: 'rule file contents',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after reading the rule file',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'sort numbers.txt',
    },
    {
      kind: 'waitFor',
      text: 'before-enter: you typed: sort numbers.txt',
      label: 'message naming the typed line',
    },
    {
      kind: 'waitFor',
      text: '--numeric-sort',
      label: 'rewritten line at the prompt',
    },
    {
      kind: 'waitFor',
      text: '31',
      label: 'sorted numbers',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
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
