/**
 Records `forbidden-strings` scanning named files against the default local
 rules file, including a content finding, a redacted pathname finding and a
 clean file.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Invented tail-format rules file with named literal and regex rules.
 */
const RULES_TEXT = [
  '==> project-codename <==',
  'pebble-lantern-7',
  '',
  '==> partner-key <==',
  '/(?:key_[0-9]{4}) & ~(key_0000)/',
  '',
].join('\n',);

/**
 What the recorder types, waits for and checks.
 */
const scenario: Scenario = {
  name: 'scan-files',
  title: 'forbidden-strings scans files and reports redacted findings',
  columns: 112,
  rows: 16,
  sampleFiles: [
    {
      path: 'forbidden-strings.local.txt',
      content: RULES_TEXT,
    },
    {
      path: 'notes.txt',
      content: [
        'hello',
        'this line holds pebble-lantern-7 here',
        'key_1234',
        '',
      ].join('\n',),
    },
    {
      path: 'key_1234-notes.txt',
      content: 'clean content here\n',
    },
    {
      path: 'clean.txt',
      content: 'nothing to report\n',
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'forbidden-strings notes.txt',
    },
    {
      kind: 'waitFor',
      text: 'notes.txt:2 rule=project-codename',
    },
    {
      kind: 'waitFor',
      text: 'notes.txt:3 rule=partner-key',
    },
    {
      kind: 'type',
      text: 'echo "exit status: $?"',
      inShell: {
        fish: 'echo "exit status: $status"',
        pwsh: 'echo "exit status: $LASTEXITCODE"',
      },
    },
    {
      kind: 'waitFor',
      text: 'exit status: 1',
    },
    {
      kind: 'type',
      text: 'forbidden-strings key_1234-notes.txt',
    },
    {
      kind: 'waitFor',
      text: '[REDACTED]:name:1 rule=partner-key',
    },
    {
      kind: 'type',
      text: 'forbidden-strings clean.txt',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the clean scan',
    },
    {
      kind: 'type',
      text: 'echo "exit status: $?"',
      inShell: {
        fish: 'echo "exit status: $status"',
        pwsh: 'echo "exit status: $LASTEXITCODE"',
      },
    },
    {
      kind: 'waitFor',
      text: 'exit status: 0',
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
