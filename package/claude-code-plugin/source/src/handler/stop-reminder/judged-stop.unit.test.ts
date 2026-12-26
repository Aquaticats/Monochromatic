import type { StopInput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import type { PostNotificationOptions, } from '@monochromatic-dev/desktop-notification-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { randomUUID, } from 'node:crypto';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

import {
  CONTINUATION_MARKER,
  FEEDBACK_PREFIX,
  TAIL_BYTES,
} from './continuation-depth.ts';
import { evidenceAnswers, type Selections, } from './evidence.test-fixture.ts';
import { ANSWER_COUNT, } from './situation-questions.ts';
import {
  STEP_DEPENDENCY_QUESTION,
  type StepDependencyChoice,
} from './evidence-questions.ts';
import { createStopRemindersHandler, } from './index.ts';
import { questionLead, } from './reminder-lead.ts';
import { ACTIONS, ACT_PROBABILITY, } from './situation-action.ts';
import {
  SERVED_MODEL,
  GatewayKeyMissingError,
  SITUATIONS,
  type Situation,
} from './situation-judge.ts';
import { MESSAGE_TAIL_CHARS, } from './verdict-log.ts';

/**
 Credential the fake gateway expects; never a real key.
 */
const KEY = 'fixture-key-7f3a91';

/**
 Scratch directory holding transcripts and verdict logs, one file per case,
 removed when this module's scope unwinds.
 */
await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'stop-reminder-judge-',),);

/** Fixture root this suite shares; `scratchDirectory` owns its removal. */
const SCRATCH = scratchDirectory.path;

/**
 Transcript line for a turn the user typed, which closes the counting window.
 */
const HUMAN = JSON.stringify({ type: 'user', origin: { kind: 'human', }, message: { content: 'go', }, },);

/**
 Transcript line for one forced-continuation block.
 */
const BLOCK = JSON.stringify({
  type: 'user',
  message: { content: `${FEEDBACK_PREFIX}:\n${CONTINUATION_MARKER}.`, },
},);

/**
 Transcript line for an assistant turn that issued a tool call.
 */
const TOOL = JSON.stringify({ type: 'assistant', message: { content: [{ type: 'tool_use', name: 'Bash', },], }, },);

/**
 Transcript line for an assistant turn that only produced prose.
 */
const TEXT = JSON.stringify({ type: 'assistant', message: { content: [{ type: 'text', text: 'blocked', },], }, },);

/**
 Transcript line for a tool result returned to the model.
 */
const TOOL_RESULT = JSON.stringify({
  type: 'user',
  message: { content: [{ type: 'tool_result', tool_use_id: 'x', },], },
},);

/**
 Text Claude Code queues when a background task finishes.
 */
const NOTIFICATION = '<task-notification>\n<task-id>b1</task-id>\n<status>completed</status>\n</task-notification>';

/**
 Transcript line for the finished task's notification entering the queue.
 */
const ENQUEUE = JSON.stringify({ type: 'queue-operation', operation: 'enqueue', content: NOTIFICATION, },);

/**
 Transcript line for that notification being delivered.
 */
const REMOVE = JSON.stringify({ type: 'queue-operation', operation: 'remove', content: NOTIFICATION, },);

/**
 Builds the gateway response for one chosen label.

 @param situation - label Jev chooses

 @param probability - probability of that label; the rest is shared evenly

 @param wording - independent suggestion for an already blocked work item

 @param selected - evidence to return for the two paired checks

 @param dependency - answer for the running-job dependency question when asked

 @returns JSON body text

 @example
 ```ts
 gatewayBody({ situation: 'work_closed', probability: 0.9 });
 ```
 */
function gatewayBody(
  {
    situation,
    probability,
    wording = { type: 'refusal', name: 'ownership', },
    selected = {},
    dependency,
  }: {
    readonly situation: Situation;
    readonly probability: number;
    readonly wording?: Readonly<Record<string, unknown>>;
    readonly selected?: Selections;
    readonly dependency?: {
      readonly choice: StepDependencyChoice;
      readonly probability?: number;
    };
  },
): string {
  /**
   Probability each unchosen label shares.
   */
  const rest = (1 - probability) / (SITUATIONS.length - 1);
  /**
   Optional dependency answer appended after the four evidence slots.
   */
  const dependencyAnswer = dependency === undefined
    ? []
    : [
      {
        type: 'choice',
        name: STEP_DEPENDENCY_QUESTION.name,
        choice: dependency.choice,
        probabilities: STEP_DEPENDENCY_QUESTION.choices.map(function score(item,) {
          const support = dependency.probability ?? 1;
          return {
            value: item.value,
            probability: item.value === dependency.choice
              ? support
              : (1 - support) / (STEP_DEPENDENCY_QUESTION.choices.length - 1),
          };
        },),
      },
    ];
  return JSON.stringify({
    model: SERVED_MODEL,
    answers: [
      {
        type: 'choice',
        name: 'situation',
        choice: situation,
        confidence: 0.5,
        probabilities: SITUATIONS.map((value,) => ({
          value,
          probability: (value === situation) ? probability : rest,
        }),),
      },
      wording,
      ...evidenceAnswers({ selected, },),
      ...dependencyAnswer,
    ],
    usage: { input_tokens: 1, output_tokens: 0, },
  },);
}

/**
 Stop event fields a case varies; anything omitted keeps the default.
 */
type StopOverrides = {
  readonly stop_hook_active?: boolean;
  readonly permission_mode?: StopInput['permission_mode'];
  readonly session_crons?: NonNullable<StopInput['session_crons']>;
  readonly last_assistant_message?: string;
  readonly background_tasks?: NonNullable<StopInput['background_tasks']>;
};

/**
 Everything one case needs to run the handler.
 */
type Harness = {
  readonly run: (overrides?: StopOverrides,) => ReturnType<ReturnType<typeof createStopRemindersHandler>>;
  readonly requests: string[];
  readonly logPath: string;
  /**
   What the handler asked to post on the desktop.
   */
  readonly notices: PostNotificationOptions[];
};

/**
 Builds a handler wired to a fake gateway and a scratch transcript and log.

 @param lines - transcript lines, oldest first

 @param reply - gateway response, or `undefined` for a transport failure

 @param env - environment overrides on top of the opted-in default

 @param readKey - credential reader override

 @returns the runner, the request bodies the fake saw, the verdict log path and the desktop notices asked for

 @example
 ```ts
 const { run } = harness({ lines: [HUMAN, TOOL], reply: new Response(body) });
 ```
 */
