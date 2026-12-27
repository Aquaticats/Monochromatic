/**
 Records `folder-variables` in PowerShell 7: the account's allowed file and a
 project's file are shown, `cd` into the project sets `HCLOUD_LOCATION`, and
 `cd` out takes it away again.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell at the invented home.
 */
const PROMPT = 'recorder@recording:~$ ';

/**
 Prompt of the recorded shell inside the invented project.
 */
const PROJECT_PROMPT = 'recorder@recording:~/work/some-project$ ';

/**
 Line that loads the hook from the PowerShell profile.
 */
const PWSH_PROFILE = 'if (Get-Command folder-variables -ErrorAction SilentlyContinue) { Invoke-Expression (folder-variables init pwsh | Out-String) }\n';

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
  name: 'cd-into-a-project-sets-its-variable-in-pwsh',
  title: 'folder-variables sets HCLOUD_LOCATION after cd into a project in PowerShell and takes it away after cd out',
  shell: 'pwsh',
  columns: 80,
  rows: 24,
  sampleFiles: [
    {
      path: '.config/powershell/Microsoft.PowerShell_profile.ps1',
      content: PWSH_PROFILE,
    },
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
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: `Get-Content ${ALLOWED_FILE}`,
    },
    {
      kind: 'waitFor',
      text: '~/work/.*',
      label: 'allowed file contents',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after reading the allowed file',
      readingPauseMs: 1_200,
    },
    {
      kind: 'type',
      text: `Get-Content ${PROJECT_FILE}`,
    },
    {
      kind: 'waitFor',
      text: '"HCLOUD_LOCATION": "nbg1"',
      label: 'project file contents',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after reading the project file',
      readingPauseMs: 1_200,
    },
    {
      kind: 'type',
      text: 'cd work/some-project',
    },
    {
      kind: 'waitFor',
      text: PROJECT_PROMPT,
      label: 'prompt inside the project',
    },
    {
      kind: 'type',
      text: 'echo "<$env:HCLOUD_LOCATION>"',
    },
    {
      kind: 'waitFor',
      text: '<nbg1>',
      label: 'variable inside the project',
    },
    {
      kind: 'waitFor',
      text: PROJECT_PROMPT,
      label: 'prompt after looking at the variable inside the project',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'cd ../..',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after leaving the project',
    },
    {
      kind: 'type',
      text: 'echo "<$env:HCLOUD_LOCATION>"',
    },
    {
      kind: 'waitFor',
      text: '<>',
      label: 'variable after leaving the project',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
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
