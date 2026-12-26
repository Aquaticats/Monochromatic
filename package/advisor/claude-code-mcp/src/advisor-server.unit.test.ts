/**
 Built-artifact tests for the advisor stdio MCP server.

 Every test starts `dist/final/node/index.mjs` with a disposable home and
 project folder, speaks newline-delimited JSON-RPC to it over standard streams,
 and uses a stand-in `claude` written by the test. Session files are built by
 hand from the record shapes in
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`.
 No test starts the real `claude`, reads an owner session or registers the
 server anywhere.

 @module
 */

import {
  spawn,
  type ChildProcessWithoutNullStreams,
} from 'node:child_process';
import {
  existsSync,
} from 'node:fs';
import {
  access,
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, resolve as resolvePath, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ADVISOR_REVIEWER_MARKER_VALUE,
  ADVISOR_REVIEWER_MARKER_VARIABLE,
  createAdvisorServer,
  readAdvisorLedger,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 Built server entry spawned by every test.
 */
const SERVER_BIN = resolvePath(
  import.meta.dirname,
  '../dist/final/node/index.mjs',
);

/**
 Session id passed to the server as `CLAUDE_CODE_SESSION_ID`.
 */
const SESSION_ID = 'session-advisor-fixture';

/**
 Direct tool-call id held by the fixture assistant record.
 */
const DIRECT_TOOL_USE_ID = 'toolu_advisor_fixture_direct';

/**
 Script request id starting `repl_` as probe six measured.
 */
const SCRIPT_TOOL_USE_ID = 'repl_advisor_fixture_script';

/**
 Description recorded for the subagent fixture.
 */
const SUBAGENT_DESCRIPTION = 'repair the fixture package';

/**
 Subagent tool-call id held by the subagent's own file.
 */
const SUBAGENT_TOOL_USE_ID = 'toolu_advisor_fixture_subagent';

/**
 Tool-call id holding the second concurrent call.
 */
const SECOND_CONCURRENT_TOOL_USE_ID = 'toolu_advisor_fixture_concurrent_two';

/**
 Script text hand-written to name the advisor tool.
 */
const RUNNING_SCRIPT_CODE = 'await mcp__advisor__advisor({});';

/**
 Text prompt in the direct fixture user record.
 */
const DIRECT_PROMPT = 'Direct fixture prompt for the reviewer.';

/**
 Text prompt in the subagent fixture user record.
 */
const SUBAGENT_PROMPT = 'Subagent fixture prompt for the reviewer.';

/**
 Focus question passed to the reviewer in the question test.
 */
const FOCUS_QUESTION = 'Is the fixture plan sound?';

/**
 Answer text the stand-in returns for the direct call.
 */
const DIRECT_ANSWER = 'Stand-in answer for the direct call.';

/**
 Reported model name the stand-in prints for the answering Fable fixture.
 */
const FABLE_REPORTED_MODEL = 'claude-fable-fixture';

/**
 Reported model name the stand-in prints for the answering Opus fixture.
 */
const OPUS_REPORTED_MODEL = 'claude-opus-fixture';

/**
 Context window the stand-in reports in modelUsage, copied from
 `long-conversation-review-by-fable-result.txt` line 18.
 */
const STAND_IN_CONTEXT_WINDOW = 1_000_000;

/**
 Stand-in reset time the plan-limit stand-in names in its result text.

 The measurements record withheld the real reset time because reset times the
 harness gives are unreliable; this string stands in for the withheld time so a
 test can show neither the last line nor the ledger line carries it.
 */
const PLAN_LIMIT_STAND_IN_RESET_TIME = '2026-12-21T00:00:00Z';

/**
 Token total the stand-in's answering result reports.
 */
const ANSWER_TOKENS = 100;

/**
 Token total the stand-in's failing result reports.
 */
const FAILURE_TOKENS = 6;

/**
 Token total the stand-in's size-refusal result reports.
 */
const REFUSAL_TOKENS = 15;

/**
 Input token count in each stand-in usage fixture.
 */
const USAGE_INPUT_ANSWER = 60;

/**
 Output token count in each stand-in answer usage fixture.
 */
const USAGE_OUTPUT_ANSWER = 40;

/**
 Input token count in each stand-in failure usage fixture.
 */
const USAGE_INPUT_FAILURE = 2;

/**
 Cache-creation token count in each stand-in failure usage fixture.
 */
const USAGE_CACHE_CREATION_FAILURE = 1;

/**
 Output token count in each stand-in failure usage fixture.
 */
const USAGE_OUTPUT_FAILURE = 3;

/**
 Input token count in each stand-in refusal usage fixture.
 */
const USAGE_INPUT_REFUSAL = 5;

/**
 Cache-creation token count in each stand-in refusal usage fixture.
 */
const USAGE_CACHE_CREATION_REFUSAL = 10;

/**
 Number of long-conversation messages in the cut fixture.
 */
const LONG_MESSAGE_COUNT = 60;

/**
 Characters in each long-conversation fixture message.
 */
const LONG_MESSAGE_CHARS = 250;

/**
 Character threshold above which the stand-in refuses a text as too large.
 */
const TOO_LARGE_THRESHOLD_CHARS = 6_000;

/**
 Characters per token the stand-in's prompt-too-long refusal reports.

 Stand-in boundary for the refusal's numeric fields, not a tokenizer figure.
 */
const STAND_IN_CHARS_PER_TOKEN = 4;

/**
 Share of the stand-in's reported request it calls the conversation.

 Stand-in boundary for the shape's second number; the real record's share is
 555416 of 751246.
 */
const STAND_IN_CONVERSATION_SHARE = 0.75;

/**
 Token limit the stand-in's API prompt-too-long refusal reports.

 Stand-in boundary the fixture's expected room is derived from.
 */
const STATED_LIMIT_TOKENS = 7_000;

/**
 Character threshold above which the stand-in returns the API prompt-too-long shape.

 Derived from the stated token limit and the stand-in's characters per token so
 the first full fixture text is refused and a fit to the stated room answers.
 */
const STATED_TOO_LARGE_THRESHOLD_CHARS = STATED_LIMIT_TOKENS * STAND_IN_CHARS_PER_TOKEN;

/**
 Bound on size-retry attempts for the cut fixture, derived from halving rooms.
 */
const CUT_ATTEMPT_BOUND = 8;

/**
 Delay of the slower concurrent call's answer.
 */
const SLOW_ANSWER_DELAY_MS = 300;

/**
 Bound on any test wait for a file or process event.
 */
const WAIT_LIMIT_MS = 10_000;

/**
 Poll interval while a test waits for a file or process event.
 */
const WAIT_POLL_MS = 10;

/**
 Per-request timeout for one MCP reply.
 */
const REQUEST_TIMEOUT_MS = 20_000;

/**
 Short deadline the direct server test passes to createAdvisorServer so a
 hanging stand-in reaches the deadline branch quickly.
 */
const SHORT_DEADLINE_MS = 250;

/**
 Reviewer effort value the direct-server option tests pass as the
 `createAdvisorServer` option; a stand-in input, not a measurement.
 */
const TEST_REVIEWER_EFFORT = 'xhigh';

/**
 Deadline the direct-server option tests pass to createAdvisorServer so an
 ordinary stand-in answer finishes well inside it.
 */
const DIRECT_CALL_DEADLINE_MS = 30_000;

/**
 Sentinel returned when a recorded invocation carries no `--effort` argument.
 */
const NO_EFFORT_ARGUMENT: unique symbol = Symbol('advisor-test/no-effort-argument',);

/**
 MCP protocol revision the server implements.
 */
const PROTOCOL_VERSION = '2026-07-28';

/**
 MCP protocol version metadata key.
 */
const META_PROTOCOL_VERSION = 'io.modelcontextprotocol/protocolVersion';

/**
 Tool-call metadata key naming the calling tool call.
 */
const META_TOOL_USE_ID = 'claudecode/toolUseId';

//endregion Constants

//region Stand-in executable

/**
 Source of the test's stand-in `claude` executable.

 The stand-in records each invocation, reads its behavior from
 `standin-config.json` beside itself, and prints one JSON result. It is a
 test stand-in, not a capture of the real program.
 */
const STAND_IN_SOURCE = `#!/usr/bin/env node
const { appendFileSync, readFileSync } = require('node:fs');
const { join } = require('node:path');

const directory = __dirname;
const args = process.argv.slice(2);
const input = readFileSync(0, 'utf8');
const environment = {};
for (const [name, value] of Object.entries(process.env)) {
  if (value !== undefined) environment[name] = value;
}
const modelIndex = args.indexOf('--model');
const model = modelIndex >= 0 ? args[modelIndex + 1] : '';
const record = {
  args,
  env: environment,
  stdin: input,
  cwd: process.cwd(),
  pid: process.pid,
  startedAt: Date.now(),
};
appendFileSync(join(directory, 'invocations.jsonl'), JSON.stringify(record) + '\\n');

const config = JSON.parse(readFileSync(join(directory, 'standin-config.json'), 'utf8'));
function usageOf(counts) {
  if (!counts) return undefined;
  return {
    input_tokens: counts.input,
    cache_creation_input_tokens: counts.cacheCreation || 0,
    cache_read_input_tokens: 0,
    output_tokens: counts.output,
  };
}
function successResult(answer, reportedModel, contextWindow, usage) {
  const entry = { inputTokens: 1, outputTokens: 1 };
  if (contextWindow !== undefined) entry.contextWindow = contextWindow;
  return {
    type: 'result',
    subtype: 'success',
    is_error: false,
    result: answer,
    terminal_reason: 'completed',
    modelUsage: { [reportedModel]: entry },
    usage: usageOf(usage),
  };
}
function refusalResult(usage) {
  return {
    type: 'result',
    subtype: 'success',
    is_error: true,
    result: 'Prompt is too long',
    terminal_reason: 'blocking_limit',
    modelUsage: {},
    usage: usageOf(usage),
  };
}
function failureResult(reason, usage) {
  return {
    type: 'result',
    subtype: 'success',
    is_error: true,
    result: reason,
    terminal_reason: 'api_error',
    api_error: 'other',
    modelUsage: {},
    usage: usageOf(usage),
  };
}
function planLimitResult(model, usage) {
  return {
    type: 'result',
    subtype: 'success',
    is_error: true,
    terminal_reason: 'api_error',
    api_error: 'usage_limit_reached',
    api_error_status: 429,
    api_error_type: 'rate_limit_error',
    total_cost_usd: 0,
    result: "You've hit your " + model + " limit · resets ${PLAN_LIMIT_STAND_IN_RESET_TIME}. Switch to another model, or manage usage credits at https://claude.ai/settings/usage?from=cc_cli_limit_message, to continue.",
    modelUsage: {},
    usage: usageOf(usage),
  };
}
const STAND_IN_CHARS_PER_TOKEN = ${String(STAND_IN_CHARS_PER_TOKEN)};
const STAND_IN_CONVERSATION_SHARE = ${String(STAND_IN_CONVERSATION_SHARE)};
function promptTooLongResult(text, limitTokens, usage) {
  const conversationTokens = Math.ceil(text.length / STAND_IN_CHARS_PER_TOKEN);
  const requestTokens = Math.ceil(conversationTokens / STAND_IN_CONVERSATION_SHARE);
  return {
    is_error: true,
    subtype: 'success',
    terminal_reason: 'prompt_too_long',
    api_error_status: 400,
    api_error_type: 'invalid_request_error',
    stop_reason: 'stop_sequence',
    result: 'Prompt is too long · the request is ~' + requestTokens +
      ' tokens (limit ' + limitTokens + ') but this conversation is only ~' +
      conversationTokens +
      ' tokens — the rest is system prompt, tool definitions, and attachment content. A single-exchange conversation cannot be compacted; reduce attached files/tools or start with less context.',
    cost: 0,
    usage: usageOf(usage),
  };
}
function chooseBehavior(base, text) {
  if (Array.isArray(base.markerAnswers)) {
    for (const candidate of base.markerAnswers) {
      if (text.includes(candidate.marker)) return Object.assign({}, base, candidate);
    }
  }
  return base;
}
const baseBehavior = (config.models && config.models[model]) || config.default ||
  { kind: 'fail', reason: 'no stand-in behavior configured' };
const behavior = chooseBehavior(baseBehavior, input);

if (behavior.kind === 'hang') {
  setInterval(function () {}, 1000);
} else {
  const run = function () {
    let result;
    if (behavior.kind === 'tooLarge') {
      if (input.length > behavior.maxChars) {
        result = refusalResult(behavior.refusalUsage);
      } else {
        result = successResult(
          behavior.answer,
          behavior.reportedModel,
          behavior.contextWindow,
          behavior.answerUsage,
        );
      }
    } else if (behavior.kind === 'tooLargePromptTooLong') {
      if (input.length > behavior.maxChars) {
        result = promptTooLongResult(input, behavior.limitTokens, behavior.refusalUsage);
      } else {
        result = successResult(
          behavior.answer,
          behavior.reportedModel,
          behavior.contextWindow,
          behavior.answerUsage,
        );
      }
    } else if (behavior.kind === 'answer') {
      result = successResult(
        behavior.answer,
        behavior.reportedModel,
        behavior.contextWindow,
        behavior.usage,
      );
    } else if (behavior.kind === 'fail') {
      result = failureResult(behavior.reason, behavior.usage);
    } else if (behavior.kind === 'planLimit') {
      result = planLimitResult(model, behavior.usage);
    } else {
      throw new Error('unknown stand-in behavior');
    }
    process.stdout.write(JSON.stringify(result));
    process.exitCode = behavior.exitCode === undefined ? 0 : behavior.exitCode;
  };
  const delayMs = behavior.delayMs || 0;
  if (delayMs > 0) setTimeout(run, delayMs); else run();
}
`;

//endregion Stand-in executable

//region Types

/**
 Behavior of one model attempt the stand-in answers.
 */
type StandInBehavior = Readonly<{
  readonly kind: 'answer' | 'fail' | 'planLimit' | 'tooLarge' | 'tooLargePromptTooLong' | 'hang';
  readonly answer?: string;
  readonly reportedModel?: string;
  readonly contextWindow?: number;
  readonly reason?: string;
  readonly maxChars?: number;
  readonly limitTokens?: number;
  readonly delayMs?: number;
  readonly exitCode?: number;
  readonly usage?: Readonly<{ readonly input: number; readonly cacheCreation?: number; readonly output: number; }>;
  readonly refusalUsage?: Readonly<{ readonly input: number; readonly cacheCreation?: number; readonly output: number; }>;
  readonly answerUsage?: Readonly<{ readonly input: number; readonly cacheCreation?: number; readonly output: number; }>;
  readonly markerAnswers?: readonly Readonly<{
    readonly marker: string;
    readonly answer?: string;
    readonly reportedModel?: string;
    readonly contextWindow?: number;
    readonly delayMs?: number;
    readonly usage?: Readonly<{ readonly input: number; readonly cacheCreation?: number; readonly output: number; }>;
  }>[];
}>;

/**
 Configuration file the stand-in reads.
 */
type StandInConfig = Readonly<{
  readonly models?: Readonly<Record<string, StandInBehavior>>;
  readonly default?: StandInBehavior;
}>;

/**
 One recorded stand-in invocation.
 */
type StandInInvocation = Readonly<{
  readonly args: readonly string[];
  readonly env: Readonly<Record<string, string>>;
  readonly stdin: string;
  readonly cwd: string;
  readonly pid: number;
  readonly startedAt: number;
}>;

/**
 One fixture with disposable home, project folder and stand-in executable.
 */
type AdvisorFixture = Readonly<{
  readonly root: string;
  readonly home: string;
  readonly project: string;
  readonly binFolder: string;
  readonly standInPath: string;
  readonly configure: (config: StandInConfig,) => Promise<void>;
  readonly invocations: () => Promise<readonly StandInInvocation[]>;
  readonly ledgerPath: string;
}>;

/**
 One MCP response received over the spawned server's standard output.
 */
type McpResponse = Readonly<{
  readonly id?: number | string;
  readonly result?: Readonly<{
    readonly content?: readonly Readonly<{ readonly type: string; readonly text?: string; }>[];
    readonly isError?: boolean;
    readonly tools?: readonly Readonly<Record<string, unknown>>[];
    readonly instructions?: string;
  }>;
  readonly error?: Readonly<Record<string, unknown>>;
}>;

/**
 Running built server process and its JSON-RPC client.
 */
type AdvisorServerProcess = Readonly<{
  readonly request: (options: {
    readonly id: number | string;
    readonly method: string;
    readonly params?: Readonly<Record<string, unknown>>;
  },) => Promise<McpResponse>;
  readonly send: (message: Readonly<Record<string, unknown>>,) => void;
  readonly responseOrder: string[];
  readonly stdoutErrors: string[];
  readonly stderr: () => string;
  readonly close: () => Promise<void>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}>;

//endregion Types

//region Fixture helpers

/**
 Turn a project folder into the session folder slug Claude Code uses.

 @param projectFolder - absolute project folder path

 @returns every character outside ASCII letters and digits replaced by a hyphen

 @example
 ```ts
 projectSlug('/work/my project'); // '-work-my-project'
 ```
 */
function projectSlug(projectFolder: string,): string {
  /**
   Slug characters collected in order.
   */
  const characters: string[] = [];
  for (const character of projectFolder) {
    const code = character.codePointAt(0,) ?? 0;
    const isDigit = (code >= 48) && (code <= 57);
    const isUpper = (code >= 65) && (code <= 90);
    const isLower = (code >= 97) && (code <= 122);
    characters.push((isDigit || isUpper || isLower) ? character : '-',);
  }
  return characters.join('',);
}

/**
 Create a disposable fixture with home, project folder and stand-in `claude`.

 @param root - disposable root folder under the test scratch root

 @returns fixture paths and helpers

 @example
 ```ts
 const fixture = await createAdvisorFixture(root,);
 ```
 */
async function createAdvisorFixture(root: string,): Promise<AdvisorFixture> {
  /**
   Folders inside the disposable root.
   */
  const home = join(root, 'home',);
  const project = join(root, 'project',);
  const binFolder = join(root, 'bin',);
  await mkdir(
    home,
    { recursive: true, },
  );
  await mkdir(
    project,
    { recursive: true, },
  );
  await mkdir(
    binFolder,
    { recursive: true, },
  );
  /**
   Absolute path of the stand-in executable named `claude`.
   */
  const standInPath = join(binFolder, 'claude',);
  await writeFile(
    standInPath,
    STAND_IN_SOURCE,
    'utf8',
  );
  await chmod(
    standInPath,
    0o755,
  );
  return {
    root,
    home,
    project,
    binFolder,
    standInPath,
    async configure(config,) {
      await writeFile(
        join(binFolder, 'standin-config.json',),
        JSON.stringify(config,),
        'utf8',
      );
    },
    async invocations() {
      /**
       Raw invocation log text.
       */
      const text = await readFile(
        join(binFolder, 'invocations.jsonl',),
        'utf8',
      );
      return text
        .split('\n',)
        .filter(function notBlank(line,): boolean {
          return line.trim().length > 0;
        },)
        .map(function parseInvocation(line,): StandInInvocation {
          return JSON.parse(line,) as StandInInvocation;
        },);
    },
    ledgerPath: join(
      home,
      '.local',
      'state',
      'monochromatic-dev',
      'advisor',
      'calls.jsonl',
    ),
  };
}

/**
 Build a user record for a fixture session file.

 @param options - record uuid, parent uuid, session id and text

 @returns hand-written user record

 @example
 ```ts
 userRecord({ uuid: 'u1', text: 'prompt', sessionId: SESSION_ID });
 ```
 */
function userRecord(
  {
    uuid,
    parentUuid,
    sessionId = SESSION_ID,
    text,
  }: {
    readonly uuid: string;
    readonly parentUuid?: string;
    readonly sessionId?: string;
    readonly text: string;
  },
): Readonly<Record<string, unknown>> {
  return {
    type: 'user',
    uuid,
    parentUuid: parentUuid ?? null,
    isSidechain: false,
    sessionId,
    message: {
      role: 'user',
      content: text,
    },
  };
}

/**
 Build an assistant tool-call record for a fixture session file.

 @param options - record uuid, parent uuid, tool-call id, session id and madeBy

 @returns hand-written assistant record holding one tool call

 @example
 ```ts
 assistantToolCallRecord({ uuid: 'a1', parentUuid: 'u1', toolUseId: DIRECT_TOOL_USE_ID });
 ```
 */
function assistantToolCallRecord(
  {
    uuid,
    parentUuid,
    toolUseId,
    sessionId = SESSION_ID,
    madeBy = 'model',
  }: {
    readonly uuid: string;
    readonly parentUuid: string;
    readonly toolUseId: string;
    readonly sessionId?: string;
    readonly madeBy?: string;
  },
): Readonly<Record<string, unknown>> {
  return {
    type: 'assistant',
    uuid,
    parentUuid,
    isSidechain: false,
    madeBy,
    sessionId,
    message: {
      role: 'assistant',
      content: [
        {
          type: 'text',
          text: 'Reviewing the fixture.',
        },
        {
          type: 'tool_use',
          name: 'mcp__advisor__advisor',
          id: toolUseId,
          input: {},
        },
      ],
    },
  };
}

/**
 Build an assistant REPL script record for a script fixture.

 @param options - record uuid, parent uuid, REPL tool-call id and script text

 @returns hand-written assistant script record
 */
function replScriptRecord(
  {
    uuid,
    parentUuid = 'user-fixture-1',
    toolUseId,
    code = RUNNING_SCRIPT_CODE,
    sessionId = SESSION_ID,
  }: {
    readonly uuid: string;
    readonly parentUuid?: string;
    readonly toolUseId: string;
    readonly code?: string;
    readonly sessionId?: string;
  },
): Readonly<Record<string, unknown>> {
  return {
    type: 'assistant',
    uuid,
    parentUuid,
    isSidechain: false,
    madeBy: 'model',
    sessionId,
    message: {
      role: 'assistant',
      content: [{
        type: 'tool_use',
        name: 'REPL',
        id: toolUseId,
        input: { code, description: 'fixture script', },
      },],
    },
  };
}

/**
 Build a call-started record for a script fixture.

 @param toolUseId - tool-call id the started call names

 @returns hand-written call-started record

 @example
 ```ts
 callStartedRecord(SCRIPT_STARTED_TOOL_USE_ID);
 ```
 */
function callStartedRecord(toolUseId: string,): Readonly<Record<string, unknown>> {
  return {
    type: 'call-started',
    sessionId: SESSION_ID,
    timestamp: '2026-12-20T10:00:00.000Z',
    toolUseId,
    name: 'REPL',
    input: {},
    promptUuid: 'user-fixture-1',
    lastRowUuid: 'assistant-fixture-last',
  };
}

/**
 Write JSONL records under a fixture project's session folder.

 @param options - fixture home, project, session file name, records and optional subfolder

 @returns absolute path of the written transcript file

 @example
 ```ts
 await writeSessionFile({ fixture, fileName: `${SESSION_ID}.jsonl`, records });
 ```
 */
async function writeSessionFile(
  {
    fixture,
    fileName,
    records,
    subfolder,
  }: {
    readonly fixture: AdvisorFixture;
    readonly fileName: string;
    readonly records: readonly Readonly<Record<string, unknown>>[];
    readonly subfolder?: string;
  },
): Promise<string> {
  /**
   Session folder named after the fixture project path.
   */
  const sessionFolder = join(
    fixture.home,
    '.claude',
    'projects',
    projectSlug(fixture.project,),
  );
  /**
   Folder holding the transcript file.
   */
  const folder = subfolder === undefined
    ? sessionFolder
    : join(
      sessionFolder,
      subfolder,
    );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Absolute path of the transcript file.
   */
  const path = join(
    folder,
    fileName,
  );
  await writeFile(
    path,
    `${records
      .map(function toLine(record,): string {
        return JSON.stringify(record,);
      },)
      .join('\n',)}\n`,
    'utf8',
  );
  return path;
}

/**
 Write the metadata file beside one subagent transcript fixture.

 @param options - fixture, subagent file name, session id folder and description

 @returns absolute path of the written metadata file
 */
async function writeSubagentMeta({
  fixture,
  fileName,
  sessionId = SESSION_ID,
  description,
}: {
  readonly fixture: AdvisorFixture;
  readonly fileName: string;
  readonly sessionId?: string;
  readonly description: string;
},): Promise<string> {
  /**
   Folder holding the subagent transcript and its metadata.
   */
  const folder = join(
    fixture.home,
    '.claude',
    'projects',
    projectSlug(fixture.project,),
    sessionId,
    'subagents',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Path of the sibling metadata file.
   */
  const metaPath = join(
    folder,
    `${fileName.slice(0, -'.jsonl'.length)}.meta.json`,
  );
  await writeFile(
    metaPath,
    JSON.stringify({ description, },),
    'utf8',
  );
  return metaPath;
}

/**
 Write the direct-call session fixture used by most tests.

 @param fixture - disposable fixture

 @returns the written transcript path

 @example
 ```ts
 await writeDirectSession(fixture);
 ```
 */
function writeDirectSession(fixture: AdvisorFixture,): Promise<string> {
  return writeSessionFile({
    fixture,
    fileName: `${SESSION_ID}.jsonl`,
    records: [
      userRecord({
        uuid: 'user-fixture-1',
        text: DIRECT_PROMPT,
      },),
      callStartedRecord(DIRECT_TOOL_USE_ID,),
      assistantToolCallRecord({
        uuid: 'assistant-call',
        parentUuid: 'user-fixture-1',
        toolUseId: DIRECT_TOOL_USE_ID,
      },),
    ],
  },);
}

/**
 Write a long conversation fixture whose middle messages make the serialized
 text much larger than the stand-in's threshold.

 @param fixture - disposable fixture

 @returns nothing

 @example
 ```ts
 await writeLongSession(fixture);
 ```
 */
async function writeLongSession(fixture: AdvisorFixture,): Promise<void> {
  /**
   Long user records in parent-chain order, each pointing at the previous uuid.
   */
  const longUserRecords = Array.from(
    { length: LONG_MESSAGE_COUNT, },
    function longUserRecord(_, index): Readonly<Record<string, unknown>> {
      /**
       Uuid of this long-conversation user record.
       */
      const uuid = `long-user-${String(index,)}`;
      return userRecord({
        uuid,
        ...(index === 0 ? {} : { parentUuid: `long-user-${String(index - 1,)}`, }),
        text: `Long message ${String(index,)}: ${'x'.repeat(LONG_MESSAGE_CHARS,)}`,
      },);
    },
  );
  /**
   Records of the long conversation in parent-chain order.
   */
  const records = [
    ...longUserRecords,
    assistantToolCallRecord({
      uuid: 'long-assistant-call',
      parentUuid: `long-user-${String(LONG_MESSAGE_COUNT - 1,)}`,
      toolUseId: DIRECT_TOOL_USE_ID,
    },),
  ];
  await writeSessionFile({
    fixture,
    fileName: `${SESSION_ID}.jsonl`,
    records,
  },);
}

//endregion Fixture helpers

//region Server client helpers

/**
 Wait until one predicate holds or a deadline elapses.

 @param options - predicate, failure description and optional wait limit

 @returns nothing when the predicate became true

 @throws Error when the wait limit elapsed

 @example
 ```ts
 await waitForValue({ check: () => true, description: 'fixture ready' });
 ```
 */
async function waitForValue(
  {
    check,
    description,
    limitMs = WAIT_LIMIT_MS,
  }: {
    readonly check: () => boolean | Promise<boolean>;
    readonly description: string;
    readonly limitMs?: number;
  },
): Promise<void> {
  /**
   Absolute time after which the wait fails.
   */
  const deadline = Date.now() + limitMs;
  for (;;) {
    /* oxlint-disable-next-line eslint/no-await-in-loop -- bounded wait for one file or process event */
    if (await check())
      return;
    if (Date.now() >= deadline)
      throw new Error(`timed out waiting for ${description}`,);
    /* oxlint-disable-next-line eslint/no-await-in-loop -- bounded poll cadence of the same wait */
    await wait(WAIT_POLL_MS,);
  }
}

/**
 Read ledger entries written under a fixture home.

 @param fixture - disposable fixture

 @returns entries in write order

 @example
 ```ts
 const entries = await ledgerEntries(fixture);
 ```
 */
async function ledgerEntries(fixture: AdvisorFixture,): Promise<readonly Readonly<Record<string, unknown>>[]> {
  /**
   Ledger read from the disposable home.
   */
  const read = await readAdvisorLedger({
    home: fixture.home,
    environment: {},
  },);
  return read.entries as readonly Readonly<Record<string, unknown>>[];
}

/**
 Start the built advisor server and connect a small stdio JSON-RPC client.

 @param options - fixture, session id, project folder and optional extra environment

 @returns running server client

 @example
 ```ts
 await using server = await startAdvisorServer({ fixture });
 ```
 */
async function startAdvisorServer(
  {
    fixture,
    sessionId = SESSION_ID,
    projectFolder = fixture.project,
    extraEnvironment = {},
  }: {
    readonly fixture: AdvisorFixture;
    readonly sessionId?: string;
    readonly projectFolder?: string;
    readonly extraEnvironment?: Readonly<Record<string, string>>;
  },
): Promise<AdvisorServerProcess> {
  /**
   Environment for the spawned server process.
   */
  const childEnvironment: NodeJS.ProcessEnv = {
    HOME: fixture.home,
    PATH: [
      fixture.binFolder,
      dirname(process.execPath,),
      process.env.PATH ?? '',
    ].join(':',),
    CLAUDE_CODE_SESSION_ID: sessionId,
    CLAUDE_PROJECT_DIR: projectFolder,
    ...extraEnvironment,
  };
  /**
   Spawned built server process.
   */
  const child: ChildProcessWithoutNullStreams = spawn(
    process.execPath,
    [SERVER_BIN,],
    {
      cwd: projectFolder,
      env: childEnvironment,
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Pending request resolvers keyed by JSON-RPC request id.
   */
  const pending = new Map<string, {
    readonly resolve: (response: McpResponse,) => void;
    readonly reject: (error: Error,) => void;
  }>();
  /**
   Buffer of stdout bytes waiting for a newline.
   */
  let stdoutBuffer = '';
  /**
   Standard error text collected from the server.
   */
  let stderrText = '';
  /**
   Ids of responses in arrival order, used to prove concurrent calls overlap.
   */
  const responseOrder: string[] = [];
  /**
   Lines that were not valid JSON-RPC replies.
   */
  const stdoutErrors: string[] = [];
  /**
   Write one JSON-RPC frame to the spawned server stdin.
   */
  function writeLine(message: Readonly<Record<string, unknown>>,): void {
    child.stdin.write(`${JSON.stringify(message,)}\n`,);
  }
  child.stdout.setEncoding('utf8',);
  child.stdout.on('data', function onStdout(chunk: string,) {
    stdoutBuffer += chunk;
    for (;;) {
      /**
       Offset of the next newline in the buffer, or minus one when none arrived.
       */
      const newlineIndex = stdoutBuffer.indexOf('\n',);
      if (newlineIndex === (-1))
        return;
      /**
       One complete output line without its newline.
       */
      const line = stdoutBuffer.slice(
        0,
        newlineIndex,
      );
      stdoutBuffer = stdoutBuffer.slice(newlineIndex + 1,);
      if (line.trim().length === 0)
        continue;
      try {
        /**
         Parsed response line.
         */
        const response = JSON.parse(line,) as McpResponse;
        if ((typeof response.id) === 'string')
          responseOrder.push(response.id,);
        if ((typeof response.id) === 'number')
          responseOrder.push(String(response.id,),);
        /**
         Pending resolver for this response id.
         */
        const responseId = response.id;
        const hasReplyId = ((typeof responseId) === 'string') || ((typeof responseId) === 'number');
        const waiter = hasReplyId ? pending.get(String(responseId,),) : undefined;
        if (waiter !== undefined) {
          pending.delete(String(response.id,),);
          waiter.resolve(response,);
        }
      }
      catch (error: unknown) {
        stdoutErrors.push(`${String(error,)}: ${line}`,);
      }
    }
  },);
  child.stderr.setEncoding('utf8',);
  child.stderr.on('data', function onStderr(chunk: string,) {
    stderrText += chunk;
  },);
  child.on('exit', function onExit() {
    for (const [id, waiter,] of pending) {
      pending.delete(id,);
      waiter.reject(new Error(`server exited before replying to ${id}`,),);
    }
  },);
  /**
   Send one request and resolve with its reply.
   */
  function request(
    {
      id,
      method,
      params = {},
    }: {
      readonly id: number | string;
      readonly method: string;
      readonly params?: Readonly<Record<string, unknown>>;
    },
  ): Promise<McpResponse> {
    return new Promise<McpResponse>(function sendRequest(resolve, reject) {
      pending.set(String(id,), {
        resolve,
        reject,
      },);
      /**
       Request metadata merged with the protocol revision every request needs.
       */
      const existingMeta = params._meta;
      /**
       Existing `_meta` object when params carried one.
       */
      const baseMeta = ((typeof existingMeta) === 'object') && (existingMeta !== null)
        ? existingMeta as Readonly<Record<string, unknown>>
        : {};
      writeLine({
        jsonrpc: '2.0',
        id,
        method,
        params: {
          ...params,
          _meta: {
            [META_PROTOCOL_VERSION]: PROTOCOL_VERSION,
            ...baseMeta,
          },
        },
      },);
      setTimeout(function timeoutReply() {
        /**
         Pending waiter still registered for this request, when it has not replied.
         */
        const waiter = pending.get(String(id,),);
        if (waiter === undefined)
          return;
        pending.delete(String(id,),);
        waiter.reject(new Error(`request ${String(id,)} timed out`,),);
      }, REQUEST_TIMEOUT_MS,);
    },);
  }
  /**
   Send one JSON-RPC message without waiting for a reply.
   */
  function send(message: Readonly<Record<string, unknown>>,): void {
    writeLine(message,);
  }
  /**
   Close stdin and wait for the server process to exit.
   */
  async function close(): Promise<void> {
    if (child.exitCode === null)
      child.stdin.end();
    await waitForValue({
      check: function exited(): boolean {
        return (child.exitCode !== null) || (child.signalCode !== null);
      },
      description: 'server process exit',
      limitMs: WAIT_LIMIT_MS,
    },);
  }
  const processHandle: AdvisorServerProcess = {
    request,
    send,
    responseOrder,
    stdoutErrors,
    stderr(): string {
      return stderrText;
    },
    close,
    async [Symbol.asyncDispose](): Promise<void> {
      try {
        await close();
      }
      catch (error: unknown) {
        if ((child.exitCode === null) && (child.signalCode === null))
          child.kill('SIGKILL',);
        throw error;
      }
    },
  };
  return processHandle;
}

/**
 Build a `tools/call` params object for the advisor tool.

 @param options - tool-call id, optional question and extra request metadata

 @returns params with protocol-independent tool fields and call metadata

 @example
 ```ts
 toolCallParams({ toolUseId: DIRECT_TOOL_USE_ID });
 ```
 */
function toolCallParams(
  {
    toolUseId,
    question,
    extraMeta = {},
  }: {
    readonly toolUseId: string;
    readonly question?: string;
    readonly extraMeta?: Readonly<Record<string, unknown>>;
  },
): Readonly<Record<string, unknown>> {
  return {
    name: 'advisor',
    arguments: question === undefined ? {} : { question, },
    _meta: {
      [META_TOOL_USE_ID]: toolUseId,
      progressToken: 'fixture-progress-token',
      ...extraMeta,
    },
  };
}

/**
 Read the text content and error flag of one tool-call response.

 @param response - JSON-RPC response from `tools/call`

 @returns first content item text and whether the result is an error

 @example
 ```ts
 toolTextOf(response);
 ```
 */
function toolTextOf(response: McpResponse,): Readonly<{
  readonly text: string;
  readonly isError: boolean;
}> {
  /**
   First content item of the tool result.
   */
  const firstContent = response.result?.content?.[0];
  if (firstContent?.text === undefined)
    throw new Error(`tool response carried no text content: ${JSON.stringify(response,)}`,);
  return {
    text: firstContent.text,
    isError: response.result?.isError === true,
  };
}

/**
 Return the last non-empty line of a text.

 @param text - multi-line text

 @returns last non-empty line

 @example
 ```ts
 lastLineOf('answer\n\nReviewed by model.');
 ```
 */
function lastLineOf(text: string,): string {
  /**
   Non-empty lines in order.
   */
  const lines = text
    .split('\n',)
    .filter(function nonEmpty(line,): boolean {
      return line.trim().length > 0;
    },);
  return lines.at(-1,) ?? '';
}

/**
 Read the `--effort` value from one recorded stand-in argument list.

 @param args - recorded argument list

 @returns effort value, or {@link NO_EFFORT_ARGUMENT} when the list carries no `--effort`

 @throws Error when `--effort` repeats or has no value
 */
function effortArgumentOf(args: readonly string[],): string | typeof NO_EFFORT_ARGUMENT {
  /**
   Effort value of the last `--effort` argument seen.
   */
  let effort: string | typeof NO_EFFORT_ARGUMENT = NO_EFFORT_ARGUMENT;
  /**
   Number of `--effort` arguments in the list.
   */
  let occurrences = 0;
  for (let index = 0; index < args.length; index += 1) {
    if (args[index] !== '--effort')
      continue;
    occurrences += 1;
    const value = args[index + 1];
    if (value === undefined)
      throw new Error('recorded invocation carries --effort with no value',);
    effort = value;
  }
  if (occurrences > 1)
    throw new Error(`recorded invocation carries --effort ${String(occurrences,)} times`,);
  return effort;
}

/**
 Dispatch one advisor tool call through a server assembled directly in-process.

 @param options - fixture, tool-call id and optional reviewer effort

 @returns JSON-RPC response of the tool call
 */
async function dispatchDirectToolCall(
  {
    fixture,
    toolUseId,
    effort,
  }: {
    readonly fixture: AdvisorFixture;
    readonly toolUseId: string;
    readonly effort?: string;
  },
): Promise<McpResponse> {
  /**
   Server assembled with the fixture's stand-in and optional effort under test.
   */
  const server = createAdvisorServer({
    deadlineMs: DIRECT_CALL_DEADLINE_MS,
    environment: {
      HOME: fixture.home,
      PATH: [
        fixture.binFolder,
        dirname(process.execPath,),
        process.env.PATH ?? '',
      ].join(':',),
      CLAUDE_CODE_SESSION_ID: SESSION_ID,
      CLAUDE_PROJECT_DIR: fixture.project,
    },
    home: fixture.home,
    cwd: fixture.project,
    executable: fixture.standInPath,
    ...(effort === undefined ? {} : { effort, }),
  },);
  /**
   Dispatch outcome for the direct tool call.
   */
  const dispatch = await server.handleMessage({
    jsonrpc: '2.0',
    id: 'call-direct-option',
    method: 'tools/call',
    params: {
      name: 'advisor',
      arguments: {},
      _meta: {
        [META_PROTOCOL_VERSION]: PROTOCOL_VERSION,
        [META_TOOL_USE_ID]: toolUseId,
        progressToken: 'fixture-progress-token',
      },
    },
  },);
  return dispatch as McpResponse;
}

//endregion Server client helpers

//region Suite

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'advisor MCP server',
      concurrency: 1,
      children: [
        //region Tool listing

        it({
          name: 'lists the advisor tool with its description, optional question and alwaysLoad meta, and serves the three decision points as instructions',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-list-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Discover result carrying server instructions.
             */
            const discover = await server.request({
              id: 'discover-1',
              method: 'server/discover',
            },);
            expect(discover.result?.instructions,).toContain('before committing to an approach',);
            expect(discover.result?.instructions,).toContain('when an error keeps recurring',);
            expect(discover.result?.instructions,).toContain('before declaring the task done',);
            /**
             Tool list result.
             */
            const listed = await server.request({
              id: 'list-1',
              method: 'tools/list',
            },);
            expect(listed.result?.tools,).toHaveLength(1,);
            /**
             The one listed tool.
             */
            const tool = listed.result?.tools?.[0];
            expect(tool?.name,).toBe('advisor',);
            expect(tool?.description,).toContain('before committing to an approach',);
            expect(tool?.description,).toContain('when an error keeps recurring',);
            expect(tool?.description,).toContain('before declaring the task done',);
            expect(tool?._meta,).toEqual({ 'anthropic/alwaysLoad': true, },);
            /**
             Advertised input schema with its properties and required list.
             */
            const inputSchema = tool?.inputSchema as Readonly<{
              readonly properties?: Readonly<Record<string, unknown>>;
              readonly required?: readonly string[];
            }>;
            expect(inputSchema.properties,).toHaveProperty('question',);
            /**
             Required argument names the advertised schema lists.
             */
            const requiredNames = inputSchema.required ?? [];
            expect(requiredNames,).not.toContain('question');
            expect(server.stdoutErrors,).toEqual([],);
          },
          timeout: 20_000,
        },),

        //endregion Tool listing

        //region Direct call and focus question

        it({
          name: 'answers a direct call from start to finish and writes its ledger line without conversation or advice',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-direct-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'answer',
                  answer: DIRECT_ANSWER,
                  reportedModel: FABLE_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                  usage: {
                    input: USAGE_INPUT_ANSWER,
                    output: USAGE_OUTPUT_ANSWER,
                  },
                },
              },
            },);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Tool-call response for the direct call.
             */
            const response = await server.request({
              id: 'call-direct',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: DIRECT_TOOL_USE_ID, },),
            },);
            /**
             Text and error flag of the tool result.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(false,);
            expect(outcome.text,).toContain(DIRECT_ANSWER,);
            expect(outcome.text,).toContain(FABLE_REPORTED_MODEL,);
            expect(lastLineOf(outcome.text,),).toContain(FABLE_REPORTED_MODEL,);
            expect(lastLineOf(outcome.text,),).not.toContain('cut conversation',);
            /**
             Invocations the stand-in recorded.
             */
            const invocations = await fixture.invocations();
            expect(invocations,).toHaveLength(1,);
            expect(invocations[0]?.stdin,).toContain(DIRECT_PROMPT,);
            expect(invocations[0]?.stdin,).toContain('No focus question was supplied,',);
            expect(invocations[0]?.cwd,).toBe(fixture.project,);
            expect(invocations[0]?.env[ADVISOR_REVIEWER_MARKER_VARIABLE],).toBe(
              ADVISOR_REVIEWER_MARKER_VALUE,
            );
            /**
             Ledger entries written for the call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.sessionId,).toBe(SESSION_ID,);
            expect(entries[0]?.toolCallId,).toBe(DIRECT_TOOL_USE_ID,);
            expect(entries[0]?.model,).toBe(FABLE_REPORTED_MODEL,);
            expect(entries[0]?.outcome,).toBe('answered',);
            expect(entries[0]?.tokens,).toBe(ANSWER_TOKENS,);
            expect(entries[0]?.serializedTextBytes,).toBeGreaterThan(0,);
            expect(entries[0]?.seconds,).toBeGreaterThanOrEqual(0,);
            /**
             Raw ledger line read to prove no conversation or advice is kept.
             */
            const rawLedger = await readFile(fixture.ledgerPath, 'utf8',);
            expect(rawLedger,).not.toContain(DIRECT_PROMPT,);
            expect(rawLedger,).not.toContain(DIRECT_ANSWER,);
            expect(server.stdoutErrors,).toEqual([],);
            expect(await server.close(),).toBeUndefined();
          },
          timeout: 25_000,
        },),

        it({
          name: 'passes the focus question to the reviewer inside its frames',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-question-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'answer',
                  answer: 'Question answer from the stand-in.',
                  reportedModel: FABLE_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                },
              },
            },);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Tool-call response for the focused question.
             */
            const response = await server.request({
              id: 'call-question',
              method: 'tools/call',
              params: toolCallParams({
                toolUseId: DIRECT_TOOL_USE_ID,
                question: FOCUS_QUESTION,
              },),
            },);
            expect(toolTextOf(response,).isError,).toBe(false,);
            /**
             Invocation the stand-in recorded.
             */
            const [invocation,] = await fixture.invocations();
            expect(invocation?.stdin,).toContain('FOCUS QUESTION BEGIN',);
            expect(invocation?.stdin,).toContain(FOCUS_QUESTION,);
            expect(invocation?.stdin,).not.toContain('No focus question was supplied,',);
            expect(await ledgerEntries(fixture,),).toHaveLength(1,);
          },
          timeout: 25_000,
        },),

        //endregion Direct call and focus question

        //region Script and subagent calls

        it({
          name: 'answers a script call whose exact record is in the main transcript and names it',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-script-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeSessionFile({
              fixture,
              fileName: `${SESSION_ID}.jsonl`,
              records: [
                userRecord({
                  uuid: 'script-user-1',
                  text: 'Script fixture prompt for the reviewer.',
                },),
                callStartedRecord('toolu_script_started',),
                replScriptRecord({
                  uuid: 'assistant-script-started',
                  parentUuid: 'script-user-1',
                  toolUseId: 'toolu_script_started',
                },),
              ],
            },);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'answer',
                  answer: 'Script answer from the stand-in.',
                  reportedModel: FABLE_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                },
              },
            },);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Tool-call response for the script's request id.
             */
            const response = await server.request({
              id: 'call-script',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: SCRIPT_TOOL_USE_ID, },),
            },);
            /**
             Text and error flag of the script call result.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(false,);
            expect(outcome.text,).toContain('Script answer from the stand-in.',);
            expect(lastLineOf(outcome.text,),).toContain('from the main conversation',);
            /**
             Invocation the stand-in recorded.
             */
            const [invocation,] = await fixture.invocations();
            expect(invocation?.stdin,).toContain('Script fixture prompt for the reviewer.',);
            /**
             Ledger entries written for the script call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.toolCallId,).toBe(SCRIPT_TOOL_USE_ID,);
            expect(entries[0]?.outcome,).toBe('answered',);
          },
          timeout: 25_000,
        },),

        it({
          name: 'answers a script call from a subagent transcript and names its description',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-subagent-script-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeSessionFile({
              fixture,
              fileName: `${SESSION_ID}.jsonl`,
              records: [
                userRecord({
                  uuid: 'parent-user-1',
                  text: 'Parent conversation prompt.',
                },),
                callStartedRecord('toolu_parent_script',),
                replScriptRecord({
                  uuid: 'parent-script-record',
                  parentUuid: 'parent-user-1',
                  toolUseId: 'toolu_parent_script',
                  code: 'console.log("parent fixture");',
                },),
              ],
            },);
            await writeSessionFile({
              fixture,
              fileName: 'agent-fixture-script-subagent.jsonl',
              subfolder: join(SESSION_ID, 'subagents',),
              records: [
                userRecord({
                  uuid: 'subagent-user-1',
                  text: SUBAGENT_PROMPT,
                },),
                replScriptRecord({
                  uuid: 'subagent-script-call-record',
                  parentUuid: 'subagent-user-1',
                  toolUseId: 'toolu_subagent_script',
                },),
              ],
            },);
            await writeSubagentMeta({
              fixture,
              fileName: 'agent-fixture-script-subagent.jsonl',
              description: SUBAGENT_DESCRIPTION,
            },);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'answer',
                  answer: 'Subagent script answer from the stand-in.',
                  reportedModel: FABLE_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                },
              },
            },);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Tool-call response for the subagent's script call.
             */
            const response = await server.request({
              id: 'call-subagent-script',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: SCRIPT_TOOL_USE_ID, },),
            },);
            /**
             Text and error flag of the subagent script call result.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(false,);
            expect(outcome.text,).toContain('Subagent script answer from the stand-in.',);
            expect(lastLineOf(outcome.text,),).toContain(`from the subagent "${SUBAGENT_DESCRIPTION}"`,);
            const [invocation,] = await fixture.invocations();
            expect(invocation?.stdin,).toContain(SUBAGENT_PROMPT,);
            expect(invocation?.stdin,).not.toContain('Parent conversation prompt.',);
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.outcome,).toBe('answered',);
          },
          timeout: 25_000,
        },),

        it({
          name: 'refuses a script call whose record is absent instead of reviewing the main transcript',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-script-absent-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeSessionFile({
              fixture,
              fileName: `${SESSION_ID}.jsonl`,
              records: [
                userRecord({
                  uuid: 'script-user-1',
                  text: 'Script fixture prompt for the reviewer.',
                },),
              ],
            },);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'answer',
                  answer: 'Script answer from the stand-in.',
                  reportedModel: FABLE_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                },
              },
            },);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Tool-call response for the absent script record.
             */
            const response = await server.request({
              id: 'call-script-absent',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: SCRIPT_TOOL_USE_ID, },),
            },);
            /**
             Text and error flag of the refusal.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(true,);
            expect(outcome.text,).toContain(SCRIPT_TOOL_USE_ID,);
            expect(outcome.text,).toContain('Call the advisor tool directly',);
            /**
             Whether the stand-in recorded any reviewer invocation.
             */
            const invoked = existsSync(join(fixture.binFolder, 'invocations.jsonl',),);
            expect(invoked,).toBe(false,);
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.outcome,).toBe('conversation-not-found',);
          },
          timeout: 25_000,
        },),

        it({
          name: 'answers a subagent call from its own file under the session subagents folder',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-subagent-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeSessionFile({
              fixture,
              fileName: `${SESSION_ID}.jsonl`,
              records: [
                userRecord({
                  uuid: 'parent-user-1',
                  text: 'Parent conversation prompt.',
                },),
                assistantToolCallRecord({
                  uuid: 'parent-agent-call',
                  parentUuid: 'parent-user-1',
                  toolUseId: 'toolu_fixture_agent',
                },),
              ],
            },);
            await writeSessionFile({
              fixture,
              fileName: 'agent-fixture-subagent.jsonl',
              subfolder: join(
                SESSION_ID,
                'subagents',
              ),
              records: [
                userRecord({
                  uuid: 'subagent-user-1',
                  text: SUBAGENT_PROMPT,
                },),
                assistantToolCallRecord({
                  uuid: 'subagent-call-record',
                  parentUuid: 'subagent-user-1',
                  toolUseId: SUBAGENT_TOOL_USE_ID,
                },),
              ],
            },);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'answer',
                  answer: 'Subagent answer from the stand-in.',
                  reportedModel: FABLE_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                },
              },
            },);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Tool-call response for the subagent's call id.
             */
            const response = await server.request({
              id: 'call-subagent',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: SUBAGENT_TOOL_USE_ID, },),
            },);
            expect(toolTextOf(response,).isError,).toBe(false,);
            /**
             Invocation the stand-in recorded.
             */
            const [invocation,] = await fixture.invocations();
            expect(invocation?.stdin,).toContain(SUBAGENT_PROMPT,);
            expect(invocation?.stdin,).not.toContain('Parent conversation prompt.',);
            /**
             Ledger entries written for the subagent call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.toolCallId,).toBe(SUBAGENT_TOOL_USE_ID,);
            expect(entries[0]?.outcome,).toBe('answered',);
          },
          timeout: 25_000,
        },),

        //endregion Script and subagent calls

        //region Refusals

        it({
          name: 'refuses when the settings turn the advisor off and records the refusal',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-disabled-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            /**
             Advisor settings file path under the disposable home.
             */
            const settingsFolder = join(
              fixture.home,
              '.config',
              'monochromatic-dev',
              'advisor',
            );
            await mkdir(
              settingsFolder,
              { recursive: true, },
            );
            await writeFile(
              join(settingsFolder, 'claude-code.jsonc',),
              '{ "enabled": false }\n',
              'utf8',
            );
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Refusal response for the disabled advisor.
             */
            const response = await server.request({
              id: 'call-disabled',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: DIRECT_TOOL_USE_ID, },),
            },);
            /**
             Text and error flag of the disabled refusal.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(true,);
            expect(outcome.text,).toContain('turned off',);
            expect(outcome.text,).toContain('enabled',);
            expect(outcome.text,).toContain('claude-code.jsonc',);
            /**
             Path the stand-in records its invocations to.
             */
            const invocationLogPath = join(fixture.binFolder, 'invocations.jsonl',);
            expect(existsSync(invocationLogPath,),).toBe(false,);
            /**
             Ledger entries written for the disabled call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.outcome,).toBe('disabled',);
            expect(entries[0]?.serializedTextBytes,).toBe(0,);
            expect(entries[0]?.tokens,).toBe(0,);
          },
          timeout: 20_000,
        },),

        it({
          name: 'refuses malformed settings naming the file, key and valid values and records the refusal',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-settings-invalid-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            /**
             Advisor settings folder under the disposable home.
             */
            const settingsFolder = join(
              fixture.home,
              '.config',
              'monochromatic-dev',
              'advisor',
            );
            await mkdir(
              settingsFolder,
              { recursive: true, },
            );
            await writeFile(
              join(settingsFolder, 'claude-code.jsonc',),
              '{ "enabled": "yes" }\n',
              'utf8',
            );
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Refusal response for invalid settings.
             */
            const response = await server.request({
              id: 'call-settings-invalid',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: DIRECT_TOOL_USE_ID, },),
            },);
            /**
             Text and error flag of the settings refusal.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(true,);
            expect(outcome.text,).toContain('claude-code.jsonc',);
            expect(outcome.text,).toContain('enabled',);
            expect(outcome.text,).toContain('true or false',);
            /**
             Ledger entries written for the invalid-settings call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.outcome,).toBe('settings-invalid',);
          },
          timeout: 20_000,
        },),

        it({
          name: 'refuses a call made from inside a reviewer run and records it',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-recursion-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'answer',
                  answer: 'Should never be asked.',
                  reportedModel: FABLE_REPORTED_MODEL,
                },
              },
            },);
            await using server = await startAdvisorServer({
              fixture,
              extraEnvironment: { [ADVISOR_REVIEWER_MARKER_VARIABLE]: ADVISOR_REVIEWER_MARKER_VALUE, },
            },);
            /**
             Refusal response for the reviewer-internal call.
             */
            const response = await server.request({
              id: 'call-recursion',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: DIRECT_TOOL_USE_ID, },),
            },);
            /**
             Text and error flag of the recursion refusal.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(true,);
            expect(outcome.text,).toContain(ADVISOR_REVIEWER_MARKER_VARIABLE,);
            expect(outcome.text,).toContain('reviewer',);
            /**
             Path the stand-in records its invocations to.
             */
            const invocationLogPath = join(fixture.binFolder, 'invocations.jsonl',);
            expect(existsSync(invocationLogPath,),).toBe(false,);
            /**
             Ledger entries written for the recursion refusal.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.outcome,).toBe('recursion-refused',);
          },
          timeout: 20_000,
        },),

        it({
          name: 'refuses a call from a conversation that cannot be found and records it',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-not-found-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Refusal response for the untraceable conversation.
             */
            const response = await server.request({
              id: 'call-not-found',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: DIRECT_TOOL_USE_ID, },),
            },);
            /**
             Text and error flag of the conversation refusal.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(true,);
            expect(outcome.text,).toContain('No Claude Code session folder was found',);
            expect(outcome.text,).toContain('--no-session-persistence',);
            /**
             Ledger entries written for the untraceable call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.outcome,).toBe('conversation-not-found',);
            expect(entries[0]?.serializedTextBytes,).toBe(0,);
          },
          timeout: 20_000,
        },),

        it({
          name: 'refuses a call without a toolUseId and records missing metadata',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-missing-id-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Refusal response for metadata without a toolUseId.
             */
            const response = await server.request({
              id: 'call-missing-id',
              method: 'tools/call',
              params: {
                name: 'advisor',
                arguments: {},
                _meta: { progressToken: 'fixture-progress-token', },
              },
            },);
            /**
             Text and error flag of the missing-metadata refusal.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(true,);
            expect(outcome.text,).toContain('claudecode/toolUseId',);
            expect(outcome.text,).toContain('Claude Code',);
            /**
             Ledger entries written for the missing-metadata call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.outcome,).toBe('missing-call-metadata',);
          },
          timeout: 20_000,
        },),

        //endregion Refusals

        //region Size cut and fallback

        it({
          name: 'cuts whole middle messages after a size refusal, answers, says the review saw a cut conversation, bounds attempts and records summed tokens',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-cut-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeLongSession(fixture,);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'tooLarge',
                  maxChars: TOO_LARGE_THRESHOLD_CHARS,
                  answer: 'Cut conversation answer from the stand-in.',
                  reportedModel: FABLE_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                  refusalUsage: {
                    input: USAGE_INPUT_REFUSAL,
                    cacheCreation: USAGE_CACHE_CREATION_REFUSAL,
                    output: 0,
                  },
                  answerUsage: {
                    input: USAGE_INPUT_ANSWER,
                    output: USAGE_OUTPUT_ANSWER,
                  },
                },
              },
            },);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Response for the long-conversation call.
             */
            const response = await server.request({
              id: 'call-cut',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: DIRECT_TOOL_USE_ID, },),
            },);
            /**
             Text and error flag of the cut review result.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(false,);
            expect(outcome.text,).toContain('Cut conversation answer from the stand-in.',);
            expect(lastLineOf(outcome.text,),).toContain('The review saw a cut conversation',);
            expect(lastLineOf(outcome.text,),).toContain('whole messages',);
            /**
             Invocations the stand-in recorded across size retries.
             */
            const invocations = await fixture.invocations();
            expect(invocations.length,).toBeGreaterThan(1,);
            expect(invocations.length,).toBeLessThanOrEqual(CUT_ATTEMPT_BOUND,);
            expect(invocations.length,).toBeLessThan(LONG_MESSAGE_COUNT,);
            /**
             Effort the entry file passed on the first attempt.
             */
            const entryEffort = effortArgumentOf(invocations[0]?.args ?? [],);
            if ((typeof entryEffort) !== 'string')
              throw new Error('entry file passed no --effort argument',);
            expect(entryEffort,).not.toBe('',);
            for (const invocation of invocations) {
              expect(effortArgumentOf(invocation.args,),).toBe(entryEffort,);
            }
            /**
             First text the server sent, refused as too large.
             */
            const firstText = invocations[0]?.stdin ?? '';
            /**
             Last text the server sent, answered by the reviewer.
             */
            const lastText = invocations.at(-1,)?.stdin ?? '';
            expect(lastText.length,).toBeLessThan(firstText.length,);
            expect(lastText,).toContain('OMITTED MIDDLE BEGIN',);
            /**
             Refusals before the answering attempt.
             */
            const refusalAttempts = invocations.length - 1;
            /**
             Ledger entries written for the cut call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.outcome,).toBe('answered',);
            expect(entries[0]?.tokens,).toBe((refusalAttempts * REFUSAL_TOKENS) + ANSWER_TOKENS,);
            expect(entries[0]?.serializedTextBytes,).toBeGreaterThan(lastText.length,);
          },
          timeout: 30_000,
        },),

        it({
          name: 'cuts to the room a prompt_too_long API refusal states, answers after one refusal and names the cut conversation',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-stated-cut-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeLongSession(fixture,);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'tooLargePromptTooLong',
                  maxChars: STATED_TOO_LARGE_THRESHOLD_CHARS,
                  limitTokens: STATED_LIMIT_TOKENS,
                  answer: 'Stated-room cut conversation answer from the stand-in.',
                  reportedModel: FABLE_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                  answerUsage: {
                    input: USAGE_INPUT_ANSWER,
                    output: USAGE_OUTPUT_ANSWER,
                  },
                },
              },
            },);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Response for the long-conversation call.
             */
            const response = await server.request({
              id: 'call-stated-cut',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: DIRECT_TOOL_USE_ID, },),
            },);
            /**
             Text and error flag of the cut review result.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(false,);
            expect(outcome.text,).toContain('Stated-room cut conversation answer from the stand-in.',);
            expect(lastLineOf(outcome.text,),).toContain('The review saw a cut conversation',);
            expect(lastLineOf(outcome.text,),).toContain('whole messages',);
            /**
             Invocations the stand-in recorded across the refusal and retry.
             */
            const invocations = await fixture.invocations();
            expect(invocations,).toHaveLength(2,);
            /**
             First text the server sent, refused with the API shape.
             */
            const firstText = invocations[0]?.stdin ?? '';
            /**
             Second text the server sent, answered by the stand-in.
             */
            const lastText = invocations[1]?.stdin ?? '';
            expect(firstText.length,).toBeGreaterThan(STATED_TOO_LARGE_THRESHOLD_CHARS,);
            expect(lastText.length,).toBeLessThanOrEqual(STATED_TOO_LARGE_THRESHOLD_CHARS,);
            expect(lastText,).toContain('OMITTED MIDDLE BEGIN',);
            /**
             Request size the stand-in reported for the refused first text.
             */
            const conversationTokens = Math.ceil(firstText.length / STAND_IN_CHARS_PER_TOKEN,);
            const requestTokens = Math.ceil(conversationTokens / STAND_IN_CONVERSATION_SHARE,);
            /**
             Character room the reported request size and limit give the first text.
             */
            const statedRoomChars = (firstText.length * STATED_LIMIT_TOKENS) / requestTokens;
            expect(lastText.length,).toBeGreaterThan(statedRoomChars * 0.75,);
            expect(lastText.length,).toBeLessThanOrEqual(statedRoomChars,);
            /**
             Ledger entries written for the stated-room cut call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.outcome,).toBe('answered',);
            expect(entries[0]?.model,).toBe(FABLE_REPORTED_MODEL,);
          },
          timeout: 30_000,
        },),

        it({
          name: 'falls back from a failing first model to the second and names both in the last line and ledger',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-fallback-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            /**
             Failure reason the first model reports in its stand-in result.
             */
            const failureReason = 'Fable unavailable for fixture';
            await fixture.configure({
              models: {
                fable: {
                  kind: 'fail',
                  reason: failureReason,
                  usage: {
                    input: USAGE_INPUT_FAILURE,
                    cacheCreation: USAGE_CACHE_CREATION_FAILURE,
                    output: USAGE_OUTPUT_FAILURE,
                  },
                },
                opus: {
                  kind: 'answer',
                  answer: 'Fallback answer from the stand-in.',
                  reportedModel: OPUS_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                  usage: {
                    input: USAGE_INPUT_ANSWER,
                    output: USAGE_OUTPUT_ANSWER,
                  },
                },
              },
            },);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Response answered by the fallback model.
             */
            const response = await server.request({
              id: 'call-fallback',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: DIRECT_TOOL_USE_ID, },),
            },);
            /**
             Text and error flag of the fallback result.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(false,);
            expect(outcome.text,).toContain('Fallback answer from the stand-in.',);
            expect(lastLineOf(outcome.text,),).toContain(OPUS_REPORTED_MODEL,);
            expect(lastLineOf(outcome.text,),).toContain('fable',);
            expect(lastLineOf(outcome.text,),).toContain(failureReason,);
            /**
             Ledger entries written for the fallback call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.model,).toBe(OPUS_REPORTED_MODEL,);
            expect(entries[0]?.fallbackReason,).toContain('fable',);
            expect(entries[0]?.fallbackReason,).toContain(failureReason,);
            expect(entries[0]?.tokens,).toBe(FAILURE_TOKENS + ANSWER_TOKENS,);
            expect(entries[0]?.outcome,).toBe('answered',);
            /**
             Invocations the stand-in recorded for both models.
             */
            const invocations = await fixture.invocations();
            expect(invocations,).toHaveLength(2,);
            /**
             Effort the entry file passed on the first attempt.
             */
            const entryEffort = effortArgumentOf(invocations[0]?.args ?? [],);
            if ((typeof entryEffort) !== 'string')
              throw new Error('entry file passed no --effort argument',);
            expect(entryEffort,).not.toBe('',);
            for (const invocation of invocations) {
              expect(effortArgumentOf(invocation.args,),).toBe(entryEffort,);
            }
          },
          timeout: 25_000,
        },),

        it({
          name: 'falls back from a plan-limit refusal and names no reset time in the last line or ledger',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-plan-limit-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'planLimit',
                  exitCode: 1,
                  usage: {
                    input: USAGE_INPUT_FAILURE,
                    cacheCreation: USAGE_CACHE_CREATION_FAILURE,
                    output: USAGE_OUTPUT_FAILURE,
                  },
                },
                opus: {
                  kind: 'answer',
                  answer: 'Plan-limit fallback answer from the stand-in.',
                  reportedModel: OPUS_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                  usage: {
                    input: USAGE_INPUT_ANSWER,
                    output: USAGE_OUTPUT_ANSWER,
                  },
                },
              },
            },);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Response answered by the fallback model.
             */
            const response = await server.request({
              id: 'call-plan-limit-fallback',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: DIRECT_TOOL_USE_ID, },),
            },);
            /**
             Text and error flag of the fallback result.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(false,);
            expect(outcome.text,).toContain('Plan-limit fallback answer from the stand-in.',);
            /**
             Final status line naming the models and the plan-limit reason.
             */
            const lastLine = lastLineOf(outcome.text,);
            expect(lastLine,).toContain(OPUS_REPORTED_MODEL,);
            expect(lastLine,).toContain('fable',);
            expect(lastLine,).toContain('plan-limit-reached',);
            expect(lastLine,).toContain("the plan's usage limit for model fable is reached",);
            expect(lastLine,).not.toContain(PLAN_LIMIT_STAND_IN_RESET_TIME,);
            expect(lastLine,).not.toContain('resets',);
            /**
             Ledger entries written for the plan-limit fallback call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.model,).toBe(OPUS_REPORTED_MODEL,);
            expect(entries[0]?.outcome,).toBe('answered',);
            expect(entries[0]?.fallbackReason,).toContain('fable',);
            expect(entries[0]?.fallbackReason,).toContain('plan-limit-reached',);
            expect(entries[0]?.fallbackReason,).toContain(
              "the plan's usage limit for model fable is reached",
            );
            /**
             Raw ledger file text.
             */
            const rawLedger = await readFile(fixture.ledgerPath, 'utf8',);
            expect(rawLedger,).not.toContain(PLAN_LIMIT_STAND_IN_RESET_TIME,);
            expect(rawLedger,).not.toContain('resets',);
            /**
             Invocations the stand-in recorded for both models.
             */
            const invocations = await fixture.invocations();
            expect(invocations,).toHaveLength(2,);
          },
          timeout: 25_000,
        },),

        it({
          name: 'reports every model failing with each reason and records the exhausted call',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-exhausted-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            /**
             Failure reason the first stand-in model reports.
             */
            const fableReason = 'Fable refused for fixture';
            /**
             Failure reason the second stand-in model reports.
             */
            const opusReason = 'Opus refused for fixture';
            await fixture.configure({
              models: {
                fable: {
                  kind: 'fail',
                  reason: fableReason,
                  usage: {
                    input: USAGE_INPUT_FAILURE,
                    cacheCreation: USAGE_CACHE_CREATION_FAILURE,
                    output: USAGE_OUTPUT_FAILURE,
                  },
                },
                opus: {
                  kind: 'fail',
                  reason: opusReason,
                  usage: {
                    input: USAGE_INPUT_FAILURE,
                    cacheCreation: USAGE_CACHE_CREATION_FAILURE,
                    output: USAGE_OUTPUT_FAILURE,
                  },
                },
              },
            },);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Error response after every model failed.
             */
            const response = await server.request({
              id: 'call-exhausted',
              method: 'tools/call',
              params: toolCallParams({ toolUseId: DIRECT_TOOL_USE_ID, },),
            },);
            /**
             Text and error flag of the exhausted refusal.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(true,);
            expect(outcome.text,).toContain('fable',);
            expect(outcome.text,).toContain(fableReason,);
            expect(outcome.text,).toContain('opus',);
            expect(outcome.text,).toContain(opusReason,);
            expect(outcome.text,).toContain('reviewerModels',);
            expect(outcome.text,).toContain('call the tool again',);
            /**
             Ledger entries written for the exhausted call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.model,).toBeUndefined();
            expect(entries[0]?.fallbackReason,).toContain(fableReason,);
            expect(entries[0]?.fallbackReason,).toContain(opusReason,);
            expect(entries[0]?.tokens,).toBe(2 * FAILURE_TOKENS,);
            expect(entries[0]?.outcome,).toBe('reviewer-exhausted',);
          },
          timeout: 25_000,
        },),

        //endregion Size cut and fallback

        //region Reviewer effort

        it({
          name: 'passes an optional reviewer effort to the first reviewer attempt',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-effort-first-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'answer',
                  answer: DIRECT_ANSWER,
                  reportedModel: FABLE_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                  usage: {
                    input: USAGE_INPUT_ANSWER,
                    output: USAGE_OUTPUT_ANSWER,
                  },
                },
              },
            },);
            /**
             Response for the direct call carrying the effort option.
             */
            const response = await dispatchDirectToolCall({
              fixture,
              toolUseId: DIRECT_TOOL_USE_ID,
              effort: TEST_REVIEWER_EFFORT,
            },);
            /**
             Text and error flag of the tool result.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(false,);
            expect(outcome.text,).toContain(DIRECT_ANSWER,);
            /**
             Invocations the stand-in recorded.
             */
            const invocations = await fixture.invocations();
            expect(invocations,).toHaveLength(1,);
            expect(effortArgumentOf(invocations[0]?.args ?? [],),).toBe(TEST_REVIEWER_EFFORT,);
          },
          timeout: 25_000,
        },),

        it({
          name: 'passes an optional reviewer effort to the attempt after a size refusal',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-effort-cut-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeLongSession(fixture,);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'tooLarge',
                  maxChars: TOO_LARGE_THRESHOLD_CHARS,
                  answer: 'Cut conversation answer from the stand-in.',
                  reportedModel: FABLE_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                  refusalUsage: {
                    input: USAGE_INPUT_REFUSAL,
                    cacheCreation: USAGE_CACHE_CREATION_REFUSAL,
                    output: 0,
                  },
                  answerUsage: {
                    input: USAGE_INPUT_ANSWER,
                    output: USAGE_OUTPUT_ANSWER,
                  },
                },
              },
            },);
            /**
             Response for the long-conversation call carrying the effort option.
             */
            const response = await dispatchDirectToolCall({
              fixture,
              toolUseId: DIRECT_TOOL_USE_ID,
              effort: TEST_REVIEWER_EFFORT,
            },);
            /**
             Text and error flag of the cut review result.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(false,);
            expect(outcome.text,).toContain('Cut conversation answer from the stand-in.',);
            /**
             Invocations the stand-in recorded across the refusal and retry.
             */
            const invocations = await fixture.invocations();
            expect(invocations.length,).toBeGreaterThan(1,);
            for (const invocation of invocations) {
              expect(effortArgumentOf(invocation.args,),).toBe(TEST_REVIEWER_EFFORT,);
            }
          },
          timeout: 30_000,
        },),

        it({
          name: 'passes an optional reviewer effort to the second model after the first fails',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-effort-fallback-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'fail',
                  reason: 'Fable unavailable for fixture',
                  usage: {
                    input: USAGE_INPUT_FAILURE,
                    cacheCreation: USAGE_CACHE_CREATION_FAILURE,
                    output: USAGE_OUTPUT_FAILURE,
                  },
                },
                opus: {
                  kind: 'answer',
                  answer: 'Fallback answer from the stand-in.',
                  reportedModel: OPUS_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                  usage: {
                    input: USAGE_INPUT_ANSWER,
                    output: USAGE_OUTPUT_ANSWER,
                  },
                },
              },
            },);
            /**
             Response answered by the fallback model for the call carrying the effort option.
             */
            const response = await dispatchDirectToolCall({
              fixture,
              toolUseId: DIRECT_TOOL_USE_ID,
              effort: TEST_REVIEWER_EFFORT,
            },);
            /**
             Text and error flag of the fallback result.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(false,);
            expect(outcome.text,).toContain('Fallback answer from the stand-in.',);
            /**
             Invocations the stand-in recorded for both models.
             */
            const invocations = await fixture.invocations();
            expect(invocations,).toHaveLength(2,);
            for (const invocation of invocations) {
              expect(effortArgumentOf(invocation.args,),).toBe(TEST_REVIEWER_EFFORT,);
            }
          },
          timeout: 25_000,
        },),

        it({
          name: 'passes no --effort when no reviewer effort is given',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-effort-absent-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            await fixture.configure({
              models: {
                fable: {
                  kind: 'answer',
                  answer: DIRECT_ANSWER,
                  reportedModel: FABLE_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                  usage: {
                    input: USAGE_INPUT_ANSWER,
                    output: USAGE_OUTPUT_ANSWER,
                  },
                },
              },
            },);
            /**
             Response for the direct call carrying no effort option.
             */
            const response = await dispatchDirectToolCall({
              fixture,
              toolUseId: DIRECT_TOOL_USE_ID,
            },);
            /**
             Text and error flag of the tool result.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(false,);
            expect(outcome.text,).toContain(DIRECT_ANSWER,);
            /**
             Invocations the stand-in recorded.
             */
            const invocations = await fixture.invocations();
            expect(invocations,).toHaveLength(1,);
            expect(invocations[0]?.args,).not.toContain('--effort',);
            expect(effortArgumentOf(invocations[0]?.args ?? [],),).toBe(NO_EFFORT_ARGUMENT,);
          },
          timeout: 25_000,
        },),

        //endregion Reviewer effort

        //region Cancel and concurrency

        it({
          name: 'ends the reviewer process on a cancel and records the cancelled call',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-cancel-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            await fixture.configure({
              models: {
                fable: { kind: 'hang', },
              },
            },);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Request id of the call the test cancels.
             */
            const cancelledId = 'call-cancel';
            server.send({
              jsonrpc: '2.0',
              id: cancelledId,
              method: 'tools/call',
              params: {
                ...toolCallParams({ toolUseId: DIRECT_TOOL_USE_ID, },),
                _meta: {
                  [META_PROTOCOL_VERSION]: PROTOCOL_VERSION,
                  [META_TOOL_USE_ID]: DIRECT_TOOL_USE_ID,
                  progressToken: 'fixture-progress-token',
                },
              },
            },);
            await waitForValue({
              check: function invocationAppeared(): boolean {
                return existsSync(join(fixture.binFolder, 'invocations.jsonl',),);
              },
              description: 'stand-in reviewer start',
            },);
            /**
             Invocation the hanging stand-in recorded.
             */
            const [invocation,] = await fixture.invocations();
            expect(invocation?.pid,).toBeGreaterThan(0,);
            /**
             Process id of the hanging stand-in.
             */
            const reviewerPid = invocation?.pid ?? 0;
            server.send({
              jsonrpc: '2.0',
              method: 'notifications/cancelled',
              params: { requestId: cancelledId, },
            },);
            await waitForValue({
              check: function processGone(): boolean {
                return !existsSync(`/proc/${String(reviewerPid,)}`,);
              },
              description: 'cancelled reviewer process exit',
            },);
            await waitForValue({
              check: async function ledgerWritten(): Promise<boolean> {
                return (await ledgerEntries(fixture,)).length > 0;
              },
              description: 'cancelled call ledger line',
            },);
            /**
             Ledger entries written for the cancelled call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.outcome,).toBe('cancelled',);
            expect(entries[0]?.toolCallId,).toBe(DIRECT_TOOL_USE_ID,);
            expect(server.responseOrder,).not.toContain(cancelledId,);
          },
          timeout: 25_000,
        },),

        it({
          name: 'ends a call at the configured deadline and records reviewer-deadline',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-deadline-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeDirectSession(fixture,);
            await fixture.configure({
              models: {
                fable: { kind: 'hang', },
              },
            },);
            /**
             Server assembled with the short deadline under test.
             */
            const directServer = createAdvisorServer({
              deadlineMs: SHORT_DEADLINE_MS,
              environment: {
                HOME: fixture.home,
                PATH: [
                  fixture.binFolder,
                  dirname(process.execPath,),
                  process.env.PATH ?? '',
                ].join(':',),
                CLAUDE_CODE_SESSION_ID: SESSION_ID,
                CLAUDE_PROJECT_DIR: fixture.project,
              },
              home: fixture.home,
              cwd: fixture.project,
              executable: fixture.standInPath,
            },);
            /**
             Dispatch outcome for the deadline call.
             */
            const dispatch = await directServer.handleMessage({
              jsonrpc: '2.0',
              id: 'call-deadline',
              method: 'tools/call',
              params: {
                name: 'advisor',
                arguments: {},
                _meta: {
                  [META_PROTOCOL_VERSION]: PROTOCOL_VERSION,
                  [META_TOOL_USE_ID]: DIRECT_TOOL_USE_ID,
                  progressToken: 'fixture-progress-token',
                },
              },
            },);
            /**
             Tool-call response from the direct dispatch.
             */
            const response = dispatch as McpResponse;
            /**
             Text and error flag of the deadline refusal.
             */
            const outcome = toolTextOf(response,);
            expect(outcome.isError,).toBe(true,);
            expect(outcome.text,).toContain('deadline',);
            expect(outcome.text,).toContain('Try again',);
            /**
             Ledger entries written for the deadline call.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.outcome,).toBe('reviewer-deadline',);
            expect(entries[0]?.model,).toBeUndefined();
          },
          timeout: 20_000,
        },),

        it({
          name: 'runs two calls side by side with their own answers and ledger lines',
          fn: async () => {
            await using root = await mkdtempDisposable(join(scratchRoot(), 'advisor-server-concurrent-',),);
            const fixture = await createAdvisorFixture(root.path,);
            await writeSessionFile({
              fixture,
              fileName: `${SESSION_ID}.jsonl`,
              records: [
                userRecord({
                  uuid: 'concurrent-user-1',
                  text: 'First concurrent fixture prompt.',
                },),
                assistantToolCallRecord({
                  uuid: 'concurrent-assistant-1',
                  parentUuid: 'concurrent-user-1',
                  toolUseId: DIRECT_TOOL_USE_ID,
                },),
                userRecord({
                  uuid: 'concurrent-user-2',
                  parentUuid: 'concurrent-assistant-1',
                  text: 'Second concurrent fixture prompt.',
                },),
                assistantToolCallRecord({
                  uuid: 'concurrent-assistant-2',
                  parentUuid: 'concurrent-user-2',
                  toolUseId: SECOND_CONCURRENT_TOOL_USE_ID,
                },),
              ],
            },);
            /**
             Marker the first concurrent call carries in its question.
             */
            const markerOne = 'MARKER_ONE';
            /**
             Marker the second concurrent call carries in its question.
             */
            const markerTwo = 'MARKER_TWO';
            /**
             Answer the stand-in returns for the first marker.
             */
            const answerOne = 'Answer for the first concurrent call.';
            /**
             Answer the stand-in returns for the second marker.
             */
            const answerTwo = 'Answer for the second concurrent call.';
            await fixture.configure({
              models: {
                fable: {
                  kind: 'answer',
                  answer: 'Default concurrent answer.',
                  reportedModel: FABLE_REPORTED_MODEL,
                  contextWindow: STAND_IN_CONTEXT_WINDOW,
                  markerAnswers: [
                    {
                      marker: markerOne,
                      answer: answerOne,
                      reportedModel: FABLE_REPORTED_MODEL,
                      contextWindow: STAND_IN_CONTEXT_WINDOW,
                      delayMs: SLOW_ANSWER_DELAY_MS,
                    },
                    {
                      marker: markerTwo,
                      answer: answerTwo,
                      reportedModel: FABLE_REPORTED_MODEL,
                      contextWindow: STAND_IN_CONTEXT_WINDOW,
                    },
                  ],
                },
              },
            },);
            await using server = await startAdvisorServer({ fixture, },);
            /**
             Both concurrent call responses, keyed by call order.
             */
            const [first, second,] = await Promise.all([
              server.request({
                id: 'call-concurrent-1',
                method: 'tools/call',
                params: toolCallParams({
                  toolUseId: DIRECT_TOOL_USE_ID,
                  question: markerOne,
                },),
              },),
              server.request({
                id: 'call-concurrent-2',
                method: 'tools/call',
                params: toolCallParams({
                  toolUseId: SECOND_CONCURRENT_TOOL_USE_ID,
                  question: markerTwo,
                },),
              },),
            ],);
            /**
             Text and error flag of the first call.
             */
            const firstOutcome = toolTextOf(first,);
            /**
             Text and error flag of the second call.
             */
            const secondOutcome = toolTextOf(second,);
            expect(firstOutcome.isError,).toBe(false,);
            expect(secondOutcome.isError,).toBe(false,);
            expect(firstOutcome.text,).toContain(answerOne,);
            expect(firstOutcome.text,).not.toContain(answerTwo,);
            expect(secondOutcome.text,).toContain(answerTwo,);
            expect(secondOutcome.text,).not.toContain(answerOne,);
            expect(server.responseOrder.indexOf('call-concurrent-2',),).toBeLessThan(
              server.responseOrder.indexOf('call-concurrent-1',),
            );
            expect(await fixture.invocations(),).toHaveLength(2,);
            /**
             Ledger entries written for the two concurrent calls.
             */
            const entries = await ledgerEntries(fixture,);
            expect(entries,).toHaveLength(2,);
            /**
             Tool-call ids the two ledger entries recorded.
             */
            const recordedIds = entries.map(function idOf(entry,): unknown {
              return entry.toolCallId;
            },);
            expect(recordedIds,).toContain(DIRECT_TOOL_USE_ID,);
            expect(recordedIds,).toContain(SECOND_CONCURRENT_TOOL_USE_ID,);
          },
          timeout: 30_000,
        },),

        //endregion Cancel and concurrency
      ],
    },),
  ],
},);

//endregion Suite
