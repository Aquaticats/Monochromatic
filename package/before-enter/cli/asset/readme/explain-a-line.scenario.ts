/**
 Records `before-enter explain` showing which rule matches a line and what
 the line becomes, without running it.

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
  name: 'explain-a-line',
  title: 'before-enter explain shows what a rule does to a line without running it',
  columns: 80,
  rows: 20,
  sampleFiles: [
    ...START_FILES,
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
      text: `bat ${RULE_FILE}`,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading the rule file',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'echo sort numbers.txt | before-enter explain --shell=bash',
      inShell: {
        fish: 'echo sort numbers.txt | before-enter explain --shell=fish',
        zsh: 'echo sort numbers.txt | before-enter explain --shell=zsh',
        pwsh: 'echo "sort numbers.txt" | before-enter explain --shell=pwsh',
      },
    },
    {
      kind: 'waitFor',
      text: 'final line: sort --numeric-sort numbers.txt',
      label: 'explained final line',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the explanation',
      readingPauseMs: 1_000,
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
