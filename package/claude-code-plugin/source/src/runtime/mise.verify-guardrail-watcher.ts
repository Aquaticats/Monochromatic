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

import {
  spawn,
  execFile,
} from 'node:child_process';
import { promisify, } from 'node:util';
import {
  access,
  lstat,
  mkdir,
  mkdtempDisposable,
  open,
  readFile,
  readlink,
  realpath,
  rename,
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
  DEFAULT_HOOK_DEADLINE_MS,
} from './handler-runtime.ts';
import {
  STAND_IN_TEXT,
  startStandIn,
} from './hook-deadline-probe-stand-in.ts';

/**
 Longest the whole host probe may take before its processes are killed.
 */
const HOST_PROBE_TIMEOUT_MS = 120_000;

/**
 Milliseconds after the host starts before the FIFO write end is closed.

 The hook's judgement stays blocked until the runtime's bound answers; closing
 just after that bound lets the hook process finish exiting once its answer is
 written.
 */
const FIFO_RELEASE_AFTER_MS = 50_000;

/**
 Host-side timeout the control registers for its PreToolUse hook, in seconds.

 A value above the runtime bound keeps the host's own hook timeout from ending
 the entry before its runtime deadline answers.
 */
const HOST_HOOK_TIMEOUT_SECONDS = 120;

/**
 Milliseconds between two refreshes of the stand-in process tree.
 */
const TREE_REFRESH_MS = 50;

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
const NOT_A_RECORD = Symbol('guardrail-watcher-probe/line-is-not-a-json-object',);

/**
 Promisified `execFile`, typed through Node's own adapter contract, for `mkfifo`
 and `which`.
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
 Creates a symbolic link when its path does not exist yet.

 @param target - what the link points at

 @param path - link path
 */
async function symlinkIfAbsent(target: string, path: string,): Promise<void> {
  try {
    await lstat(path,);
  } catch (error) {
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT')) {
      await symlink(target, path,);
      return;
    }
    throw error;
  }
}

/**
 Reads one process's `stat` line from the live proc filesystem.

 @param pid - the process

 @returns its stat line, or an empty string when the process is gone
 */
async function liveStatOf(pid: number,): Promise<string> {
  try {
    return await readFile(`/proc/${String(pid,)}/stat`, 'utf8',);
  } catch (error) {
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT')) {
      return '';
    }
    throw error;
  }
}

/**
 Lists the live descendants of one process by its kernel `children` files.

 @param ancestor - the root process id

 @returns the descendant process ids
 */
async function liveDescendantsOf(ancestor: number,): Promise<number[]> {
  /**
   Descendants collected so far.
   */
  const descendants: number[] = [];
  /**
   Processes whose children are still to be listed.
   */
  const pending = [ancestor,];
  while (pending.length > 0) {
    /**
     Next process to visit.
     */
    const pid = pending.pop();
    if (pid === undefined) break;
    try {
      /**
       Space separated child process ids the kernel reports.
       */
      const text = (await readFile(`/proc/${String(pid,)}/task/${String(pid,)}/children`, 'utf8',)).trim();
      if (text === '') continue;
      for (const childText of text.split(' ',)) {
        /**
         Process id of that child.
         */
        const child = Number(childText,);
        if (!Number.isInteger(child,)) continue;
        descendants.push(child,);
        pending.push(child,);
      }
    } catch (error) {
      if (!(((typeof error) === 'object') && (error !== null)
        && ('code' in error)
        && (error.code === 'ENOENT'))) {
        throw error;
      }
    }
  }
  return descendants;
}

/**
 Creates the stand-in proc tree and the other fixture files the watcher reads.

 @param root - root folder of the stand-in host

 @returns the claims folder the hook runtime and the watcher share
 */
