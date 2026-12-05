import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { QUESTION_TOOL_NAME, } from './open-question.ts';
import { hasQuestionClosedUnanswered, } from './question-closed-unanswered.ts';

//region Fixtures

/**
 `tool_use_id` of the `REPL` call whose script asks the question the limit closes.
 */
const HOST = 'toolu_019Cyz1PLGMQCgBjSxKHBGNY';

/**
 Eval number Claude Code gave that script.
 */
const EVAL_NUMBER = 1_745;

/**
 `tool_use_id` of a later `REPL` call whose script asks again.
 */
const LATER_HOST = 'toolu_01UB45EDzuduA4ZbgdPE1rL7';

/**
 Eval number of that later script.
 */
const LATER_EVAL_NUMBER = 1_757;

/**
 Error element Claude Code 2.1.336 wrote when the limit stopped a script waiting on the question tool, as in the
 transcript of session `85326c97` at 2026-12-05T03:08:28Z.
 */
const LIMIT_ERROR = `<error>Error: REPL execution exceeded its wall-clock limit of 2h while its ${QUESTION_TOOL_NAME} call was waiting to run. It may have been waiting for the user to answer a permission prompt, which is now closed. If so, running it again will ask the user again. Otherwise it may be hung in a hook or in a check of its directories.
The script was stopped partway through: statements before the stop ran. Tool calls that had completed: Read ×1, TaskUpdate ×2, Bash ×1. Not set by this script: answer (a name that already had a value keeps it, unless this script has it in a \`let\` with no value).</error>`;

/**
 Error element Claude Code wrote when the user declined the question tool's permission prompt, as in the transcript of
 session `a6dfb206` at 2026-12-05T07:37:08Z (script 921).
 */
const DECLINED_ERROR = `<error>The user doesn't want to proceed with this tool use. STOP what you are doing and wait for the user to tell you how to proceed. The user declined the permission prompt for ${QUESTION_TOOL_NAME}({"questions":"(not shown)"}), so the script stopped.
Tool calls the script started, in order:
1. ${QUESTION_TOOL_NAME}({"questions":"(not shown)"}) did not run. The user declined it.
That is every tool call the script started.</error>`;

/**
 Builds the `REPL` tool result Claude Code writes when a script runs on past the reply.

 @param toolUseId - `REPL` call the receipt answers

 @param evalNumber - eval number in the receipt

 @returns one JSONL line

 @example
 ```ts
 receipt({ toolUseId: HOST, evalNumber: EVAL_NUMBER });
 ```
 */
function receipt(
  {
    toolUseId,
    evalNumber,
  }: {
    readonly toolUseId: string;
    readonly evalNumber: number;
  },
): string {
  return JSON.stringify({
    isSidechain: false,
    type: 'user',
    message: {
      role: 'user',
      content: [{ tool_use_id: toolUseId, type: 'tool_result', content: `(dispatched #${String(evalNumber,)})`, is_error: false, },],
    },
    toolUseResult: { code: 'await tools.AskUserQuestion({ questions: [] })', },
  },);
}

/**
 Builds the `data-flow-records` line Claude Code writes when a script calls the question tool.

 @param toolUseId - `REPL` call whose script made the call

 @returns one JSONL line

 @example
 ```ts
 questionCall(HOST);
 ```
 */
function questionCall(toolUseId: string,): string {
  return JSON.stringify({
    type: 'data-flow-records',
    v: 1,
    sessionId: 'test-session',
    records: [{ tool_name: QUESTION_TOOL_NAME, tool_use_id: toolUseId, inner_call_index: 1, },],
  },);
}

/**
 Builds the `poll_events` attachment line delivering one script's end.

 @param evalNumber - eval number of the script that ended

 @param body - what the envelope holds after its opening tag

 @returns one JSONL line

 @example
 ```ts
 delivered({ evalNumber: EVAL_NUMBER, body: LIMIT_ERROR });
 ```
 */
function delivered(
  {
    evalNumber,
    body,
  }: {
    readonly evalNumber: number;
    readonly body: string;
  },
): string {
  return JSON.stringify({
    isSidechain: false,
    attachment: {
      type: 'poll_events',
      envelopes: [`<event nonce="i26ydvHw" kind="repl-eval" at="2026-12-05T03:08:28.727Z" eval="${String(evalNumber,)}" ms="7200160" status="settled">\n${body}\n</event>`,],
      kinds: ['repl-eval',],
    },
    type: 'attachment',
  },);
}