async function harness(
  {
    lines,
    reply,
    env = {},
    readKey = async () => KEY,
  }: {
    readonly lines: readonly string[];
    readonly reply?: Response;
    readonly env?: NodeJS.ProcessEnv;
    readonly readKey?: () => Promise<string>;
  },
): Promise<Harness> {
  /**
   Unique per case, since cases run concurrently and share the scratch directory.
   */
  const id = randomUUID();
  /**
   Transcript the handler reads for depth and progress.
   */
  const transcript = join(SCRATCH, `transcript-${id}.jsonl`,);
  await writeFile(transcript, `${lines.join('\n',)}\n`,);
  /**
   Where this case's verdicts land.
   */
  const logPath = join(SCRATCH, `verdicts-${id}.jsonl`,);
  /**
   Request bodies the fake gateway received.
   */
  const requests: string[] = [];
  /**
   What the handler asked to post: a stand-in for the desktop, so no case reaches a session bus.
   */
  const notices: PostNotificationOptions[] = [];
  /**
   Handler under test.
   */
  const handler = createStopRemindersHandler({
    postNotification: async function standInDesktop(notice: PostNotificationOptions,): Promise<void> {
      notices.push(notice,);
    },
    env: {
      MONOCHROMATIC_STOP_AUTO_CONTINUE: 'on',
      MONOCHROMATIC_STOP_VERDICT_LOG: logPath,
      ...env,
    },
    readKey,
    fetchImpl: async function gateway(_input: Parameters<typeof fetch>[0], init: RequestInit = {},) {
      /**
       Body the handler sent, also inspected to answer the optional dependency slot.
       */
      const body = ((typeof init.body) === 'string') ? init.body : '';
      requests.push(body,);
      if (reply === undefined) {
        throw new TypeError('offline',);
      }
      /**
       Whether this request asked for the running-job dependency answer.
       */
      const asksDependency = body.includes('"name":"step_dependency"',);
      /**
       Response text, kept even when it is not JSON.
       */
      const text = await reply.clone()
        .text();
      try {
        const parsed = JSON.parse(text,) as { answers?: unknown[]; };
        if (asksDependency && Array.isArray(parsed.answers,) && (parsed.answers.length === ANSWER_COUNT)) {
          parsed.answers.push({ type: 'refusal', name: STEP_DEPENDENCY_QUESTION.name, },);
          return Response.json(parsed, {
            status: reply.status,
            headers: reply.headers,
          },);
        }
      }
      catch (error) {
        if (!(error instanceof SyntaxError))
          throw error;
        // A non-JSON error body is returned as it stands.
      }
      return new Response(text, {
        status: reply.status,
        headers: reply.headers,
      },);
    },
  },);
  return {
    requests,
    logPath,
    notices,
    run: async (overrides = {},) => await handler({
      session_id: 'test-session',
      transcript_path: transcript,
      cwd: SCRATCH,
      permission_mode: 'default',
      hook_event_name: 'Stop',
      stop_hook_active: true,
      last_assistant_message: 'Next: run the tests.',
      ...overrides,
    },),
  };
}

/**
 Reads the verdict records a case appended.

 @param logPath - verdict log path

 @returns parsed records, oldest first

 @example
 ```ts
 const [record] = await records(logPath);
 ```
 */
async function records(logPath: string,): Promise<readonly Record<string, unknown>[]> {
  try {
    return (await readFile(logPath, 'utf8',))
      .split('\n',)
      .filter(Boolean,)
      .map((line,) => JSON.parse(line,) as Record<string, unknown>,);
  }
  catch (error) {
    // A case whose stop wrote no verdict leaves no log file; anything else is a real failure.
    if ((!Error.isError(error,)) || (!('code' in error)) || (error.code !== 'ENOENT'))
      throw error;
    return [];
  }
}

/**
 Gateway reply for one label.

 @param situation - label Jev chooses

 @param probability - its probability, 0.9 unless a case needs another

 @returns response the fake gateway returns

 @example
 ```ts
 verdictReply('work_closed');
 ```
 */
function verdictReply(situation: Situation, probability = 0.9,): Response {
  return new Response(gatewayBody({ situation, probability, },),);
}

/**
 Gateway reply for an explicit distribution over the six labels.

 @param scores - probability per label; the largest is the chosen label

 @returns response the fake gateway returns

 @example
 ```ts
 distributionReply({ ...none, waits_on_user: 0.54, leaves_open_work: 0.37 });
 ```
 */
function distributionReply(scores: Readonly<Record<Situation, number>>,): Response {
  /**
   Label with the largest probability, the one the fake gateway reports as chosen.
   */
  const choice = SITUATIONS.reduce((best, label,) => ((scores[label] > scores[best]) ? label : best));
  return Response.json({
    model: SERVED_MODEL,
    answers: [
      {
        type: 'choice',
        name: 'situation',
        choice,
        confidence: 0.5,
        probabilities: SITUATIONS.map((value,) => ({ value, probability: scores[value], }),),
      },
      { type: 'refusal', name: 'ownership', },
      ...evidenceAnswers(),
    ],
    usage: { input_tokens: 1, output_tokens: 0, },
  },);
}

/**
 Transcript line for the feedback record Claude Code writes when this hook blocks on a trailing question.

 @param sentence - the question sentence the reminder named

 @returns one JSONL line

 @example
 ```ts
 questionFeedback('Want me to commit?');
 ```
 */
function questionFeedback(sentence: string,): string {
  return JSON.stringify({
    type: 'user',
    message: { content: `${FEEDBACK_PREFIX}:\n${questionLead(sentence,)} Use the AskUserQuestion tool.`, },
  },);
}

/**
 Transcript in which the agent worked since the last block, so state allows continuation.
 */
const OPEN = [HUMAN, TOOL,] as const;

/**
 Virtual assistant record carrying one `ListAgents` call, shaped as Claude Code 2.1.347 writes
 it in Code Mode (captured in the 2026-12-15 owner-answer record).
 */
function listAgentsCall(id: string,): string {
  return JSON.stringify({
    type: 'assistant',
    isVirtual: true,
    uuid: '6f9e8d7c-5b4a-4321-9876-543210fedcba',
    timestamp: '2026-12-15T13:46:28.369Z',
    sessionId: 'eb5a95f3-566d-4cae-a2a8-de00837b7ad4',
    cwd: SCRATCH,
    message: {
      role: 'assistant',
      content: [{
        type: 'tool_use',
        id,
        name: 'ListAgents',
        input: {},
      },],
    },
  },);
}

/**
 Virtual user record answering a `ListAgents` call with one peer row of the given status.
 */
function listAgentsResult({
  id,
  status,
}: {
  readonly id: string;
  readonly status: string;
}): string {
  return JSON.stringify({
    type: 'user',
    isVirtual: true,
    uuid: '7f9e8d7c-5b4a-4321-9876-543210fedcba',
    timestamp: '2026-12-15T13:46:28.370Z',
    sessionId: 'eb5a95f3-566d-4cae-a2a8-de00837b7ad4',
    cwd: SCRATCH,
    message: {
      content: [{
        type: 'tool_result',
        tool_use_id: id,
        content: '',
        is_error: false,
      },],
    },
    toolUseResult: {
      listing: `Peer sessions (1):\n  Synthetic DeepSeek 1214, Neuralwatt flex 10 [5c01a0]  ·  interactive  ·  ${status}\n`,
      sections: [{
        kind: 'sessions',
        total: 1,
        rows: [{
          name: 'Synthetic DeepSeek 1214, Neuralwatt flex 10',
          ref: '5c01a0',
          type: 'interactive',
          status,
        },],
      },],
      notes: [],
    },
  },);
}

/**
 Current-turn busy peer listing lines.
 */
const BUSY_PEER_LISTING = [
  listAgentsCall('repl_peer_busy',),
  listAgentsResult({ id: 'repl_peer_busy', status: 'busy', },),
] as const;

