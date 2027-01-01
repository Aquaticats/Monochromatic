/**
 Starting an installed watcher copy in a disposable path fixture to prove it can start before the `current` link is moved.

 The copied bundle is run with {@link CHECK_START_ARGUMENT}, so the built watcher resolves its paths, sensors, limits and
 inputs, opens the notification library beside it, logs its start line and exits zero; a copy that cannot open the library
 exits nonzero. Every path a pass could write or signal under is redirected into a temporary directory that this check
 removes, and the bus address names a socket that is not there, so even a copy that ignored the argument could not touch
 the live cgroup, the sample log, the hook-run claims, a real session's processes or the desktop before the check's
 deadline kills it.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { CHECK_START_ARGUMENT, } from './constants.ts';
import { installedDaemonDirectory, } from './installed-daemon-paths.ts';

/**
 Milliseconds after which one start check is killed.

 Sized from five measured starts of the built bundle with `--check-start` under the test fixture paths on
 2026-12-17T16:42:27Z (132, 125, 146, 111 and 149 ms, the measurement in
 `~/temp/agent/the-cpu-watch-runs-from-a-built-copy-scratch/keep/start-check-timing-2026-12-17.txt`): 10 s is over
 sixty times the slowest and still bounds a bundle that hangs before exiting. Those starts loaded no library; loading the
 notification library took 31.8 ms in one program
 (`doc/decision/plain-notify-send-is-deprecated-everywhere.md`, "What was measured").
 */
export const START_CHECK_TIMEOUT_MILLISECONDS = 10_000;

/**
 Prefix of the temporary directory the check creates inside the installed daemon directory.
 */
export const START_CHECK_PROBE_DIRECTORY_PREFIX = '.probe-';

/**
 What one start check found.

 `ok` true means the copy exited zero; false carries the failure text to report beside the old copy that remains
 current.
 */
export type StartCheckOutcome = Readonly<{ ok: true; }> | Readonly<{
  ok: false;
  detail: string;
}>;

/**
 Builds one failure sentence with the output the failed child wrote, when it wrote any.

 @param ending - sentence naming how the child ended

 @param stdout - standard output the child wrote

 @param stderr - standard error the child wrote

 @returns the ending, with trimmed output appended when there was some

 @example
 ```ts
 probeFailureText('exited with status 1', '', 'boom\n',); // 'exited with status 1; output: boom'
 ```
 */
function probeFailureText({
  ending,
  stdout,
  stderr,
}: Readonly<{
  ending: string;
  stdout: string;
  stderr: string;
}>): string {
  /**
   Everything the child wrote, standard error first.
   */
  const output = [
    stderr.trim(),
    stdout.trim(),
  ].filter(function nonEmpty(text,) {
    return text !== '';
  },)
    .join('\n',);
  return output === '' ? ending : `${ending}; output: ${output}`;
}

/**
 Builds the environment a start check gives the copied bundle.

 The home folder is the one being installed into, and every writable or signal-affecting path is inside the
 temporary probe directory. So are the bus address, which leads nowhere, and the data and config folders a notification
 channel would be written to: without them the notification library would find the person's own.
 `CPU_WATCH_HWMON_ROOT` stays at its default so the real host's sensor discovery runs.

 @param home - home folder the installation belongs to

 @param probeDirectory - temporary directory owned by this check

 @returns environment for the child node process

 @example
 ```ts
 startCheckEnvironment({ home: '~', probeDirectory: '~/.../.probe-x', },);
 ```
 */
function startCheckEnvironment({
  home,
  probeDirectory,
}: Readonly<{
  home: string;
  probeDirectory: string;
}>): Readonly<Record<string, string>> {
  /**
   Inherited PATH, or the standard system list when the process has none.
   */
  const { PATH: inheritedPath } = process.env;
  return {
    HOME: home,
    PATH: inheritedPath ?? '/usr/bin:/bin',
    CPU_WATCH_HOOK_RUN_MODE: 'end',
    CPU_WATCH_CAP_FILE: join(
      probeDirectory,
      'threads',
    ),
    CPU_WATCH_CGROUP_FILE: join(
      probeDirectory,
      'cpu.max',
    ),
    CPU_WATCH_IO_WEIGHT_FILE: join(
      probeDirectory,
      'io.weight',
    ),
    CPU_WATCH_IO_BFQ_WEIGHT_FILE: join(
      probeDirectory,
      'io.bfq.weight',
    ),
    CPU_WATCH_PROC_ROOT: join(
      probeDirectory,
      'proc',
    ),
    CPU_WATCH_SAMPLE_DIR: join(
      probeDirectory,
      'samples',
    ),
    CPU_WATCH_HOOK_CLAIMS_DIR: join(
      probeDirectory,
      'claims',
    ),
    DBUS_SESSION_BUS_ADDRESS: `unix:path=${join(
      probeDirectory,
      'no-bus',
    )}`,
    XDG_CONFIG_HOME: join(
      probeDirectory,
      'config',
    ),
    XDG_DATA_HOME: join(
      probeDirectory,
      'data',
    ),
    XDG_RUNTIME_DIR: join(
      probeDirectory,
      'runtime',
    ),
  };
}