/**
 Builds the `queue-operation` line Claude Code writes when it queues a script's end.

 @param evalNumber - eval number of the script that ended

 @returns one JSONL line

 @example
 ```ts
 queuedEnd(LATER_EVAL_NUMBER);
 ```
 */
function queuedEnd(evalNumber: number,): string {
  return JSON.stringify({
    type: 'queue-operation',
    operation: 'enqueue',
    timestamp: '2026-12-05T07:34:51.997Z',
    sessionId: 'test-session',
    content: `<event kind="repl-eval" at="2026-12-05T07:34:51.994Z" eval="${String(evalNumber,)}" ms="1472053" status="settled"></event>`,
  },);
}

/**
 Transcript line for a turn the user typed.
 */
const HUMAN = JSON.stringify({ type: 'user', origin: { kind: 'human', }, message: { content: 'Sorry about that.', }, },);

/**
 Builds the `queued_command` attachment line Claude Code writes for a command queued while a turn runs.

 @param kind - producer of the command: `human` for a message the user typed, `task-notification` for a finished task

 @param prompt - queued text

 @returns one JSONL line

 @example
 ```ts
 queuedCommand({ kind: 'human', prompt: 'Sorry about that.' });
 ```
 */
function queuedCommand(
  {
    kind,
    prompt,
  }: {
    readonly kind: string;
    readonly prompt: string;
  },
): string {
  return JSON.stringify({
    isSidechain: false,
    attachment: { type: 'queued_command', prompt, commandMode: kind === 'human' ? 'prompt' : kind, origin: { kind, }, },
    type: 'attachment',
  },);
}

/**
 Transcript in which the script asked and the limit then stopped it, with script logs before the error as in the
 real record.
 */
const CLOSED = [
  receipt({ toolUseId: HOST, evalNumber: EVAL_NUMBER, },),
  questionCall(HOST,),
  delivered({ evalNumber: EVAL_NUMBER, body: `<log>lint2 null bntybd2qh</log>\n${LIMIT_ERROR}`, },),
] as const;

/**
 Transcript in which the script asked and the user declined the question tool's permission prompt.
 */
const DECLINED = [
  receipt({ toolUseId: HOST, evalNumber: EVAL_NUMBER, },),
  questionCall(HOST,),
  delivered({ evalNumber: EVAL_NUMBER, body: DECLINED_ERROR, },),
] as const;

//endregion Fixtures

