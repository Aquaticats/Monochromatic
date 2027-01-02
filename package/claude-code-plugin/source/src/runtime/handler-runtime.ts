import { text, } from 'node:stream/consumers';
import { setTimeout as delay, } from 'node:timers/promises';
import {
  CLAIM_REMOVAL_GRACE_MS,
  type HookRunClaimLifetime,
  type HookRunClaimRemover,
  type HookRunClaimWriter,
  removeHookRunClaim,
  startHookRunClaim,
  waitForClaimRemoval,
  writeHookRunClaim,
} from './hook-run-claim.ts';

/**
 Sentinel returned by writers for hook outputs that intentionally emit no stdout.
 A unique symbol avoids treating an empty string as an out-of-band signal.
 */
const NO_STDOUT: unique symbol = Symbol('claude-code-plugin-runtime/hook-intentionally-emits-no-stdout-bytes',);

/**
 Default bound on one hook process when an entry passes none.

 Derived from the slowest legitimate wait a repository hook carries: the daily
 update notice read in `session-start-housekeeping` is already bounded at
 40,000 ms (`NOTICE_TIMEOUT_MS`), and the measured housekeeping run took 21.74 ms
 (measured 2026-12-15 through the built entry with a startup SessionStart event).
 The 45,000 ms leaves 5,000 ms for that housekeeping beside the notice.
 */
const DEFAULT_HOOK_DEADLINE_MS = 45_000;

/**
 A cancellation handle that clears the deadline timer when its scope exits.
 */
type DeadlineCancellation = Disposable & {
  readonly signal: AbortSignal;
};

/**
 Outcome of a hook invocation whose handler answered before its deadline.
 */
type HookFinishedOutcome = Readonly<{
  state: 'done';
  serialized: WriterOutput;
}>;

/**
 Outcome of a hook invocation whose handler met the deadline.
 */
type HookTimedOutOutcome = Readonly<{
  state: 'timed-out';
}>;

/**
 Outcome of racing one hook invocation against its own deadline.
 */
type HookOutcome = HookFinishedOutcome | HookTimedOutOutcome;

/**
 Builds a cancellation handle whose disposal aborts its timer signal.

 @returns frozen cancellation handle with its signal

 @example
 ```ts
 using cancellation = createDeadlineCancellation();
 ```
 */
function createDeadlineCancellation(): DeadlineCancellation {
  /**
   Abort controller whose signal stops the pending delay timer.
   */
  const controller = new AbortController();
  return Object.freeze({
    signal: controller.signal,
    [Symbol.dispose]: function cancel(): void {
      controller.abort();
    },
  },);
}

/**
 Error thrown inside the deadline race when a hook process uses its whole bound.
 */
class HookDeadlineExceededError extends Error {
  /**
   Builds the error naming the hook and its deadline.

   @param hookName - hook entry name placed in the line

   @param deadlineMs - the bound the hook met in milliseconds
   */
  constructor(
    {
      hookName,
      deadlineMs,
    }: {
      readonly hookName: string;
      readonly deadlineMs: number;
    },
  ) {
    super(`${hookName} met its ${String(deadlineMs,)} ms bound and was stopped; the session continues.`,);
    this.name = 'HookDeadlineExceededError';
  }
}

/**
 Serialized writer result, or {@link NO_STDOUT} when the hook protocol should
 receive no stdout bytes.
 */
type WriterOutput = string | typeof NO_STDOUT;

/**
 Parser converts the raw stdin string into the typed event the handler consumes.
 
 Each parser asserts the trusted JSON shape at its own boundary; inputs come
 from Claude Code's hook dispatch system or from JSON files written by sibling
 hooks in this package, both trusted by contract.
 
 @example
 ```ts
 const parser: Parser<PreToolUseInput> = makeHookInputParser<PreToolUseInput>();
 ```
 */
type Parser<TInput,> = (raw: string,) => TInput;

/**
 Reads one JSON file this package wrote itself, as the shape that file declares.
 */
type OwnedFileParser<TFile,> = (raw: string,) => TFile;

/**
 Serializes a handler response as JSON, which is always a string.

 Narrower than {@link Writer} on purpose: a JSON writer never answers with
 {@link NO_STDOUT}, so callers and tests may treat its result as text.
 */
type JsonWriter<TOutput,> = (output: TOutput,) => string;

/**
 Handler is the pure function at the heart of every hook plugin.
 
 Receives a parsed event and returns the response payload.
 Synchronous or async; the runtime awaits the result.
 */
type HookHandler<TInput, TOutput,> = (
  input: TInput,
  settings?: Readonly<NodeJS.ProcessEnv>,
) => TOutput | Promise<TOutput>;