/**
 Runs one installed copy with its start check and reports whether it exited zero.

 The child receives only the environment {@link startCheckEnvironment} builds, is killed at the deadline with
 `SIGKILL`, and has its output captured into the failure detail when it does not start.

 @param home - home folder the installation belongs to

 @param nodePath - node executable the service runs the bundle with

 @param copyPath - absolute path of the copied bundle to run

 @param timeoutMilliseconds - deadline for one probe child

 @returns whether the copy started, with the failure text when it did not

 @throws Error when the temporary probe directory cannot be made or removed

 @example
 ```ts
 await checkInstalledDaemonStarts({ home, nodePath, copyPath, timeoutMilliseconds: 10_000, },);
 ```
 */
export async function checkInstalledDaemonStarts({
  home,
  nodePath,
  copyPath,
  timeoutMilliseconds = START_CHECK_TIMEOUT_MILLISECONDS,
}: Readonly<{
  home: string;
  nodePath: string;
  copyPath: string;
  timeoutMilliseconds?: number;
}>): Promise<StartCheckOutcome> {
  /**
   Installed daemon directory holding the temporary probe directory.
   */
  const daemonDirectory = installedDaemonDirectory(home,);
  await mkdir(
    daemonDirectory,
    { recursive: true, },
  );
  /**
   Temporary directory the probe child may write into.
   */
  const probeDirectory = await mkdtemp(join(
    daemonDirectory,
    START_CHECK_PROBE_DIRECTORY_PREFIX,
  ),);
  await mkdir(
    join(
      probeDirectory,
      'proc',
    ),
    { recursive: true, },
  );
  /**
   Cleanup of the temporary directory when this function returns or throws.
   */
  await using _probeCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        probeDirectory,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
  /**
   Environment the child is given.
   */
  const environment = startCheckEnvironment({
    home,
    probeDirectory,
  },);
  /**
   Promise resolved once the probe child ends.
   */
  const {
    promise: outcome,
    resolve,
  } = Promise.withResolvers<StartCheckOutcome>();
  /**
   What the child wrote and whether it has already been judged.
   */
  const captured = {
    stdout: '',
    stderr: '',
    timedOut: false,
    settled: false,
  };
  /**
   The running probe child.
   */
  const child = spawn(
    nodePath,
    [
      copyPath,
      CHECK_START_ARGUMENT,
    ],
    {
      cwd: home,
      env: environment,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  child.stdout
    ?.setEncoding('utf8',);
  child.stderr
    ?.setEncoding('utf8',);
  child.stdout
    ?.on(
    'data',
    function captureStdout(chunk: string,): void {
      captured.stdout += chunk;
    },
    );
  child.stderr
    ?.on(
    'data',
    function captureStderr(chunk: string,): void {
      captured.stderr += chunk;
    },
    );
  /**
   Timer that kills the child at the probe deadline.
   */
  const deadline = setTimeout(
    function killAtDeadline(): void {
      captured.timedOut = true;
      child.kill('SIGKILL',);
    },
    timeoutMilliseconds,
  );
  child.on(
    'error',
    function reportStartFailure(error: unknown,): void {
      if (captured.settled) return;
      captured.settled = true;
      clearTimeout(deadline,);
      resolve({
        ok: false,
        detail: probeFailureText({
          ending: `could not start: ${String(error,)}`,
          stdout: captured.stdout,
          stderr: captured.stderr,
        },),
      },);
    },
  );
  child.on(
    'close',
    function reportEnding(
      exitCode,
      signalName,
    ): void {
      if (captured.settled) return;
      captured.settled = true;
      clearTimeout(deadline,);
      if (captured.timedOut) {
        resolve({
          ok: false,
          detail: probeFailureText({
            ending: `timed out after ${String(timeoutMilliseconds,)} ms`,
            stdout: captured.stdout,
            stderr: captured.stderr,
          },),
        },);
        return;
      }
      if (signalName !== null) {
        resolve({
          ok: false,
          detail: probeFailureText({
            ending: `ended by signal ${signalName}`,
            stdout: captured.stdout,
            stderr: captured.stderr,
          },),
        },);
        return;
      }
      if (exitCode === 0) {
        resolve({ ok: true, },);
        return;
      }
      resolve({
        ok: false,
        detail: probeFailureText({
          ending: `exited with status ${String(exitCode,)}`,
          stdout: captured.stdout,
          stderr: captured.stderr,
        },),
      },);
    },
  );
  return await outcome;
}
