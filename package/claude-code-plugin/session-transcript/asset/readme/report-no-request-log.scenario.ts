/**
 Records `session-transcript-check-against-request-log` reporting that an
 invented session file holds no request log and exiting with status 2.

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
 Invented session file without request log records in the recorded home folder.
 */
const SESSION_FILE = 'session.jsonl';

/**
 Workspace bin staged for the recorded shell.
 */
const COMMAND = 'session-transcript-check-against-request-log';

/**
 Invented conversation records with no request log behind them.

 @returns records of the session file in file order
 */
function sessionRecords(): readonly Record<string, unknown>[] {
  return [
    {
      type: 'user',
      uuid: 'u1',
      parentUuid: null,
      message: {
        role: 'user',
        content: 'Hello',
      },
    },
    {
      type: 'assistant',
      uuid: 'a1',
      parentUuid: 'u1',
      message: {
        role: 'assistant',
        content: 'Hi!',
      },
    },
  ];
}

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'report-no-request-log',
  title: 'session-transcript-check-against-request-log reports a session file with no request log',
  columns: 100,
  rows: 16,
  sampleFiles: [
    {
      path: SESSION_FILE,
      content: `${sessionRecords()
        .map(function toJsonLine(record,) {
          return JSON.stringify(record,);
        },)
        .join('\n',)}\n`,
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
      text: `cat ${SESSION_FILE}`,
    },
    {
      kind: 'waitFor',
      text: '"content":"Hi!"',
      label: 'shown invented session file',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the session file',
    },
    {
      kind: 'type',
      text: `${COMMAND} ${SESSION_FILE}`,
    },
    {
      kind: 'waitFor',
      text: '"status": "no-request-log"',
      label: 'status of a file with no request log',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the report',
    },
    {
      kind: 'type',
      text: 'echo "exit status: $?"',
    },
    {
      kind: 'waitFor',
      text: 'exit status: 2',
      label: 'exit status of a file with no comparable request',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the exit status',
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
