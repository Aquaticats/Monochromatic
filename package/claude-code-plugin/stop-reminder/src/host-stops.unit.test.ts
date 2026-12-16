/**
 Real Stop envelopes and history shapes from offline Codex 0.177.4 and Claude Code 2.1.346.
 Exercise the same executable for both. A test-only preload answers Jev locally.

 @module
 */

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { execFileSync, } from 'node:child_process';
import { mkdtempSync, writeFileSync, } from 'node:fs';
import { mkdtempDisposable, } from 'node:fs/promises';
import { join, resolve, } from 'node:path';

//region Host inputs

/** All process state including the verdict log belongs to the case. */
await using root = await mkdtempDisposable(join(scratchRoot(), 'ccsr-hosts-',),);

/** The active Codex turn is stable across a blocked stop. */
const TURN = 'check-the-build';
const START = { type: 'event_msg', payload: { type: 'task_started', turn_id: TURN, collaboration_mode_kind: 'default', }, };
const HUMAN = { type: 'user', origin: { kind: 'human', }, };
const HEDGE = 'This probably works.';
const CLOSED = 'I ran the tests. They passed.';
const QUESTION = 'Which sample?';

/** A completed hook item is duplicated as a user-role message in paginated history. */
function completed(item: object,): object {
  return { type: 'event_msg', payload: { type: 'item_completed', turn_id: TURN, item, }, };
}

/** A raw response item, including the only feedback form present in legacy history. */
function response(payload: object,): object {
  return { type: 'response_item', payload, };
}

/** Preserve the real envelope. Never treat text printed by a tool as hook feedback. */
function feedback(reason: string,): readonly object[] {
  const hookRunId = 'stop:1:hooks.json';
  const text = `<hook_prompt hook_run_id="${hookRunId}">${reason}</hook_prompt>`;
  return [
    response({ type: 'message', role: 'user', content: [{ type: 'input_text', text, },], },),
    completed({ type: 'HookPrompt', fragments: [{ hookRunId, text: reason, },], },),
  ];
}

/** One process, without inherited credentials, a desktop or the real home. */
function run({
  message = CLOSED,
  ephemeral = false,
  noReply = false,
  history = [START,],
  active = false,
  claude = false,
  verdict = 'off',
  votes = [],
  max = '',
}: {
  readonly message?: string;
  readonly ephemeral?: boolean;
  readonly noReply?: boolean;
  readonly history?: readonly unknown[];
  readonly active?: boolean;
  readonly claude?: boolean;
  readonly verdict?: string;
  readonly votes?: readonly string[];
  readonly max?: string;
},): { readonly decision?: string; readonly reason?: string; readonly systemMessage?: string } {
  const home = mkdtempSync(join(root.path, 'case-',),);
  const transcript = join(home, 'history.jsonl',);
  if (!ephemeral)
    writeFileSync(transcript, `${history.map(row => JSON.stringify(row,),).join('\n',)}\n`,);
  const raw = execFileSync(process.execPath, [
    '--import',
    join(import.meta.dirname, 'offline-judge.test-fixture.ts',),
    resolve(import.meta.dirname, '../bundle/node/index.mjs',),
  ], {
    input: JSON.stringify({
      cwd: home,
      session_id: 'fixture',
      transcript_path: ephemeral ? null : transcript,
      hook_event_name: 'Stop',
      permission_mode: 'default',
      stop_hook_active: active,
      last_assistant_message: noReply ? null : message,
      ...(claude ? { background_tasks: [], } : { turn_id: TURN, model: 'fixture', }),
    },),
    encoding: 'utf8',
    cwd: home,
    env: {
      PATH: home,
      HOME: home,
      STOP_REMINDER_LLMGATEWAY_API_KEY: 'offline-only',
      STOP_FIXTURE_VERDICT: verdict,
      STOP_FIXTURE_VOTES: votes.join(',',),
      MONOCHROMATIC_STOP_AUTO_CONTINUE: (verdict === 'off') ? 'off' : 'on',
      MONOCHROMATIC_STOP_AUTO_CONTINUE_MAX: max,
    },
    stdio: ['pipe', 'pipe', 'pipe',],
  },);
  return JSON.parse(raw,) as { readonly decision?: string; readonly reason?: string; readonly systemMessage?: string };
}

//endregion Host inputs