/**
 Writer serializes the handler output for stdout.
 
 Returns a string written verbatim, or {@link NO_STDOUT} for intentional
 silence. String outputs receive no trailing newline, matching the wire
 convention Claude Code expects.
 */
type Writer<TOutput,> = (output: TOutput,) => WriterOutput;

/**
 Builds the parser every hook handler uses for its own event payload.
 
 One owner for the trusted-JSON rule and its lint suppression: a hook payload
 arrives from the host that dispatched the hook, on stdin, in the shape its
 `hook_event_name` names, so it is asserted rather than re-validated in eighteen
 places. A handler that ever needs validation belongs in this function, not in a
 copy of it.
 
 @returns parser that asserts the raw payload as `TInput`
 
 @example
 ```ts
 const guardrailParser = makeHookInputParser<PreToolUseInput>();
 guardrailParser('{"hook_event_name":"PreToolUse"}');
 ```
 */
function makeHookInputParser<TInput,>(): Parser<TInput> {
  return function parseHookInput(raw: string,): TInput {
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- trusted JSON contract from Claude Code hook system
    return JSON.parse(raw,) as TInput;
  };
}

/**
 Builds the parser used for JSON this package wrote itself: spawn-state records,
 PID mappings, and transcript lines.
 
 Same trusted-JSON rule as {@link makeHookInputParser}, different owner: these
 files are produced by our own hook and CLI code, so a parse failure means a
 truncated write, which callers handle by skipping the record.
 
 @returns parser that asserts the raw file text as `TFile`
 
 @example
 ```ts
 const parseSpawnState = makeOwnedFileParser<SpawnState>();
 parseSpawnState('{"spawnId":"abc"}');
 ```
 */
function makeOwnedFileParser<TFile,>(): OwnedFileParser<TFile> {
  return function parseOwnedJson(raw: string,): TFile {
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- trusted JSON written by this package's own hooks and CLI
    return JSON.parse(raw,) as TFile;
  };
}

/**
 Builds the writer that serializes a handler response for stdout.
 
 One owner for the wire convention: no trailing newline, because the host parses
 the payload strictly. The same suppression-free `JSON.stringify` call serves
 every handler that answers in JSON.
 
 @returns writer that serializes `TOutput` as JSON
 
 @example
 ```ts
 const guardrailWriter = makeJsonWriter<GuardrailOutput>();
 process.stdout.write(guardrailWriter({}));
 ```
 */
function makeJsonWriter<TOutput,>(): JsonWriter<TOutput> {
  return function writeJson(output: TOutput,): string {
    return JSON.stringify(output,);
  };
}

/**
 Writes one hook answer to stdout and waits for the host's pipe to take the
 bytes, so a process that then ends does not cut its answer off.

 @param answer - serialized answer, or {@link NO_STDOUT} for intentional silence

 @example
 ```ts
 await writeHookAnswer({ answer: '{"decision":"allow"}', });
 ```
 */
async function writeHookAnswer({ answer, }: Readonly<{ answer: WriterOutput; }>,): Promise<void> {
  if (answer === NO_STDOUT) return;
  /**
   Write completion, awaited before the process ends so the line reaches the host.
   */
  const written = Promise.withResolvers<void>();
  process.stdout
    .write(
    answer,
    function flushed() {
      written.resolve();
    },
    );
  await written.promise;
}

/**
 Ends the hook process with its written answer already out, even if a hung
 handle of its handler or its claim left the event loop alive.

 @example
 ```ts
 exitHookProcess();
 ```
 */
function exitHookProcess(): never {
  // oxlint-disable-next-line unicorn/no-process-exit -- a hook that met its bound must end even if a hung handle keeps the event loop alive
  process.exit(0,);
}

/**
 The bound one hook entry enforces, checked and defaulted.

 @param name - hook entry name placed in the error

 @param deadlineMs - bound the entry passes, or undefined for the default

 @returns positive finite bound in milliseconds

 @throws TypeError when the bound is not a positive finite number

 @example
 ```ts
 hookDeadlineMsOrThrow({ name: 'hook', deadlineMs: undefined }); // 45000
 ```
 */
function hookDeadlineMsOrThrow({
  name,
  deadlineMs,
}: {
  readonly name: string;
  readonly deadlineMs?: number;
},): number {
  /**
   Bound after the default is applied.
   */
  const resolved = deadlineMs ?? DEFAULT_HOOK_DEADLINE_MS;
  if ((!Number.isFinite(resolved,)) || (resolved <= 0)) {
    throw new TypeError(`hook ${name} deadline must be a positive finite number of milliseconds, got ${String(resolved,)}`,);
  }
  return resolved;
}

