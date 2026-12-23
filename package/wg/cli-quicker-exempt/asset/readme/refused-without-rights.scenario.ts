/**
 Records `wg-quicker-exempt` reporting bare errors for a user id with no app
 slice and for a lifecycle command run without root.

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
 Invented user id with no app slice.
 */
const MISSING_USER_ID = '424242';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'refused-without-rights',
  title: 'wg-quicker-exempt reports bare errors without an app slice or root',
  columns: 100,
  rows: 8,
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: `wg-quicker-exempt list-targets ${MISSING_USER_ID}`,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the missing app slice',
    },
    {
      kind: 'type',
      text: 'wg-quicker-exempt attach 100 /sys/fs/cgroup',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the refused attach',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 1,
    },
  ],
};

export default scenario;
