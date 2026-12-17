// Asynchronous replacements for the synchronous child-process calls of the IDE inspection scripts.
import {
  spawn,
  type SpawnOptions,
} from 'node:child_process';
import { once } from 'node:events';

/**
 Options of one awaited child process.
 */
export type ProcessOptions = {
  readonly cwd?: string | URL | undefined;
  readonly env?: NodeJS.ProcessEnv | undefined;
  readonly encoding?: BufferEncoding | 'buffer' | null | undefined;
  readonly input?: string | ArrayBufferView | undefined;
  readonly maxBuffer?: number | undefined;
  readonly timeout?: number | undefined;
  readonly stdio?: SpawnOptions['stdio'] | undefined;
};

/**
 What an awaited child process left behind, shaped like `spawnSync`'s answer.
 */
export type ProcessResult<Output extends string | Buffer> = {
  readonly status: number | null;
  readonly signal: NodeJS.Signals | null;
  readonly stdout: Output;
  readonly stderr: Output;
  readonly error: Error | undefined;
};

/**
 Runs one program and waits for its end, returning its status and its captured streams.
 The result has the fields `spawnSync` returns, so a caller can inspect a failed start instead of catching.

 @param program - executable to start

 @param args - arguments of the program

 @param options - working directory, environment, encoding, input, buffer cap, timeout, and standard streams

 @returns the status, signal, standard output and standard error, and any spawn error

 @example
 ```ts
 const answer = await spawnProcess('node', ['--version'], { encoding: 'utf8' });
 ```
 */
export async function spawnProcess(
  program: string,
  args: readonly string[],
  options: ProcessOptions & { readonly encoding: BufferEncoding },
): Promise<ProcessResult<string>>;
/**
 Runs one program and waits for its end, with captured bytes when no encoding is named.

 @param program - executable to start

 @param args - arguments of the program

 @param options - working directory, environment, input, buffer cap, timeout, and standard streams

 @returns the status, signal, and captured bytes

 @example
 ```ts
 const answer = await spawnProcess('node', ['--version']);
 ```
 */
export async function spawnProcess(
  program: string,
  args: readonly string[],
  options?: ProcessOptions,
): Promise<ProcessResult<Buffer>>;
export async function spawnProcess(
  program: string,
  args: readonly string[],
  options: ProcessOptions = {},
): Promise<ProcessResult<string | Buffer>> {
  const {
    cwd,
    env,
    encoding,
    input,
    maxBuffer,
    timeout,
    stdio = 'pipe',
  } = options;
  const outputEncoding = ((encoding === undefined) || (encoding === null)
    || (encoding === 'buffer')) ? undefined : encoding;
  const child = spawn(
    program,
    [...args],
    {
      cwd,
      env,
      stdio
    }
  );
  const stdoutChunks: Buffer[] = [];
  const stderrChunks: Buffer[] = [];
  const state = {
    bytes: 0,
    error: undefined as Error | undefined,
    timedOut: false,
  };
  function collect(
    chunks: Buffer[],
    stream: NodeJS.ReadableStream | null
  ): void {
    if (stream === null) return;
    stream.on(
      'data',
      function appendChunk(chunk: Buffer | string) {
        const bytes = (typeof chunk) === 'string' ? Buffer.from(chunk) : chunk;
        chunks.push(bytes);
        state.bytes += bytes.length;
        if ((maxBuffer !== undefined) && (state.bytes > maxBuffer)
          && (!state.timedOut)) {
          state.error = new Error(`standard output of ${program} exceeded ${String(maxBuffer)} bytes`);
          child.kill('SIGTERM');
        }
      }
    );
  }
  collect(
    stdoutChunks,
    child.stdout
  );
  collect(
    stderrChunks,
    child.stderr
  );
  if (child.stdin !== null) {
    if (input === undefined) child.stdin
      .end();
    else if ((typeof input) === 'string') child.stdin
      .end(input);
    else child.stdin
      .end(new Uint8Array(
        input.buffer,
        input.byteOffset,
        input.byteLength
      ));
  }
  const timer = timeout === undefined
    ? undefined
    : setTimeout(
      function killAfterTimeout() {
        state.timedOut = true;
        state.error = new Error(`${program} did not finish within ${String(timeout)} ms`);
        child.kill('SIGTERM');
      },
      timeout
    );
  const outcome = await Promise.race([
    once(
      child,
      'error'
    )
      .then(function spawnFailed([cause]) { return {
        kind: 'error' as const,
        cause
      }; }),
    once(
      child,
      'close'
    )
      .then(function childClosed([status, signal]) { return {
        kind: 'close' as const,
        status,
        signal
      }; }),
  ]);
  if (timer !== undefined) clearTimeout(timer);
  const status = outcome.kind === 'close' ? outcome.status : null;
  const signal = outcome.kind === 'close' ? outcome.signal : null;
  const error = outcome.kind === 'error' ? outcome.cause : state.error;
  const stdoutBytes = Buffer.concat(stdoutChunks);
  const stderrBytes = Buffer.concat(stderrChunks);
  if (outputEncoding === undefined) {
    return {
      status,
      signal,
      stdout: stdoutBytes,
      stderr: stderrBytes,
      error,
    };
  }
  return {
    status,
    signal,
    stdout: stdoutBytes.toString(outputEncoding),
    stderr: stderrBytes.toString(outputEncoding),
    error,
  };
}

/**
 Runs one program and waits for its end, returning its standard output and throwing when it fails.

 @param program - executable to start

 @param args - arguments of the program

 @param options - working directory, environment, encoding, input, buffer cap, and timeout

 @returns standard output as text when an encoding is named

 @example
 ```ts
 const commit = await execFileProcess('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' });
 ```
 */
export async function execFileProcess(
  program: string,
  args: readonly string[],
  options: ProcessOptions & { readonly encoding: BufferEncoding },
): Promise<string>;
/**
 Runs one program and waits for its end, returning its standard output bytes and throwing when it fails.

 @param program - executable to start

 @param args - arguments of the program

 @param options - working directory, environment, input, buffer cap, and timeout

 @returns standard output as bytes

 @example
 ```ts
 const archive = await execFileProcess('tar', ['-cf', '-', 'file']);
 ```
 */
export async function execFileProcess(
  program: string,
  args: readonly string[],
  options?: ProcessOptions,
): Promise<Buffer>;
export async function execFileProcess(
  program: string,
  args: readonly string[],
  options: ProcessOptions = {},
): Promise<string | Buffer> {
  const result = await spawnProcess(
    program,
    args,
    options
  );
  if (result.error !== undefined) throw result.error;
  if (result.status !== 0) {
    const detail = (typeof result.stderr) === 'string' ? result.stderr : result.stderr
      .toString('utf8');
    throw new Error(`${program} exited with status ${String(result.status)}: ${detail}`);
  }
  return result.stdout;
}