async function createWatcherFixture(root: string,): Promise<string> {
  /**
   The stand-in proc root.
   */
  const procRoot = join(
    root,
    'proc',
  );
  /**
   The cgroup folder the watcher thinks holds `claude-code-bash`.
   */
  const cgroupDir = join(
    root,
    'cgroup',
    'claude-code-bash',
  );
  /**
   Folder the hook runtime writes its claims to.
   */
  const claimsDir = join(
    root,
    'home',
    '.local',
    'state',
    'monochromatic',
    'hook-run-claims',
  );
  await Promise.all([
    mkdir(
      procRoot,
      { recursive: true, },
    ),
    mkdir(
      join(
        procRoot,
        'pressure',
      ),
      { recursive: true, },
    ),
    mkdir(
      cgroupDir,
      { recursive: true, },
    ),
    mkdir(
      join(
        root,
        'hwmon',
      ),
      { recursive: true, },
    ),
    mkdir(
      join(
        root,
        'samples',
      ),
      { recursive: true, },
    ),
  ],);
  await Promise.all([
    symlink(
      '/proc/uptime',
      join(
        procRoot,
        'uptime',
      ),
    ),
    symlink(
      '/proc/meminfo',
      join(
        procRoot,
        'meminfo',
      ),
    ),
    symlink(
      '/proc/loadavg',
      join(
        procRoot,
        'loadavg',
      ),
    ),
    symlink(
      '/proc/cpuinfo',
      join(
        procRoot,
        'cpuinfo',
      ),
    ),
  ],);
  await writeFile(
    join(
      procRoot,
      'pressure',
      'cpu',
    ),
    'some avg10=0.00 avg60=0.00 avg300=0.00 total=0\nfull avg10=0.00 avg60=0.00 avg300=0.00 total=0\n',
  );
  await writeFile(
    join(
      procRoot,
      'pressure',
      'memory',
    ),
    'some avg10=0.00 avg60=0.00 avg300=0.00 total=0\nfull avg10=0.00 avg60=0.00 avg300=0.00 total=0\n',
  );
  await writeFile(
    join(
      root,
      'threads',
    ),
    '1\n',
  );
  await writeFile(
    join(
      cgroupDir,
      'cpu.max',
    ),
    'max 100000\n',
  );
  await writeFile(
    join(
      cgroupDir,
      'io.weight',
    ),
    'default 100\n',
  );
  await writeFile(
    join(
      cgroupDir,
      'io.bfq.weight',
    ),
    'default 100\n',
  );
  return claimsDir;
}

/**
 Mirrors the live session process and its descendants into the stand-in proc
 tree. The session's own `stat` line is rewritten to name the program `claude`
 so the watcher sees the session, while every other file of the session is a
 link to the live one; each descendant is a link to its live proc directory.

 @param procRoot - stand-in proc root

 @param sessionPid - process id of the probe host session
 */
