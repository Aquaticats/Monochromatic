/**
 Unit tests for starting a Claude Code reviewer with ordered model fallback.

 Every test drives the built package through a made-up stand-in executable
 written into its own disposable folder;
 no test starts the real `claude`.
 Result fixtures copy field names and sample values from the probe records in
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/`,
 and the answer text is a stand-in.

 @module
 */

import {
  existsSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { setTimeout as realWait, } from 'node:timers/promises';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
  type TestContext,
} from '@monochromatic-dev/test-harness-core/ts';
import { ADVISOR_SYSTEM_PROMPT, } from '@monochromatic-dev/advisor-reviewer-prompt/ts';

import {
  ADVISOR_REVIEWER_MARKER_VALUE,
  ADVISOR_REVIEWER_MARKER_VARIABLE,
  AdvisorReviewerError,
  REVIEWER_DISABLE_ADVISOR_VALUE,
  REVIEWER_DISABLE_ADVISOR_VARIABLE,
  runReviewer,
  type ReviewerRunOptions,
} from '../dist/final/node/index.mjs';

//region Fixtures

//region Types

/**
 Behavior one stand-in model invocation performs.
 */
export type StandInBehavior =
  | {
    /**
     Print a JSON result through `JSON.stringify`.
     */
    readonly kind: 'json';
    /**
     JSON value the stand-in prints.
     */
    readonly result: unknown;
    /**
     Process exit code, defaulting to zero.
     */
    readonly exitCode?: number;
    /**
     Delay before printing, for fallback timing cases.
     */
    readonly delayMs?: number;
    /**
     File whose appearance lets the stand-in print, so a case decides when it answers.
     */
    readonly releaseFile?: string;
    /**
     Text written to standard error before printing.
     */
    readonly stderr?: string;
  }
    | {
    /**
     Print raw standard output text.
     */
      readonly kind: 'raw';
    /**
     Raw standard output text.
     */
      readonly stdout: string;
    /**
     Process exit code, defaulting to zero.
     */
      readonly exitCode?: number;
    /**
     Delay before printing, for fallback timing cases.
     */
      readonly delayMs?: number;
    /**
     Text written to standard error before printing.
     */
      readonly stderr?: string;
    }
    | {
    /**
     Stay alive until the runner cancels or the deadline stops it.
     */
      readonly kind: 'hang';
    /**
     Also spawn a child process that inherits the runner's process group.
     */
      readonly spawnChild?: boolean;
    /**
     Time before the stand-in records its invocation, as a reviewer on a busy machine is slow to start.
     */
      readonly startDelayMs?: number;
    };

/**
 Configuration that decides each stand-in model's behavior.
 */
export type StandInConfig = {
  /**
   Behavior keyed by the `--model` argument.
   */
  readonly models: Readonly<Record<string, StandInBehavior>>;
  /**
   Behavior when no model matches, optional.
   */
  readonly default?: StandInBehavior;
};

/**
 One invocation the stand-in recorded.
 */
export type StandInInvocation = {
  /**
   Arguments after the executable.
   */
  readonly args: readonly string[];
  /**
   Environment the stand-in process received.
   */
  readonly env: Readonly<Record<string, string>>;
  /**
   Whole standard input text the stand-in read.
   */
  readonly stdin: string;
  /**
   Working folder of the stand-in process.
   */
  readonly cwd: string;
  /**
   Process id of the stand-in.
   */
  readonly pid: number;
};

/**
 Ready fixture in one test's disposable folder.
 */
export type ReviewerStandInFixture = {
  /**
   Absolute path to the executable stand-in.
   */
  readonly executable: string;
  /**
   Project folder the reviewer runs in, with a space in its name.
   */
  readonly projectFolder: string;
  /**
   Base environment carrying Claude session variables for filtering tests.
   */
  readonly environment: NodeJS.ProcessEnv;
  /**
   Write a new behavior configuration for later invocations.
   */
  readonly configure: (config: StandInConfig,) => Promise<void>;
  /**
   Read every invocation recorded so far in arrival order.
   */
  readonly invocations: () => readonly StandInInvocation[];
};

//endregion Types

//region Stand-in script

/**
 CommonJS source of the made-up reviewer executable.

 It reads all standard input before recording,
 so a large text is received whole,
 and appends one JSON line per invocation.
 */
const STAND_IN_SOURCE = `#!/usr/bin/env node
const { appendFileSync, existsSync, readFileSync, renameSync, writeFileSync } = require('node:fs');
const { spawn } = require('node:child_process');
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
const config = JSON.parse(readFileSync(join(directory, 'standin-config.json'), 'utf8'));
const behavior = (config.models && config.models[model]) || config.default ||
  { kind: 'raw', stdout: '', exitCode: 0 };
if (behavior.startDelayMs) {
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, behavior.startDelayMs);
}
const record = {
  args,
  env: environment,
  stdin: input,
  cwd: process.cwd(),
  pid: process.pid,
};
appendFileSync(join(directory, 'invocations.jsonl'), JSON.stringify(record) + '\\n');

if (behavior.kind === 'hang') {
  if (behavior.spawnChild) {
    const child = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], {
      stdio: 'ignore',
    });
    // Renamed into place, so a case that sees the file reads the whole number.
    writeFileSync(join(directory, 'child-pids.part'), String(child.pid));
    renameSync(join(directory, 'child-pids.part'), join(directory, 'child-pids.txt'));
  }
  setInterval(() => {}, 1000);
} else if (behavior.kind === 'raw') {
  const run = () => {
    if (behavior.stderr) process.stderr.write(behavior.stderr);
    process.stdout.write(behavior.stdout);
    process.exitCode = behavior.exitCode === undefined ? 0 : behavior.exitCode;
  };
  if (behavior.delayMs) setTimeout(run, behavior.delayMs); else run();
} else if (behavior.kind === 'json') {
  const run = () => {
    if (behavior.stderr) process.stderr.write(behavior.stderr);
    process.stdout.write(JSON.stringify(behavior.result));
    process.exitCode = behavior.exitCode === undefined ? 0 : behavior.exitCode;
  };
  if (behavior.releaseFile) {
    const look = setInterval(() => {
      if (!existsSync(behavior.releaseFile)) return;
      clearInterval(look);
      run();
    }, 5);
  } else if (behavior.delayMs) setTimeout(run, behavior.delayMs); else run();
} else {
  throw new Error('unknown stand-in behavior');
}
`;

//endregion Stand-in script

//region Fixture setup

