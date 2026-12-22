/**
 Records `forbidden-strings --all` scanning every file under the working
 directory, including a dotfile.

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
  name: 'scan-every-file',
  title: 'forbidden-strings --all scans every file in the working directory',
  columns: 112,
  rows: 7,
  sampleFiles: [
    {
      path: 'project/forbidden-strings.local.txt',
      content: RULES_TEXT,
    },
    {
      path: 'project/.env',
      content: 'APP_NOTE=pebble-lantern-7\n',
    },
    {
      path: 'project/src/notes.txt',
      content: 'nothing to report\n',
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
      text: '(cd project && forbidden-strings --all)',
    },
    {
      kind: 'waitFor',
      text: './.env:1 rule=project-codename',
    },
    {
      kind: 'type',
      text: 'echo "exit status: $?"',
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
