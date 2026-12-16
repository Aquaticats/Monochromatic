/**
 Installed Claude Code host run for the guardrail watcher probe, with a FIFO at
 the guardrail poll record path that makes the judgement hang, and a timer that
 refreshes the probe's own stand-in process tree while the host runs.

 Every path is under the probe's disposable workspace and every signal goes only
 to the host process this function started.

 @module
 */

import {
  spawn,
  execFile,
} from 'node:child_process';
import { promisify, } from 'node:util';
import {
  mkdir,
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

import {
  refreshStandInTree,
} from './guardrail-watcher-probe-tree.ts';

/**
 Longest the host probe may take before its process is killed.
 */
const HOST_PROBE_TIMEOUT_MS = 120_000;

/**
 Milliseconds after the host starts before the FIFO write end is closed.
 */
const FIFO_RELEASE_AFTER_MS = 50_000;

/**
 Host-side timeout the control registers for its PreToolUse hook, in seconds.
 */
const HOST_HOOK_TIMEOUT_SECONDS = 120;

/**
 Milliseconds between two refreshes of the stand-in process tree.
 */
const TREE_REFRESH_MS = 50;

/**
 Command the scripted model asks the host to run, whose side effect is the marker.
 */
export const PROBE_COMMAND = 'touch guardrail-ran';

/**
 Marker file the harmless command creates when it runs.
 */
export const MARKER_NAME = 'guardrail-ran';

/**
 Promisified `execFile`, typed through Node's own adapter contract, for `mkfifo`
 and `which`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Refreshes the stand-in tree once, letting a host that ends between reads pass
 without failing the probe.

 @param procRoot - stand-in proc root

 @param sessionPid - process id of the probe host session

 @throws Error when the refresh fails for a reason the probe did not expect
 */
async function refreshTreeOnce({
  procRoot,
  sessionPid,
}: Readonly<{
  procRoot: string;
  sessionPid: number;
}>): Promise<void> {
  try {
    await refreshStandInTree({
      procRoot,
      sessionPid,
    },);
  } catch (error) {
    // The host can end between a refresh's reads; anything else is the probe's own defect.
    if (!(Error.isError(error,))) throw error;
  }
}

/**
 What the guarded host run answered when the host process ended.
 */
export type GuardedHostRun = Readonly<{
  /**
   Exit status or terminating signal, as `code:<n>` or `signal:<name>`.
   */
  exitText: string;
  /**
   Wall-clock duration of the host run in milliseconds.
   */
  elapsedMs: number;
  /**
   Streams the host wrote.
   */
  captured: Readonly<{
    stdout: string;
    stderr: string;
  }>;
}>;

/**
 Runs the installed host through the probe symlink with the built guardrail
 entry registered on PreToolUse, mirroring the live session and its descendants
 into the stand-in tree while it runs.

 @param workspacePath - disposable workspace holding the host's files

 @param home - disposable home folder the host and hook runtime use

 @param config - disposable Claude config folder

 @param work - disposable working folder the host and command run in

 @param fixtureRoot - root of the watcher's stand-in host

 @param runtimeDir - runtime folder handed to the host as `XDG_RUNTIME_DIR`, which
   the hook started by the host derives its claims folder from

 @param anthropicBaseUrl - local stand-in the host talks to for model requests

 @returns what the host wrote, how it ended and how long it ran

 @throws Error when the installed host cannot be found

 @example
 ```ts
 const run = await runGuardedHost({ workspacePath, home, config, work, fixtureRoot, runtimeDir, anthropicBaseUrl });
 ```
 */
export async function runGuardedHost({
  workspacePath,
  home,
  config,
  work,
  fixtureRoot,
  runtimeDir,
  anthropicBaseUrl,
}: Readonly<{
  workspacePath: string;
  home: string;
  config: string;
  work: string;
  fixtureRoot: string;
  runtimeDir: string;
  anthropicBaseUrl: string;
}>): Promise<GuardedHostRun> {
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
    workspacePath,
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
    workspacePath,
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
   Start time used to report the host run's wall-clock duration.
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
        XDG_RUNTIME_DIR: runtimeDir,
        CLAUDE_CONFIG_DIR: config,
        DISABLE_AUTOUPDATER: '1',
        ANTHROPIC_BASE_URL: anthropicBaseUrl,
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
   Session process id the stand-in tree mirrors.
   */
  const sessionPid = child.pid ?? 0;
  /**
   Timer that refreshes the stand-in process tree while the host runs.
   */
  const treeRefresh = setInterval(
    function refreshTree(): void {
      void refreshTreeOnce({
        procRoot: join(
          fixtureRoot,
          'proc',
        ),
        sessionPid,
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
  return {
    exitText,
    elapsedMs: performance.now() - started,
    captured,
  };
}