/**
 Write the stand-in executable and empty folders into one disposable directory.

 @param options - disposable directory path

 @returns ready fixture with executable, project folder, base environment and helpers

 @example
 ```ts
 const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path });
 ```
 */
export async function createReviewerStandIn(
  {
    directory,
  }: {
    readonly directory: string;
  },
): Promise<ReviewerStandInFixture> {
  const executable = join(
    directory,
    'claude-standin.cjs',
  );
  const projectFolder = join(
    directory,
    'caller project',
  );
  await mkdir(
    projectFolder,
    { recursive: true, },
  );
  await writeFile(
    executable,
    STAND_IN_SOURCE,
    'utf8',
  );
  await chmod(
    executable,
    0o755,
  );
  await writeStandInConfig({
    directory,
    config: {
      models: {},
    },
  },);
  const environment: NodeJS.ProcessEnv = {
    PATH: dirname(process.execPath,),
    HOME: directory,
    STANDIN_KEEP: 'kept-value',
    CLAUDECODE: '1',
    CLAUDE_CODE_SESSION_ID: 'calling-session-id',
    CLAUDE_CODE_MESSAGING_SOCKET: '/fixture/messaging.sock',
    CLAUDE_CODE_MESSAGING_TOKEN: 'fixture-messaging-token',
    CLAUDE_CODE_LAUNCHED_BY_SESSION_IDS: 'parent-session-id',
    CLAUDE_CODE_CHILD_NOTES_DIR: '/fixture/child-notes',
    CLAUDE_CODE_ENTRYPOINT: 'cli',
    CLAUDE_CODE_SUBAGENT_MODEL: 'sonnet',
    CLAUDE_PROJECT_DIR: projectFolder,
    CLAUDE_CODE_DISABLE_ADVISOR_TOOL: '0',
    MONOCHROMATIC_DEV_ADVISOR_REVIEWER_RUN: 'outer-value',
  };
  return {
    executable,
    projectFolder,
    environment,
    configure: async function configure(config: StandInConfig,): Promise<void> {
      await writeStandInConfig({
        directory,
        config,
      },);
    },
    invocations: function invocations(): readonly StandInInvocation[] {
      return readInvocations(directory,);
    },
  };
}

/**
 Write one behavior configuration file the stand-in reads.

 @param options - fixture directory and configuration

 @example
 ```ts
 await writeStandInConfig({ directory, config: { models: {} } });
 ```
 */
async function writeStandInConfig(
  {
    directory,
    config,
  }: {
    readonly directory: string;
    readonly config: StandInConfig;
  },
): Promise<void> {
  await writeFile(
    join(
      directory,
      'standin-config.json',
    ),
    JSON.stringify(config,),
    'utf8',
  );
}

//endregion Fixture setup

//region Fixture reads

/**
 Read every invocation line the stand-in appended so far.

 @param directory - fixture directory

 @returns invocations in arrival order, empty before any invocation

 @example
 ```ts
 readInvocations(fixtureDirectory.path);
 ```
 */
export function readInvocations(directory: string,): readonly StandInInvocation[] {
  const path = join(
    directory,
    'invocations.jsonl',
  );
  if (!existsSync(path,))
    return [];
  const text = readFileSync(
    path,
    'utf8',
  );
  // Only whole lines: what follows the last newline is empty, or a record still being written.
  return text
    .split('\n',)
    .slice(
    0,
    -1,
    )
    .filter(function nonEmpty(line,): boolean {
      return line.trim() !== '';
    },)
    .map(function parseInvocation(line,): StandInInvocation {
      const parsed: unknown = JSON.parse(line,);
      if ((!((typeof parsed) === 'object')) || (parsed === null))
        throw new Error('stand-in invocation record is not an object',);
      return parsed as StandInInvocation;
    },);
}

/**
 Wait until a file exists or a deadline passes.

 @param options - file path and absolute deadline

 @returns when the file exists

 @throws Error when the deadline passes first

 @example
 ```ts
 await waitForFile({ path: join(directory, 'child-pids.txt'), deadlineMs: Date.now() + 5000 });
 ```
 */
export async function waitForFile(
  {
    path,
    deadlineMs,
  }: {
    readonly path: string;
    readonly deadlineMs: number;
  },
): Promise<void> {
  while (Date.now() < deadlineMs) {
    if (existsSync(path,))
      return;
    /* oxlint-disable-next-line eslint/no-await-in-loop -- bounded poll waits for the stand-in's own readiness file before the test acts */
    await wait(10,);
  }
  if (existsSync(path,))
    return;
  throw new Error(`stand-in did not write ${path} before its deadline`,);
}

/**
 Read one process id text file the stand-in wrote.

 @param path - file path holding the pid

 @returns parsed process id

 @example
 ```ts
 readPidFile(join(directory, 'child-pids.txt'));
 ```
 */
export function readPidFile(path: string,): number {
  const text = readFileSync(
    path,
    'utf8',
  )
    .trim();
  const pid = Number(text,);
  if ((!Number.isInteger(pid,)) || (pid <= 0))
    throw new Error(`pid file ${path} does not hold a process id`,);
  return pid;
}

//endregion Fixture reads


/**
 Model identifier the caller asks for first.
 */
const FABLE_MODEL = 'fable';

/**
 Model identifier the caller falls back to.
 */
const OPUS_MODEL = 'opus';

/**
 Model name the real run reported under `modelUsage` for Fable.

 Copied from `long-conversation-review-by-fable-result.txt` line 11.
 */
const FABLE_REPORTED_MODEL = 'claude-fable-5-2';

/**
 Context window the real Fable run reported for its model.

 Copied from `long-conversation-review-by-fable-result.txt` line 18.
 */
const FABLE_CONTEXT_WINDOW = 1_000_000;

/**
 Model name the real probe reported under `modelUsage` for Opus.

 Copied from `probes-of-the-reviewer-run.md` question six.
 */
const OPUS_REPORTED_MODEL = 'claude-opus-5-5';

/**
 Answer text the stand-in returns; stand-in text, not a producer capture.
 */
const STAND_IN_ANSWER = 'The reviewer answer from the stand-in.';

/**
 Fallback answer text the stand-in returns; stand-in text.
 */
const FALLBACK_ANSWER = 'The fallback answer from the stand-in.';

/**
 Conversation text sent in most cases; stand-in input.
 */
const CONVERSATION_TEXT = 'user: review this\nassistant: not yet';

/**
 Text holding quotes, newlines and option-like words to prove stdin is not a shell.
 */