/**
 One hook entry's parse, judge and write, with no process or claim around it.

 @param parser - reads the raw event text

 @param handler - judges the parsed event

 @param writer - serializes the answer for the host

 @param raw - raw event text

 @returns serialized answer, or {@link NO_STDOUT} when the entry writes nothing

 @example
 ```ts
 await answerHookEvent({ parser: makeHookInputParser(), handler: async event => ({}), writer: makeJsonWriter(), raw: '{}' }); // '{}'
 ```
 */
async function answerHookEvent<TInput, TOutput,>({
  parser,
  handler,
  writer,
  raw,
}: {
  readonly parser: Parser<TInput>;
  readonly handler: HookHandler<TInput, TOutput>;
  readonly writer: Writer<TOutput>;
  readonly raw: string;
},): Promise<WriterOutput> {
  /**
   Parsed hook event passed to the handler.
   */
  const event = parser(raw,);
  /**
   Handler response, serialized by the writer.
   */
  const output = await handler(event,);
  return writer(output,);
}

/**
 The answer a hook entry gives when it meets its bound, serialized through its writer.

 @param name - hook entry name

 @param deadlineMs - bound the entry met in milliseconds

 @param deadlineAnswer - entry's own answer, absent for the default system message

 @param writer - serializes the entry's answer

 @returns serialized answer, or {@link NO_STDOUT} when the entry writes nothing

 @example
 ```ts
 serializeHookDeadlineAnswer({ name: 'probe', deadlineMs: 150, deadlineAnswer: undefined, writer: makeJsonWriter() });
 ```
 */
function serializeHookDeadlineAnswer<TOutput,>({
  name,
  deadlineMs,
  deadlineAnswer,
  writer,
}: {
  readonly name: string;
  readonly deadlineMs: number;
  readonly deadlineAnswer?: (deadline: {
    readonly hookName: string;
    readonly deadlineMs: number;
  },) => TOutput;
  readonly writer: Writer<TOutput>;
},): WriterOutput {
  if (deadlineAnswer === undefined) {
    return JSON.stringify({
      systemMessage: new HookDeadlineExceededError({
        hookName: name,
        deadlineMs,
      },).message,
    },);
  }
  return writer(deadlineAnswer({
    hookName: name,
    deadlineMs,
  },),);
}

/**
 One hook entry as its host runs it: name, bound, parsers and answer writer.

 @example
 ```ts
 const entry: HookPluginDefinition<PreToolUseInput, GuardrailOutput> = {
   name: 'guardrail',
   parser: guardrailParser,
   handler: guardrailHandler,
   writer: guardrailWriter,
 };
 ```
 */
type HookPluginDefinition<TInput, TOutput,> = {
  readonly name: string;
  readonly deadlineMs?: number;
  readonly deadlineAnswer?: (deadline: {
    readonly hookName: string;
    readonly deadlineMs: number;
  },) => TOutput;
  readonly parser: Parser<TInput>;
  readonly handler: HookHandler<TInput, TOutput>;
  readonly writer: Writer<TOutput>;
};

/**
 Runtime shell for a hook plugin entry script.
 
 Reads stdin to EOF, runs the parser, dispatches to the handler,
 and writes the writer's serialized result to stdout.
 
 Each generated per-plugin entry script consists of importing the handler,
 parser, and writer for that plugin and calling {@link runHookPlugin} once at the
 top level.
 
 @example
 ```ts
 #!/usr/bin/env node
 import { runHookPlugin } from '../runtime/handler-runtime.ts';
 import { guardrailHandler, guardrailParser, guardrailWriter } from '../handler/guardrail.ts';
 await runHookPlugin({
   parser: guardrailParser,
   handler: guardrailHandler,
   writer: guardrailWriter,
 });
 ```
 */
