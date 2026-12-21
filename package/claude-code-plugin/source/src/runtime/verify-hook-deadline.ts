/**
 Runs one hanging hook through the installed Claude Code host against a local
 deterministic Anthropic Messages stand-in, proving the runtime deadline lets
 the session continue with one JSON line naming the bound.

 The control uses a disposable HOME, config, workspace and settings file under
 the suite scratch root; no real session, plugin, or provider is touched.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { performance, } from 'node:perf_hooks';
import { pathToFileURL, } from 'node:url';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  STAND_IN_TEXT,
  startStandIn,
} from './hook-deadline-probe-stand-in.ts';

/**
 Deadline the generated hanging entry gives its never-settling handler.
 */
const PROBE_DEADLINE_MS = 500;

/**
 Longest the whole host probe may take before its process is killed.
 */
const HOST_PROBE_TIMEOUT_MS = 20_000;

/**
 Characters of stdout or stderr kept in a failure message.
 */
const FAILURE_TAIL_CHARS = 800;

/**
 Sentinel returned when a line is not one JSON object.
 */
const NOT_A_RECORD = Symbol('hook-deadline-probe/line-is-not-a-json-object',);

/**
 Builds the entry whose one handler never settles, wired to the source runtime.

 @param runtimePath - absolute path of `handler-runtime.ts`

 @returns the entry source

 @example
 ```ts
 hangingEntrySource('/repo/package/claude-code-plugin/source/src/runtime/handler-runtime.ts');
 ```
 */
function hangingEntrySource(runtimePath: string,): string {
  /**
   File URL the generated entry imports the runtime from.
   */
  const runtimeUrl = pathToFileURL(runtimePath,)
    .href;
  return [
    `import { runHookPlugin } from ${JSON.stringify(runtimeUrl,)};`,
    'await runHookPlugin({',
    "  name: 'probe-hook',",
    `  deadlineMs: ${String(PROBE_DEADLINE_MS,)},`,
    '  parser: function parse(raw: string): unknown { return JSON.parse(raw); },',
    '  handler: function handle(): Promise<never> { return new Promise(function neverResolve() {}); },',
    '  writer: function write(output: unknown): string { return JSON.stringify(output); },',
    '});',
  ].join('\n',);
}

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
 Runs the host probe and asserts the session continued after the hook bound.

 @returns measured result summary

 @throws when the host fails, hangs, or the deadline line is absent

 @example
 ```ts
 console.log(await verifyHookDeadline());
 ```
 */
async function verifyHookDeadline(): Promise<{
  readonly elapsedMs: number;
  readonly requests: number;
  readonly systemMessage: string;
  readonly result: string;
}> {
  /**
   Local stand-in the host talks to instead of a model provider.
   */
  await using standIn = await startStandIn();
  /**
   Disposable workspace holding the host's home, config and settings.
   */
  await using workspace = await mkdtempDisposable(join(
    scratchRoot(),
    'hook-deadline-host-',
  ),);
  /**
   Disposable home folder for the host session.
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
   Disposable workspace the host runs in.
   */
  const work = join(
    workspace.path,
    'work',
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
  ],);
  /**
   Generated entry whose handler never settles.
   */
  const entryPath = join(
    workspace.path,
    'hanging-entry.ts',
  );
  /**
   Source runtime the generated entry imports.
   */
  const runtimePath = join(
    import.meta.dirname,
    'handler-runtime.ts',
  );
  await writeFile(
    entryPath,
    hangingEntrySource(runtimePath,),
    'utf8',
  );
  /**
   Settings file registering the hanging entry on UserPromptSubmit.
   */
  const settingsPath = join(
    workspace.path,
    'settings.json',
  );
  await writeFile(
    settingsPath,
    JSON.stringify({
      hooks: {
        UserPromptSubmit: [
          {
            hooks: [
              {
                type: 'command',
                command: `${process.execPath} ${entryPath}`,
              },
            ],
          },
        ],
      },
    },),
    'utf8',
  );
  /**
   Start time used to report the probe's wall-clock duration.
   */
  const started = performance.now();
  /**
   Installed Claude Code host running the hanging hook.
   */
  const child = spawn(
    'claude',
    [
      '-p',
      '--settings',
      settingsPath,
      '--output-format',
      'stream-json',
      '--verbose',
      'say ok',
    ],
    {
      cwd: work,
      env: {
        HOME: home,
        CLAUDE_CONFIG_DIR: config,
        DISABLE_AUTOUPDATER: '1',
        ANTHROPIC_BASE_URL: standIn.baseUrl,
        ANTHROPIC_API_KEY: 'stand-in-key',
        LANG: 'C.UTF-8',
        PATH: process.env
          .PATH
          ?? '/usr/local/bin:/usr/bin:/bin',
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Streams captured from the host process.
   */
  const captured = {
    stdout: '',
    stderr: '',
  };
  child.stdout
    .on(
    'data',
    function collectStdout(chunk: Buffer,): void {
      captured.stdout += String(chunk,);
    },
    );
  child.stderr
    .on(
    'data',
    function collectStderr(chunk: Buffer,): void {
      captured.stderr += String(chunk,);
    },
    );
  /**
   Exit notification resolved with the exit status or terminating signal.
   */
  const exited = Promise.withResolvers<string>();
  child.on(
    'exit',
    function onExit(
      code,
      signal,
    ): void {
      exited.resolve((code === null) ? `signal:${String(signal,)}` : `code:${String(code,)}`,);
    },
  );
  /**
   Watchdog that kills a host which outlives the probe.
   */
  const watchdog = setTimeout(
    function stopHungHost(): void {
      child.kill('SIGKILL',);
    },
    HOST_PROBE_TIMEOUT_MS,
  );
  /**
   How the host process ended.
   */
  const exitText = await exited.promise;
  clearTimeout(watchdog,);
  /**
   Wall-clock duration of the host probe.
   */
  const elapsedMs = performance.now() - started;
  /**
   One line the runtime must emit when the hook meets its bound.
   */
  const expectedLine = `probe-hook met its ${String(PROBE_DEADLINE_MS,)} ms bound and was stopped; the session continues.`;
  if (!captured.stdout
    .includes(expectedLine,)) {
    throw new Error(
      `the host probe saw no deadline line; exit=${exitText} `
        + `stdoutTail=${captured.stdout
          .slice(-FAILURE_TAIL_CHARS,)} stderrTail=${captured.stderr
            .slice(-FAILURE_TAIL_CHARS,)}`,
    );
  }
  /**
   Result line of the host's stream-json output, or absent when no line parsed.
   */
  const resultLine = captured.stdout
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
  if ((exitText !== 'code:0') || (resultText !== STAND_IN_TEXT)
    || (standIn.requestCount() === 0)) {
    throw new Error(
      `the host probe did not complete after the deadline; exit=${exitText} `
        + `requests=${String(standIn.requestCount(),)} stdoutTail=${captured.stdout
          .slice(-FAILURE_TAIL_CHARS,)}`,
    );
  }
  return {
    elapsedMs: Math.round(elapsedMs,),
    requests: standIn.requestCount(),
    systemMessage: expectedLine,
    result: resultText,
  };
}

/**
 Result summary the verification prints for the reader.
 */
const answer = await verifyHookDeadline();
console.log(JSON.stringify(answer,),);