const SPECIAL_TEXT = `user: "quoted"\n--model opus\n; rm -rf /\n'single' \`tick\` $HOME \\\\ end`;

/**
 Text longer than a pipe buffer to prove the whole input arrives.

 Stand-in boundary: many systems buffer 64 KiB in a pipe, so this has ample margin.
 */
const LARGE_TEXT = `begin\n${'x'.repeat(200_000,)}\nend`;

/**
 Poll interval for waiting on a stand-in readiness file.
 */
const POLL_INTERVAL_MS = 10;

/**
 Window a test allows for its own file and process waits.
 */
const FIXTURE_WAIT_WINDOW_MS = 5_000;

/**
 Deadline window for ordinary calls.
 */
const ORDINARY_CALL_WINDOW_MS = 30_000;

/**
 Deadline window for the shared-deadline case, in that case's own clock, which moves only when the case moves it.
 */
const DEADLINE_WINDOW_MS = 400;

/**
 How long, in real time, the second stand-in of the shared-deadline case waits before it records itself: longer
 than the whole window, as a reviewer on a busy machine can be.
 */
const SLOW_START_MS = DEADLINE_WINDOW_MS * 2;

/**
 How long, in real time, the shared-deadline case waits for each thing a stand-in does.
 */
const STAND_IN_ACTION_WINDOW_MS = 10_000;

/**
 Build a successful JSON result fixture.

 Field names and numeric values come from
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/long-conversation-review-by-fable-result.txt`
 lines 6 to 17;
 the answer text is a stand-in.

 @param options - answer text and reported model name

 @returns result object the stand-in prints
 */
function successfulResult(
  {
    answer = STAND_IN_ANSWER,
    reportedModel = FABLE_REPORTED_MODEL,
  }: {
    readonly answer?: string;
    readonly reportedModel?: string;
  } = {},
): Record<string, unknown> {
  return {
    type: 'result',
    subtype: 'success',
    is_error: false,
    duration_ms: 322_201,
    duration_api_ms: 321_895,
    ttft_ms: 297_634,
    result: answer,
    stop_reason: 'end_turn',
    terminal_reason: 'completed',
    num_turns: 2,
    usage: {
      input_tokens: 2,
      cache_creation_input_tokens: 347_991,
      cache_read_input_tokens: 0,
      output_tokens: 29_945,
      output_tokens_details: {
        thinking_tokens: 27_206,
      },
    },
    modelUsage: {
      [reportedModel]: {
        inputTokens: 2,
        outputTokens: 29_945,
        cacheCreationInputTokens: 347_991,
        cacheReadInputTokens: 0,
        contextWindow: FABLE_CONTEXT_WINDOW,
        maxOutputTokens: 128_000,
      },
    },
    total_cost_usd: 6.765672,
  };
}

/**
 Result text of the API's prompt-too-long refusal, verbatim from shape two of
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt`,
 captured 2026-12-20 for 2,219,715 characters of serialized conversation.
 */
const API_SIZE_REFUSAL_TEXT = 'Prompt is too long · the request is ~751246 tokens (limit 200000) but this conversation is only ~555416 tokens — the rest is system prompt, tool definitions, and attachment content. A single-exchange conversation cannot be compacted; reduce attached files/tools or start with less context.';

/**
 Build the pre-send input-too-large result fixture.

 Fields copied from the nine-megabyte refusal in
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`
 (probe record lines 198 to 202) beside shape one of
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt`.
 */
function sizeRefusalResult(): Record<string, unknown> {
  return {
    type: 'result',
    subtype: 'success',
    is_error: true,
    result: 'Prompt is too long',
    terminal_reason: 'blocking_limit',
    api_error: 'prompt_too_long',
    api_error_status: null,
    total_cost_usd: 0,
    modelUsage: {},
  };
}

/**
 Build the API input-too-large result fixture from shape two of the record.

 Every field and value is copied from shape two of
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/two-shapes-of-a-size-refusal-from-claude-print.txt`.
 */
function apiSizeRefusalResult(): Record<string, unknown> {
  return {
    is_error: true,
    subtype: 'success',
    terminal_reason: 'prompt_too_long',
    api_error_status: 400,
    api_error_type: 'invalid_request_error',
    stop_reason: 'stop_sequence',
    result: API_SIZE_REFUSAL_TEXT,
    cost: 0,
  };
}

/**
 Build an output-limit cut fixture.

 Fields copied from question five in
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`
 lines 301 to 311.
 */
function outputLimitResult(): Record<string, unknown> {
  return {
    type: 'result',
    subtype: 'success',
    is_error: true,
    stop_reason: 'stop_sequence',
    terminal_reason: 'api_error',
    api_error: 'max_output_tokens',
    num_turns: 4,
    result:
      'API Error: Claude\'s response exceeded the 256 output token maximum. To configure this behavior, set the CLAUDE_CODE_MAX_OUTPUT_TOKENS environment variable.',
    modelUsage: {},
  };
}

/**
 Build a rate-limit error result fixture.

 Fields copied from the local-endpoint stand-in of question six in
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`
 lines 367 to 371;
 that probe called the result a stand-in for a real provider refusal.
 */
function rateLimitErrorResult(): Record<string, unknown> {
  return {
    type: 'result',
    subtype: 'success',
    is_error: true,
    stop_reason: 'stop_sequence',
    terminal_reason: 'api_error',
    api_error_status: 429,
    api_error_type: 'rate_limit_error',
    modelUsage: {},
    result:
      'API Error: Server is temporarily limiting requests (not your usage limit) · Plan limit reached for this account',
  };
}

/**
 Stand-in reset time the plan-limit refusal fixture names in its result text.

 The measurements record withheld the real reset time because reset times the
 harness gives are unreliable; this string stands in for the withheld time so a
 test can show the reason drops it.
 */
const PLAN_LIMIT_STAND_IN_RESET_TIME = '2026-12-21T00:00:00Z';

/**
 Build the plan-limit refusal result fixture.

 Every field and value except the stand-in reset time inside `result` is copied
 from "The plan-limit refusal" of
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/measurements-of-the-reviewer-on-recorded-long-sessions.md`,
 which withheld the reset time.
 */
function planLimitRefusalResult(): Record<string, unknown> {
  return {
    is_error: true,
    subtype: 'success',
    terminal_reason: 'api_error',
    api_error: 'usage_limit_reached',
    api_error_status: 429,
    api_error_type: 'rate_limit_error',
    total_cost_usd: 0,
    result: `You've hit your Fable limit · resets ${PLAN_LIMIT_STAND_IN_RESET_TIME}. Switch to another model, or manage usage credits at https://claude.ai/settings/usage?from=cc_cli_limit_message, to continue.`,
  };
}