async function refreshStandInTree(procRoot: string, sessionPid: number,): Promise<void> {
  /**
   The session's live `stat` line, empty when the session ended.
   */
  const stat = await liveStatOf(sessionPid,);
  if (stat === '') return;
  /**
   Position of the program name's closing parenthesis.
   */
  const close = stat.lastIndexOf(')',);
  /**
   Position of its opening parenthesis.
   */
  const open = stat.indexOf('(',);
  if ((close === -1) || (open === -1) || (close < open)) return;
  /**
   Directory of the session in the stand-in proc root.
   */
  const sessionDir = join(
    procRoot,
    String(sessionPid,),
  );
  await mkdir(
    sessionDir,
    { recursive: true, },
  );
  await symlinkIfAbsent(`/proc/${String(sessionPid,)}/status`, join(
    sessionDir,
    'status',
  ),);
  await symlinkIfAbsent(`/proc/${String(sessionPid,)}/cgroup`, join(
    sessionDir,
    'cgroup',
  ),);
  try {
    /**
     Target of the live executable link.
     */
    const executable = await readlink(`/proc/${String(sessionPid,)}/exe`,);
    await symlinkIfAbsent(executable, join(
      sessionDir,
      'exe',
    ),);
  } catch (error) {
    if (!(((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && ((error.code === 'ENOENT') || (error.code === 'EACCES')))) {
      throw error;
    }
  }
  /**
   The session's `stat` line with its program name replaced.
   */
  const rewritten = `${String(sessionPid,)} (claude)${stat.slice(
    close + 1,
  )}`;
  /**
   Temporary file this write fills before the rename that publishes it.
   */
  const temporary = join(
    sessionDir,
    '.stat.tmp',
  );
  await writeFile(temporary, rewritten,);
  await rename(
    temporary,
    join(
      sessionDir,
      'stat',
    ),
  );
  for (const child of await liveDescendantsOf(sessionPid,)) {
    await symlinkIfAbsent(`/proc/${String(child,)}`, join(
      procRoot,
      String(child,),
    ),);
  }
}

/**
 Waits for the watcher to print its start line, or to exit early.

 @param captured - what the watcher wrote so far

 @param exited - promise resolved when the watcher exits

 @returns whether the start line arrived
 */
async function waitForWatcherStart(
  captured: { combined: string },
  exited: Promise<string>,
): Promise<boolean> {
  /**
   Timer that resolves the wait when the bound is reached.
   */
  const timeout = Promise.withResolvers<false>();
  /**
   Timer that bounds the wait.
   */
  const timer = setTimeout(
    function timingOut(): void {
      timeout.resolve(false,);
    },
    WATCHER_START_TIMEOUT_MS,
  );
  try {
    return await Promise.race([
      exited.then(function exitedFirst(): false {
        return false;
      },),
      timeout.promise,
      (async function poll(): Promise<boolean> {
        while (!captured.combined.includes('WATCHER-STARTED',)) {
          await new Promise(function pause(resolve,): void {
            setTimeout(resolve, 20,);
          },);
        }
        return true;
      })(),
    ],);
  } finally {
    clearTimeout(timer,);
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
   Folder the hook runtime writes its claim to and the watcher reads it from.
   */
  const claimsDir = await createWatcherFixture(fixtureRoot,);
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
  await mkdir(
    recordFolder,
    { recursive: true, },
  );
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
   Installed Claude Code executable found on PATH.
   */
  const installedClaude = (await promisifyExecFile(execFile,)(
    'which',
    ['claude',],
  )).stdout
    .trim();
  /**
   Symlink through which the installed host runs under another process name,
   so the live watcher of this machine does not see the probe session.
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
      env: {
        HOME: home,
        LANG: 'C.UTF-8',
        PATH: process.env.PATH ?? '/usr/local/bin:/usr/bin:/bin',
        CPU_WATCH_CAP_FILE: join(
          fixtureRoot,
          'threads',
        ),
        CPU_WATCH_CGROUP_FILE: join(
          fixtureRoot,
          'cgroup',
          'claude-code-bash',
          'cpu.max',
        ),
        CPU_WATCH_HOOK_CLAIMS_DIR: claimsDir,
        CPU_WATCH_HOOK_RUN_MODE: 'end',
        CPU_WATCH_HWMON_ROOT: join(
          fixtureRoot,
          'hwmon',
        ),
        CPU_WATCH_IO_BFQ_WEIGHT_FILE: join(
          fixtureRoot,
          'cgroup',
          'claude-code-bash',
          'io.bfq.weight',
        ),
        CPU_WATCH_IO_WEIGHT_FILE: join(
          fixtureRoot,
          'cgroup',
          'claude-code-bash',
          'io.weight',
        ),
        CPU_WATCH_LIMIT_MEMORY_TAKEN_PERCENT: '100',
        CPU_WATCH_LIMIT_SESSION_HOOK_RUN_AGE_S: '1000',
        CPU_WATCH_LIMIT_SESSION_PROCESSES: '10000',
        CPU_WATCH_LIMIT_SESSION_RESIDENT_MIB: '1000000',
        CPU_WATCH_PROC_ROOT: join(
          fixtureRoot,
          'proc',
        ),
        CPU_WATCH_SAMPLE_DIR: join(
          fixtureRoot,
          'samples',
        ),
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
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
    },
  );
  watcher.stdout
    .on(
    'data',
    function collectWatcherStdout(chunk: Buffer,): void {
      watcherCaptured.combined += String(chunk,);
    },
    );
  watcher.stderr
    .on(
    'data',
    function collectWatcherStderr(chunk: Buffer,): void {
      watcherCaptured.combined += String(chunk,);
    },
    );
  if (!(await waitForWatcherStart(watcherCaptured, watcherExited.promise,))) {
    watcher.kill('SIGKILL',);
    throw new Error(`the probe watcher did not start: ${watcherCaptured.combined.slice(-FAILURE_TAIL_CHARS,)}`,);
  }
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
        PATH: process.env.PATH ?? '/usr/local/bin:/usr/bin:/bin',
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
   Timer that refreshes the stand-in process tree while the host runs.
   */
  const treeRefresh = setInterval(
    function refreshTree(): void {
      void refreshStandInTree(join(
        fixtureRoot,
        'proc',
      ), child.pid ?? 0,)
        .catch(function ignoreRefresh(): void {
          // The host can end between a refresh's reads; the next tick is not needed then.
        },);
    },
    TREE_REFRESH_MS,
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
  clearInterval(treeRefresh,);
  /**
   Wall-clock duration of the host probe.
   */
  const elapsedMs = performance.now() - started;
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
      return line.includes('HOOK-RUN-ENDED',) || line.includes('HOOK-RUN-WOULD-END',)
        || line.includes('HOOK-RUN-KILLED',) || line.includes('HOOK-RUN-WOULD-KILL',);
    },);
  /**
   Whether the harmless command wrote its marker, which proves it ran unjudged.
   */
  const markerExists = await pathExists(join(
    work,
    MARKER_NAME,
  ),);
  /**
   Refusal the guardrail entry must return, naming its bound and the retry.
   */
  const expectedRefusal = `guardrail met its ${String(DEFAULT_HOOK_DEADLINE_MS,)} ms bound before it finished judging this call, so the call was refused and did not run. Run the call again.`;
  if (!captured.stdout.includes(expectedRefusal,)) {
    throw new Error(
      `the host probe saw no guardrail refusal naming its bound; exit=${exitText} `
        + `elapsedMs=${String(Math.round(elapsedMs,),)} requests=${String(standIn.requestCount(),)} `
        + `marker=${String(markerExists,)} watcherEndedLines=${JSON.stringify(watcherEndedLines,)} `
        + `stdoutTail=${captured.stdout.slice(-FAILURE_TAIL_CHARS,)} `
        + `stderrTail=${captured.stderr.slice(-FAILURE_TAIL_CHARS,)} `
        + `watcherTail=${watcherCaptured.combined.slice(-FAILURE_TAIL_CHARS,)}`,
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
