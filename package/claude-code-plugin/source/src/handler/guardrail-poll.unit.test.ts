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
  readFile,
  truncate,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { DELTA_MAX_BYTES, } from './guardrail-poll-transcript-delta.ts';
import {
  guardrailHandler,
  type GuardrailOutput,
} from './guardrail.ts';

/**
 Scratch folder of this suite; its `home` holds the records the hook keeps, so no real state is touched.
 */
await using scratch = await mkdtempDisposable(join(scratchRoot(), 'guardrail-poll-',),);
process.env.HOME = join(scratch.path, 'home',);

/**
 Session ids this suite has already handed out, so every thread writes its own record file.
 */
const SESSIONS = new Set<string>();

/**
 Denial's opening words, which every poll denial must carry.
 */
const POLL_PREFIX = 'poll blocked';

/**
 One thread under test: its ids and its transcript file.
 */
type Thread = {
  readonly sessionId: string;
  readonly transcript: string;
  readonly agentId?: string;
};

/**
 Hands out a session id no other thread of this suite holds.

 @returns a fresh session id

 @example
 ```ts
 nextSessionId(); // 'session-7'
 ```
 */
function nextSessionId(): string {
  /**
   Id for the next thread, whose number follows the count already handed out.
   */
  const sessionId = `session-${SESSIONS.size + 1}`;
  SESSIONS.add(sessionId,);
  return sessionId;
}

/**
 Makes a thread whose transcript holds one seed row, which is the user's first prompt.

 @param agentId - subagent id, when the thread is a subagent's own

 @returns the thread

 @example
 ```ts
 await freshThread();
 ```
 */
async function freshThread(agentId?: string,): Promise<Thread> {
  /**
   Session the fresh thread belongs to.
   */
  const sessionId = nextSessionId();
  /**
   Transcript file the thread writes its rows to, which the seed row fills.
   */
  const transcript = join(scratch.path, `${sessionId}-${(agentId === undefined) ? 'main' : 'subagent'}.jsonl`,);
  await writeFile(transcript, `${JSON.stringify({ type: 'user', message: { content: 'seed', }, },)}\n`,);
  if (agentId === undefined)
    return { sessionId, transcript, };
  return { sessionId, transcript, agentId, };
}

/**
 Builds the hook input of one call of a thread.

 @param thread - thread making the call

 @param tool - tool name

 @param input - tool input

 @param id - `tool_use_id`

 @returns the event Claude Code would send

 @example
 ```ts
 eventOf({ thread, tool: 'Bash', input: { command: 'cat done.txt' }, id: 'first' });
 ```
 */