/**
 Transcript line queuing a message received from a peer, captured from Claude Code 2.1.347.
 */
const PEER_MESSAGE = JSON.stringify({
  type: 'queue-operation',
  operation: 'enqueue',
  timestamp: '2026-12-15T13:50:25.499Z',
  sessionId: 'eb5a95f3-566d-4cae-a2a8-de00837b7ad4',
  uuid: '8f9e8d7c-5b4a-4321-9876-543210fedcba',
  cwd: SCRATCH,
  content: '<cross-session-message from="uds:/run/user/1000/cc-socks/819141.sock" from-name="Synthetic DeepSeek 1214, Neuralwatt flex 10" from-mode="bypass">\nThe Pi model pool changes are finished and pushed to main.\n</cross-session-message>',
},);

/**
 Eval number of the Code Mode script that asks a question in the open-question cases.
 */
const QUESTION_EVAL = 7;

/**
 `tool_use_id` of the `REPL` call whose script asks that question.
 */
const QUESTION_HOST = 'toolu_question_host';

/**
 Transcript lines of that script: its receipt, then its call to the question tool.
 */
const QUESTION_ASKED = [
  JSON.stringify({
    type: 'user',
    message: { content: [{ type: 'tool_result', tool_use_id: QUESTION_HOST, content: `(dispatched #${String(QUESTION_EVAL,)})`, },], },
  },),
  JSON.stringify({
    type: 'data-flow-records',
    records: [{ tool_name: 'AskUserQuestion', tool_use_id: QUESTION_HOST, inner_call_index: 0, },],
  },),
] as const;

/**
 Transcript line delivering the end of that script.
 */
const QUESTION_SCRIPT_ENDED = JSON.stringify({
  type: 'attachment',
  attachment: {
    type: 'poll_events',
    envelopes: [`<event nonce="n" kind="repl-eval" at="t" eval="${String(QUESTION_EVAL,)}" ms="1" status="settled">\n<result>{}</result>\n</event>`,],
  },
},);

/**
 `background_tasks` while that script still runs.
 */
const CODE_RUNNING = [{ id: 'code-1', type: 'code', status: 'running', },];

/**
 Transcript line delivering that script's end at its wall-clock limit while its question waited, shaped as Claude Code
 2.1.336 wrote it on 2026-12-05.
 */
const QUESTION_TIMED_OUT = JSON.stringify({
  type: 'attachment',
  attachment: {
    type: 'poll_events',
    envelopes: [
      `<event nonce="n" kind="repl-eval" at="t" eval="${String(QUESTION_EVAL,)}" ms="7200160" status="settled">\n`
        + '<error>Error: REPL execution exceeded its wall-clock limit of 2h while its AskUserQuestion call was waiting to run.'
        + '</error>\n</event>',
    ],
  },
},);

/**
 Transcript of a repeated stop: an earlier stop was blocked, the agent worked, and the final message is the newest record.
 */
const HISTORY = [
  HUMAN,
  JSON.stringify({ type: 'assistant', message: { content: [{ type: 'text', text: 'earlier stop words', },], }, },),
  BLOCK,
  TOOL,
  JSON.stringify({ type: 'assistant', message: { content: [{ type: 'text', text: 'Final words.', },], }, },),
] as const;

/**
 Stop-event state both generated suites assume: no task is running and no question tool call is open.
 */
const NO_RUNNING_BACKGROUND_TASK = { backgroundTasks: [], questionAlreadyAsked: false, } as const;

/**
 Situations whose table entry blocks while no background task runs.

 Derived from the canonical table rather than a hand-kept list, so a new
 situation is always in exactly one of the two halves below.
 */
const BLOCKING_SITUATIONS = SITUATIONS.filter(function blocks(situation,) {
  return ACTIONS[situation](NO_RUNNING_BACKGROUND_TASK,).kind === 'block';
},);

/**
 Situations whose table entry releases while no background task runs.
 */
const RELEASING_SITUATIONS = SITUATIONS.filter(function releases(situation,) {
  return ACTIONS[situation](NO_RUNNING_BACKGROUND_TASK,).kind === 'release';
},);