/**
 Build an empty-answer result fixture.

 Field shape is the successful result above; the blank result text is a
 stand-in boundary input for an empty answer.
 */
function emptyAnswerResult(): Record<string, unknown> {
  return successfulResult({ answer: '   ', },);
}

/**
 Build the exact argument list the design requires.

 @param options - model and optional effort level

 @returns expected arguments
 */
function expectedArguments(
  {
    model,
    effort,
  }: {
    readonly model: string;
    readonly effort?: string;
  },
): readonly string[] {
  return [
    '--print',
    '--model',
    model,
    '--setting-sources',
    '',
    '--system-prompt',
    ADVISOR_SYSTEM_PROMPT,
    '--tools',
    '',
    '--safe-mode',
    '--strict-mcp-config',
    '--no-session-persistence',
    '--output-format',
    'json',
    ...(effort === undefined ? [] : ['--effort', effort,]),
  ];
}

/**
 Read the `--model` argument from one recorded invocation.

 @param args - recorded argument list

 @returns model argument value

 @throws Error when the argument list carries no model
 */
function modelArgumentOf(args: readonly string[],): string {
  const index = args.indexOf('--model',);
  if ((index === (-1)) || ((index + 1) >= args.length))
    throw new Error('recorded invocation carries no --model value',);
  return args[index + 1] as string;
}

/**
 Build options for one test call against a stand-in fixture.

 @param options - fixture and optional overrides

 @returns reviewer run options
 */
function runOptions(
  {
    fixture,
    models = [FABLE_MODEL, OPUS_MODEL,],
    text = CONVERSATION_TEXT,
    effort,
    signal = new AbortController().signal,
    deadlineAtMs = Date.now() + ORDINARY_CALL_WINDOW_MS,
    executable = fixture.executable,
    environment = fixture.environment,
  }: {
    readonly fixture: ReviewerStandInFixture;
    readonly models?: readonly string[];
    readonly text?: string;
    readonly effort?: string;
    readonly signal?: AbortSignal;
    readonly deadlineAtMs?: number;
    readonly executable?: string;
    readonly environment?: NodeJS.ProcessEnv;
  },
): ReviewerRunOptions {
  return {
    text,
    models,
    cwd: fixture.projectFolder,
    signal,
    deadlineAtMs,
    ...(effort === undefined ? {} : { effort, }),
    executable,
    environment,
  };
}

/**
 Capture the {@link AdvisorReviewerError} a call throws.

 @param promise - reviewer call expected to fail

 @returns the thrown reviewer error

 @throws Error when the call resolves or throws another type
 */
async function reviewerFailureOf(promise: Promise<unknown>,): Promise<AdvisorReviewerError> {
  try {
    await promise;
  }
  catch (error: unknown) {
    if (error instanceof AdvisorReviewerError)
      return error;
    throw new Error('expected an AdvisorReviewerError, but the call threw another value', { cause: error },);
  }
  throw new Error('expected an AdvisorReviewerError, but the call resolved',);
}

/**
 Return whether one process is still present.

 @param pid - process id to probe

 @returns true when the kernel still has the process
 */
function processIsAlive(pid: number,): boolean {
  try {
    process.kill(pid, 0,);
    return true;
  }
  catch (error: unknown) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ESRCH'))
      return false;
    throw error;
  }
}

/**
 Wait until one process is gone or a deadline passes.

 @param options - process id and absolute deadline

 @throws Error when the process is still present at the deadline
 */
async function waitForProcessGone(
  {
    pid,
    deadlineMs,
  }: {
    readonly pid: number;
    readonly deadlineMs: number;
  },
): Promise<void> {
  while (Date.now() < deadlineMs) {
    if (!processIsAlive(pid,))
      return;
    /* oxlint-disable-next-line eslint/no-await-in-loop -- bounded poll waits for the killed process to be reaped before asserting it is gone */
    await wait(POLL_INTERVAL_MS,);
  }
  if (processIsAlive(pid,))
    throw new Error(`process ${String(pid,)} is still alive at the deadline`,);
}

/**
 Wait for both the stand-in invocation record and its child pid file.

 @param options - fixture directory and absolute deadline

 @returns when both files exist
 */
async function waitForStandInReady(
  {
    directory,
    deadlineMs,
  }: {
    readonly directory: string;
    readonly deadlineMs: number;
  },
): Promise<void> {
  await waitForFile({
    path: join(directory, 'invocations.jsonl',),
    deadlineMs,
  },);
  await waitForFile({
    path: join(directory, 'child-pids.txt',),
    deadlineMs,
  },);
}

/**
 Waits in real time until something holds, for a case whose own clock stands still.

 @param what - what is waited for, named in the error

 @param holds - says whether it holds yet

 @throws Error when it does not hold within the window

 @example
 ```ts
 await inRealTime({ what: 'the first invocation', holds: () => fixture.invocations().length === 1, });
 ```
 */
async function inRealTime(
  {
    what,
    holds,
  }: {
    readonly what: string;
    readonly holds: () => boolean;
  },
): Promise<void> {
  /**
   When to give up; `performance.now` is not faked.
   */
  const deadline = performance.now() + STAND_IN_ACTION_WINDOW_MS;
  while (!holds()) {
    if (performance.now() >= deadline)
      throw new Error(`waited in vain for ${what}`,);
    /* oxlint-disable-next-line eslint/no-await-in-loop -- bounded poll; the timers of node:timers/promises are not faked */
    await realWait(POLL_INTERVAL_MS,);
  }
}

/**
 Holds the event loop until a child has exited and is not yet collected.

 @param pid - process number of the child

 @throws Error when it has not exited within the window

 @example
 ```ts
 holdUntilExited(pid,);
 ```
 */
function holdUntilExited(pid: number,): void {
  /**
   When to give up; `performance.now` is not faked.
   */
  const deadline = performance.now() + STAND_IN_ACTION_WINDOW_MS;
  /**
   A cell nothing writes to, waited on as a pause that leaves the event loop held.
   */
  const pause = new Int32Array(new SharedArrayBuffer(4,),);
  // The state letter follows the command name's closing parenthesis; `Z` is exited and not yet collected.
  while (!readFileSync(`/proc/${String(pid,)}/stat`, 'utf8',).includes(') Z ',)) {
    if (performance.now() >= deadline)
      throw new Error(`process ${String(pid,)} did not exit`,);
    Atomics.wait(pause, 0, 0, POLL_INTERVAL_MS,);
  }
}

