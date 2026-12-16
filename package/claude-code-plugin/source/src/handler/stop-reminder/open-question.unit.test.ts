import type { StopInput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { stopRemindersDecision, } from './decision.ts';
import {
  hasOpenQuestionTool,
  QUESTION_TOOL_NAME,
} from './open-question.ts';

//region Fixtures

/**
 `tool_use_id` of the `REPL` call whose script asks the question.
 */
const HOST = 'toolu_01UKKMZqWzYfkyo4nye7MgjR';

/**
 Eval number Claude Code gave that script.
 */
const EVAL_NUMBER = 120;

/**
 `background_tasks` while that script still runs.
 */
const CODE_RUNNING = [{ id: 'code-1', type: 'code', status: 'running', },] as const;

/**
 Builds the `REPL` tool result Claude Code writes when a script runs on past the reply.

 Shaped like the real record: a user record whose one `tool_result` block holds the receipt.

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
 Builds the `data-flow-records` line Claude Code writes when a script calls a tool.

 @param toolUseId - `REPL` call whose script made the call

 @param toolName - tool the script called

 @returns one JSONL line

 @example
 ```ts
 innerCall({ toolUseId: HOST, toolName: QUESTION_TOOL_NAME });
 ```
 */
function innerCall(
  {
    toolUseId,
    toolName,
  }: {
    readonly toolUseId: string;
    readonly toolName: string;
  },
): string {
  return JSON.stringify({
    type: 'data-flow-records',
    v: 1,
    sessionId: 'test-session',
    records: [{ tool_name: toolName, tool_use_id: toolUseId, inner_call_index: 1, },],
  },);
}

/**
 Builds the `poll_events` attachment line carrying one delivered event.

 @param envelope - delivered event text

 @returns one JSONL line

 @example
 ```ts
 delivered('<event kind="repl-eval" eval="1" status="settled">');
 ```
 */
function delivered(envelope: string,): string {
  return JSON.stringify({
    isSidechain: false,
    attachment: { type: 'poll_events', envelopes: [envelope,], },
    type: 'attachment',
  },);
}

/**
 Builds the delivered event that reports a script's end.

 @param evalNumber - eval number of the script that ended

 @param body - what the script returned or threw

 @returns one JSONL line

 @example
 ```ts
 ended({ evalNumber: EVAL_NUMBER, body: '<result>{}</result>' });
 ```
 */
function ended(
  {
    evalNumber,
    body,
  }: {
    readonly evalNumber: number;
    readonly body: string;
  },
): string {
  return delivered(
    `<event nonce="ovSnBhUA" kind="repl-eval" at="2026-12-03T09:27:27.778Z" eval="${String(evalNumber,)}" ms="3615201" status="settled">\n${body}\n</event>`,
  );
}

/**
 Builds the `queue-operation` line Claude Code writes when it queues a script's end, the form most ends take.

 @param evalNumber - eval number of the script that ended

 @returns one JSONL line

 @example
 ```ts
 queuedEnd(EVAL_NUMBER);
 ```
 */
function queuedEnd(evalNumber: number,): string {
  return JSON.stringify({
    type: 'queue-operation',
    operation: 'enqueue',
    timestamp: '2026-12-03T09:27:27.779Z',
    sessionId: 'test-session',
    content: `<event kind="repl-eval" at="2026-12-03T09:27:27.778Z" eval="${String(evalNumber,)}" ms="3615201" status="settled"></event>`,
  },);
}

/**
 Transcript in which the script that asked is still running.
 */
const ASKED = [
  receipt({ toolUseId: HOST, evalNumber: EVAL_NUMBER, },),
  innerCall({ toolUseId: HOST, toolName: QUESTION_TOOL_NAME, },),
] as const;

/**
 Stop event with every field the decision reads, so each test varies one thing.

 @param message - final assistant message

 @returns event shaped like Claude Code's `Stop` payload

 @example
 ```ts
 stopEvent('Which option do you want?');
 ```
 */
function stopEvent(message: string,): StopInput {
  return {
    session_id: 'test-session',
    transcript_path: '/dev/null',
    cwd: '/tmp',
    permission_mode: 'default',
    hook_event_name: 'Stop',
    stop_hook_active: false,
    last_assistant_message: message,
  };
}

//endregion Fixtures

await describe({
  name: 'stop-reminder open question tool',
  children: [
    describe({
      name: 'detection',
      children: [
        it({
          name: 'reports a question open while the script that asked runs and has not ended',
          fn: async () => {
            expect(hasOpenQuestionTool({ transcriptLines: ASKED, backgroundTasks: CODE_RUNNING, },),).toBe(true,);
          },
        },),
        it({
          name: 'reports none once the script that asked has ended',
          fn: async () => {
            expect(hasOpenQuestionTool({
              transcriptLines: [...ASKED, ended({ evalNumber: EVAL_NUMBER, body: '<result>{ answers: {} }</result>', },),],
              backgroundTasks: CODE_RUNNING,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'reports none once the end of the script that asked is queued',
          fn: async () => {
            expect(hasOpenQuestionTool({ transcriptLines: [...ASKED, queuedEnd(EVAL_NUMBER,),], backgroundTasks: CODE_RUNNING, },),)
              .toBe(false,);
          },
        },),
        it({
          name: 'ignores a queued status update that is not a script end',
          fn: async () => {
            /**
             The status line Claude Code queues while a script runs on.
             */
            const statusUpdate = JSON.stringify({
              type: 'queue-operation',
              operation: 'enqueue',
              content: `<event kind="repl-status" at="2026-12-03T09:26:42.634Z" pending="1">1 eval pending: #${String(EVAL_NUMBER,)}</event>`,
            },);
            expect(hasOpenQuestionTool({ transcriptLines: [...ASKED, statusUpdate,], backgroundTasks: CODE_RUNNING, },),).toBe(true,);
          },
        },),
        it({
          name: 'reports none once the script that asked stopped at its wall-clock limit',
          fn: async () => {
            expect(hasOpenQuestionTool({
              transcriptLines: [
                ...ASKED,
                ended({ evalNumber: EVAL_NUMBER, body: '<error>Error: REPL execution exceeded its wall-clock limit</error>', },),
              ],
              backgroundTasks: CODE_RUNNING,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'reports none without a running code task, whatever the transcript shows',
          fn: async () => {
            expect(hasOpenQuestionTool({ transcriptLines: ASKED, backgroundTasks: [], },),).toBe(false,);
            expect(hasOpenQuestionTool({
              transcriptLines: ASKED,
              backgroundTasks: [{ id: 'b1', type: 'shell', status: 'running', },],
            },),).toBe(false,);
            expect(hasOpenQuestionTool({
              transcriptLines: ASKED,
              backgroundTasks: [{ id: 'code-1', type: 'code', status: 'completed', },],
            },),).toBe(false,);
          },
        },),
        it({
          name: 'reports none for a question call whose receipt is outside the tail, as after a compaction',
          fn: async () => {
            expect(hasOpenQuestionTool({
              transcriptLines: [innerCall({ toolUseId: HOST, toolName: QUESTION_TOOL_NAME, },),],
              backgroundTasks: CODE_RUNNING,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'counts an end written before the receipt, as Claude Code writes a quick script\'s records',
          fn: async () => {
            expect(hasOpenQuestionTool({
              transcriptLines: [ASKED[1], queuedEnd(EVAL_NUMBER,), ASKED[0],],
              backgroundTasks: CODE_RUNNING,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'ignores the end of an earlier script that had the same eval number',
          fn: async () => {
            expect(hasOpenQuestionTool({
              transcriptLines: [ended({ evalNumber: EVAL_NUMBER, body: '<result>1</result>', },), ...ASKED,],
              backgroundTasks: CODE_RUNNING,
            },),).toBe(true,);
          },
        },),
        it({
          name: 'reports none once a later receipt shows the REPL context started over',
          fn: async () => {
            expect(hasOpenQuestionTool({
              transcriptLines: [...ASKED, receipt({ toolUseId: 'toolu_after_restart', evalNumber: EVAL_NUMBER, },),],
              backgroundTasks: CODE_RUNNING,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'keeps the question open while later scripts start and end',
          fn: async () => {
            /**
             Eval number of a script started after the one that asked.
             */
            const later = EVAL_NUMBER + 1;
            expect(hasOpenQuestionTool({
              transcriptLines: [
                ...ASKED,
                receipt({ toolUseId: 'toolu_later', evalNumber: later, },),
                ended({ evalNumber: later, body: '<result>2</result>', },),
              ],
              backgroundTasks: CODE_RUNNING,
            },),).toBe(true,);
          },
        },),
        it({
          name: 'ignores tool calls other than the question tool',
          fn: async () => {
            expect(hasOpenQuestionTool({
              transcriptLines: [receipt({ toolUseId: HOST, evalNumber: EVAL_NUMBER, },), innerCall({ toolUseId: HOST, toolName: 'Read', },),],
              backgroundTasks: CODE_RUNNING,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'ignores a question asked directly, which carries no inner call index',
          fn: async () => {
            expect(hasOpenQuestionTool({
              transcriptLines: [
                receipt({ toolUseId: HOST, evalNumber: EVAL_NUMBER, },),
                JSON.stringify({ type: 'data-flow-records', v: 1, records: [{ tool_name: QUESTION_TOOL_NAME, tool_use_id: HOST, },], },),
              ],
              backgroundTasks: CODE_RUNNING,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'ignores records quoted inside a tool result',
          fn: async () => {
            /**
             A tool result that printed transcript lines, as a session reading its own transcript does.
             */
            const quoting = JSON.stringify({
              type: 'user',
              message: { content: [{ type: 'tool_result', tool_use_id: 'toolu_reader', content: ASKED.join('\n',), },], },
            },);
            expect(hasOpenQuestionTool({
              transcriptLines: [receipt({ toolUseId: HOST, evalNumber: EVAL_NUMBER, },), quoting,],
              backgroundTasks: CODE_RUNNING,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'reads only the opening tag of a delivered event, never a tag quoted in its body',
          fn: async () => {
            /**
             An event of another kind whose body quotes the end of the script that asked.
             */
            const quotedEnd = delivered(
              `<event nonce="x" kind="task-notification" at="2026-12-03T09:00:00Z">\n<event kind="repl-eval" eval="${String(EVAL_NUMBER,)}" status="settled">\n</event>`,
            );
            expect(hasOpenQuestionTool({ transcriptLines: [...ASKED, quotedEnd,], backgroundTasks: CODE_RUNNING, },),).toBe(true,);
          },
        },),
        it({
          name: 'skips unreadable lines',
          fn: async () => {
            expect(hasOpenQuestionTool({
              transcriptLines: [ASKED[0], '{"type":"data-flow-records","records":[{"tool_na', ASKED[1],],
              backgroundTasks: CODE_RUNNING,
            },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: 'reminders that say to ask',
      children: [
        it({
          name: 'raises no trailing-question reminder while a question tool call is open',
          fn: async () => {
            expect(stopRemindersDecision({
              event: stopEvent('Which of the three options do you want?',),
              forcedContinuationAllowed: false,
              questionAlreadyAsked: true,
            },),).toEqual({},);
          },
        },),
        it({
          name: 'raises the trailing-question reminder when no question tool call is open',
          fn: async () => {
            /**
             Output for the same message with nothing open.
             */
            const output = stopRemindersDecision({
              event: stopEvent('Which of the three options do you want?',),
              forcedContinuationAllowed: false,
            },);
            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain(QUESTION_TOOL_NAME,);
          },
        },),
        it({
          name: 'raises no parked-decision reminder while a question tool call is open',
          fn: async () => {
            expect(stopRemindersDecision({
              event: stopEvent('The draft is ready. Say so if you want it posted.',),
              forcedContinuationAllowed: false,
              questionAlreadyAsked: true,
            },),).toEqual({},);
          },
        },),
        it({
          name: 'keeps reminders that do not say to ask while a question tool call is open',
          fn: async () => {
            /**
             Output for a hedged message with a question open.
             */
            const output = stopRemindersDecision({
              event: stopEvent('That is probably the cause.',),
              forcedContinuationAllowed: false,
              questionAlreadyAsked: true,
            },);
            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('probably',);
          },
        },),
      ],
    },),
  ],
},);
