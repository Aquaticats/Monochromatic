/**
 Records `session-transcript-check-against-request-log --request early` finding
 a disagreement in an earlier request of an invented session while a later
 request agrees.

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
const REPORT_FILE = 'r';

/**
 Workspace bin staged for the recorded shell.
 */
const COMMAND = 'session-transcript-check-against-request-log';

/**
 Lines shown from the start of the invented session file: the conversation
 and both request records; the blob records for their hashes follow them.
 */
const SHOW_SESSION = `head --lines=5 ${SESSION_FILE}`;

/**
 Lines selected from the saved report: status and counts at the start,
 verdict at the end.
 */
const SHOW_REPORT = `head --lines=7 ${REPORT_FILE}; tail --lines=5 ${REPORT_FILE}`;

/**
 Invented conversation records, two requests and the blobs they name.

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
      type: 'api-request',
      keep: 0,
      tail: [
        'h1',
        'h2',
        'h3',
      ],
    },
    {
      type: 'api-request',
      keep: 2,
      tail: ['h4',],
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
          content: 'other.md',
        },],
      },
    },
    {
      type: 'api-request-blob',
      hash: 'h4',
      message: {
        role: 'user',
        content: [{
          type: 'tool_result',
          tool_use_id: 't1',
          content: 'notes.md',
        },],
      },
    },
  ];
}

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'check-an-earlier-request',
  title: 'session-transcript-check-against-request-log --request early finds a differing tool result',
  columns: 100,
  rows: 27,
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
      text: SHOW_SESSION,
    },
    {
      kind: 'waitFor',
      text: '{"type":"api-request","keep":2,"tail":["h4"]}',
      label: 'both request records of the invented session file',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the session file',
    },
    {
      kind: 'type',
      text: `${COMMAND} --request early ${SESSION_FILE} >${REPORT_FILE}`,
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
      text: 'exit status: 1',
      label: 'exit status of the disagreement',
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
      text: '"tool-result-different"',
      label: 'disagreement kind of the earlier request',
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
