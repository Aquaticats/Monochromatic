/**
 Runs the built guardrail entry through the installed Claude Code host while a
 watcher of the probe's own runs over a stand-in process tree of the probe's own
 processes. The stand-in tree mirrors only the probe session and its live
 descendants, and names the session `claude` so the watcher sees it.

 The control proves a deciding hook that stands still is not ended by the
 watcher before its own bound is over: the guardrail refusal naming the bound
 arrives and the harmless command never runs. The probe uses a disposable HOME,
 config, workspace and settings file under the suite scratch root; no real
 session, plugin or provider is touched, and only processes the probe started
 are signalled.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  createWatcherFixture,
} from './guardrail-watcher-probe-fixture.ts';
import {
  watcherEnvironment,
} from './guardrail-watcher-probe-watcher-environment.ts';
import {
  probePathExists,
} from './guardrail-watcher-probe-tree.ts';
import {
  MARKER_NAME,
  PROBE_COMMAND,
  runGuardedHost,
} from './guardrail-watcher-probe-host.ts';
import {
  DEFAULT_HOOK_DEADLINE_MS,
} from './handler-runtime.ts';
import {
  STAND_IN_TEXT,
  startStandIn,
} from './hook-deadline-probe-stand-in.ts';

/**
 Milliseconds to wait for the watcher's start line.
 */
const WATCHER_START_TIMEOUT_MS = 10_000;

/**
 Milliseconds to wait for the watcher to stop after SIGTERM.
 */
const WATCHER_STOP_TIMEOUT_MS = 5_000;

/**
 Characters of stdout, stderr and the watcher log kept in a failure message.
 */
const FAILURE_TAIL_CHARS = 1_600;

/**
 Sentinel returned when a line is not one JSON object.
 */
const NOT_A_RECORD = Symbol('guardrail-watcher-probe/line-is-not-a-json-object',);

/**
 Parses one JSON line into an object, or returns {@link NOT_A_RECORD}.

 @param line - line to parse

 @returns the parsed object, or the sentinel

 @example
 ```ts
 parseJsonObject('{"type":"result"}');
 ```
 */
function parseJsonObject(line: string,): Readonly<Record<string, unknown>> | typeof NOT_A_RECORD {
  try {
    /**
     Parsed JSON value before its shape is checked.
     */
    const parsed: unknown = JSON.parse(line,);
    if (((typeof parsed) !== 'object') || (parsed === null)) return NOT_A_RECORD;
    return Object.fromEntries(Object.entries(parsed,),);
  } catch (error) {
    if (error instanceof SyntaxError) return NOT_A_RECORD;
    throw error;
  }
}

/**
 Run the guardrail control against the probe's own watcher and report what happened.

 @returns measured result summary

 @throws when the watcher does not see the run, the refusal is absent, or the
   marker exists

 @example
 ```ts
 console.log(await verifyGuardrailWatcher());
 ```
 */