async function runHookPlugin<TInput, TOutput,>(
  {
    name = 'hook',
    deadlineMs = DEFAULT_HOOK_DEADLINE_MS,
    deadlineAnswer,
    waitsOutsideItsProcesses = false,
    parser,
    handler,
    writer,
    writeClaim = writeHookRunClaim,
    removeClaim = removeHookRunClaim,
  }: {
    readonly name?: string;
    readonly deadlineMs?: number;
    /**
     Answer serialized through {@link writer} when the deadline is met,
     instead of the default one-line `systemMessage`; an entry whose silence
     would let an action run unjudged returns its refusal here.
     */
    readonly deadlineAnswer?: (deadline: {
      readonly hookName: string;
      readonly deadlineMs: number;
    },) => TOutput;
    /**
     Whether this entry, by design, can wait longer than two of the CPU
     watcher's intervals on something outside its own processes (a daemon's
     answer over a socket, a service manager, a lock another program holds).
     Such an entry writes the claim a deciding entry writes, so the watcher
     leaves the run alone until its own deadline instead of ending it while it
     waits; an entry that neither decides nor names this writes no claim.
     */
    readonly waitsOutsideItsProcesses?: boolean;
    readonly parser: Parser<TInput>;
    readonly handler: HookHandler<TInput, TOutput>;
    readonly writer: Writer<TOutput>;
    /**
     Writer that places this deciding run's claim; tests hand in one that never
     returns to stand for a stalled drive.
     */
    readonly writeClaim?: HookRunClaimWriter;
    /**
     Remover that takes this deciding run's claim away; tests hand in one that
     never returns to stand for a stalled drive.
     */
    readonly removeClaim?: HookRunClaimRemover;
  },
): Promise<void> {
  /**
   Checked bound this entry enforces.
   */
  const boundMs = hookDeadlineMsOrThrow({
    name,
    deadlineMs,
  },);
  /**
   Cancellation that clears the deadline timer when this scope exits.
   */
  using deadlineCancellation = createDeadlineCancellation();
  /**
   The deadline starts before anything touches a file system or awaits input,
   so a stalled claim write cannot stand in front of the limit.
   */
  const deadline = delay(
    boundMs,
    'timed-out' as const,
    { signal: deadlineCancellation.signal, },
  );
  /**
   Console-sink routing for the hook process. The writer's bytes are the host
   protocol on stdout (Codex parses them strictly, so a trailing log line
   fails every event as `invalid ... JSON output`), so diagnostics go to
   stderr. An explicit `MONOCHROMATIC_LOG_CONSOLE` value still wins.
   */
  process.env
    .MONOCHROMATIC_LOG_CONSOLE ??= 'stderr';
  /**
   The claim this deciding hook writes and removes in the background for the
   watcher, or a handle that withdraws nothing for an entry that does not decide.
   */
  const claim: HookRunClaimLifetime = startHookRunClaim({
    deadlineMs: boundMs,
    env: process.env,
    decides: (deadlineAnswer !== undefined) || waitsOutsideItsProcesses,
    writeClaim,
    removeClaim,
  },);
  /**
   Work one hook invocation does: stdin to EOF, parse, dispatch, serialize output.
   */
  const work: Promise<WriterOutput> = (async function runHookWork(): Promise<WriterOutput> {
    /**
     Full stdin payload from Claude Code, awaited to EOF before parsing.
     */
    const raw = await text(process.stdin,);
    return await answerHookEvent({
      parser,
      handler,
      writer,
      raw,
    },);
  })();
  /**
   Race outcome: the hook finished with its serialized payload, or its deadline elapsed.
   */
  const outcome = await (async function raceOutcome(): Promise<HookOutcome> {
    try {
      return await Promise.race<HookOutcome>([
        work.then(function hookFinished(serialized,): HookOutcome {
          return {
            state: 'done',
            serialized,
          };
        },),
        deadline.then(function deadlineReached(): HookOutcome {
          return { state: 'timed-out', };
        },),
      ],);
    } catch (error) {
      claim.withdraw();
      throw error;
    }
  })();
  if (outcome.state === 'done') {
    claim.withdraw();
    await writeHookAnswer({ answer: outcome.serialized, },);
    if (!(await waitForClaimRemoval({
      lifetime: claim,
      graceMs: CLAIM_REMOVAL_GRACE_MS,
    },))) exitHookProcess();
    return;
  }
  /**
   Answer the host receives when the entry has no answer of its own: one JSON
   line naming the bound and letting the session continue. An entry that can
   decide supplies its refusal through {@link deadlineAnswer} instead.
   */
  const answer = serializeHookDeadlineAnswer({
    name,
    deadlineMs: boundMs,
    ...(deadlineAnswer === undefined ? {} : { deadlineAnswer, }),
    writer,
  },);
  claim.withdraw();
  await writeHookAnswer({ answer, },);
  await waitForClaimRemoval({
    lifetime: claim,
    graceMs: CLAIM_REMOVAL_GRACE_MS,
  },);
  exitHookProcess();
}

export type {
  HookHandler,
  HookPluginDefinition,
  JsonWriter,
  OwnedFileParser,
  Parser,
  Writer,
  WriterOutput,
};

export {
  answerHookEvent,
  DEFAULT_HOOK_DEADLINE_MS,
  hookDeadlineMsOrThrow,
  makeHookInputParser,
  makeJsonWriter,
  makeOwnedFileParser,
  NO_STDOUT,
  runHookPlugin,
  serializeHookDeadlineAnswer,
};