await describe({
  name: 'Claude and Codex stop at the same command',
  children: [
    it({
      name: 'never restarts a Claude retry from an unreadable or unrecognized transcript',
      fn: async () => {
        for (const history of [[], [{}], [{ type: 'unknown', }], [null],]) {
          expect(run({ active: true, claude: true, message: HEDGE, history, },),).toEqual({},);
        }
        expect(run({ active: true, claude: true, message: HEDGE, history: [HUMAN,], },).decision,).toBe('block',);
      },
    },),
    it({
      name: 'resets a delivered question on human input and excludes quoted question output',
      fn: async () => {
        const asyncQuestion = completed({ type: 'AgentMessage', delivery: 'async', questions: [{ title: QUESTION, },], },);
        const reply = completed({ type: 'UserMessage', content: [{ type: 'text', text: 'Alpha', },], },);
        const history = [START, reply, asyncQuestion, reply,];
        expect(run({ message: QUESTION, history, active: true, },).decision,).toBe('block',);
        const unrelated = response({ type: 'function_call', name: 'exec_command', call_id: 'read', },);
        const fake = response({ type: 'function_call_output', call_id: 'read', output: '{"answers":{}}', },);
        expect(run({ message: QUESTION, history: [START, unrelated, fake,], },).decision,).toBe('block',);
      },
    },),
    it({
      name: 'uses the actual Code Mode answer to tell an unanswered question from a new one',
      fn: async () => {
        const call = response({ type: 'custom_tool_call', call_id: 'cell', name: 'exec',
          input: 'text(await tools.message_user__request_user_input(options))', },);
        for (const answered of [false, true,]) {
          const answers = answered ? { choice: { answers: ['Alpha',], }, } : {};
          const output = response({ type: 'custom_tool_call_output', call_id: 'cell',
            output: [{ type: 'input_text', text: JSON.stringify({ answers, },), },], },);
          const { decision, } = run({ message: QUESTION, history: [START, call, output,], },);
          expect(decision,).toBe(answered ? 'block' : undefined,);
        }
      },
    },),
    it({
      name: 'accepts only the current Codex turn and ignores tool results that quote feedback',
      fn: async () => {
        const previous = { ...START, payload: { ...START.payload, turn_id: 'other', }, };
        const reason = run({ message: HEDGE, },).reason ?? '';
        const other = [previous, ...feedback(reason,),];
        expect(run({ history: other, active: true, message: HEDGE, },).decision,).toBeUndefined();
        const output = response({ type: 'function_call_output', output: JSON.stringify(other,), },);
        const history = [...other, START, ...feedback('Different reminder',), output,];
        expect(run({ message: HEDGE, active: true, history, },).decision,).toBe('block',);
      },
    },),
    it({
      name: 'routes Codex questions through async first and retains the synchronous alternative',
      fn: async () => {
        for (const message of [QUESTION, 'Say so if you agree.',]) {
          const { reason, } = run({ message, },);
          expect(reason,).toContain('request_user_input_async',);
          expect(reason,).toContain('`request_user_input`',);
          expect(reason,).not.toContain('AskUserQuestion',);
        }
        expect(run({ message: QUESTION, claude: true, history: [HUMAN,], },).reason,).toContain('AskUserQuestion',);
      },
    },),
    it({
      name: 'releases an unknown background wait without changing a known empty list',
      fn: async () => {
        const verdict = 'waits_on_background_work';
        expect(run({ verdict, },).decision,).toBeUndefined();
        expect(run({ verdict, claude: true, history: [HUMAN,], },).decision,).toBe('block',);
      },
    },),
    it({
      name: 'uses the shared pairs to continue an independent Codex step and release a verified Claude quotation',
      fn: async () => {
        const verdict = 'waits_on_background_work';
        const message = 'The snapshot ends with “Worker still running”. The two snapshots match.';
        const quoted = run({ claude: true, history: [HUMAN,], verdict, message, votes: ['artifact', 'delivered',], },);
        expect(quoted,).toEqual({},);
        const unsupported = run({ claude: true, history: [HUMAN,], verdict, message, votes: ['artifact',], },);
        expect(unsupported.decision,).toBe('block',);
        const step = 'The example says “Waiting for the build”. I will test its layout next.';
        const active = run({ verdict, message: step, votes: ['active', 'owed',], },);
        expect(active.decision,).toBe('block',);
        expect(active.reason,).toContain('request_user_input_async',);
        expect(active.reason,).not.toContain('AskUserQuestion',);
        expect(run({ verdict, message: step, votes: ['active', 'running',], },),).toEqual({},);
      },
    },),
    it({
      name: 'blocks a next step, keeps the current host question route and releases in plan mode',
      fn: async () => {
        const verdict = 'announces_own_next_step';
        const first = run({ verdict, },);
        expect(first.decision,).toBe('block',);
        expect(first.reason,).toContain('request_user_input_async',);
        expect(first.reason,).not.toContain('AskUserQuestion',);
        const plan = { ...START, payload: { ...START.payload, collaboration_mode_kind: 'plan', }, };
        expect(run({ verdict, history: [plan,], },).decision,).toBeUndefined();
      },
    },),
    it({
      name: 'uses wording checks on an ephemeral first stop and releases a retry without history',
      fn: async () => {
        expect(run({ ephemeral: true, message: HEDGE, },).decision,).toBe('block',);
        expect(run({ ephemeral: true, message: HEDGE, active: true, },).decision,).toBeUndefined();
        expect(run({ ephemeral: true, noReply: true, verdict: 'offline', },).decision,).toBeUndefined();
        expect(run({ history: [{}], message: HEDGE, active: true, },).decision,).toBeUndefined();
      },
    },),
    it({
      name: 'delivers each reminder once in both rollout formats and still catches another trigger',
      fn: async () => {
        const reason = run({ message: HEDGE, },).reason ?? '';
        const prompts = feedback(reason,);
        for (const records of [prompts, prompts.slice(0, 1,), prompts.slice(1,),]) {
          const history = [START, ...records,];
          expect(run({ message: HEDGE, history, active: true, },).decision,).toBeUndefined();
          expect(run({ message: QUESTION, history, active: true, },).decision,).toBe('block',);
        }
      },
    },),
    it({
      name: 'raises the admitted-gap family once per turn with clear wording and citation exemption',
      fn: async () => {
        const first = run({ message: 'I have not rerun those.', },);
        expect(first.decision,).toBe('block',);
        expect(first.reason,).toContain('Your reply says a check was skipped.',);
        expect(first.reason,).toContain('"i have not rerun"',);
        expect(first.reason,).not.toContain('uncertain language',);
        expect(first.reason,).toContain('on purpose and why',);
        const history = [START, ...feedback(first.reason ?? '',),];
        expect(run({ message: 'I did not run the suites a second time.', history, active: true, },).decision,)
          .toBeUndefined();
        expect(
          run({ message: "I did not rerun the suites; pi-as-subagent/SKILL.md says to read the writer's results.", },).decision,
        ).toBeUndefined();
      },
    },),
    it({
      name: 'counts both copies of one block once, requires real work and respects the maximum',
      fn: async () => {
        const verdict = 'leaves_open_work';
        const reason = run({ verdict, },).reason ?? '';
        const blocked = [START, ...feedback(reason,),];
        const output = response({ type: 'function_call_output', call_id: 'file', output: reason, },);
        expect(run({ verdict, active: true, history: [...blocked, output,], },).decision,).toBeUndefined();
        const work = response({ type: 'custom_tool_call', name: 'exec', input: 'text(true)', call_id: 'file', },);
        const history = [...blocked, work, output,];
        expect(run({ verdict, active: true, history, max: '2', },).decision,).toBe('block',);
        expect(run({ verdict, active: true, history, max: '1', },).decision,).toBeUndefined();
      },
    },),
    it({
      name: 'releases an open async question and an unanswered synchronous one without hiding a hedge',
      fn: async () => {
        const asyncQuestion = completed({ type: 'AgentMessage', delivery: 'async', questions: [{ title: QUESTION, },], },);
        const call = response({ type: 'function_call', name: 'request_user_input', call_id: 'pick', },);
        const result = response({ type: 'function_call_output', call_id: 'pick', output: '{"answers":{}}', },);
        for (const history of [[START, asyncQuestion,], [START, call, result,],]) {
          expect(run({ message: QUESTION, history, },).decision,).toBeUndefined();
          expect(run({ verdict: 'waits_on_user', history, },).decision,).toBeUndefined();
          expect(run({ message: HEDGE, history, },).decision,).toBe('block',);
        }
      },
    },),
    it({
      name: 'uses only the latest successfully recorded checklist during a gateway outage',
      fn: async () => {
        const verdict = 'offline';
        const history: object[] = [START,];
        expect(run({ verdict, history, },).decision,).toBeUndefined();
        for (const status of ['pending', 'completed',]) {
          history.push(response({
            type: 'function_call',
            name: 'update_plan',
            arguments: JSON.stringify({ plan: [{ step: 'Check', status, },], },),
            call_id: status,
          },), response({ type: 'function_call_output', call_id: status, output: 'Plan updated', },),);
          const result = run({ verdict, history, },);
          expect(result.decision,).toBe((status === 'pending') ? 'block' : undefined,);
          expect(result.systemMessage,).toContain('Jev stop check failed',);
        }
      },
    },),
  ],
},);
