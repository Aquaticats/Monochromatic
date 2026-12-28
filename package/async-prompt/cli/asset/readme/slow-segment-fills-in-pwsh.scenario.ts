/**
 Records the prompt appearing at once while a slow custom segment fills in
 later in PowerShell 7, then its kept value dimmed before the fresh value
 replaces it.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Delay of the custom segment's command before it prints the kept state file.
 */
const SLOW_COMMAND = 'sleep 2; cat checks-state';

/**
 Line that loads the hook the way the README tells a person to.
 */
const PWSH_PROFILE = 'Invoke-Expression (async-prompt init pwsh | Out-String)\n';

/**
 Custom prompt configuration: the slow `checks` segment reads `checks-state`.
 */
const PROMPT_CONFIGURATION = [
  '{',
  '  "lines": [',
  '    { "start": ["folder", "checks"], "end": ["clock"] },',
  '    { "start": ["shell", "character"], "end": [] }',
  '  ],',
  '  "segments": {',
  '    "checks": {',
  '      "when-folder-has": ["checks-state"],',
  `      "run": ["sh", "-c", "${SLOW_COMMAND}"]`,
  '    }',
  '  }',
  '}',
  '',
].join('\n',);

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'slow-segment-fills-in-pwsh',
  title: 'async-prompt shows the prompt at once and fills a slow segment later in PowerShell',
  shell: 'pwsh',
  columns: 80,
  rows: 8,
  sampleFiles: [
    {
      path: '.config/powershell/Microsoft.PowerShell_profile.ps1',
      content: PWSH_PROFILE,
    },
    {
      path: '.config/monochromatic-dev/async-prompt/prompt.jsonc',
      content: PROMPT_CONFIGURATION,
    },
    {
      path: 'checks-state',
      content: 'deploy: ready\n',
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: '❯',
      label: 'first prompt drawn at once',
    },
    {
      kind: 'waitFor',
      text: 'deploy: ready',
      label: 'slow segment result after the prompt appeared',
    },
    {
      kind: 'writeFile',
      path: 'checks-state',
      content: 'deploy: live\n',
      caption: 'update checks-state',
    },
    {
      kind: 'waitFor',
      text: '[outside the terminal] update checks-state',
      label: 'outside change caption',
      readingPauseMs: 500,
    },
    {
      kind: 'key',
      key: 'Enter',
    },
    {
      kind: 'waitFor',
      text: 'deploy: live',
      label: 'fresh slow value replaces the old one',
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
