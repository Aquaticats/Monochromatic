/**
 Records `folder-variables`: the account's allowed file and a
 project's file are shown, `cd` into the project sets `HCLOUD_LOCATION`, and
 `cd` out takes it away again.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Lines that load the hook, in the start file of each shell.
 */
const START_FILES = [
  {
    path: '.bashrc',
    content: 'if command -v folder-variables >/dev/null 2>&1; then eval "$(folder-variables init bash)"; fi\n',
  },
  {
    path: '.zshrc',
    content: 'if command -v folder-variables >/dev/null 2>&1; then eval "$(folder-variables init zsh)"; fi\n',
  },
  {
    path: '.config/fish/config.fish',
    content: 'type -q folder-variables; and folder-variables init fish | source\n',
  },
  {
    path: '.config/powershell/Microsoft.PowerShell_profile.ps1',
    content: 'if (Get-Command folder-variables -ErrorAction SilentlyContinue) { Invoke-Expression (folder-variables init pwsh | Out-String) }\n',
  },
] as const;

/**
 The account's allowed file in the invented home.
 */
const ALLOWED_FILE = '.config/folder-variables/allowed.jsonc';

/**
 The project's file in the invented project folder.
 */
const PROJECT_FILE = 'work/some-project/.folder-variables.jsonc';

/**
 Allowed file text that lets the project set `HCLOUD_LOCATION`.
 */
const ALLOWED = [
  '{',
  '  "allowed": [',
  '    {',
  '      "name": ["HCLOUD_LOCATION"],',
  '      "value": ["[a-z]{3}[0-9]"],',
  '      "in": ["~/work/.*"]',
  '    }',
  '  ]',
  '}',
  '',
].join('\n',);

/**
 Project file text that asks for `HCLOUD_LOCATION` to be `nbg1`.
 */
const PROJECT = [
  '{',
  '  "HCLOUD_LOCATION": "nbg1"',
  '}',
  '',
].join('\n',);

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'cd-into-a-project-sets-its-variable',
  title: 'folder-variables sets HCLOUD_LOCATION after cd into a project and takes it away after cd out',
  columns: 80,
  rows: 24,
  sampleFiles: [
    ...START_FILES,
    {
      path: ALLOWED_FILE,
      content: ALLOWED,
    },
    {
      path: PROJECT_FILE,
      content: PROJECT,
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: `bat ${ALLOWED_FILE}`,
    },
    {
      kind: 'waitFor',
      text: '~/work/.*',
      label: 'allowed file contents',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading the allowed file',
      readingPauseMs: 1_200,
    },
    {
      kind: 'type',
      text: `bat ${PROJECT_FILE}`,
    },
    {
      kind: 'waitFor',
      text: '"HCLOUD_LOCATION": "nbg1"',
      label: 'project file contents',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading the project file',
      readingPauseMs: 1_200,
    },
    {
      kind: 'type',
      text: 'cd work/some-project',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt inside the project',
    },
    {
      kind: 'type',
      text: 'echo "<$HCLOUD_LOCATION>"',
      inShell: {
        pwsh: 'echo "<$env:HCLOUD_LOCATION>"',
      },
    },
    {
      kind: 'waitFor',
      text: '<nbg1>',
      label: 'variable inside the project',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after looking at the variable inside the project',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'cd ../..',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after leaving the project',
    },
    {
      kind: 'type',
      text: 'echo "<$HCLOUD_LOCATION>"',
      inShell: {
        pwsh: 'echo "<$env:HCLOUD_LOCATION>"',
      },
    },
    {
      kind: 'waitFor',
      text: '<>',
      label: 'variable after leaving the project',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after looking at the variable after leaving',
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
