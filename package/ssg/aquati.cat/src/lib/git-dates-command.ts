/**
 The absent sentinel and captured-output runner for git and gh commands.
 
 @module
 */

import { spawn as nodeSpawn, } from 'node:child_process';
import { once, } from 'node:events';

import spawn, { type Result, } from 'nano-spawn';

import {
  findRootCached,
  MISE_MONOREPO,
} from '@monochromatic-dev/fs-path-core/ts';

/**
 Sentinel marking a git or GitHub probe that produced no value: no GitHub
 remote, no commit date from the API, or no local commit history. A real,
 unique symbol rather than the empty string, so an absent value can never be
 confused with a genuine (if implausible) empty date or slug.
 */
export const ABSENT: unique symbol = Symbol('git dates probe returned nothing',);

/**
 Result of running a git (or gh) command with stdout captured as UTF-8.
 */
export type CommandResult = Pick<Result, 'stdout' | 'stderr'>;

/**
 Executes a command, returning captured stdout and stderr strings.
 
 Wraps `nano-spawn` so callers see a narrow return type containing only
 the stream fields they consume.
 
 @param cmd - executable name or absolute path
 
 @param args - argument vector passed without shell interpretation
 
 @returns captured stdout and stderr as strings
 
 @throws when the command exits with a non-zero status
 
 @example
 ```ts
 const { stdout } = await runCapture({ cmd: 'git', args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function runCapture(
  {
    cmd,
    args,
    cwd,
  }: {
    readonly cmd: string;
    readonly args: readonly string[];
    readonly cwd?: string;
  },
): Promise<CommandResult> {
  /**
   Destructured spawn result; only stdout and stderr are forwarded to the caller.
   */
  const {
    stdout,
    stderr,
  } = await spawn(
    cmd,
    args,
    { cwd, },
  );
  return {
    stdout,
    stderr,
  };
}

/**
 Runs a program and resolves with its standard output as raw bytes.
 
 `nano-spawn` decodes output as UTF-8 text, but `git cat-file --batch` sizes
 each object in bytes, so its reader needs the bytes before decoding.
 
 @param cmd - executable name
 
 @param args - argument vector passed without shell interpretation
 
 @param input - text written to standard input
 
 @param cwd - directory the program runs in
 
 @returns standard output bytes
 
 @throws when the program cannot start or exits with a non-zero status
 */
async function runCaptureBuffer(
  {
    cmd,
    args,
    input,
    cwd,
  }: {
    readonly cmd: string;
    readonly args: readonly string[];
    readonly input: string;
    readonly cwd: string;
  },
): Promise<Buffer> {
  /**
   Spawned program whose standard streams are read as buffers.
   */
  const child = nodeSpawn(
    cmd,
    args,
    {
      cwd,
      stdio: 'pipe',
    },
  );
  /**
   Destructured streams, non-null because stdio is piped.
   */
  const {
    stdout: stdoutStream,
    stderr: stderrStream,
    stdin: stdinStream,
  } = child;
  /**
   Whether any required standard stream is missing.
   */
  const missingStdout = stdoutStream === null;
  /**
   Whether standard error is missing.
   */
  const missingStderr = stderrStream === null;
  /**
   Whether standard input is missing.
   */
  const missingStdin = stdinStream === null;
  if (missingStdout || missingStderr || missingStdin) {
    throw new Error(`${cmd} could not open piped standard streams`,);
  }
  /**
   Collected standard output chunks.
   */
  const stdout: Buffer[] = [];
  /**
   Collected standard error chunks.
   */
  const stderr: Buffer[] = [];
  stdoutStream.on(
    'data',
    function collectStdout(chunk: Buffer,) {
      stdout.push(chunk,);
    },
  );
  stderrStream.on(
    'data',
    function collectStderr(chunk: Buffer,) {
      stderr.push(chunk,);
    },
  );
  stdinStream.on(
    'error',
    function ignoreBrokenInputPipe() {
      // The close event reports the program's own failure.
    },
  );
  stdinStream.end(
    input,
    'utf8',
  );
  /**
   Close event arguments carrying exit code and signal.
   */
  const closed: unknown = await once(
    child,
    'close',
  );
  /**
   Close event arguments as a narrow unknown list.
   */
  const closedValues: readonly unknown[] = Array.isArray(closed,)
    ? closed
    : [];
  /**
   Exit code taken from the close event.
   */
  const code: unknown = closedValues[0];
  /**
   Signal taken from the close event.
   */
  const signal: unknown = closedValues[1];
  if (code === 0)
    return Buffer.concat(stdout,);
  /**
   Error output that names why the program refused.
   */
  const message = Buffer.concat(stderr,)
    .toString('utf8',)
    .trim();
  /**
   Human-readable exit status for the error message.
   */
  const status = (typeof code) === 'number'
    ? String(code,)
    : (typeof signal) === 'string'
      ? signal
      : 'no status';
  throw new Error(
    `${cmd} exited with ${status}: ${message}`,
  );
}

/**
 Runs git with an input and returns raw standard output bytes.
 
 @param args - git subcommand and arguments
 
 @param input - text written to standard input
 
 @param repoDir - directory to run git in, absent for the repository root
 
 @returns standard output bytes
 
 @example
 ```ts
 const bytes = await runGitBuffer({ args: ['cat-file', '--batch'], input: `${sha}\n` });
 ```
 */
export async function runGitBuffer(
  {
    args,
    input,
    repoDir,
  }: {
    readonly args: readonly string[];
    readonly input: string;
    readonly repoDir?: string;
  },
): Promise<Buffer> {
  /**
   Directory git runs in: the caller's, or the cached repository root.
   */
  const cwd = repoDir
    ?? await findRootCached({ marker: MISE_MONOREPO, },);
  return await runCaptureBuffer({
    cmd: 'git',
    args,
    input,
    cwd,
  },);
}

/**
 Runs git with the cwd pinned to the repository root, or to `repoDir`.
 
 `repoDir` exists so a test can ask about a throwaway repository: the build
 always lets the cached root lookup decide.
 
 @param args - git subcommand and arguments
 
 @param repoDir - directory to run git in, absent for the repository root
 
 @returns captured stdout and stderr
 
 @example
 ```ts
 const { stdout } = await runGit({ args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function runGit(
  {
    args,
    repoDir,
  }: {
    readonly args: readonly string[];
    readonly repoDir?: string;
  },
): Promise<CommandResult> {
  /**
   Directory git runs in: the caller's, or the cached repository root.
   */
  const cwd = repoDir
    ?? await findRootCached({ marker: MISE_MONOREPO, },);
  return runCapture({
    cmd: 'git',
    args,
    cwd,
  },);
}