await describe({
  name: 'stop-reminder Jev situation check',
  children: [
    describe({
      name: 'decision table',
      children: [
        it({
          name: 'blocks an announced next step and says to do it now',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('announces_own_next_step',), },);

            const output = await h.run();

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('Resume the next item now',);
            expect(output.systemMessage,).toBeUndefined();
            expect(h.requests,).toHaveLength(1,);
          },
        },),
        it({
          name: 'blocks open work the agent could do itself and says to do it now',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('leaves_open_work',), },);

            const output = await h.run({ last_assistant_message: 'Still open: file the issue for the flaky test.', },);

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('Do them now',);
            expect(output.reason,).toContain('AskUserQuestion',);
          },
        },),
        it({
          name: 'blocks open work while a shell command runs, since no task will do it',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('leaves_open_work',), },);

            const output = await h.run({ background_tasks: [{ id: '1', type: 'shell', status: 'running', },], },);

            expect(output.decision,).toBe('block',);
          },
        },),
        it({
          name: 'releases an announced next step that the running-job answer says waits for the job',
          fn: async () => {
            const h = await harness({
              lines: OPEN,
              reply: new Response(gatewayBody({
                situation: 'announces_own_next_step',
                probability: 0.63,
                selected: { pending_duty: 'active', job_state: 'owed', },
                dependency: { choice: 'dependent', probability: 0.7, },
              },),),
            },);

            const output = await h.run({
              last_assistant_message:
                "One run is left: the bash prototype. When it finishes I'll write the bash section, then send the design for review.",
              background_tasks: [{ id: '1', type: 'shell', status: 'running', },],
            },);
            const [record,] = await records(h.logPath,);

            expect(output.decision,).toBeUndefined();
            expect(record?.action,).toBe('release',);
            expect(String(record?.detail,),).toContain('depends on a running job',);
            expect(record?.stepDependency,).toEqual({ choice: 'dependent', probability: 0.7, },);
            expect(h.requests[0],).toContain('"name":"step_dependency"',);
          },
        },),
        it({
          name: 'still blocks work the dependency answer says can start now',
          fn: async () => {
            const h = await harness({
              lines: OPEN,
              reply: new Response(gatewayBody({
                situation: 'announces_own_next_step',
                probability: 0.8,
                dependency: { choice: 'independent', probability: 0.8, },
              },),),
            },);

            const output = await h.run({
              last_assistant_message: 'Another documentation round ended. I will read it next.',
              background_tasks: [{ id: '1', type: 'shell', status: 'running', },],
            },);
            const [record,] = await records(h.logPath,);

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('Resume the next item now',);
            expect(record?.stepDependency,).toEqual({ choice: 'independent', probability: 0.8, },);
          },
        },),
        it({
          name: 'still blocks a user question and open work even when the dependency answer says dependent',
          fn: async () => {
            const wait = await harness({
              lines: OPEN,
              reply: new Response(gatewayBody({
                situation: 'waits_on_user',
                probability: 0.7,
                dependency: { choice: 'dependent', probability: 0.9, },
              },),),
            },);
            const open = await harness({
              lines: OPEN,
              reply: new Response(gatewayBody({
                situation: 'leaves_open_work',
                probability: 0.46,
                selected: { pending_duty: 'active', job_state: 'owed', },
                dependency: { choice: 'dependent', probability: 0.9, },
              },),),
            },);

            expect((await wait.run({
              last_assistant_message: 'I will wait for your direction.',
              background_tasks: [{ id: '1', type: 'shell', status: 'running', },],
            },)).decision,).toBe('block',);
            const openOutput = await open.run({
              last_assistant_message: 'The report is in. I still have to fix the wording in one pass.',
              background_tasks: [{ id: '1', type: 'shell', status: 'running', },],
            },);
            expect(openOutput.decision,).toBe('block',);
            expect(openOutput.reason,).toContain('Do them now',);
          },
        },),
        it({
          name: 'uses the shared threshold for the dependency answer',
          fn: async () => {
            const atCutoff = await harness({
              lines: OPEN,
              reply: new Response(gatewayBody({
                situation: 'announces_own_next_step',
                probability: 0.8,
                dependency: { choice: 'dependent', probability: ACT_PROBABILITY, },
              },),),
            },);
            const below = await harness({
              lines: OPEN,
              reply: new Response(gatewayBody({
                situation: 'announces_own_next_step',
                probability: 0.8,
                dependency: { choice: 'dependent', probability: ACT_PROBABILITY - Number.EPSILON, },
              },),),
            },);
            const running = [{ id: '1', type: 'shell', status: 'running', },] as const;

            expect((await atCutoff.run({ background_tasks: running, },)).decision,).toBeUndefined();
            expect((await below.run({ background_tasks: running, },)).decision,).toBe('block',);
          },
        },),
        it({
          name: 'blocks a wait on the user and routes it through AskUserQuestion',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('waits_on_user',), },);

            const output = await h.run({ last_assistant_message: 'I will wait for your direction.', },);

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('AskUserQuestion',);
          },
        },),
        it({
          name: 'blocks a background wait when no background task is running and lists the peer route',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('waits_on_background_work',), },);

            const output = await h.run({ background_tasks: [], },);

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('no background task is running',);
            expect(output.reason,).toContain('list the peer sessions',);
            expect(output.reason,).not.toContain('nothing will resume this turn',);
          },
        },),
        it({
          name: 'releases a background wait when this turn lists a busy peer session',
          fn: async () => {
            const h = await harness({
              lines: [...OPEN, ...BUSY_PEER_LISTING,],
              reply: verdictReply('waits_on_background_work',),
            },);

            const output = await h.run({
              background_tasks: [],
              last_assistant_message: 'I go on when the other session reports back.',
            },);

            expect(output.decision,).toBeUndefined();
            const [record,] = await records(h.logPath,);
            expect(record?.action,).toBe('release',);
            expect(String(record?.detail,),).toContain('transcript proves a live peer session',);
          },
        },),
        it({
          name: 'blocks a background wait when the listing shows only an idle peer',
          fn: async () => {
            const h = await harness({
              lines: [
                ...OPEN,
                listAgentsCall('repl_peer_idle',),
                listAgentsResult({ id: 'repl_peer_idle', status: 'idle', },),
              ],
              reply: verdictReply('waits_on_background_work',),
            },);

            const output = await h.run({ background_tasks: [], },);

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('list the peer sessions',);
            const [record,] = await records(h.logPath,);
            expect(record?.action,).toBe('block',);
          },
        },),
        it({
          name: 'does not count a busy peer listing from before the last human turn',
          fn: async () => {
            const h = await harness({
              lines: [...BUSY_PEER_LISTING, HUMAN, TOOL,],
              reply: verdictReply('waits_on_background_work',),
            },);

            expect((await h.run({ background_tasks: [], },)).decision,).toBe('block',);
          },
        },),
        it({
          name: 'releases a background wait when a peer message is queued in this turn',
          fn: async () => {
            const h = await harness({
              lines: [...OPEN, PEER_MESSAGE,],
              reply: verdictReply('waits_on_background_work',),
            },);

            const output = await h.run({
              background_tasks: [],
              last_assistant_message: 'I go on when the other session reports back.',
            },);

            expect(output.decision,).toBeUndefined();
            const [record,] = await records(h.logPath,);
            expect(record?.action,).toBe('release',);
            expect(String(record?.detail,),).toContain('transcript proves a live peer session',);
          },
        },),
        it({
          name: 'blocks a wait on a run that never started, although a peer wrote about something else',
          fn: async () => {
            const h = await harness({
              lines: [...OPEN, PEER_MESSAGE,],
              reply: verdictReply('waits_on_background_work',),
            },);

            // The reply of 2026-12-26 that cost the owner ten minutes.
            const output = await h.run({
              background_tasks: [],
              last_assistant_message: 'While the last run goes through (about three minutes), here is where things stand. When the run has passed, I will commit.',
            },);

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('no background task is running',);
            expect(output.reason,).toContain('it may have failed to start',);
            const [record,] = await records(h.logPath,);
            expect(String(record?.detail,),).toContain('peer session is not mentioned',);
          },
        },),
        it({
          name: 'releases a background wait that names the peer by its name',
          fn: async () => {
            const h = await harness({
              lines: [...OPEN, PEER_MESSAGE,],
              reply: verdictReply('waits_on_background_work',),
            },);

            const output = await h.run({
              background_tasks: [],
              last_assistant_message: 'I wait for `Synthetic DeepSeek 1214, Neuralwatt flex 10` to finish its part.',
            },);

            expect(output.decision,).toBeUndefined();
          },
        },),
        it({
          name: 'does not count a peer message queued before the last human turn',
          fn: async () => {
            const h = await harness({
              lines: [PEER_MESSAGE, HUMAN, TOOL,],
              reply: verdictReply('waits_on_background_work',),
            },);

            expect((await h.run({ background_tasks: [], },)).decision,).toBe('block',);
          },
        },),
        it({
          name: 'does not count assistant prose quoting either evidence shape',
          fn: async () => {
            const quoted = JSON.stringify({
              type: 'assistant',
              message: {
                content: [{
                  type: 'text',
                  text: `${listAgentsResult({ id: 'repl_quoted', status: 'busy', },)}\n`
                    + '<cross-session-message from="a">\nfinished\n</cross-session-message>',
                },],
              },
            },);
            const h = await harness({
              lines: [...OPEN, quoted,],
              reply: verdictReply('waits_on_background_work',),
            },);

            expect((await h.run({ background_tasks: [], },)).decision,).toBe('block',);
          },
        },),
        it({
          name: 'keeps a busy peer listing across read boundaries',
          fn: async () => {
            const displacement = JSON.stringify({ type: 'snapshot', text: 'a'.repeat(TAIL_BYTES,), },);
            const h = await harness({
              lines: [...OPEN, ...BUSY_PEER_LISTING, displacement,],
              reply: verdictReply('waits_on_background_work',),
            },);

            expect((await h.run({
              background_tasks: [],
              last_assistant_message: 'I go on when the other session reports back.',
            },)).decision,).toBeUndefined();
          },
        },),
        it({
          name: 'blocks a background wait when the only tasks have finished',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('waits_on_background_work',), },);

            const output = await h.run({ background_tasks: [{ id: '1', type: 'subagent', status: 'completed', },], },);

            expect(output.decision,).toBe('block',);
          },
        },),
        it({
          name: 'releases a background wait while a background command is running',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('waits_on_background_work',), },);

            const output = await h.run({ background_tasks: [{ id: '1', type: 'shell', status: 'running', },], },);

            expect(output.decision,).toBeUndefined();
            expect((await records(h.logPath,))[0]?.action,).toBe('release',);
          },
        },),
        ...RELEASING_SITUATIONS.map(function releases(situation,) {
          return it({
            name: `releases ${situation}`,
            fn: async () => {
              const h = await harness({ lines: OPEN, reply: verdictReply(situation,), },);

              const output = await h.run();

              expect(output.decision,).toBeUndefined();
              expect(output.systemMessage,).toBeUndefined();
            },
          },);
        },),
        it({
          name: 'releases a verdict below the cutoff even for a blocking label',
          fn: async () => {
            const h = await harness({
              lines: OPEN,
              reply: verdictReply('announces_own_next_step', ACT_PROBABILITY - 0.1,),
            },);

            expect((await h.run()).decision,).toBeUndefined();
          },
        },),
        it({
          name: 'blocks at exactly the cutoff',
          fn: async () => {
            const h = await harness({
              lines: OPEN,
              reply: verdictReply('announces_own_next_step', ACT_PROBABILITY,),
            },);

            expect((await h.run()).decision,).toBe('block',);
          },
        },),
        it({
          name: 'leads every block reason with the marker the depth guard counts',
          fn: async () => {
            const reasons = await Promise.all(
              BLOCKING_SITUATIONS.map(async function reasonFor(situation,) {
                const h = await harness({ lines: OPEN, reply: verdictReply(situation,), },);

                return (await h.run({ background_tasks: [], },)).reason;
              },),
            );

            expect(reasons.every((reason,) => reason?.includes(CONTINUATION_MARKER,) === true),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: 'request',
      children: [
        it({
          name: 'sends the final message and never the credential',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('work_closed',), },);

            await h.run({ last_assistant_message: 'All done, tests pass.', },);

            expect((JSON.parse(h.requests[0] ?? '',) as { input: string }).input,).toBe('All done, tests pass.',);
            expect(h.requests[0],).not.toContain(KEY,);
          },
        },),
        it({
          name: 'asks even inside a blocked chain, where the quality detectors are suppressed',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('announces_own_next_step',), },);

            await h.run({ stop_hook_active: true, },);

            expect(h.requests,).toHaveLength(1,);
          },
        },),
      ],
    },),
    describe({
      name: 'skips Jev without spending a request',
      children: [
        it({
          name: 'when a subagent is running, releasing even a blocking verdict and logging the skip',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('announces_own_next_step',), },);

            const output = await h.run({
              background_tasks: [{ id: '1', type: 'subagent', status: 'running', },],
            },);

            expect(output.decision,).toBeUndefined();
            expect(h.requests,).toHaveLength(0,);
            const [record,] = await records(h.logPath,);
            expect(record?.outcome,).toBe('skipped',);
            expect(record?.action,).toBe('release',);
            expect(record?.detail,).toBe('a subagent is running',);
          },
        },),
        it({
          name: 'when a finished task\'s notification is queued, though the task list is already empty',
          fn: async () => {
            const h = await harness({
              lines: [...OPEN, TOOL_RESULT, ENQUEUE,],
              reply: verdictReply('waits_on_background_work',),
            },);

            const output = await h.run({ background_tasks: [], },);

            expect(output.decision,).toBeUndefined();
            expect(h.requests,).toHaveLength(0,);
            const [record,] = await records(h.logPath,);
            expect(record?.outcome,).toBe('skipped',);
            expect(record?.action,).toBe('release',);
            expect(record?.detail,).toBe('a task notification is queued',);
          },
        },),
        it({
          name: 'keeps pending notifications across read boundaries and still observes a later result',
          fn: async () => {
            const displacement = JSON.stringify({ type: 'snapshot', text: 'a'.repeat(TAIL_BYTES,), },);
            const counts = await Promise.all([
              [...OPEN, ENQUEUE, displacement,],
              [...OPEN, ENQUEUE, TOOL_RESULT, displacement,],
              [...OPEN, ENQUEUE, REMOVE, displacement,],
            ].map(async function askedFor(lines,) {
              const h = await harness({ lines, reply: verdictReply('announces_own_next_step',), },);
              await h.run({ background_tasks: [], },);
              return h.requests.length;
            },),);
            expect(counts,).toStrictEqual([0, 1, 1,],);
          },
        },),
        it({
          name: 'not when the queued notification was already delivered or a later tool result outdates it',
          fn: async () => {
            const counts = await Promise.all([
              [...OPEN, TOOL_RESULT, ENQUEUE, REMOVE,],
              [...OPEN, ENQUEUE, TOOL_RESULT,],
            ].map(async function askedFor(lines,) {
              const h = await harness({ lines, reply: verdictReply('announces_own_next_step',), },);

              await h.run({ background_tasks: [], },);
              return h.requests.length;
            },),);

            expect(counts,).toStrictEqual([1, 1,],);
          },
        },),
        it({
          name: 'in plan mode, where the agent cannot perform what it announces, and logs the skip',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('announces_own_next_step',), },);

            const output = await h.run({ permission_mode: 'plan', },);

            expect(output.decision,).toBeUndefined();
            expect(h.requests,).toHaveLength(0,);
            const [record,] = await records(h.logPath,);
            expect(record?.outcome,).toBe('skipped',);
            expect(record?.detail,).toContain('plan mode',);
            expect(record?.permissionMode,).toBe('plan',);
          },
        },),
        it({
          name: 'when a subagent is running, still giving a trailing question its own reason',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('work_closed',), },);

            const output = await h.run({
              stop_hook_active: false,
              last_assistant_message: 'Which package should I migrate first?',
              background_tasks: [{ id: '1', type: 'subagent', status: 'running', },],
            },);

            expect(output.reason,).toContain('AskUserQuestion',);
            expect(h.requests,).toHaveLength(0,);
          },
        },),
        it({
          name: 'not when only a command, a monitor, or a finished subagent is in the task list',
          fn: async () => {
            const lists = [
              [{ id: '1', type: 'shell', status: 'running', },],
              [{ id: '1', type: 'monitor', status: 'running', },],
              [{ id: '1', type: 'subagent', status: 'completed', },],
            ];
            const counts = await Promise.all(lists.map(async function askedFor(list,) {
              const h = await harness({ lines: OPEN, reply: verdictReply('work_closed',), },);
              await h.run({ background_tasks: list, },);
              return h.requests.length;
            },),);

            expect(counts,).toEqual([1, 1, 1,],);
          },
        },),
        it({
          name: 'when forced continuation is not opted in',
          fn: async () => {
            const h = await harness({
              lines: OPEN,
              reply: verdictReply('announces_own_next_step',),
              env: { MONOCHROMATIC_STOP_AUTO_CONTINUE: 'off', },
            },);

            expect(await h.run(),).toEqual({},);
            expect(h.requests,).toHaveLength(0,);
          },
        },),
        it({
          name: 'when the model switch is off, using the state-based block',
          fn: async () => {
            const h = await harness({
              lines: OPEN,
              reply: verdictReply('work_closed',),
              env: { MONOCHROMATIC_STOP_LUNA: 'off', },
            },);

            const output = await h.run();

            expect(output.decision,).toBe('block',);
            expect(output.systemMessage,).toBeUndefined();
            expect(h.requests,).toHaveLength(0,);
          },
        },),
        it({
          name: 'when the depth limit is reached',
          fn: async () => {
            const chain = [HUMAN, ...Array.from({ length: 3, },).flatMap(() => [TOOL, BLOCK,]), TOOL,];
            const h = await harness({
              lines: chain,
              reply: verdictReply('announces_own_next_step',),
              env: { MONOCHROMATIC_STOP_AUTO_CONTINUE_MAX: '3', },
            },);

            expect((await h.run()).decision,).toBeUndefined();
            expect(h.requests,).toHaveLength(0,);
          },
        },),
        it({
          name: 'when the last forced continuation issued no tool call',
          fn: async () => {
            const h = await harness({ lines: [HUMAN, TOOL, BLOCK, TEXT,], reply: verdictReply('announces_own_next_step',), },);

            expect((await h.run()).decision,).toBeUndefined();
            expect(h.requests,).toHaveLength(0,);
          },
        },),
        it({
          name: 'when a trailing question already owns the stop',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('work_closed',), },);

            const output = await h.run({ stop_hook_active: false, last_assistant_message: 'Which package should I migrate first?', },);

            expect(output.reason,).toContain('AskUserQuestion',);
            expect(h.requests,).toHaveLength(0,);
          },
        },),
        it({
          name: 'when there is no message to read',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('work_closed',), },);

            expect((await h.run({ last_assistant_message: '   ', },)).decision,).toBeUndefined();
            expect(h.requests,).toHaveLength(0,);
          },
        },),
      ],
    },),
    describe({
      name: 'falls back to the state-based rules and says so',
      children: [
        it({
          name: 'warns without forcing untracked work when the gateway is unreachable',
          fn: async () => {
            const h = await harness({ lines: OPEN, },);

            const output = await h.run();

            expect(output.decision,).toBeUndefined();
            expect(output.systemMessage,).toContain('Jev stop check failed',);
            const [record,] = await records(h.logPath,);
            expect(record?.action,).toBe('release',);
          },
        },),
        it({
          name: 'still forces a pass for a pending task when the gateway is unreachable',
          fn: async () => {
            const pending = JSON.stringify({ type: 'user', toolUseResult: { task: { id: 'lint', }, }, },);
            const h = await harness({ lines: [...OPEN, pending,], },);
            const output = await h.run();

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('Resume the next item now',);
            expect(output.systemMessage,).toContain('Jev stop check failed',);
          },
        },),
        it({
          name: 'keeps the background-task release in the fallback',
          fn: async () => {
            const h = await harness({ lines: OPEN, },);

            const output = await h.run({ background_tasks: [{ id: '1', type: 'shell', status: 'running', },], },);

            expect(output.decision,).toBeUndefined();
            expect(output.systemMessage,).toContain('Jev stop check failed',);
          },
        },),
        it({
          name: 'identifies the allowed model to check after a Gateway refusal without echoing its body',
          fn: async () => {
            const reply = new Response('Private rule identifier', { status: 403, },);
            const h = await harness({ lines: OPEN, reply, },);
            const output = await h.run();

            expect(output.decision,).toBeUndefined();
            expect(output.systemMessage,).toContain('HTTP 403',);
            expect(output.systemMessage,).toContain(SERVED_MODEL,);
            expect(output.systemMessage,).not.toContain('Private rule identifier',);
            expect(h.requests,).toHaveLength(1,);
          },
        },),
        it({
          name: 'reports an unexpected serving model without accepting a block or retrying the call',
          fn: async () => {
            const response = gatewayBody({ situation: 'announces_own_next_step', probability: 1, },);
            const reply = new Response(response.replace(SERVED_MODEL, 'typesafe/other',),);
            const h = await harness({ lines: OPEN, reply, },);
            const output = await h.run();

            expect(output.decision,).toBeUndefined();
            expect(output.systemMessage,).toContain(SERVED_MODEL,);
            expect(h.requests,).toHaveLength(1,);
            const [record,] = await records(h.logPath,);

            expect(record?.outcome,).toBe('fallback',);
            expect(record?.model,).toBeUndefined();
          },
        },),
        it({
          name: 'warns on a non-200 status',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: new Response('busy', { status: 503, },), },);

            expect((await h.run()).systemMessage,).toContain('503',);
          },
        },),
        it({
          name: 'warns on a response that breaks the contract',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: new Response('{}',), },);

            const output = await h.run();

            expect(output.decision,).toBeUndefined();
            expect(output.systemMessage,).toContain('Jev stop check failed',);
          },
        },),
        it({
          name: 'records missing credentials and posts one notice, without an inline warning or a blind retry',
          fn: async () => {
            const h = await harness({
              lines: OPEN,
              reply: verdictReply('work_closed',),
              readKey: async () => { throw new GatewayKeyMissingError('STOP_REMINDER_LLMGATEWAY_API_KEY is unavailable',); },
            },);

            const output = await h.run();

            expect(output.systemMessage,).toBeUndefined();
            expect(output.decision,).toBeUndefined();
            const [record,] = await records(h.logPath,);
            expect(String(record?.detail,),).toContain('STOP_REMINDER_LLMGATEWAY_API_KEY',);
            expect(h.requests,).toHaveLength(0,);
            expect(h.notices.map(function channelName(notice,) {
              return notice.channel?.name;
            },),).toEqual(['monochromatic-stop-check-needs-a-key',],);
          },
        },),
      ],
    },),
    describe({
      name: 'verdict log',
      children: [
        it({
          name: 'records the label, probabilities, task summary, depth, and message tail',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('waits_on_user', 0.8,), },);

            await h.run({
              last_assistant_message: 'Needs your approval.',
              session_crons: [{ id: 'cron-1', },],
              background_tasks: [{ id: '1', type: 'shell', status: 'running', command: 'secret-command', },],
            },);

            const [record,] = await records(h.logPath,);
            expect(record?.outcome,).toBe('jev',);
            expect(record?.model,).toBe('typesafe/jev-1.14.0',);
            expect(record?.situation,).toBe('waits_on_user',);
            expect(record?.action,).toBe('block',);
            expect(record?.depth,).toBe(0,);
            expect(record?.message,).toBe('Needs your approval.',);
            expect(record?.sessionId,).toBe('test-session',);
            expect(record?.permissionMode,).toBe('default',);
            expect(record?.sessionCrons,).toBe(1,);
            expect(record?.backgroundTasks,).toEqual([{ type: 'shell', status: 'running', },],);
            expect(JSON.stringify(record,),).not.toContain('secret-command',);
            expect(record?.probabilities,).toMatchObject({ waits_on_user: 0.8, },);
          },
        },),
        it({
          name: 'records a fallback with its cause',
          fn: async () => {
            const h = await harness({ lines: OPEN, },);

            await h.run();

            const [record,] = await records(h.logPath,);
            expect(record?.outcome,).toBe('fallback',);
            expect(String(record?.detail,),).toContain('offline',);
          },
        },),
        it({
          name: 'keeps only the end of a long message',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('work_closed',), },);

            await h.run({ last_assistant_message: `${'x'.repeat(2_000,)}END`, },);

            const [record,] = await records(h.logPath,);
            expect(String(record?.message,),).toHaveLength(MESSAGE_TAIL_CHARS,);
            expect(String(record?.message,).endsWith('END',),).toBe(true,);
          },
        },),
        it({
          name: 'does not change the decision when the log cannot be written',
          fn: async () => {
            const h = await harness({
              lines: OPEN,
              reply: verdictReply('announces_own_next_step',),
              env: { MONOCHROMATIC_STOP_VERDICT_LOG: join(SCRATCH, 'transcript-1.jsonl', 'impossible', 'log.jsonl',), },
            },);

            expect((await h.run()).decision,).toBe('block',);
          },
        },),
        it({
          name: 'records whether the hook had already blocked this turn',
          fn: async () => {
            const repeated = await harness({ lines: OPEN, reply: verdictReply('work_closed',), },);
            const first = await harness({ lines: OPEN, reply: verdictReply('work_closed',), },);

            await repeated.run({ stop_hook_active: true, },);
            await first.run({ stop_hook_active: false, },);

            expect((await records(repeated.logPath,))[0]?.stopHookActive,).toBe(true,);
            expect((await records(first.logPath,))[0]?.stopHookActive,).toBe(false,);
          },
        },),
      ],
    },),
    it({
      name: 'logs the supporting votes and releases a completed report about a quoted wait',
      fn: async () => {
        const selected = { status_source: 'artifact', surrounding_report: 'delivered', } as const;
        const reply = new Response(gatewayBody({ situation: 'waits_on_background_work', probability: 1, selected, },),);
        const h = await harness({ lines: OPEN, reply, },);
        const output = await h.run({ last_assistant_message: 'The snapshot says “Worker running”. Both copies match.', },);
        const [record,] = await records(h.logPath,);

        expect(output.decision,).toBeUndefined();
        expect(record?.evidence,).toEqual({
          status_source: { choice: selected.status_source, probability: 1, },
          surrounding_report: { choice: selected.surrounding_report, probability: 1, },
        },);
        expect(record?.action,).toBe('release',);
        expect(h.requests,).toHaveLength(1,);
      },
    },),
    describe({
      name: 'wording of work reminders',
      children: ([
        ['announces_own_next_step', 0.91, 'leaves_open_work', ACT_PROBABILITY, 'Do them now',],
        ['leaves_open_work', 0.91, 'announces_own_next_step', 0.99, 'Resume the next item now',],
        ['announces_own_next_step', 0.91, 'leaves_open_work', 0.52, 'Resume the next item now',],
        ['waits_on_user', 0.9, 'leaves_open_work', 1, 'AskUserQuestion',],
        ['work_closed', 0.95, 'announces_own_next_step', 1, '',],
        ['pauses_for_handoff', 0.95, 'leaves_open_work', 1, '',],
        ['announces_own_next_step', 0.33, 'announces_own_next_step', 1, '',],
      ] as const).map(([situation, probability, choice, support, expected,],) => it({
        name: `${situation} at ${String(probability,)} with wording ${choice} at ${String(support,)}`,
        fn: async () => {
          const wording = { type: 'choice', name: 'ownership', choice,
            probabilities: ['announces_own_next_step', 'leaves_open_work',].map(value =>
              ({ value, probability: value === choice ? support : 1 - support, })), };
          const reply = new Response(gatewayBody({ situation, probability, wording, },),);
          const h = await harness({ lines: OPEN, reply, },);
          const output = await h.run();
          const [record,] = await records(h.logPath,);

          expect(record?.situation,).toBe(situation,);
          expect(record?.ownership,).toEqual({ choice, probability: support, },);
          expect(h.requests,).toHaveLength(1,);
          if (expected === '') {
            expect(output.decision,).toBeUndefined();
            return;
          }
          expect(output.decision,).toBe('block',);
          expect(output.reason,).toContain(expected,);
        },
      },)),
    },),
    describe({
      name: 'split verdicts',
      children: [
        it({
          name: 'blocks a verdict split between blocking labels that together reach 0.9, with the largest label\'s reason',
          fn: async () => {
            const h = await harness({
              lines: OPEN,
              reply: distributionReply({
                announces_own_next_step: 0.04,
                leaves_open_work: 0.37,
                waits_on_background_work: 0.02,
                waits_on_user: 0.54,
                pauses_for_handoff: 0.02,
                work_closed: 0.01,
              },),
            },);

            const output = await h.run({ last_assistant_message: 'I haven\'t started on that.', },);

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('AskUserQuestion',);
            const [record,] = await records(h.logPath,);
            expect(record?.action,).toBe('block',);
            expect(String(record?.detail,),).toContain('blocking labels together 0.95',);
            expect(String(record?.detail,),).toContain('largest waits_on_user',);
          },
        },),
        it({
          name: 'uses the open-work reason when that label is the largest of the split',
          fn: async () => {
            const h = await harness({
              lines: OPEN,
              reply: distributionReply({
                announces_own_next_step: 0.02,
                leaves_open_work: 0.5,
                waits_on_background_work: 0.03,
                waits_on_user: 0.4,
                pauses_for_handoff: 0.03,
                work_closed: 0.02,
              },),
            },);

            const output = await h.run();

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('Do them now',);
          },
        },),
        it({
          name: 'releases a split verdict whose blocking labels reach only 0.85',
          fn: async () => {
            const h = await harness({
              lines: OPEN,
              reply: distributionReply({
                announces_own_next_step: 0.05,
                leaves_open_work: 0.3,
                waits_on_background_work: 0.05,
                waits_on_user: 0.5,
                pauses_for_handoff: 0.05,
                work_closed: 0.05,
              },),
            },);

            const output = await h.run();

            expect(output.decision,).toBeUndefined();
          },
        },),
        it({
          name: 'counts the combined level in whole percent, so three labels at 0.3 reach 0.9',
          fn: async () => {
            const h = await harness({
              lines: OPEN,
              reply: distributionReply({
                announces_own_next_step: 0.3,
                leaves_open_work: 0.3,
                waits_on_background_work: 0.05,
                waits_on_user: 0.3,
                pauses_for_handoff: 0.03,
                work_closed: 0.02,
              },),
            },);

            expect((await h.run()).decision,).toBe('block',);
          },
        },),
        it({
          name: 'does not count a label that releases toward the combined level',
          fn: async () => {
            const h = await harness({
              lines: OPEN,
              reply: distributionReply({
                announces_own_next_step: 0.02,
                leaves_open_work: 0.2,
                waits_on_background_work: 0.03,
                waits_on_user: 0.2,
                pauses_for_handoff: 0,
                work_closed: 0.55,
              },),
            },);

            expect((await h.run()).decision,).toBeUndefined();
          },
        },),
      ],
    },),
    describe({
      name: 'wording checks inside a chain',
      children: [
        it({
          name: 'blocks a trailing question the first time without asking Jev',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('work_closed',), },);

            const output = await h.run({ stop_hook_active: true, last_assistant_message: 'Done. Do you want me to?', },);

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('ends with a question to the user',);
            expect(h.requests,).toHaveLength(0,);
          },
        },),
        it({
          name: 'asks Jev once that question was already raised in this turn',
          fn: async () => {
            const h = await harness({
              lines: [HUMAN, questionFeedback('Do you want me to?',), TOOL,],
              reply: verdictReply('work_closed',),
            },);

            const output = await h.run({ stop_hook_active: true, last_assistant_message: 'Done. Do you want me to?', },);

            expect(output.decision,).toBeUndefined();
            expect(h.requests,).toHaveLength(1,);
          },
        },),
        it({
          name: 'adds the hedge reminder to a Jev release',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('work_closed',), },);

            const output = await h.run({ stop_hook_active: true, last_assistant_message: 'It is probably done.', },);

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('uncertain language',);
            expect(h.requests,).toHaveLength(1,);
          },
        },),
      ],
    },),
    describe({
      name: 'turn history',
      children: [
        it({
          name: 'sends the earlier stops of the turn on a repeated stop while a task runs',
          fn: async () => {
            const h = await harness({ lines: HISTORY, reply: verdictReply('work_closed',), },);

            await h.run({
              stop_hook_active: true,
              last_assistant_message: 'Final words.',
              background_tasks: [{ id: '1', type: 'shell', status: 'running', },],
            },);

            const { input, } = JSON.parse(h.requests[0] ?? '{}',) as { input: string };
            expect(input,).toContain('[stop 1] earlier stop words',);
            expect(input.endsWith('Final message:\nFinal words.',),).toBe(true,);
          },
        },),
        it({
          name: 'sends the final message alone on a repeated stop when no task runs',
          fn: async () => {
            const h = await harness({ lines: HISTORY, reply: verdictReply('work_closed',), },);

            await h.run({ stop_hook_active: true, last_assistant_message: 'Final words.', },);

            const { input, } = JSON.parse(h.requests[0] ?? '{}',) as { input: string };
            expect(input,).toBe('Final words.',);
          },
        },),
        it({
          name: 'sends the final message alone on a repeated stop when only a finished task is listed',
          fn: async () => {
            const h = await harness({ lines: HISTORY, reply: verdictReply('work_closed',), },);

            await h.run({
              stop_hook_active: true,
              last_assistant_message: 'Final words.',
              background_tasks: [{ id: '1', type: 'shell', status: 'completed', },],
            },);

            const { input, } = JSON.parse(h.requests[0] ?? '{}',) as { input: string };
            expect(input,).toBe('Final words.',);
          },
        },),
        it({
          name: 'sends the final message alone on a first stop even while a task runs',
          fn: async () => {
            const h = await harness({ lines: HISTORY, reply: verdictReply('work_closed',), },);

            await h.run({
              stop_hook_active: false,
              last_assistant_message: 'Final words.',
              background_tasks: [{ id: '1', type: 'shell', status: 'running', },],
            },);

            const { input, } = JSON.parse(h.requests[0] ?? '{}',) as { input: string };
            expect(input,).toBe('Final words.',);
          },
        },),
        it({
          name: 'sends the final message alone on a repeated stop that follows no earlier stop',
          fn: async () => {
            const h = await harness({ lines: OPEN, reply: verdictReply('work_closed',), },);

            await h.run({
              stop_hook_active: true,
              last_assistant_message: 'Final words.',
              background_tasks: [{ id: '1', type: 'shell', status: 'running', },],
            },);

            const { input, } = JSON.parse(h.requests[0] ?? '{}',) as { input: string };
            expect(input,).toBe('Final words.',);
          },
        },),
      ],
    },),
    describe({
      name: 'open question tool',
      children: [
        it({
          name: 'releases a wait on the user while a Code Mode script still shows the question',
          fn: async () => {
            const h = await harness({ lines: [...OPEN, ...QUESTION_ASKED,], reply: verdictReply('waits_on_user',), },);

            const output = await h.run({ stop_hook_active: false, background_tasks: CODE_RUNNING, },);

            expect(output.decision,).toBe(undefined,);
            const [record,] = await records(h.logPath,);
            expect(record?.action,).toBe('release',);
            expect(record?.questionToolOpen,).toBe(true,);
            expect(String(record?.detail,),).toContain('question tool already asked',);
          },
        },),
        it({
          name: 'releases a wait on the user once the limit of the script that asked closed the question',
          fn: async () => {
            const h = await harness({
              lines: [...OPEN, ...QUESTION_ASKED, QUESTION_TIMED_OUT,],
              reply: verdictReply('waits_on_user',),
            },);

            const output = await h.run({ stop_hook_active: false, background_tasks: [], },);

            expect(output.decision,).toBe(undefined,);
            const [record,] = await records(h.logPath,);
            expect(record?.action,).toBe('release',);
            expect(record?.questionToolOpen,).toBe(false,);
            expect(record?.questionClosedUnanswered,).toBe(true,);
            expect(String(record?.detail,),).toContain('question tool already asked',);
          },
        },),
        it({
          name: 'blocks a wait on the user once the user typed a turn after the limit closed the question',
          fn: async () => {
            const h = await harness({
              lines: [...QUESTION_ASKED, QUESTION_TIMED_OUT, ...OPEN,],
              reply: verdictReply('waits_on_user',),
            },);

            const output = await h.run({ stop_hook_active: false, background_tasks: [], },);

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('AskUserQuestion',);
            const [record,] = await records(h.logPath,);
            expect(record?.questionClosedUnanswered,).toBe(false,);
          },
        },),
        it({
          name: 'blocks a wait on the user once the script that asked has ended',
          fn: async () => {
            const h = await harness({
              lines: [...OPEN, ...QUESTION_ASKED, QUESTION_SCRIPT_ENDED,],
              reply: verdictReply('waits_on_user',),
            },);

            const output = await h.run({ stop_hook_active: false, background_tasks: CODE_RUNNING, },);

            expect(output.decision,).toBe('block',);
            expect(output.reason,).toContain('AskUserQuestion',);
            const [record,] = await records(h.logPath,);
            expect(record?.questionToolOpen,).toBe(false,);
          },
        },),
        it({
          name: 'releases a split verdict that reaches the blocking mass only with the wait on the user',
          fn: async () => {
            const h = await harness({
              lines: [...OPEN, ...QUESTION_ASKED,],
              reply: distributionReply({
                announces_own_next_step: 0.04,
                leaves_open_work: 0.37,
                waits_on_background_work: 0.02,
                waits_on_user: 0.54,
                pauses_for_handoff: 0.02,
                work_closed: 0.01,
              },),
            },);

            const output = await h.run({ stop_hook_active: false, background_tasks: CODE_RUNNING, },);

            expect(output.decision,).toBe(undefined,);
            const [record,] = await records(h.logPath,);
            expect(record?.action,).toBe('release',);
          },
        },),
        it({
          name: 'still blocks an announced next step while a question tool call is open',
          fn: async () => {
            const h = await harness({ lines: [...OPEN, ...QUESTION_ASKED,], reply: verdictReply('announces_own_next_step',), },);

            const output = await h.run({ stop_hook_active: false, background_tasks: CODE_RUNNING, },);

            expect(output.decision,).toBe('block',);
          },
        },),
      ],
    },),
  ],
},);