await describe({
  name: 'stop-reminder question closed unanswered',
  children: [
    it({
      name: 'reports a question the limit closed when nothing followed the close',
      fn: async () => {
        expect(hasQuestionClosedUnanswered({ transcriptLines: CLOSED, },),).toBe(true,);
      },
    },),
    it({
      name: 'reports it while the agent keeps working after the close',
      fn: async () => {
        /**
         A later `REPL` receipt that asks nothing, as the agent keeps working.
         */
        const later = receipt({ toolUseId: 'toolu_other', evalNumber: LATER_EVAL_NUMBER, },);
        expect(hasQuestionClosedUnanswered({ transcriptLines: [...CLOSED, later, queuedEnd(LATER_EVAL_NUMBER,),], },),)
          .toBe(true,);
      },
    },),
    it({
      name: 'reports none once the user has typed a turn since the close',
      fn: async () => {
        expect(hasQuestionClosedUnanswered({ transcriptLines: [...CLOSED, HUMAN,], },),).toBe(false,);
      },
    },),
    it({
      name: 'reports none once the user typed a message while a turn ran after the close',
      fn: async () => {
        expect(hasQuestionClosedUnanswered({
          transcriptLines: [...CLOSED, queuedCommand({ kind: 'human', prompt: 'Sorry about that.', },),],
        },),).toBe(false,);
      },
    },),
    it({
      name: 'reports it when only a task notification was queued after the close',
      fn: async () => {
        expect(hasQuestionClosedUnanswered({
          transcriptLines: [...CLOSED, queuedCommand({ kind: 'task-notification', prompt: '<task-notification></task-notification>', },),],
        },),).toBe(true,);
      },
    },),
    it({
      name: 'reports none once a later question tool call ended without the limit',
      fn: async () => {
        expect(hasQuestionClosedUnanswered({
          transcriptLines: [
            ...CLOSED,
            receipt({ toolUseId: LATER_HOST, evalNumber: LATER_EVAL_NUMBER, },),
            questionCall(LATER_HOST,),
            queuedEnd(LATER_EVAL_NUMBER,),
          ],
        },),).toBe(false,);
      },
    },),
    it({
      name: 'reports the newest close after an earlier question was answered',
      fn: async () => {
        expect(hasQuestionClosedUnanswered({
          transcriptLines: [
            receipt({ toolUseId: LATER_HOST, evalNumber: LATER_EVAL_NUMBER, },),
            questionCall(LATER_HOST,),
            queuedEnd(LATER_EVAL_NUMBER,),
            ...CLOSED,
          ],
        },),).toBe(true,);
      },
    },),
    it({
      name: 'reports none for a question script that ended without the limit',
      fn: async () => {
        expect(hasQuestionClosedUnanswered({
          transcriptLines: [
            receipt({ toolUseId: HOST, evalNumber: EVAL_NUMBER, },),
            questionCall(HOST,),
            delivered({ evalNumber: EVAL_NUMBER, body: '<result>{}</result>', },),
          ],
        },),).toBe(false,);
      },
    },),
    it({
      name: 'reports none for a script the limit stopped while it waited on something else',
      fn: async () => {
        expect(hasQuestionClosedUnanswered({
          transcriptLines: [
            receipt({ toolUseId: HOST, evalNumber: EVAL_NUMBER, },),
            delivered({
              evalNumber: EVAL_NUMBER,
              body: '<error>Error: REPL execution exceeded its wall-clock limit of 2h while its Bash call was waiting to run.</error>',
            },),
          ],
        },),).toBe(false,);
      },
    },),
    it({
      name: 'reports none when the words of the error sit only in escaped script output',
      fn: async () => {
        /**
         Script output quoting the error, escaped as Claude Code escapes every log line.
         */
        const quoted = LIMIT_ERROR.replaceAll('<', '&lt;',).replaceAll('>', '&gt;',);
        expect(hasQuestionClosedUnanswered({
          transcriptLines: [
            receipt({ toolUseId: HOST, evalNumber: EVAL_NUMBER, },),
            questionCall(HOST,),
            delivered({ evalNumber: EVAL_NUMBER, body: `<log>${quoted}</log>\n<result>1</result>`, },),
          ],
        },),).toBe(false,);
      },
    },),
    it({
      name: 'reports none when the limit error names the question tool only after its own end',
      fn: async () => {
        expect(hasQuestionClosedUnanswered({
          transcriptLines: [
            receipt({ toolUseId: HOST, evalNumber: EVAL_NUMBER, },),
            delivered({
              evalNumber: EVAL_NUMBER,
              body: `<error>Error: REPL execution exceeded its wall-clock limit of 2h.</error>\n<log>while its ${QUESTION_TOOL_NAME} call was waiting to run</log>`,
            },),
          ],
        },),).toBe(false,);
      },
    },),
    it({
      name: 'reports none when only a tool result quotes the close',
      fn: async () => {
        /**
         A tool result whose text holds the delivered close, as a transcript search prints it.
         */
        const quotedInResult = JSON.stringify({
          type: 'user',
          message: { content: [{ type: 'tool_result', tool_use_id: 'toolu_search', content: CLOSED[2], },], },
          toolUseResult: { stdout: CLOSED[2], },
        },);
        expect(hasQuestionClosedUnanswered({ transcriptLines: [quotedInResult,], },),).toBe(false,);
      },
    },),
    it({
      name: 'reports a question the user declined when nothing followed the decline',
      fn: async () => {
        expect(hasQuestionClosedUnanswered({ transcriptLines: DECLINED, },),).toBe(true,);
      },
    },),
    it({
      name: 'reports none once the user typed a message while a turn ran after the decline',
      fn: async () => {
        expect(hasQuestionClosedUnanswered({
          transcriptLines: [...DECLINED, queuedCommand({ kind: 'human', prompt: 'Not now.', },),],
        },),).toBe(false,);
      },
    },),
    it({
      name: 'reports none for a declined call of another tool',
      fn: async () => {
        expect(hasQuestionClosedUnanswered({
          transcriptLines: [
            receipt({ toolUseId: HOST, evalNumber: EVAL_NUMBER, },),
            questionCall(HOST,),
            delivered({
              evalNumber: EVAL_NUMBER,
              body: DECLINED_ERROR.replaceAll(QUESTION_TOOL_NAME, 'Bash',),
            },),
          ],
        },),).toBe(false,);
      },
    },),
    it({
      name: 'reports none for an empty transcript',
      fn: async () => {
        expect(hasQuestionClosedUnanswered({ transcriptLines: [], },),).toBe(false,);
      },
    },),
  ],
},);
