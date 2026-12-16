/**
 Runs the built guardrail entry through the installed Claude Code host with a
 judgement that never ends, proving the call is refused after the runtime bound
 and never runs.

 The control uses a disposable HOME, config, workspace and settings file under
 the suite scratch root; no real session, plugin, or provider is touched. A
 FIFO at the guardrail poll record path makes the judgement hang, and the
 local stand-in answers the host with one harmless Bash call, `touch
 guardrail-ran`.

 @module
 */

import {
  spawn,
  execFile
} from 'node:child_process';
import { promisify, } from 'node:util';
import {
  access,
  mkdir,
  mkdtempDisposable,
  open,
  realpath,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  createHash,
  randomUUID,
} from 'node:crypto';
import { join, } from 'node:path';
import { performance, } from 'node:perf_hooks';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  STAND_IN_TEXT,
  startStandIn,
} from './hook-deadline-probe-stand-in.ts';

/**
 Deadline the guardrail entry uses by default, named by its refusal.
 */
const GUARDRAIL_DEADLINE_MS = 45_000;

/**
 Longest the whole host probe may take before its process is killed.
 */
const HOST_PROBE_TIMEOUT_MS = 120_000;

/**
 Milliseconds after the host starts before the FIFO write end is closed.

 The hook's judgement stays blocked until the runtime's 45,000 ms bound answers;
 closing just after that bound lets the hook process finish exiting once its
 answer is written.
 */
const FIFO_RELEASE_AFTER_MS = 50_000;

/**
 Host-side timeout the control registers for its PreToolUse hook, in seconds.

 A value above the runtime's 45,000 ms bound keeps the host's own hook timeout
 from ending the entry before its runtime deadline answers.
 */
const HOST_HOOK_TIMEOUT_SECONDS = 120;

/**
 Characters of stdout or stderr kept in a failure message.
 */
const FAILURE_TAIL_CHARS = 1_200;

/**
 Command the scripted model asks the host to run, whose side effect is the marker.
 */
const PROBE_COMMAND = 'touch guardrail-ran';

/**
 Marker file the harmless command creates when it runs.
 */
const MARKER_NAME = 'guardrail-ran';

/**
 Sentinel returned when a line is not one JSON object.
 */
const NOT_A_RECORD = Symbol('guardrail-hook-deadline-probe/line-is-not-a-json-object',);

/**
 Promisified `execFile`, typed through Node's own adapter contract, for `mkfifo`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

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
 Reports whether a path exists.

 @param path - absolute path to check

 @returns whether access succeeded
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  } catch (error) {
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT')) {
      return false;
    }
    throw error;
  }
}

/**
 Runs the guardrail control and asserts the refusal and the absent marker.

 @returns measured result summary

 @throws when the host fails, hangs, the refusal is absent, or the marker exists

 @example
 ```ts
 console.log(await verifyGuardrailDeadline());
 ```
 */
