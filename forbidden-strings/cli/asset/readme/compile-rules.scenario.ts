/**
 Records `forbidden-strings compile-rules` building the rules cache ahead of
 time, then a scan finding violations without a cache warning.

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
  name: 'compile-rules',
  title: 'forbidden-strings compile-rules builds the rules cache before scanning',
  columns: 112,
  rows: 9,
  sampleFiles: [
    {
      path: 'rules.txt',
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
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'forbidden-strings compile-rules --rules rules.txt',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after compile-rules',
    },
    {
      kind: 'type',
      text: 'forbidden-strings --rules rules.txt notes.txt',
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
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 0,
    },
  ],
};

export default scenario;
