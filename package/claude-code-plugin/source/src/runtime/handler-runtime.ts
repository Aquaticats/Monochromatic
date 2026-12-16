import { text, } from 'node:stream/consumers';
import { setTimeout as delay, } from 'node:timers/promises';
import {
  type HookRunClaimWritten,
  removeHookRunClaim,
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
type HookHandler<TInput, TOutput,> = (input: TInput,) => TOutput | Promise<TOutput>;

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
    readonly parser: Parser<TInput>;
    readonly handler: HookHandler<TInput, TOutput>;
    readonly writer: Writer<TOutput>;
    /**
     Writer that places this deciding run's claim; tests hand in one that never
     returns to stand for a stalled drive.
     */
    readonly writeClaim?: (request: Readonly<{
      deadlineMs: number;
      env: Readonly<NodeJS.ProcessEnv>;
    }>) => Promise<HookRunClaimWritten>;
    /**
     Remover that takes this deciding run's claim away; tests hand in one that
     never returns to stand for a stalled drive.
     */
    readonly removeClaim?: (request: Readonly<{
      claim: HookRunClaimWritten;
    }>) => Promise<void>;
  },
): Promise<void> {
  if ((!Number.isFinite(deadlineMs,)) || (deadlineMs <= 0)) {
    throw new TypeError(`hook deadline must be a positive finite number of milliseconds, got ${String(deadlineMs,)}`,);
  }
  /**
   Console-sink routing for the hook process. The writer's bytes are the host
   protocol on stdout (Codex parses them strictly, so a trailing log line
   fails every event as `invalid ... JSON output`), so diagnostics go to
   stderr. An explicit `MONOCHROMATIC_LOG_CONSOLE` value still wins.
   */
  process.env
    .MONOCHROMATIC_LOG_CONSOLE ??= 'stderr';
  /**
   The claim this deciding hook writes about itself for the watcher, or that no
   claim was written.
   */
  const claim: HookRunClaimWritten = deadlineAnswer === undefined
    ? { state: 'unclaimed', }
    : await writeClaim({
      deadlineMs,
      env: process.env,
    },);
  /**
   Removes this run's claim when the hook function leaves its scope, whether it
   finished the work or threw.
   */
  await using claimLifetime = {
    remove: async function removeHookClaim(): Promise<void> {
      await removeClaim({ claim, },);
    },
    [Symbol.asyncDispose]: async function disposeHookClaim(): Promise<void> {
      await removeClaim({ claim, },);
    },
  };
  /**
   Work one hook invocation does: stdin to EOF, parse, dispatch, write output.
   */
  const work: Promise<void> = (async function runHookWork(): Promise<void> {
    /**
     Full stdin payload from Claude Code, awaited to EOF before parsing.
     */
    const raw = await text(process.stdin,);
    /**
     Parsed hook event passed to the plugin handler below.
     */
    const event = parser(raw,);
    /**
     Handler response; serialized by the writer for stdout.
     */
    const output = await handler(event,);
    /**
     Serialized payload from the writer; the sentinel means the hook intentionally
     emits no stdout bytes.
     */
    const serialized = writer(output,);
    if (serialized !== NO_STDOUT) {
      process.stdout
        .write(serialized,);
    }
  })();
  /**
   Cancellation that clears the deadline timer when this scope exits.
   */
  using deadlineCancellation = createDeadlineCancellation();
  /**
   Race outcome: the hook finished, or its deadline elapsed.
   */
  const outcome = await Promise.race([
    work.then(function hookFinished() {
      return 'done' as const;
    },),
    delay(
      deadlineMs,
      'timed-out' as const,
      { signal: deadlineCancellation.signal, },
    ),
  ],);
  if (outcome !== 'timed-out') return;
  /**
   Answer the host receives when the entry has no answer of its own: one JSON
   line naming the bound and letting the session continue. An entry that can
   decide supplies its refusal through {@link deadlineAnswer} instead.
   */
  const answer = deadlineAnswer === undefined
    ? JSON.stringify({
      systemMessage: new HookDeadlineExceededError({
        hookName: name,
        deadlineMs,
      },).message,
    },)
    : writer(deadlineAnswer({
      hookName: name,
      deadlineMs,
    },),);
  if (answer !== NO_STDOUT) {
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
  await claimLifetime.remove();
  // oxlint-disable-next-line unicorn/no-process-exit -- a hook that met its bound must end even if a hung handle keeps the event loop alive
  process.exit(0,);
}

export type {
  HookHandler,
  JsonWriter,
  OwnedFileParser,
  Parser,
  Writer,
  WriterOutput,
};

export {
  DEFAULT_HOOK_DEADLINE_MS,
  makeHookInputParser,
  makeJsonWriter,
  makeOwnedFileParser,
  NO_STDOUT,
  runHookPlugin,
};