async function verifyGuardrailDeadline(): Promise<{
  readonly elapsedMs: number;
  readonly requests: number;
  readonly refusal: string;
  readonly result: string;
}> {
  /**
   Local stand-in whose first request asks for one harmless Bash call, then answers text.
   */
  await using standIn = await startStandIn({
    firstRequestToolCall: {
      toolName: 'Bash',
      toolUseId: 'toolu_guardrail_probe',
      input: {
        command: PROBE_COMMAND,
        description: 'probe a harmless command',
      },
    },
  },);
  /**
   Disposable workspace holding the host's home, config and settings.
   */
  await using workspace = await mkdtempDisposable(join(
    scratchRoot(),
    'guardrail-hook-deadline-host-',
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
   Disposable folder holding the guardrail poll record FIFO.
   */
  const recordFolder = join(
    home,
    '.local',
    'state',
    'monochromatic',
    'guardrail-poll',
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
      recordFolder,
      { recursive: true, },
    ),
  ],);
  /**
   Session id the host is launched with, which names the guardrail record file.
   */
  const sessionId = randomUUID();
  /**
   Guardrail record file path for the main thread of that session.
   */
  const recordPath = join(
    recordFolder,
    `${createHash('sha256',)
      .update(`${sessionId}\n`,)
      .digest('hex',)}.json`,
  );
  await promisifyExecFile(execFile,)(
    'mkfifo',
    [recordPath,],
  );
  /**
   Holder of the FIFO's write end, so the hook's read blocks waiting for data
   rather than its open blocking a threadpool thread that process.exit waits on.
   */
  await using recordFifoWriter = await open(
    recordPath,
    'r+',
  );
  /**
   Built guardrail entry the settings file registers on PreToolUse.
   */
  const guardrailBundlePath = join(
    import.meta.dirname,
    '..',
    '..',
    '..',
    'guardrail',
    'bundle',
    'node',
    'index.mjs',
  );
  /**
   Installed Claude Code executable found on PATH.
   */
  const installedClaude = (await promisifyExecFile(execFile,)(
    'which',
    ['claude',],
  )).stdout
    .trim();
  /**
   Symlink through which the installed host runs under another process name.

   The workstation's claude-cpu-cap watcher ends a no-progress hook at about
   4,000 ms when the session's comm is `claude` (`package/claude-cpu-cap/daemon/README.md`,
   "What a hook run is"), before the runtime's 45,000 ms bound could answer.
   The control runs the same installed binary through this symlink so the
   watcher does not preempt the bound; the session is still the installed host.
   */
  const probeHost = join(
    workspace.path,
    'probe-host',
  );
  await symlink(
    await realpath(installedClaude,),
    probeHost,
  );
  /**
   Settings file registering the built guardrail entry on PreToolUse.
   */
  const settingsPath = join(
    workspace.path,
    'settings.json',
  );
  await writeFile(
    settingsPath,
    JSON.stringify({
      hooks: {
        PreToolUse: [
          {
            hooks: [
              {
                type: 'command',
                command: `${process.execPath} ${guardrailBundlePath}`,
                timeout: HOST_HOOK_TIMEOUT_SECONDS,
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
   Installed Claude Code host running the hanging guardrail hook.
   */
  const child = spawn(
    probeHost,
    [
      '-p',
      '--settings',
      settingsPath,
      '--output-format',
      'stream-json',
      '--verbose',
      '--session-id',
      sessionId,
      'say ok',
      '--allowedTools',
      'Bash',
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
   Timer that releases the FIFO write end after the runtime deadline has answered.
   */
  const fifoRelease = setTimeout(
    function releaseRecordFifo(): void {
      void recordFifoWriter.close();
    },
    FIFO_RELEASE_AFTER_MS,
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
  clearTimeout(fifoRelease,);
  /**
   Wall-clock duration of the host probe.
   */
  const elapsedMs = performance.now() - started;
  /**
   Refusal the guardrail entry must return, naming its bound and the retry.
   */
  const expectedRefusal = `guardrail met its ${String(GUARDRAIL_DEADLINE_MS,)} ms bound before it finished judging this call, so the call was refused and did not run. Run the call again.`;
  if (!captured.stdout
    .includes(expectedRefusal,)) {
    throw new Error(
      `the host probe saw no guardrail refusal naming its bound; exit=${exitText} `
        + `elapsedMs=${String(Math.round(elapsedMs,),)} requests=${String(standIn.requestCount(),)} `
        + `marker=${String(
          await pathExists(join(
          work,
          MARKER_NAME,
        ),),
        )} stdoutTail=${captured.stdout
          .slice(-FAILURE_TAIL_CHARS,)} stderrTail=${captured.stderr
            .slice(-FAILURE_TAIL_CHARS,)}`,
    );
  }
  if (await pathExists(join(
    work,
    MARKER_NAME,
  ),)) {
    throw new Error('the guardrail refused the call, yet the harmless command ran and wrote its marker',);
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
    || (standIn.requestCount() < 2)) {
    throw new Error(
      `the host probe did not complete after the refusal; exit=${exitText} `
        + `requests=${String(standIn.requestCount(),)} stdoutTail=${captured.stdout
          .slice(-FAILURE_TAIL_CHARS,)}`,
    );
  }
  return {
    elapsedMs: Math.round(elapsedMs,),
    requests: standIn.requestCount(),
    refusal: expectedRefusal,
    result: resultText,
  };
}

/**
 Result summary the verification prints for the reader.
 */
const answer = await verifyGuardrailDeadline();
console.log(JSON.stringify(answer,),);
