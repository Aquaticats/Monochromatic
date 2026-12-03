import type { PreToolUseInput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  appendFile,
  mkdir,
  mkdtempDisposable,
  open,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { guardrailHandler, } from './guardrail.ts';

/**
 Scratch folder of this suite; its `home` holds the records the hook keeps, so no real state is touched.
 */
await using scratch = await mkdtempDisposable(join(scratchRoot(), 'guardrail-poll-',),);
process.env.HOME = join(scratch.path, 'home',);

/**
 Counter that gives every thread of this suite its own session id.
 */
let sessions = 0;

/**
 One thread under test: its ids and its transcript file.
 */
type Thread = { readonly sessionId: string; readonly transcript: string; readonly agentId?: string; };

/**
 Makes a thread whose transcript holds one seed row.

 @returns the thread
 */
async function freshThread(): Promise<Thread> {
  sessions += 1;
  const sessionId = `session-${sessions}`;
  const transcript = join(scratch.path, `${sessionId}.jsonl`,);
  await writeFile(transcript, `${JSON.stringify({ type: 'user', message: { content: 'seed', }, },)}\n`,);
  return { sessionId, transcript, };
}

/**
 Runs the hook for one call.

 @param call - thread, tool, input and id of the call
 @param call.thread - thread making the call
 @param call.tool - tool name
 @param call.input - tool input
 @param call.id - `tool_use_id`

 @returns the denial reason, or `undefined` when the call goes through
 */
async function hook(
  { thread, tool, input, id, }: {
    readonly thread: Thread;
    readonly tool: string;
    readonly input: Record<string, unknown>;
    readonly id: string;
  },
): Promise<string | undefined> {
  const event: PreToolUseInput = {
    hook_event_name: 'PreToolUse',
    session_id: thread.sessionId,
    transcript_path: thread.transcript,
    cwd: scratch.path,
    permission_mode: 'default',
    tool_name: tool,
    tool_input: input,
    tool_use_id: id,
    ...(thread.agentId === undefined ? {} : { agent_id: thread.agentId, }),
  };
  const output = await guardrailHandler(event,);
  return ('hookSpecificOutput' in output) ? output.hookSpecificOutput.permissionDecisionReason : undefined;
}

/**
 Appends rows to a thread's transcript.

 @param thread - thread
 @param rows - rows to append, one JSON line each
 */
async function append(thread: Thread, rows: readonly object[],): Promise<void> {
  await appendFile(thread.transcript, rows.map((row,) => `${JSON.stringify(row,)}\n`,).join('',),);
}

/**
 The rows a finished call leaves: its own tool_use row and its own result.

 @param id - `tool_use_id` of the call
 @param tool - tool name
 @param input - tool input

 @returns the two rows
 */
function ownRows(id: string, tool: string, input: Record<string, unknown>,): readonly object[] {
  return [
    { type: 'assistant', message: { content: [{ type: 'tool_use', id, name: tool, input, },], }, },
    { type: 'user', isVirtual: true, message: { content: [{ type: 'tool_result', tool_use_id: id, content: 'ok', },], }, },
  ];
}

const BASH = { command: 'cat done.txt', };

/**
 Runs a call, appends what stands between it and the next, and runs an identical call.

 @param between - rows the harness writes between the two calls besides the first call's own rows
 @param tool - tool of both calls
 @param input - input of both calls

 @returns the denial reason of the second call
 */
async function secondCallAfter(
  between: readonly object[],
  tool = 'Bash',
  input: Record<string, unknown> = BASH,
): Promise<string | undefined> {
  const thread = await freshThread();
  await hook({ thread, tool, input, id: 'first', },);
  await append(thread, [...ownRows('first', tool, input,), ...between,],);
  return await hook({ thread, tool, input, id: 'second', },);
}

/**
 Entry kinds the harness writes by itself, each found between two tool calls in real transcripts of 2026-12-02.
 */
const HARNESS_ROWS: Readonly<Record<string, object>> = {
  'api-request': { type: 'api-request', },
  'api-request-blob': { type: 'api-request-blob', },
  'ai-title': { type: 'ai-title', },
  'last-prompt': { type: 'last-prompt', },
  'session-owner': { type: 'session-owner', },
  'atis-latch': { type: 'atis-latch', },
  'data-flow-records': { type: 'data-flow-records', },
  'repl-mode': { type: 'repl-mode', },
  'file-history-delta': { type: 'file-history-delta', },
  'attachment hook_success': { type: 'attachment', attachment: { type: 'hook_success', hookEvent: 'PreToolUse', toolUseID: 'first', }, },
  'attachment async_hook_response': { type: 'attachment', attachment: { type: 'async_hook_response', hookEvent: 'PostToolUse', }, },
  'attachment task_reminder': { type: 'attachment', attachment: { type: 'task_reminder', }, },
  'attachment poll_events': { type: 'attachment', attachment: { type: 'poll_events', envelopes: [], }, },
  'queue-operation enqueue': { type: 'queue-operation', operation: 'enqueue', },
  'system turn_duration': { type: 'system', subtype: 'turn_duration', },
};

await describe({
  name: 'guardrail poll check',
  children: [
    describe({
      name: 'denied as a poll',
      children: [
        it({
          name: 'an identical Bash call straight after the first, with only its own rows between',
          fn: async () => {
            expect(await secondCallAfter([],),).toMatch(/^poll blocked: /v,);
          },
        },),
        it({
          name: 'an identical Read call straight after the first',
          fn: async () => {
            expect(await secondCallAfter([], 'Read', { file_path: '/a/done.txt', },),).toMatch(/^poll blocked: /v,);
          },
        },),
        it({
          name: 'an identical call with the input keys in another order',
          fn: async () => {
            const thread = await freshThread();
            await hook({ thread, tool: 'Edit', input: { a: 1, b: { c: 2, d: 3, }, }, id: 'first', },);
            expect(await hook({ thread, tool: 'Edit', input: { b: { d: 3, c: 2, }, a: 1, }, id: 'second', },),)
              .toMatch(/^poll blocked: /v,);
          },
        },),
        it({
          name: 'a call that follows a first call whose result was never written (a script loop writes no rows)',
          fn: async () => {
            const thread = await freshThread();
            await hook({ thread, tool: 'Bash', input: BASH, id: 'first', },);
            expect(await hook({ thread, tool: 'Bash', input: BASH, id: 'second', },),).toMatch(/^poll blocked: /v,);
          },
        },),
        it({
          name: 'a call identical to one that was itself denied, with nothing between',
          fn: async () => {
            const thread = await freshThread();
            await hook({ thread, tool: 'Bash', input: BASH, id: 'first', },);
            await hook({ thread, tool: 'Bash', input: BASH, id: 'second', },);
            expect(await hook({ thread, tool: 'Bash', input: BASH, id: 'third', },),).toMatch(/^poll blocked: /v,);
          },
        },),
        it({
          name: 'an identical call of a subagent, judged on the subagent transcript and not the parent one',
          fn: async () => {
            const parent = await freshThread();
            const folder = join(scratch.path, parent.sessionId, 'subagents',);
            await mkdir(folder, { recursive: true, },);
            const transcript = join(folder, 'agent-abc123.jsonl',);
            await writeFile(transcript, `${JSON.stringify({ type: 'user', },)}\n`,);
            const sub: Thread = { sessionId: parent.sessionId, transcript: parent.transcript, agentId: 'abc123', };
            await hook({ thread: parent, tool: 'Bash', input: BASH, id: 'main-first', },);
            expect(await hook({ thread: sub, tool: 'Bash', input: BASH, id: 'sub-first', },),).toBeUndefined();
            expect(await hook({ thread: sub, tool: 'Bash', input: BASH, id: 'sub-second', },),).toMatch(/^poll blocked: /v,);
          },
        },),
        it({
          name: 'an identical call when the transcript is a sparse file far larger than what the hook reads',
          fn: async () => {
            const thread = await freshThread();
            {
              await using handle = await open(thread.transcript, 'r+',);
              await handle.truncate(1_073_741_823,);
            }
            // A transcript always ends at a row boundary.
            await appendFile(thread.transcript, '\n',);
            await hook({ thread, tool: 'Bash', input: BASH, id: 'first', },);
            await append(thread, [...ownRows('first', 'Bash', BASH,),],);
            expect(await hook({ thread, tool: 'Bash', input: BASH, id: 'second', },),).toMatch(/^poll blocked: /v,);
          },
        },),
      ],
    },),
    describe({
      name: 'allowed through',
      children: [
        it({
          name: 'a session first call',
          fn: async () => {
            const thread = await freshThread();
            expect(await hook({ thread, tool: 'Bash', input: BASH, id: 'only', },),).toBeUndefined();
          },
        },),
        it({
          name: 'the same call after another tool call',
          fn: async () => {
            const thread = await freshThread();
            await hook({ thread, tool: 'Bash', input: BASH, id: 'first', },);
            await hook({ thread, tool: 'Read', input: { file_path: '/b', }, id: 'other', },);
            expect(await hook({ thread, tool: 'Bash', input: BASH, id: 'third', },),).toBeUndefined();
          },
        },),
        it({
          name: 'a call with another input',
          fn: async () => {
            const thread = await freshThread();
            await hook({ thread, tool: 'Bash', input: BASH, id: 'first', },);
            await append(thread, [...ownRows('first', 'Bash', BASH,),],);
            expect(await hook({ thread, tool: 'Bash', input: { command: 'cat other.txt', }, id: 'second', },),).toBeUndefined();
          },
        },),
        it({
          name: 'an identical call after a message of the user',
          fn: async () => {
            expect(await secondCallAfter([{ type: 'user', message: { content: 'hello', }, },],),).toBeUndefined();
          },
        },),
        it({
          name: 'an identical call after a task notification',
          fn: async () => {
            expect(await secondCallAfter([
              { type: 'queue-operation', operation: 'enqueue', },
              { type: 'attachment', attachment: { type: 'queued_command', commandMode: 'task-notification', }, },
              { type: 'user', origin: { kind: 'task-notification', }, message: { content: 'x', }, },
            ],),).toBeUndefined();
          },
        },),
        it({
          name: 'an identical call after a sentence of the assistant',
          fn: async () => {
            expect(await secondCallAfter([
              { type: 'assistant', message: { content: [{ type: 'text', text: 'waiting', },], }, },
            ],),).toBeUndefined();
          },
        },),
        it({
          name: 'an identical call after a thinking block of the assistant',
          fn: async () => {
            expect(await secondCallAfter([
              { type: 'assistant', message: { content: [{ type: 'thinking', thinking: 'hmm', },], }, },
            ],),).toBeUndefined();
          },
        },),
        describe({
          name: 'an identical call after an entry the harness writes by itself',
          children: Object.entries(HARNESS_ROWS,).map(([kind, row,],) => it({
            name: kind,
            fn: async () => {
              expect(await secondCallAfter([row,],),).toBeUndefined();
            },
          },),),
        },),
        it({
          name: 'an identical call after another call result',
          fn: async () => {
            expect(await secondCallAfter([...ownRows('elsewhere', 'Read', { file_path: '/z', },),],),).toBeUndefined();
          },
        },),
        it({
          name: 'an identical call when what stands between is not readable as rows',
          fn: async () => {
            const thread = await freshThread();
            await hook({ thread, tool: 'Bash', input: BASH, id: 'first', },);
            await appendFile(thread.transcript, 'not json\n',);
            expect(await hook({ thread, tool: 'Bash', input: BASH, id: 'second', },),).toBeUndefined();
          },
        },),
        it({
          name: 'a call whose transcript cannot be read, with one line on standard error',
          fn: async () => {
            const thread: Thread = { sessionId: 'session-missing', transcript: join(scratch.path, 'missing.jsonl',), };
            const lines: string[] = [];
            const original = process.stderr.write.bind(process.stderr,);
            process.stderr.write = ((chunk: string | Uint8Array,): boolean => {
              lines.push(String(chunk,),);
              return true;
            }) as typeof process.stderr.write;
            try {
              expect(await hook({ thread, tool: 'Bash', input: BASH, id: 'only', },),).toBeUndefined();
              await new Promise((resolve,) => setTimeout(resolve, 50,),);
            } finally {
              process.stderr.write = original;
            }
            // Other tests of this suite log to the same stream, so only the line that names this transcript is counted.
            expect(lines.join('',).split('\n',).filter((line,) => line.includes('missing.jsonl',),).length,).toBe(1,);
          },
        },),
      ],
    },),
  ],
},);