async function verifyGuardrailWatcher(): Promise<{
  readonly elapsedMs: number;
  readonly markerExists: boolean;
  readonly requests: number;
  readonly refusal: string;
  readonly result: string;
  readonly watcherEndedLines: readonly string[];
}> {
  /**
   Local stand-in whose first request asks for one harmless Bash call, then answers text.
   */
  await using standIn = await startStandIn({
    firstRequestToolCall: {
      toolName: 'Bash',
      toolUseId: 'toolu_guardrail_watcher_probe',
      input: {
        command: PROBE_COMMAND,
        description: 'probe a harmless command',
      },
    },
  },);
  /**
   Disposable workspace holding the host's home, config, settings and stand-in tree.
   */
  await using workspace = await mkdtempDisposable(join(
    scratchRoot(),
    'guardrail-watcher-host-',
  ),);
  /**
   Disposable home folder for the host session and its guardrail record folder.
   */
  const home = join(
    workspace.path,
    'home',
  );
  /**
   Disposable Claude config folder.
   */
  const config = join(
    workspace.path,
    'config',
  );
  /**
   Disposable workspace the host and the harmless command run in.
   */
  const work = join(
    workspace.path,
    'work',
  );
  /**
   Root of the stand-in host the watcher reads.
   */
  const fixtureRoot = join(
    workspace.path,
    'watcher-host',
  );
  await Promise.all([
    mkdir(
      home,
      { recursive: true, },
    ),
    mkdir(
      config,
      { recursive: true, },
    ),
    mkdir(
      work,
      { recursive: true, },
    ),
    mkdir(
      fixtureRoot,
      { recursive: true, },
    ),
  ],);
  /**
   Folder the hook runtime writes its claim to and the watcher reads it from,
   and the runtime folder both derive it from.
   */
  const { runtimeDir, } = await createWatcherFixture({
    root: fixtureRoot,
  },);
  /**
   The watcher entry point run against the stand-in host.
   */
  const watcherPath = join(
    import.meta.dirname,
    '..',
    '..',
    '..',
    '..',
    'claude-cpu-cap',
    'daemon',
    'src',
    'cpu-watch.ts',
  );
  /**
   What the watcher process wrote so far, streams combined.
   */
  const watcherCaptured = { combined: '', };
  /**
   Watcher of the probe's own, over the stand-in proc tree.
   */
  const watcher = spawn(
    process.execPath,
    [watcherPath,],
    {
      env: watcherEnvironment({
        fixtureRoot,
        home,
        runtimeDir,
      },),
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Whether the watcher printed its start line, resolved when it does or exits.
   */
  const watcherStarted = Promise.withResolvers<boolean>();
  /**
   Exit notification of the watcher.
   */
  const watcherExited = Promise.withResolvers<string>();
  watcher.on(
    'exit',
    function onWatcherExit(
      code,
      signal,
    ): void {
      watcherExited.resolve((code === null) ? `signal:${String(signal,)}` : `code:${String(code,)}`,);
      watcherStarted.resolve(false,);
    },
  );
  watcher.stdout
    .on(
    'data',
    function collectWatcherStdout(chunk: Buffer,): void {
      watcherCaptured.combined += String(chunk,);
      if (watcherCaptured.combined
        .includes('WATCHER-STARTED',)) watcherStarted.resolve(true,);
    },
    );
  watcher.stderr
    .on(
    'data',
    function collectWatcherStderr(chunk: Buffer,): void {
      watcherCaptured.combined += String(chunk,);
      if (watcherCaptured.combined
        .includes('WATCHER-STARTED',)) watcherStarted.resolve(true,);
    },
    );
  /**
   Timer that resolves the watcher start wait when its bound is reached.
   */
  const watcherStartTimer = setTimeout(
    function watcherStartTimedOut(): void {
      watcherStarted.resolve(false,);
    },
    WATCHER_START_TIMEOUT_MS,
  );
  /**
   Whether the watcher printed its start line in time.
   */
  const startedOk = await watcherStarted.promise;
  clearTimeout(watcherStartTimer,);
  if (!startedOk) {
    watcher.kill('SIGKILL',);
    /**
     What the watcher wrote before the probe gave up.
     */
    const watcherTail = watcherCaptured.combined
      .slice(-FAILURE_TAIL_CHARS,);
    throw new Error(`the probe watcher did not start: ${watcherTail}`,);
  }
  /**
   What the guarded host run answered.
   */
  const run = await runGuardedHost({
    workspacePath: workspace.path,
    home,
    config,
    work,
    fixtureRoot,
    runtimeDir,
    anthropicBaseUrl: standIn.baseUrl,
  },);
  watcher.kill('SIGTERM',);
  /**
   Timer that kills the watcher if it does not stop on SIGTERM.
   */
  const watcherStopWatchdog = setTimeout(
    function stopHungWatcher(): void {
      watcher.kill('SIGKILL',);
    },
    WATCHER_STOP_TIMEOUT_MS,
  );
  await watcherExited.promise;
  clearTimeout(watcherStopWatchdog,);
  /**
   Lines the watcher wrote that name a run it ended or would end.
   */
  const watcherEndedLines = watcherCaptured.combined
    .split('\n',)
    .filter(function isEndingLine(line,): boolean {
      return line.includes('HOOK-RUN-ENDED',)
        || line.includes('HOOK-RUN-WOULD-END',)
        || line.includes('HOOK-RUN-KILLED',)
        || line.includes('HOOK-RUN-WOULD-KILL',);
    },);
  /**
   Whether the harmless command wrote its marker, which proves it ran unjudged.
   */
  const markerExists = await probePathExists(join(
    work,
    MARKER_NAME,
  ),);
  /**
   Refusal the guardrail entry must return, naming its bound and the retry.
   */
  const expectedRefusal = `guardrail met its ${String(DEFAULT_HOOK_DEADLINE_MS,)} ms bound before it finished judging this call, so the call was refused and did not run. Run the call again.`;
  /**
   The end of the host's stdout, kept for a failure message.
   */
  const stdoutTail = run.captured
    .stdout
    .slice(-FAILURE_TAIL_CHARS,);
  /**
   The end of the host's stderr, kept for a failure message.
   */
  const stderrTail = run.captured
    .stderr
    .slice(-FAILURE_TAIL_CHARS,);
  /**
   The end of the watcher's log, kept for a failure message.
   */
  const watcherTail = watcherCaptured.combined
    .slice(-FAILURE_TAIL_CHARS,);
  if (!run.captured
    .stdout
    .includes(expectedRefusal,)) {
    throw new Error(
      `the host probe saw no guardrail refusal naming its bound; exit=${run.exitText} `
        + `elapsedMs=${String(Math.round(run.elapsedMs,),)} requests=${String(standIn.requestCount(),)} `
        + `marker=${String(markerExists,)} watcherEndedLines=${JSON.stringify(watcherEndedLines,)} `
        + `stdoutTail=${stdoutTail} stderrTail=${stderrTail} watcherTail=${watcherTail}`,
    );
  }
  if (markerExists) {
    throw new Error('the guardrail refused the call, yet the harmless command ran and wrote its marker',);
  }
  if (watcherEndedLines.length > 0) {
    throw new Error(
      `the watcher ended the deciding hook run: ${JSON.stringify(watcherEndedLines,)}`,
    );
  }
  /**
   Result line of the host's stream-json output, or absent when no line parsed.
   */
  const resultLine = run.captured
    .stdout
    .split('\n',)
    .map(function parseLine(line: string,): Readonly<Record<string, unknown>> | typeof NOT_A_RECORD {
      return parseJsonObject(line,);
    },)
    .find(function isResult(message: Readonly<Record<string, unknown>> | typeof NOT_A_RECORD,): boolean {
      return (message !== NOT_A_RECORD) && (message.type === 'result');
    },);
  /**
   The result's text, empty when no result line parsed.
   */
  const resultText = ((resultLine === undefined) || (resultLine === NOT_A_RECORD)
    || ((typeof resultLine.result) !== 'string'))
    ? ''
    : resultLine.result;
  if ((run.exitText !== 'code:0') || (resultText !== STAND_IN_TEXT)
    || (standIn.requestCount() < 2)) {
    throw new Error(
      `the host probe did not complete after the refusal; exit=${run.exitText} `
        + `requests=${String(standIn.requestCount(),)} stdoutTail=${stdoutTail}`,
    );
  }
  return {
    elapsedMs: Math.round(run.elapsedMs,),
    markerExists,
    requests: standIn.requestCount(),
    refusal: expectedRefusal,
    result: resultText,
    watcherEndedLines,
  };
}

/**
 Result summary the verification prints for the reader.
 */
const answer = await verifyGuardrailWatcher();
console.log(JSON.stringify(answer,),);
