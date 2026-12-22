/**
 Records `session-transcript-check-against-request-log` agreeing with the latest
 request log of an invented session file.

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
 Invented session file in the recorded home folder.
 */
const SESSION_FILE = 'session.jsonl';

/**
 File the recording saves the JSON report to before showing its lines.
 */
const REPORT_FILE = 'report.json';

/**
 Workspace bin staged for the recorded shell.
 */
const COMMAND = 'session-transcript-check-against-request-log';

/**
 Last line of the invented session file, shown before the check runs.
 */
const LAST_RECORD_LINE = '{"type":"api-request","keep":0,"tail":["h1","h2","h3"]}';

/**
 Lines selected from the saved report: status and counts at the start,
 verdict at the end.
 */
const SHOW_REPORT = `head --lines=7 ${REPORT_FILE}; tail --lines=3 ${REPORT_FILE}`;

/**
 Invented conversation records and the request log that sent the same messages.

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
        content: 'List the files',
      },
      origin: { kind: 'human', },
    },
    {
      type: 'assistant',
      uuid: 'a1',
      parentUuid: 'u1',
      message: {
        role: 'assistant',
        content: [
          {
            type: 'text',
            text: 'Listing now.',
          },
          {
            type: 'tool_use',
            id: 't1',
            name: 'ls',
            input: {},
          },
        ],
      },
    },
    {
      type: 'user',
      uuid: 'u2',
      parentUuid: 'a1',
      message: {
        role: 'user',
        content: [{
          type: 'tool_result',
          tool_use_id: 't1',
          content: 'notes.md',
        },],
      },
    },
    {
      type: 'api-request-blob',
      hash: 'h1',
      message: {
        role: 'user',
        content: [{
          type: 'text',
          text: 'List the files',
        },],
      },
    },
    {
      type: 'api-request-blob',
      hash: 'h2',
      message: {
        role: 'assistant',
        content: [
          {
            type: 'text',
            text: 'Listing now.',
          },
          {
            type: 'tool_use',
            id: 't1',
            name: 'ls',
            input: {},
          },
        ],
      },
    },
    {
      type: 'api-request-blob',
      hash: 'h3',
      message: {
        role: 'user',
        content: [{
          type: 'tool_result',
          tool_use_id: 't1',
          content: 'notes.md',
        },],
      },
    },
    {
      type: 'api-request',
      keep: 0,
      tail: [
        'h1',
        'h2',
        'h3',
      ],
    },
  ];
}

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'agree-with-latest-request',
  title: 'session-transcript-check-against-request-log agrees with a session request log',
  columns: 100,
  rows: 30,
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
      text: LAST_RECORD_LINE,
      label: 'shown invented session file',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the session file',
    },
    {
      kind: 'type',
      text: `${COMMAND} ${SESSION_FILE} > ${REPORT_FILE}`,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the check wrote the report',
    },
    {
      kind: 'type',
      text: 'echo "exit status: $?"',
    },
    {
      kind: 'waitFor',
      text: 'exit status: 0',
      label: 'exit status of the agreeing check',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the exit status',
    },
    {
      kind: 'type',
      text: SHOW_REPORT,
    },
    {
      kind: 'waitFor',
      text: '"disagreementKinds": []',
      label: 'verdict line of the report',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the report lines',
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