//endregion Fixtures

//region Tests

await describe({
  name: runReviewer.name,
  children: [
    //region Answer and argument boundary

    it({
      name: 'returns the answer, reported model, tokens, time and exact flags through a stand-in',
      fn: async () => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-answer-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        await fixture.configure({
          models: {
            [FABLE_MODEL]: {
              kind: 'json',
              result: successfulResult({},),
            },
          },
        },);
        const result = await runReviewer(runOptions({ fixture, },),);
        expect(result.status,).toBe('answered',);
        if (result.status !== 'answered')
          throw new Error('expected an answered result',);
        expect(result.answer,).toBe(STAND_IN_ANSWER,);
        expect(result.model,).toBe(FABLE_REPORTED_MODEL,);
        expect(result.requestedModel,).toBe(FABLE_MODEL,);
        expect(result.fallbacks,).toEqual([],);
        expect(result.attempts.length,).toBe(1,);
        const [attempt,] = result.attempts;
        expect(attempt?.model,).toBe(FABLE_MODEL,);
        expect(attempt?.outcome,).toBe('answered',);
        expect(attempt?.reportedModel,).toBe(FABLE_REPORTED_MODEL,);
        expect(attempt?.contextWindow,).toBe(FABLE_CONTEXT_WINDOW,);
        expect(result.contextWindow,).toBe(FABLE_CONTEXT_WINDOW,);
        expect(attempt?.durationMs,).toBeGreaterThanOrEqual(0,);
        expect(attempt?.reportedDurationMs,).toBe(322_201,);
        expect(attempt?.reportedApiDurationMs,).toBe(321_895,);
        expect(attempt?.reportedTtftMs,).toBe(297_634,);
        expect(attempt?.usage,).toEqual({
          inputTokens: 2,
          cacheCreationInputTokens: 347_991,
          cacheReadInputTokens: 0,
          outputTokens: 29_945,
          thinkingTokens: 27_206,
          totalCostUsd: 6.765672,
        },);

        const invocations = fixture.invocations();
        expect(invocations.length,).toBe(1,);
        const [invocation,] = invocations;
        expect(invocation?.args,).toEqual(expectedArguments({ model: FABLE_MODEL, },),);
        expect(invocation?.cwd,).toBe(fixture.projectFolder,);
        expect(invocation?.stdin,).toBe(CONVERSATION_TEXT,);
        expect(invocation?.env[REVIEWER_DISABLE_ADVISOR_VARIABLE],).toBe(
          REVIEWER_DISABLE_ADVISOR_VALUE,
        );
        expect(invocation?.env[ADVISOR_REVIEWER_MARKER_VARIABLE],).toBe(
          ADVISOR_REVIEWER_MARKER_VALUE,
        );
        expect(invocation?.env.STANDIN_KEEP,).toBe('kept-value',);
        expect(invocation?.env.HOME,).toBe(fixtureDirectory.path,);
        expect(invocation?.env.CLAUDECODE,).toBeUndefined();
        expect(invocation?.env.CLAUDE_CODE_SESSION_ID,).toBeUndefined();
        expect(invocation?.env.CLAUDE_CODE_MESSAGING_SOCKET,).toBeUndefined();
        expect(invocation?.env.CLAUDE_CODE_MESSAGING_TOKEN,).toBeUndefined();
        expect(invocation?.env.CLAUDE_CODE_LAUNCHED_BY_SESSION_IDS,).toBeUndefined();
        expect(invocation?.env.CLAUDE_CODE_CHILD_NOTES_DIR,).toBeUndefined();
        expect(invocation?.env.CLAUDE_CODE_ENTRYPOINT,).toBeUndefined();
        expect(invocation?.env.CLAUDE_CODE_SUBAGENT_MODEL,).toBeUndefined();
        expect(invocation?.env.CLAUDE_PROJECT_DIR,).toBeUndefined();
        const claudeNames = Object.keys(invocation?.env ?? {},).filter(
          function startsWithClaude(name,): boolean {
            return name.startsWith('CLAUDE',);
          },
        );
        expect(claudeNames,).toEqual([REVIEWER_DISABLE_ADVISOR_VARIABLE,],);
      },
      timeout: 15_000,
    },),

    it({
      name: 'passes effort and delivers quotes, newlines and option-like words on stdin unchanged',
      fn: async () => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-special-text-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        await fixture.configure({
          models: {
            [FABLE_MODEL]: {
              kind: 'json',
              result: successfulResult({},),
            },
          },
        },);
        const result = await runReviewer(runOptions({
          fixture,
          text: SPECIAL_TEXT,
          effort: 'xhigh',
        },),);
        expect(result.status,).toBe('answered',);
        const [invocation,] = fixture.invocations();
        expect(invocation?.stdin,).toBe(SPECIAL_TEXT,);
        expect(invocation?.args,).toEqual(
          expectedArguments({ model: FABLE_MODEL, effort: 'xhigh', },),
        );
        expect(invocation?.args,).toContain('--effort',);
        expect(invocation?.args,).not.toContain('opus',);
      },
      timeout: 15_000,
    },),

    it({
      name: 'delivers text larger than a pipe buffer whole on stdin',
      fn: async () => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-large-text-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        await fixture.configure({
          models: {
            [FABLE_MODEL]: {
              kind: 'json',
              result: successfulResult({},),
            },
          },
        },);
        const result = await runReviewer(runOptions({
          fixture,
          text: LARGE_TEXT,
        },),);
        expect(result.status,).toBe('answered',);
        const [invocation,] = fixture.invocations();
        expect(invocation?.stdin,).toBe(LARGE_TEXT,);
      },
      timeout: 15_000,
    },),

    //endregion Answer and argument boundary

    //region Non-fallback outcomes

    it({
      name: 'returns input too large at once without asking the next model',
      fn: async () => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-too-large-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        await fixture.configure({
          models: {
            [FABLE_MODEL]: {
              kind: 'json',
              result: sizeRefusalResult(),
              exitCode: 1,
            },
            [OPUS_MODEL]: {
              kind: 'json',
              result: successfulResult({
                answer: FALLBACK_ANSWER,
                reportedModel: OPUS_REPORTED_MODEL,
              },),
            },
          },
        },);
        const result = await runReviewer(runOptions({ fixture, },),);
        expect(result.status,).toBe('input-too-large',);
        if (result.status !== 'input-too-large')
          throw new Error('expected an input-too-large result',);
        expect(result.model,).toBe(FABLE_MODEL,);
        expect(result.reason,).toBe('Prompt is too long',);
        expect(result.attempts.length,).toBe(1,);
        expect(result.attempts[0]?.outcome,).toBe('input-too-large',);
        expect(result.attempts[0]?.exitCode,).toBe(1,);
        const invocations = fixture.invocations();
        expect(invocations.length,).toBe(1,);
        expect(modelArgumentOf(invocations[0]?.args ?? [],),).toBe(FABLE_MODEL,);
      },
      timeout: 15_000,
    },),

    it({
      name: 'returns input too large at once for the API prompt_too_long refusal shape without asking the next model',
      fn: async () => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-api-too-large-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        await fixture.configure({
          models: {
            [FABLE_MODEL]: {
              kind: 'json',
              result: apiSizeRefusalResult(),
              exitCode: 1,
            },
            [OPUS_MODEL]: {
              kind: 'json',
              result: successfulResult({
                answer: FALLBACK_ANSWER,
                reportedModel: OPUS_REPORTED_MODEL,
              },),
            },
          },
        },);
        const result = await runReviewer(runOptions({ fixture, },),);
        expect(result.status,).toBe('input-too-large',);
        if (result.status !== 'input-too-large')
          throw new Error('expected an input-too-large result',);
        expect(result.model,).toBe(FABLE_MODEL,);
        expect(result.reason,).toBe(API_SIZE_REFUSAL_TEXT,);
        expect(result.attempts.length,).toBe(1,);
        expect(result.attempts[0]?.outcome,).toBe('input-too-large',);
        expect(fixture.invocations().length,).toBe(1,);
      },
      timeout: 15_000,
    },),

    it({
      name: 'fails every model and throws an error carrying every attempt',
      fn: async () => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-exhausted-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        await fixture.configure({
          models: {
            [FABLE_MODEL]: {
              kind: 'json',
              result: emptyAnswerResult(),
            },
            [OPUS_MODEL]: {
              kind: 'json',
              result: outputLimitResult(),
              exitCode: 1,
            },
          },
        },);
        const error = await reviewerFailureOf(
          runReviewer(runOptions({ fixture, },),),
        );
        expect(error.kind,).toBe('exhausted',);
        expect(error.attempts.length,).toBe(2,);
        expect(error.attempts.map(function outcomeOf(attempt,) {
          return attempt.outcome;
        },),).toEqual(['empty-answer', 'cut-at-output-limit',],);
        expect(error.message,).toContain(FABLE_MODEL,);
        expect(error.message,).toContain(OPUS_MODEL,);
        expect(fixture.invocations().length,).toBe(2,);
      },
      timeout: 15_000,
    },),

    it({
      name: 'classifies a failure to start and asks the next model before throwing every attempt',
      fn: async () => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-failed-start-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        const missingExecutable = join(fixtureDirectory.path, 'no-such-claude',);
        const error = await reviewerFailureOf(
          runReviewer(runOptions({
            fixture,
            executable: missingExecutable,
          },),),
        );
        expect(error.kind,).toBe('exhausted',);
        expect(error.attempts.length,).toBe(2,);
        expect(error.attempts[0]?.outcome,).toBe('failed-start',);
        expect(error.attempts[1]?.outcome,).toBe('failed-start',);
        expect(error.attempts[0]?.reason,).toContain('could not start',);
        expect(fixture.invocations().length,).toBe(0,);
      },
      timeout: 15_000,
    },),

    it({
      name: 'throws when the model list is empty',
      fn: async () => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-empty-models-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        try {
          await runReviewer(runOptions({
            fixture,
            models: [],
          },),);
        }
        catch (error: unknown) {
          expect(Error.isError(error,),).toBe(true,);
          expect(error instanceof AdvisorReviewerError,).toBe(false,);
          expect((error as Error).message,).toContain('model list is empty',);
          expect(fixture.invocations().length,).toBe(0,);
          return;
        }
        throw new Error('expected the empty model list to throw',);
      },
      timeout: 15_000,
    },),

    //endregion Non-fallback outcomes

    //region Fallback cases

    ...([
      {
        name: 'falls back after a cut-at-output-limit answer',
        behavior: {
          kind: 'json',
          result: outputLimitResult(),
          exitCode: 1,
        } satisfies StandInBehavior,
        outcome: 'cut-at-output-limit',
      },
      {
        name: 'falls back after an answer cut reported by stop_reason max_tokens',
        behavior: {
          kind: 'json',
          result: {
            ...successfulResult({},),
            stop_reason: 'max_tokens',
          },
          exitCode: 0,
        } satisfies StandInBehavior,
        outcome: 'cut-at-output-limit',
      },
      {
        name: 'falls back after an empty answer',
        behavior: {
          kind: 'json',
          result: emptyAnswerResult(),
        } satisfies StandInBehavior,
        outcome: 'empty-answer',
      },
      {
        name: 'falls back after output that is not JSON',
        behavior: {
          kind: 'raw',
          stdout: 'not json at all',
        } satisfies StandInBehavior,
        outcome: 'invalid-json',
      },
      {
        name: 'falls back after an error result',
        behavior: {
          kind: 'json',
          result: rateLimitErrorResult(),
          exitCode: 1,
        } satisfies StandInBehavior,
        outcome: 'error-result',
      },
      {
        name: 'falls back with error-result for a usage_limit_reached refusal missing the recorded fields',
        behavior: {
          kind: 'json',
          result: {
            ...planLimitRefusalResult(),
            api_error_status: 500,
          },
          exitCode: 1,
        } satisfies StandInBehavior,
        outcome: 'error-result',
      },
      {
        name: 'falls back after a prompt_too_long terminal reason lacking the recorded API status',
        behavior: {
          kind: 'json',
          result: {
            ...apiSizeRefusalResult(),
            api_error_status: 500,
          },
          exitCode: 1,
        } satisfies StandInBehavior,
        outcome: 'error-result',
      },
    ] as const).map(function mapFallbackCase(testCase,) {
      return it({
        name: testCase.name,
        fn: async () => {
          await using fixtureDirectory = await mkdtempDisposable(join(
            scratchRoot(),
            'advisor-claude-code-mcp-fallback-',
          ),);
          const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
          await fixture.configure({
            models: {
              [FABLE_MODEL]: testCase.behavior,
              [OPUS_MODEL]: {
                kind: 'json',
                result: successfulResult({
                  answer: FALLBACK_ANSWER,
                  reportedModel: OPUS_REPORTED_MODEL,
                },),
              },
            },
          },);
          const result = await runReviewer(runOptions({ fixture, },),);
          expect(result.status,).toBe('answered',);
          if (result.status !== 'answered')
            throw new Error('expected an answered result',);
          expect(result.answer,).toBe(FALLBACK_ANSWER,);
          expect(result.model,).toBe(OPUS_REPORTED_MODEL,);
          expect(result.requestedModel,).toBe(OPUS_MODEL,);
          expect(result.fallbacks.length,).toBe(1,);
          expect(result.fallbacks[0]?.model,).toBe(FABLE_MODEL,);
          expect(result.fallbacks[0]?.outcome,).toBe(testCase.outcome,);
          expect(result.attempts.length,).toBe(2,);
          expect(result.attempts[0]?.outcome,).toBe(testCase.outcome,);
          expect(result.attempts[1]?.outcome,).toBe('answered',);
          expect(result.attempts[1]?.usage,).toBeDefined();
          expect(result.attempts[0]?.durationMs,).toBeGreaterThanOrEqual(0,);
          expect(result.attempts[1]?.durationMs,).toBeGreaterThanOrEqual(0,);
          const invocations = fixture.invocations();
          expect(invocations.length,).toBe(2,);
          expect(modelArgumentOf(invocations[0]?.args ?? [],),).toBe(FABLE_MODEL,);
          expect(modelArgumentOf(invocations[1]?.args ?? [],),).toBe(OPUS_MODEL,);
          expect(invocations[0]?.stdin,).toBe(CONVERSATION_TEXT,);
          expect(invocations[1]?.stdin,).toBe(CONVERSATION_TEXT,);
        },
        timeout: 15_000,
      },);
    },),

    it({
      name: 'classifies the measured plan-limit refusal by its fields and drops its reset time',
      fn: async () => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-plan-limit-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        await fixture.configure({
          models: {
            [FABLE_MODEL]: {
              kind: 'json',
              result: planLimitRefusalResult(),
              exitCode: 1,
            },
            [OPUS_MODEL]: {
              kind: 'json',
              result: successfulResult({
                answer: FALLBACK_ANSWER,
                reportedModel: OPUS_REPORTED_MODEL,
              },),
            },
          },
        },);
        const result = await runReviewer(runOptions({ fixture, },),);
        expect(result.status,).toBe('answered',);
        if (result.status !== 'answered')
          throw new Error('expected an answered result',);
        expect(result.requestedModel,).toBe(OPUS_MODEL,);
        expect(result.fallbacks.length,).toBe(1,);
        expect(result.fallbacks[0]?.model,).toBe(FABLE_MODEL,);
        expect(result.fallbacks[0]?.outcome,).toBe('plan-limit-reached',);
        expect(result.attempts[0]?.outcome,).toBe('plan-limit-reached',);
        expect(result.attempts[0]?.reason,).toBe(
          "the plan's usage limit for model fable is reached",
        );
        expect(result.attempts[0]?.reason,).not.toContain(PLAN_LIMIT_STAND_IN_RESET_TIME,);
        expect(result.fallbacks[0]?.reason,).toBe(result.attempts[0]?.reason,);
        const invocations = fixture.invocations();
        expect(invocations.length,).toBe(2,);
        expect(modelArgumentOf(invocations[0]?.args ?? [],),).toBe(FABLE_MODEL,);
        expect(modelArgumentOf(invocations[1]?.args ?? [],),).toBe(OPUS_MODEL,);
      },
      timeout: 15_000,
    },),

    //endregion Fallback cases

    //region Deadline and cancellation

    it({
      name: 'cancels the running reviewer and leaves no stand-in process behind',
      fn: async () => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-cancel-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        await fixture.configure({
          models: {
            [FABLE_MODEL]: {
              kind: 'hang',
              spawnChild: true,
            },
            [OPUS_MODEL]: {
              kind: 'json',
              result: successfulResult({
                answer: FALLBACK_ANSWER,
                reportedModel: OPUS_REPORTED_MODEL,
              },),
            },
          },
        },);
        const controller = new AbortController();
        const pending = runReviewer(runOptions({
          fixture,
          signal: controller.signal,
        },),);
        await waitForStandInReady({
          directory: fixtureDirectory.path,
          deadlineMs: Date.now() + FIXTURE_WAIT_WINDOW_MS,
        },);
        controller.abort();
        const error = await reviewerFailureOf(pending,);
        expect(error.kind,).toBe('cancelled',);
        expect(error.attempts.length,).toBe(1,);
        expect(error.attempts[0]?.outcome,).toBe('cancelled',);
        expect(error.attempts[0]?.reason,).toContain('cancelled',);
        expect(fixture.invocations().length,).toBe(1,);
        const standInPid = fixture.invocations()[0]?.pid;
        expect(standInPid,).toBeDefined();
        if (standInPid === undefined)
          throw new Error('stand-in invocation carried no pid',);
        const childPid = readPidFile(join(fixtureDirectory.path, 'child-pids.txt',),);
        const waitDeadline = Date.now() + FIXTURE_WAIT_WINDOW_MS;
        await waitForProcessGone({ pid: standInPid, deadlineMs: waitDeadline, },);
        await waitForProcessGone({ pid: childPid, deadlineMs: waitDeadline, },);
      },
      timeout: 15_000,
    },),

    it({
      name: 'refuses before start when the signal is already aborted',
      fn: async () => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-pre-aborted-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        const controller = new AbortController();
        controller.abort();
        const error = await reviewerFailureOf(
          runReviewer(runOptions({
            fixture,
            signal: controller.signal,
          },),),
        );
        expect(error.kind,).toBe('cancelled',);
        expect(error.attempts,).toEqual([],);
        expect(fixture.invocations().length,).toBe(0,);
      },
      timeout: 15_000,
    },),

    it({
      name: 'refuses before start when the deadline has already passed',
      fn: async () => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-pre-deadline-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        const error = await reviewerFailureOf(
          runReviewer(runOptions({
            fixture,
            deadlineAtMs: Date.now() - 1,
          },),),
        );
        expect(error.kind,).toBe('deadline',);
        expect(error.attempts,).toEqual([],);
        expect(fixture.invocations().length,).toBe(0,);
      },
      timeout: 15_000,
    },),

    //endregion Deadline and cancellation
  ],
},);