function eventOf({
  thread,
  tool,
  input,
  id,
}: {
  readonly thread: Thread;
  readonly tool: string;
  readonly input: Record<string, unknown>;
  readonly id: string;
},): PreToolUseInput {
  return {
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
}

/**
 Runs the hook for one call.

 @param call - thread, tool, input and id of the call

 @returns what the handler answered

 @example
 ```ts
 await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt' }, id: 'first' });
 ```
 */
function hook({
  thread,
  tool,
  input,
  id,
}: {
  readonly thread: Thread;
  readonly tool: string;
  readonly input: Record<string, unknown>;
  readonly id: string;
}): Promise<GuardrailOutput> {
  return guardrailHandler(eventOf({ thread, tool, input, id, },),);
}

/**
 Reads the denial reason out of a handler answer.

 @param output - what the handler answered

 @returns the reason the call was denied

 @throws {Error} when the call was not denied

 @example
 ```ts
 reasonOf(await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt' }, id: 'second' }));
 ```
 */
function reasonOf(output: GuardrailOutput,): string {
  /**
   The denial, when the answer holds one.
   */
  const denial = output.hookSpecificOutput;
  if ((denial === undefined) || (denial.permissionDecision !== 'deny') || (denial.permissionDecisionReason === undefined))
    throw new Error('this call was not denied, so it carries no reason',);
  return denial.permissionDecisionReason;
}

/**
 Reports whether an answer denies the call.

 @param output - what the handler answered

 @returns whether the answer holds a deny decision

 @example
 ```ts
 isDenied(await hook({ thread, tool: 'Read', input: { file_path: '/a' }, id: 'first' })); // false
 ```
 */
function isDenied(output: GuardrailOutput,): boolean {
  return ('hookSpecificOutput' in output)
    && (output.hookSpecificOutput.permissionDecision === 'deny');
}

/**
 Reports whether a denial carries the words every poll denial must begin with.

 @param output - what the handler answered

 @returns whether the denial begins with `poll blocked`

 @example
 ```ts
 deniedAsPoll(await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt' }, id: 'second' }));
 ```
 */
function deniedAsPoll(output: GuardrailOutput,): boolean {
  return reasonOf(output,).startsWith(POLL_PREFIX,);
}

/**
 Appends rows to a thread's transcript.

 @param thread - thread

 @param rows - rows to append, one JSON line each

 @example
 ```ts
 await appendRows(thread, [{ type: 'system', subtype: 'turn_duration' }]);
 ```
 */
async function appendRows(thread: Thread, rows: readonly object[],): Promise<void> {
  await appendFile(
    thread.transcript,
    rows.map((row,) => `${JSON.stringify(row,)}\n`,).join('',),
  );
}

/**
 The records of the hooks that ran for one call, as the transcript holds them:
 the hooks registered at PreToolUse and at PostToolUse, each naming the call.

 @param id - `tool_use_id` of the call

 @param tool - tool name

 @returns one hook record per hook event

 @example
 ```ts
 hookRecordsOf('toolu_1', 'Bash');
 ```
 */
function hookRecordsOf(id: string, tool: string,): readonly object[] {
  return [
    { type: 'attachment', attachment: { type: 'hook_success', hookEvent: 'PreToolUse', hookName: `PreToolUse:${tool}`, toolUseID: id, exitCode: 0, stdout: '', stderr: '', content: '', }, },
    { type: 'attachment', attachment: { type: 'hook_success', hookEvent: 'PostToolUse', hookName: `PostToolUse:${tool}`, toolUseID: id, exitCode: 0, stdout: '', stderr: '', content: '', }, },
  ];
}

/**
 The rows a finished call leaves by itself: its own tool_use row and its own result,
 with the records of the hooks that ran for it, as measured in this machine's transcripts on 2026-12-02.

 @param id - `tool_use_id` of the call

 @param tool - tool name

 @param input - tool input

 @returns those rows, in the order the transcript holds them

 @example
 ```ts
 ownRowsOf('toolu_1', 'Bash', { command: 'cat done.txt' });
 ```
 */
function ownRowsOf(id: string, tool: string, input: Record<string, unknown>,): readonly object[] {
  return [
    { type: 'assistant', message: { content: [{ type: 'tool_use', id, name: tool, input, },], }, },
    ...hookRecordsOf(id, tool,),
    { type: 'user', message: { content: [{ type: 'tool_result', tool_use_id: id, content: 'ok', },], }, },
  ];
}

/**
 Runs a call, appends what stands between it and the next, and runs an identical call.

 @param between - rows the harness writes between the two calls besides the first call's own rows

 @param tool - tool of both calls

 @param input - input of both calls

 @returns what the handler answered to the second call

 @example
 ```ts
 await secondCallAfter([{ type: 'user', message: { content: 'hello' } }]);
 ```
 */
async function secondCallAfter(
  between: readonly object[],
  tool = 'Bash',
  input: Record<string, unknown> = { command: 'cat done.txt', },
): Promise<GuardrailOutput> {
  /**
   Thread both calls belong to.
   */
  const thread = await freshThread();
  return await secondCallAfterOn(thread, between, tool, input,);
}

/**
 Runs two identical calls on a thread the caller already holds.

 @param thread - thread both calls belong to

 @param between - rows the harness writes between the two calls besides the first call's own rows

 @param tool - tool of both calls

 @param input - input of both calls

 @returns what the handler answered to the second call

 @example
 ```ts
 await secondCallAfterOn(thread, [{ type: 'data-flow-records' }]);
 ```
 */
async function secondCallAfterOn(
  thread: Thread,
  between: readonly object[],
  tool = 'Bash',
  input: Record<string, unknown> = { command: 'cat done.txt', },
): Promise<GuardrailOutput> {
  await hook({ thread, tool, input, id: 'first', },);
  await appendRows(thread, [
    ...ownRowsOf('first', tool, input,),
    ...between,
  ],);
  return await hook({ thread, tool, input, id: 'second', },);
}

/**
 Reads the kinds of a thread's transcript rows, in the order the file holds them.

 @param thread - thread whose transcript is read

 @returns one label per row: its type, and the sub-kind a row of a kind whose meaning lives there carries

 @example
 ```ts
 await rowKindsOf(thread); // ['user', 'assistant', ...]
 ```
 */
async function rowKindsOf(thread: Thread,): Promise<string[]> {
  /**
   Every line of the transcript, which this suite writes one row to a line.
   */
  const lines = (await readFile(thread.transcript, 'utf8',)).split('\n',)
    .filter(function notBlank(line: string,): boolean {
      return line !== '';
    },);
  return lines.map(function kindOfLine(line: string,): string {
    /**
     The row the line holds.
     */
    const row = JSON.parse(line,) as Record<string, unknown>;
    if (row.type === 'attachment') {
      /**
       The attachment that row carries.
       */
      const attachment = row.attachment as Record<string, unknown>;
      return `attachment ${String(attachment.type,)}`;
    }
    return String(row.type,);
  },);
}

/**
 The six rows the coordinating session's transcript held from its first call to its second on 2026-12-03,
 made up in that shape: no text of that session is copied here.

 The sixth item is the second call itself, which the harness writes after the hook has answered,
 so the hook's own read of the transcript stops before it.

 @param firstId - `tool_use_id` of the first call

 @param secondId - `tool_use_id` of the second call

 @param tool - tool name both calls use

 @param input - tool input both calls carry

 @returns the rows that stand between the two calls, then the second call's own row

 @example
 ```ts
 const rows = liveSessionRowsOf({ firstId: 'toolu_1', secondId: 'toolu_2', tool: 'Bash', input: { command: 'cat done.txt' } });
 ```
 */
function liveSessionRowsOf({
  firstId,
  secondId,
  tool,
  input,
}: {
  readonly firstId: string;
  readonly secondId: string;
  readonly tool: string;
  readonly input: Record<string, unknown>;
},): { readonly beforeTheHook: readonly object[]; readonly second: object; } {
  return {
    beforeTheHook: [
      { type: 'assistant', message: { content: [{ type: 'tool_use', id: firstId, name: tool, input, },], }, },
      ...hookRecordsOf(firstId, tool,),
      { type: 'user', message: { content: [{ type: 'tool_result', tool_use_id: firstId, content: 'ok', },], }, },
      { type: 'api-request', params: { max_tokens: 1, }, timestamp: '2026-12-03T01:37:00-05:00', },
      {
        type: 'data-flow-records',
        v: 1,
        sessionId: 'session-of-the-live-session',
        records: [{ response_id: 'resp_1', mark_sent_by: 'harness', listed: 1, },],
      },
    ],
    second: { type: 'assistant', message: { content: [{ type: 'tool_use', id: secondId, name: tool, input, },], }, },
  };
}

/**
 Rows that carry something of the conversation, and are entries between two calls,
 each one found in this machine's transcripts on 2026-12-02 by a survey that printed kinds and counts and no text.
 */
const ENTRY_ROWS: Readonly<Record<string, object>> = {
  'api-request-blob carrying the assistant text': { type: 'api-request-blob', message: { role: 'assistant', content: [{ type: 'text', text: 'waiting', },], }, },
  'api-request-blob carrying the assistant thinking': { type: 'api-request-blob', message: { role: 'assistant', content: [{ type: 'thinking', thinking: 'hmm', signature: 'x', },], }, },
  'a queued command row': { type: 'queue-operation', operation: 'enqueue', content: 'go on', },
  'a compact boundary': { type: 'system', subtype: 'compact_boundary', },
  'a local command': { type: 'system', subtype: 'local_command', },
  'a scheduled task firing': { type: 'system', subtype: 'scheduled_task_fire', },
};

/**
 Rows the harness writes about its own bookkeeping, which hold no message and are no entry between two calls,
 each one found in this machine's transcripts on 2026-12-03 by a survey that printed kinds and counts and no text.
 */
const BOOKKEEPING_ROWS: Readonly<Record<string, object>> = {
  'ai-title': { type: 'ai-title', },
  'atis-latch': { type: 'atis-latch', },
  'cost-state': { type: 'cost-state', },
  'data-flow-records': { type: 'data-flow-records', },
  'data-flow-incomplete': { type: 'data-flow-incomplete', },
  'deferred tools record': { type: 'attachment', attachment: { type: 'deferred_tools_record', }, },
  'derived-from': { type: 'derived-from', },
  'edited text file': { type: 'attachment', attachment: { type: 'edited_text_file', }, },
  'file-history-delta': { type: 'file-history-delta', },
  'file-history-snapshot': { type: 'file-history-snapshot', },
  'last-prompt': { type: 'last-prompt', },
  'mode': { type: 'mode', },
  'permission-mode': { type: 'permission-mode', },
  'poll events': { type: 'attachment', attachment: { type: 'poll_events', envelopes: [], }, },
  'repl-mode': { type: 'repl-mode', },
  'session-owner': { type: 'session-owner', },
  'task reminder': { type: 'attachment', attachment: { type: 'task_reminder', }, },
  'tools-used': { type: 'tools-used', },
  'turn duration': { type: 'system', subtype: 'turn_duration', },
};

/**
 Rows that record something other than the call being judged:
 a hook run for another call, and the record a turn's end leaves.
 */
const OTHER_CALL_ROWS: Readonly<Record<string, object>> = {
  'a hook record naming another call': { type: 'attachment', attachment: { type: 'hook_success', hookEvent: 'PreToolUse', toolUseID: 'elsewhere', }, },
  'a Stop hook record naming this call': { type: 'attachment', attachment: { type: 'hook_success', hookEvent: 'Stop', hookName: 'Stop', toolUseID: 'first', }, },
  'the Stop hook summary naming this call': { type: 'system', subtype: 'stop_hook_summary', toolUseID: 'first', },
};

//region Capturing a stream

/**
 Lines written to one stream while one capture stood.
 */
type StreamCapture = {
  readonly lines: string[];
  [Symbol.dispose]: () => void;
};

/**
 Replaces one of the process's output streams for the life of one `using` binding and records what is written to it.

 @param stream - the stream this capture replaces

 @returns the recorded lines and the disposal that puts the original writer back

 @example
 ```ts
 using capture = streamCapture(process.stderr);
 ```
 */
function streamCapture(stream: NodeJS.WriteStream,): StreamCapture {
  /**
   Lines written to the stream while this capture stood.
   */
  const lines: string[] = [];
  /**
   The writer this capture replaces.
   */
  const original = stream.write.bind(stream,);
  stream.write = function capture(chunk: string | Uint8Array,): boolean {
    lines.push(String(chunk,),);
    return true;
  } as typeof stream.write;
  return {
    lines,
    [Symbol.dispose]() {
      stream.write = original;
    },
  };
}

/**
 Records what is written to standard error while one `using` binding stands.

 @returns the recorded lines and the disposal that puts the original writer back

 @example
 ```ts
 using capture = stderrCapture();
 ```
 */
function stderrCapture(): StreamCapture {
  return streamCapture(process.stderr,);
}

/**
 Records what is written to standard output while one `using` binding stands.

 @returns the recorded lines and the disposal that puts the original writer back

 @example
 ```ts
 using capture = stdoutCapture();
 ```
 */
function stdoutCapture(): StreamCapture {
  return streamCapture(process.stdout,);
}

//endregion Capturing a stream

await describe({
  name: 'guardrail poll check',
  // One test at a time, because four of these capture a stream of the process while they run,
  // and a capture that another test replaces sees nothing of its own.
  concurrency: 1,
  children: [
    //region Denied as a poll

    describe({
      name: 'denied as a poll',
      children: [
        it({
          name: 'an identical Bash call straight after the first, with only its own rows between',
          fn: async () => {
            expect(
              deniedAsPoll(await secondCallAfter([],),),
            ).toBe(true,);
          },
        },),
        it({
          name: 'an identical call whose own rows include the harness record of the request',
          fn: async () => {
            /**
             The second call's answer, with the request metadata rows a model turn leaves.
             */
            const output = await secondCallAfter([
              { type: 'api-request', params: { max_tokens: 1, }, timestamp: 'x', },
              { type: 'api-request-shape', },
            ],);
            expect(deniedAsPoll(output,),).toBe(true,);
          },
        },),
        it({
          name: 'an identical call after the row of a kind the harness added later, as the live session of 2026-12-03 held it',
          fn: async () => {
            /**
             Thread the two calls belong to.
             */
            const thread = await freshThread();
            /**
             Input both calls carry.
             */
            const input = { command: 'cat done.txt', };
            /**
             The rows of that session, whose sixth item is the second call.
             */
            const rows = liveSessionRowsOf({
              firstId: 'first',
              secondId: 'second',
              tool: 'Bash',
              input,
            },);
            await hook({ thread, tool: 'Bash', input, id: 'first', },);
            await appendRows(thread, rows.beforeTheHook,);
            /**
             What the handler answered to the second call, before the harness wrote that call's own row.
             */
            const output = await hook({ thread, tool: 'Bash', input, id: 'second', },);
            await appendRows(thread, [rows.second,],);
            // The fixture is the shape the brief names: a call, its two hook records, its result, the request row,
            // the row kind the harness added, and the second call.
            expect((await rowKindsOf(thread,)).slice(-7,),).toEqual([
              'assistant',
              'attachment hook_success',
              'attachment hook_success',
              'user',
              'api-request',
              'data-flow-records',
              'assistant',
            ],);
            expect(deniedAsPoll(output,),).toBe(true,);
          },
        },),
        it({
          name: 'an identical call after a row kind this check has never seen, which is no entry, with one line naming it on standard error',
          fn: async () => {
            /**
             Thread the two calls belong to.
             */
            const thread = await freshThread();
            using onStandardError = stderrCapture();
            using onStandardOutput = stdoutCapture();
            /**
             What the handler answered to the second call, after a row kind nothing has classified.
             */
            const output = await secondCallAfterOn(thread, [{ type: 'a-kind-the-harness-added-later', },],);
            expect(deniedAsPoll(output,),).toBe(true,);
            // One line names the kind, and it is on standard error.
            expect(onStandardError.lines.filter(function namesTheKind(line: string,): boolean {
              return line.includes('a-kind-the-harness-added-later',);
            },),).toHaveLength(1,);
            // Standard output carries the hook's answer and nothing else, so no warning can reach it.
            expect(onStandardOutput.lines.filter(function namesTheKind(line: string,): boolean {
              return line.includes('a-kind-the-harness-added-later',);
            },),).toHaveLength(0,);
          },
        },),
        it({
          name: 'the same unseen row kind is warned about once in a record`s life, and still no entry the second time',
          fn: async () => {
            /**
             Thread making three identical calls, each with one row of the same unseen kind before it.
             */
            const thread = await freshThread();
            /**
             Input all three calls carry.
             */
            const input = { command: 'cat done.txt', };
            await hook({ thread, tool: 'Bash', input, id: 'first', },);
            using onStandardError = stderrCapture();
            await appendRows(thread, [
              ...ownRowsOf('first', 'Bash', input,),
              { type: 'a-kind-the-harness-added-later', },
            ],);
            expect(
              deniedAsPoll(await hook({ thread, tool: 'Bash', input, id: 'second', },),),
            ).toBe(true,);
            await appendRows(thread, [
              ...ownRowsOf('second', 'Bash', input,),
              { type: 'a-kind-the-harness-added-later', },
            ],);
            expect(
              deniedAsPoll(await hook({ thread, tool: 'Bash', input, id: 'third', },),),
            ).toBe(true,);
            expect(onStandardError.lines.filter(function namesTheKind(line: string,): boolean {
              return line.includes('a-kind-the-harness-added-later',);
            },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'an identical Read call straight after the first',
          fn: async () => {
            expect(
              deniedAsPoll(await secondCallAfter([], 'Read', { file_path: '/a/done.txt', },),),
            ).toBe(true,);
          },
        },),
        it({
          name: 'an identical call with the input keys in another order',
          fn: async () => {
            /**
             Thread both calls belong to.
             */
            const thread = await freshThread();
            await hook({ thread, tool: 'Edit', input: { a: 1, b: { c: 2, d: 3, }, }, id: 'first', },);
            expect(
              deniedAsPoll(await hook({ thread, tool: 'Edit', input: { b: { d: 3, c: 2, }, a: 1, }, id: 'second', },),),
            ).toBe(true,);
          },
        },),
        it({
          name: 'the same call repeated inside one script, which writes no row while it runs (the Code Mode wait helper)',
          fn: async () => {
            /**
             Thread the script's calls belong to.
             */
            const thread = await freshThread();
            await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'first', },);
            expect(
              deniedAsPoll(await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'second', },),),
            ).toBe(true,);
          },
        },),
        it({
          name: 'an identical call to one that was itself denied, with nothing between',
          fn: async () => {
            /**
             Thread the three calls belong to.
             */
            const thread = await freshThread();
            await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'first', },);
            await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'second', },);
            expect(
              deniedAsPoll(await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'third', },),),
            ).toBe(true,);
          },
        },),
        it({
          name: 'a subagent call judged on the subagent transcript and not the parent one',
          fn: async () => {
            /**
             Parent thread, whose transcript the subagent's hook input names.
             */
            const parent = await freshThread();
            /**
             Folder Claude Code keeps a session's subagent transcripts in.
             */
            const folder = join(scratch.path, parent.sessionId, 'subagents',);
            await mkdir(folder, { recursive: true, },);
            /**
             The subagent's own transcript, which its calls write to.
             */
            const transcript = join(folder, 'agent-abc123.jsonl',);
            await writeFile(transcript, `${JSON.stringify({ type: 'user', },)}\n`,);
            /**
             The subagent's thread, whose hook input names the parent's transcript.
             */
            const sub: Thread = { sessionId: parent.sessionId, transcript: parent.transcript, agentId: 'abc123', };
            await hook({ thread: parent, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'main-first', },);
            expect(
              isDenied(await hook({ thread: sub, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'sub-first', },),),
            ).toBe(false,);
            expect(
              deniedAsPoll(await hook({ thread: sub, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'sub-second', },),),
            ).toBe(true,);
          },
        },),
        it({
          name: 'an identical call when the transcript is a sparse file far larger than what the hook reads',
          fn: async () => {
            /**
             Thread whose transcript is grown to a gigabyte without writing a gigabyte.
             */
            const thread = await freshThread();
            await truncate(thread.transcript, 1_073_741_823,);
            // A transcript always ends at a row boundary.
            await appendFile(thread.transcript, '\n',);
            await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'first', },);
            await appendRows(thread, ownRowsOf('first', 'Bash', { command: 'cat done.txt', },),);
            expect(
              deniedAsPoll(await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'second', },),),
            ).toBe(true,);
          },
        },),
      ],
    },),

    //endregion Denied as a poll

    //region Allowed through

    describe({
      name: 'allowed through',
      children: [
        it({
          name: 'a session first call',
          fn: async () => {
            /**
             Thread making its first call.
             */
            const thread = await freshThread();
            expect(
              isDenied(await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'only', },),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'the same call after another tool call',
          fn: async () => {
            /**
             Thread making three calls.
             */
            const thread = await freshThread();
            await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'first', },);
            await hook({ thread, tool: 'Read', input: { file_path: '/b', }, id: 'other', },);
            expect(
              isDenied(await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'third', },),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'a call with another input',
          fn: async () => {
            /**
             Thread making both calls.
             */
            const thread = await freshThread();
            await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'first', },);
            await appendRows(thread, ownRowsOf('first', 'Bash', { command: 'cat done.txt', },),);
            expect(
              isDenied(await hook({ thread, tool: 'Bash', input: { command: 'cat other.txt', }, id: 'second', },),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'a Bash call that differs only in its description, which the whole input makes another call',
          fn: async () => {
            /**
             Thread making both calls.
             */
            const thread = await freshThread();
            /**
             The call both calls run.
             */
            const command = 'cat done.txt';
            await hook({ thread, tool: 'Bash', input: { command, description: 'check whether it is done', }, id: 'first', },);
            await appendRows(thread, ownRowsOf('first', 'Bash', { command, description: 'check whether it is done', },),);
            expect(
              isDenied(await hook({ thread, tool: 'Bash', input: { command, description: 'look again', }, id: 'second', },),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'an identical call after a message of the user',
          fn: async () => {
            expect(
              isDenied(await secondCallAfter([{ type: 'user', message: { content: 'hello', }, },],),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'an identical call after a task notification',
          fn: async () => {
            expect(
              isDenied(await secondCallAfter([
                { type: 'queue-operation', operation: 'enqueue', },
                { type: 'attachment', attachment: { type: 'queued_command', commandMode: 'task-notification', }, },
                { type: 'user', origin: { kind: 'task-notification', }, message: { content: 'x', }, },
              ],),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'an identical call after a sentence of the assistant',
          fn: async () => {
            expect(
              isDenied(await secondCallAfter([
                { type: 'assistant', message: { content: [{ type: 'text', text: 'waiting', },], }, },
              ],),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'an identical call after a thinking block of the assistant',
          fn: async () => {
            expect(
              isDenied(await secondCallAfter([
                { type: 'assistant', message: { content: [{ type: 'thinking', thinking: 'hmm', },], }, },
              ],),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'an identical call after another call result',
          fn: async () => {
            expect(
              isDenied(
                await secondCallAfter(ownRowsOf('elsewhere', 'Read', { file_path: '/z', },),),
              ),
            ).toBe(false,);
          },
        },),
        it({
          name: 'an identical call whose own row carries another call as well (two identical calls made at the same moment)',
          fn: async () => {
            expect(
              isDenied(await secondCallAfter([
                { type: 'assistant', message: { content: [{ type: 'tool_use', id: 'twin', name: 'Bash', input: { command: 'cat done.txt', }, },], }, },
              ],),),
            ).toBe(false,);
          },
        },),
        describe({
          name: 'an identical call after an entry the harness writes by itself',
          children: Object.entries(ENTRY_ROWS,).map(([kind, row,],) => it({
            name: kind,
            fn: async () => {
              expect(
                isDenied(await secondCallAfter([row,],),),
              ).toBe(false,);
            },
          },),),
        },),
        describe({
          name: 'an identical call after a row holding only the harness`s own bookkeeping, which is no entry',
          children: Object.entries(BOOKKEEPING_ROWS,).map(([kind, row,],) => it({
            name: kind,
            fn: async () => {
              expect(
                deniedAsPoll(await secondCallAfter([row,],),),
              ).toBe(true,);
            },
          },),),
        },),
        describe({
          name: 'an identical call after a row that records something other than this call',
          children: Object.entries(OTHER_CALL_ROWS,).map(([kind, row,],) => it({
            name: kind,
            fn: async () => {
              expect(
                isDenied(await secondCallAfter([row,],),),
              ).toBe(false,);
            },
          },),),
        },),
        it({
          name: 'an identical call when what stands between is not readable as rows',
          fn: async () => {
            /**
             Thread making both calls.
             */
            const thread = await freshThread();
            await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'first', },);
            await appendFile(thread.transcript, 'not json\n',);
            expect(
              isDenied(await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'second', },),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'an identical call when the transcript shrank, which means it was rewritten',
          fn: async () => {
            /**
             Thread whose transcript is shorter at the second call.
             */
            const thread = await freshThread();
            await appendRows(thread, [{ type: 'system', subtype: 'turn_duration', },],);
            await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'first', },);
            await writeFile(thread.transcript, '\n',);
            expect(
              isDenied(await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'second', },),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'an identical call when the transcript grew past the most bytes the check reads',
          fn: async () => {
            /**
             Thread whose second call follows more own bytes than the check reads.
             */
            const thread = await freshThread();
            await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'first', },);
            await appendRows(thread, [
              { type: 'assistant', message: { content: [{ type: 'tool_use', id: 'first', name: 'Bash', input: { pad: 'x'.repeat(DELTA_MAX_BYTES,), }, },], }, },
            ],);
            expect(
              isDenied(await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'second', },),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'a call whose transcript cannot be read, with one line on standard error',
          fn: async () => {
            /**
             Thread whose transcript file does not exist.
             */
            const thread: Thread = { sessionId: nextSessionId(), transcript: join(scratch.path, 'missing.jsonl',), };
            using capture = stderrCapture();
            expect(
              isDenied(await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'only', },),),
            ).toBe(false,);
            // Other tests of this suite log to the same stream, so only the line that names this transcript is counted.
            expect(capture.lines.filter(function namesMissingTranscript(line: string,): boolean {
              return line.includes('missing.jsonl',);
            },).length,).toBe(1,);
          },
        },),
        it({
          name: 'a call whose event names no transcript path at all, which is judged by nothing',
          fn: async () => {
            /**
             Thread making a call whose event carries no transcript path.
             */
            const thread = await freshThread();
            using capture = stderrCapture();
            /**
             The event, with the transcript path a hook from another harness may leave out.
             */
            const event = { ...eventOf({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'only', },), transcript_path: undefined, } as unknown as PreToolUseInput;
            /**
             What the handler answered to that call.
             */
            const output = await guardrailHandler(event,);
            expect(isDenied(output,),).toBe(false,);
            // Other tests of this suite write to the same stream while they run, so only this thread's lines are counted.
            expect(capture.lines.filter(function namesThisThread(line: string,): boolean {
              return line.includes(thread.sessionId,);
            },).length,).toBe(0,);
          },
        },),
        it({
          name: 'a subagent call whose ids cannot name a transcript path, with one line on standard error',
          fn: async () => {
            /**
             Subagent thread whose agent id holds a path separator.
             */
            const thread = await freshThread('bad/id',);
            using capture = stderrCapture();
            expect(
              isDenied(await hook({ thread, tool: 'Bash', input: { command: 'cat done.txt', }, id: 'only', },),),
            ).toBe(false,);
            expect(capture.lines.filter(function namesTheUnsafeId(line: string,): boolean {
              return line.includes('cannot name a transcript path',);
            },).length,).toBe(1,);
          },
        },),
      ],
    },),

    //endregion Allowed through
  ],
},);
