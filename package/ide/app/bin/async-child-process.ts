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
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process ExecFileSyncOptions.cwd, which includes undefined.
  readonly cwd?: string | URL | undefined;
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process ExecFileSyncOptions.env, which includes undefined.
  readonly env?: NodeJS.ProcessEnv | undefined;
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process ExecFileSyncOptions.encoding, which includes null and undefined.
  readonly encoding?: BufferEncoding | 'buffer' | null | undefined;
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process ExecFileSyncOptions.input, which includes undefined.
  readonly input?: string | ArrayBufferView | undefined;
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process ExecFileSyncOptions.maxBuffer, which includes undefined.
  readonly maxBuffer?: number | undefined;
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process ExecFileSyncOptions.timeout, which includes undefined.
  readonly timeout?: number | undefined;
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process ExecFileSyncOptions.stdio, which includes undefined.
  readonly stdio?: SpawnOptions['stdio'] | undefined;
};

/**
 What an awaited child process left behind, shaped like `spawnSync`'s answer.
 */
export type ProcessResult<Output extends string | Buffer> = {
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
  readonly status: number | null;
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
  readonly signal: NodeJS.Signals | null;
  readonly stdout: Output;
  readonly stderr: Output;
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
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
 const answer = await spawnProcess({ program: 'node', args: ['--version'], options: { encoding: 'utf8' } });
 ```
 */
export async function spawnProcess({
  program,
  args,
  options
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly options: ProcessOptions & { readonly encoding: BufferEncoding }
}): Promise<ProcessResult<string>>;
/**
 Runs one program and waits for its end, with captured bytes when no encoding is named.

 @param program - executable to start

 @param args - arguments of the program

 @param options - working directory, environment, input, buffer cap, timeout, and standard streams

 @returns the status, signal, and captured bytes

 @example
 ```ts
 const answer = await spawnProcess({ program: 'node', args: ['--version'] });
 ```
 */
export async function spawnProcess({
  program,
  args,
  options
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly options?: ProcessOptions
}): Promise<ProcessResult<Buffer>>;
/**
 The spawnProcess function.

 @param program - The program argument.

 @param args - The args argument.

 @param options - The options argument.

 @returns The spawnProcess result.

 @example
 ```ts
 spawnProcess({ program: program, args: args, options: options });
 ```
 */
export async function spawnProcess({
  program,
  args,
  options = {}
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly options?: ProcessOptions
}): Promise<ProcessResult<string | Buffer>> {
  /**
   The anonymous value.
   */
  const {
    cwd,
    env,
    encoding,
    input,
    maxBuffer,
    timeout,
    stdio = 'pipe',
  } = options;
  /**
   The output encoding value.
   */
  const outputEncoding = ((encoding === undefined) || (encoding === null)
    || (encoding === 'buffer')) ? undefined : encoding;
  /**
   The child value.
   */
  const child = spawn(
    program,
    [...args],
    {
      cwd,
      env,
      stdio
    }
  );
  /**
   The stdout chunks value.
   */
  const stdoutChunks: Buffer[] = [];
  /**
   The stderr chunks value.
   */
  const stderrChunks: Buffer[] = [];
  /**
   The state value.
   */
  const state: {
    bytes: number;
    error?: Error;
    timedOut: boolean
  } = {
    bytes: 0,
    timedOut: false,
  };
  /**
   The collect function.
  
   @param chunks - The chunks argument.
  
   @param stream - The stream argument.
   */
  function collect({
    chunks,
    stream
  }: {
    readonly chunks: Buffer[];
    readonly stream?: NodeJS.ReadableStream
  }): void {
    if (stream === undefined) return;
    stream.on(
      'data',
      function appendChunk(chunk: Buffer | string) {
        /**
         The bytes value.
         */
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
  collect({
    chunks: stdoutChunks,
    ...(child.stdout === null ? {} : { stream: child.stdout })
  });
  collect({
    chunks: stderrChunks,
    ...(child.stderr === null ? {} : { stream: child.stderr })
  });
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
  /**
   The timer value.
   */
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
  /**
   The outcome value.
   */
  const {
    promise: outcomePromise,
    resolve: settle
  } = Promise.withResolvers<{
    readonly kind: 'error';
    readonly cause: Error
  } | {
    readonly kind: 'close';
    readonly status: ProcessResult<string>['status'];
    readonly signal: ProcessResult<string>['signal']
  }>();
  child.once(
    'error',
    function spawnFailed(cause: Error) {
      settle({
        kind: 'error',
        cause
      });
    }
  );
  child.once(
    'close',
    function childClosed(
      status,
      signal
    ) {
      settle({
        kind: 'close',
        status,
        signal
      });
    }
  );
  /**
   The settled outcome value.
   */
  const outcome = ((await outcomePromise));
  if (timer !== undefined) clearTimeout(timer);
  /**
   The status value.
   */
  const status = outcome.kind === 'close' ? outcome.status : null;
  /**
   The signal value.
   */
  const signal = outcome.kind === 'close' ? outcome.signal : null;
  /**
   The error value.
   */
  const error = outcome.kind === 'error' ? outcome.cause : state.error;
  /**
   The stdout bytes value.
   */
  const stdoutBytes = Buffer.concat(stdoutChunks);
  /**
   The stderr bytes value.
   */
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
 const commit = await execFileProcess({ program: 'git', args: ['rev-parse', 'HEAD'], options: { encoding: 'utf8' } });
 ```
 */
export async function execFileProcess({
  program,
  args,
  options
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly options: ProcessOptions & { readonly encoding: BufferEncoding }
}): Promise<string>;
/**
 Runs one program and waits for its end, returning its standard output bytes and throwing when it fails.

 @param program - executable to start

 @param args - arguments of the program

 @param options - working directory, environment, input, buffer cap, and timeout

 @returns standard output as bytes

 @example
 ```ts
 const archive = await execFileProcess({ program: 'tar', args: ['-cf', '-', 'file'] });
 ```
 */
export async function execFileProcess({
  program,
  args,
  options
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly options?: ProcessOptions
}): Promise<Buffer>;
/**
 The execFileProcess function.

 @param program - The program argument.

 @param args - The args argument.

 @param options - The options argument.

 @returns The execFileProcess result.

 @example
 ```ts
 execFileProcess({ program: program, args: args, options: options });
 ```
 */
export async function execFileProcess({
  program,
  args,
  options = {}
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly options?: ProcessOptions
}): Promise<string | Buffer> {
  /**
   The result value.
   */
  const result = await spawnProcess({
    program,
    args,
    options
  });
  if (result.error !== undefined) throw result.error;
  if (result.status !== 0) {
    /**
     The detail value.
     */
    const detail = (typeof result.stderr) === 'string' ? result.stderr : result.stderr
      .toString('utf8');
    throw new Error(`${program} exited with status ${String(result.status)}: ${detail}`);
  }
  return result.stdout;
}