// Faked clocks are the whole process's, so these cases are a group of their own, run one at a time.
await describe({
  name: `${runReviewer.name} at its deadline`,
  concurrency: 1,
  children: [
    it({
      name: 'shares one deadline across attempts and stops the running process',
      fn: async ({ sinon, }: TestContext,) => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-deadline-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        /**
         File that lets the first model answer.
         */
        const releaseFile = join(fixtureDirectory.path, 'first-model-may-answer',);
        /**
         File the second model writes once it runs and has started a child of its own.
         */
        const childPidsFile = join(fixtureDirectory.path, 'child-pids.txt',);
        await fixture.configure({
          models: {
            [FABLE_MODEL]: {
              kind: 'json',
              result: outputLimitResult(),
              exitCode: 1,
              releaseFile,
            },
            [OPUS_MODEL]: {
              kind: 'hang',
              spawnChild: true,
              startDelayMs: SLOW_START_MS,
            },
          },
        },);
        /**
         This case's clock: the deadline passes only when the case moves it, however long a stand-in takes to
         start.
         */
        const clock = sinon.useFakeTimers({
          now: Date.now(),
          toFake: [
            'Date',
            'setTimeout',
            'clearTimeout',
          ],
        },);
        /**
         The failure the call ends with.
         */
        const failure = reviewerFailureOf(
          runReviewer(runOptions({
            fixture,
            deadlineAtMs: Date.now() + DEADLINE_WINDOW_MS,
          },),),
        );
        await inRealTime({
          what: 'the first model to be asked',
          holds: () => fixture.invocations().length === 1,
        },);
        // The first model takes half of the shared window.
        await clock.tickAsync(DEADLINE_WINDOW_MS / 2,);
        await writeFile(releaseFile, '', 'utf8',);
        await inRealTime({
          what: 'the second model to run',
          holds: () => existsSync(childPidsFile,),
        },);
        // Only the other half is left: an attempt with a window of its own would still be running after it.
        await clock.tickAsync(DEADLINE_WINDOW_MS / 2,);
        const error = await failure;
        clock.restore();
        expect(error.kind,).toBe('deadline',);
        expect(error.attempts.length,).toBe(2,);
        expect(error.attempts[0]?.outcome,).toBe('cut-at-output-limit',);
        expect(error.attempts[1]?.outcome,).toBe('deadline',);
        expect(error.attempts[1]?.reason,).toContain('deadline',);
        expect(fixture.invocations().length,).toBe(2,);
        const hangingPid = fixture.invocations()[1]?.pid;
        expect(hangingPid,).toBeDefined();
        if (hangingPid === undefined)
          throw new Error('second stand-in invocation carried no pid',);
        const childPid = readPidFile(childPidsFile,);
        const waitDeadline = Date.now() + FIXTURE_WAIT_WINDOW_MS;
        await waitForProcessGone({ pid: hangingPid, deadlineMs: waitDeadline, },);
        await waitForProcessGone({ pid: childPid, deadlineMs: waitDeadline, },);
      },
      timeout: 30_000,
    },),
    it({
      name: 'keeps the answer of a reviewer that had exited when its deadline was reached only later',
      fn: async ({ sinon, }: TestContext,) => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-late-look-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        /**
         File that lets the model answer.
         */
        const releaseFile = join(fixtureDirectory.path, 'model-may-answer',);
        await fixture.configure({
          models: {
            [FABLE_MODEL]: {
              kind: 'json',
              result: successfulResult({
                answer: FALLBACK_ANSWER,
                reportedModel: OPUS_REPORTED_MODEL,
              },),
              releaseFile,
            },
          },
        },);
        /**
         This case's clock.
         */
        const clock = sinon.useFakeTimers({
          now: Date.now(),
          toFake: [
            'Date',
            'setTimeout',
            'clearTimeout',
          ],
        },);
        /**
         The call, which is answered before its deadline.
         */
        const call = runReviewer(runOptions({
          fixture,
          deadlineAtMs: Date.now() + DEADLINE_WINDOW_MS,
        },),);
        await inRealTime({
          what: 'the model to be asked',
          holds: () => fixture.invocations().length === 1,
        },);
        /**
         Process number of the stand-in.
         */
        const pid = fixture.invocations()[0]?.pid ?? 0;
        // From here to the clock's move nothing is awaited, so nothing of the stand-in's end is read first: the
        // deadline is reached by a process that is late to look, as on a busy machine.
        writeFileSync(releaseFile, '',);
        holdUntilExited(pid,);
        clock.tick(DEADLINE_WINDOW_MS,);
        const result = await call;
        clock.restore();
        expect(result.status,).toBe('answered',);
        expect(result.status === 'answered' ? result.answer : '',).toBe(FALLBACK_ANSWER,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'stops at a deadline the first model eats whole, and asks no second model',
      fn: async ({ sinon, }: TestContext,) => {
        await using fixtureDirectory = await mkdtempDisposable(join(
          scratchRoot(),
          'advisor-claude-code-mcp-whole-window-',
        ),);
        const fixture = await createReviewerStandIn({ directory: fixtureDirectory.path, },);
        /**
         File the first model writes once it runs and has started a child of its own.
         */
        const childPidsFile = join(fixtureDirectory.path, 'child-pids.txt',);
        await fixture.configure({
          models: {
            [FABLE_MODEL]: {
              kind: 'hang',
              spawnChild: true,
            },
          },
        },);
        /**
         This case's clock.
         */
        const clock = sinon.useFakeTimers({
          now: Date.now(),
          toFake: [
            'Date',
            'setTimeout',
            'clearTimeout',
          ],
        },);
        /**
         The failure the call ends with.
         */
        const failure = reviewerFailureOf(
          runReviewer(runOptions({
            fixture,
            deadlineAtMs: Date.now() + DEADLINE_WINDOW_MS,
          },),),
        );
        await inRealTime({
          what: 'the first model to run',
          holds: () => existsSync(childPidsFile,),
        },);
        await clock.tickAsync(DEADLINE_WINDOW_MS,);
        const error = await failure;
        clock.restore();
        expect(error.kind,).toBe('deadline',);
        expect(error.attempts.map((attempt,) => [attempt.model, attempt.outcome,],),)
          .toEqual([[FABLE_MODEL, 'deadline',],],);
        expect(fixture.invocations().length,).toBe(1,);
      },
      timeout: 30_000,
    },),
  ],
},);
