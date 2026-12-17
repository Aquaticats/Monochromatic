// run_the_measured_command.ts
// Starts one measured tool and answers its exit status, output byte count and first output line.

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';

/**
 Bytes in one kibibyte.
 */
const BYTES_PER_KIBIBYTE = 1_024;

/**
 Bytes in one mebibyte.
 */
const BYTES_PER_MEBIBYTE = 1_024;

/**
 Largest standard output a measured run may print.
 */
const MAX_OUTPUT_BYTES = (BYTES_PER_KIBIBYTE * BYTES_PER_KIBIBYTE) * BYTES_PER_MEBIBYTE;

/**
 Milliseconds in one minute.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 Minutes a measured run may take.
 */
const RUN_MINUTES = 15;

/**
 Longest a measured run may take.
 */
const RUN_TIMEOUT_MILLISECONDS = RUN_MINUTES * MILLISECONDS_PER_MINUTE;

/**
 What one measured run answered.
 */
export type RunResult = {
  readonly status: number;
  readonly bytes: number;
  readonly firstLine: string;
};

/**
 Collects one child stream's chunks as buffers.

 @param stream - readable stream to drain

 @returns every chunk in arrival order
 */
function collectChunks(stream: NodeJS.ReadableStream,): Promise<readonly Buffer[]> {
  return Array.fromAsync(
    stream,
    function chunkBuffer(chunk: unknown,): Buffer {
      if (!Buffer.isBuffer(chunk,)) {
        throw new Error(`measured output chunk is not a buffer: ${typeof chunk}`,);
      }
      return chunk;
    },
  );
}

/**
 Runs one command and answers what the caller saw: the exit status, the bytes on standard output and the first line of
 standard output, which is where a tool prints its version.

 @param words - program and arguments

 @param environment - environment the run gets

 @returns the run's status, output byte count and first output line

 @example
 ```ts
 await runMeasuredCommand({ words: ['du', '--version',], environment: process.env, });
 ```
 */
export async function runMeasuredCommand({
  words,
  environment,
}: {
  readonly words: readonly string[];
  readonly environment: NodeJS.ProcessEnv;
},): Promise<RunResult> {
  /**
   Program name to start.
   */
  const [program,] = words;
  if (program === undefined) {
    throw new Error(`no program word in ${words.join(' ',)}`,);
  }
  /**
   Child process running the measured tool.
   */
  const child = spawn(
    program,
    words.slice(1,),
    {
      env: environment,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      timeout: RUN_TIMEOUT_MILLISECONDS,
    },
  );
  if ((child.stdout === null) || (child.stderr === null)) {
    throw new Error(`${program} has no output pipe`,);
  }
  /**
   Standard output, standard error and close details, collected together.
   */
  const [outputChunks, errorChunks, closeEvent,] = await Promise.all([
    collectChunks(child.stdout,),
    collectChunks(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  /**
   Close event values, read as unknown before their types are checked.
   */
  const closeParts: readonly unknown[] = Array.from(
    closeEvent,
    function unknownPart(part: unknown,): unknown {
      return part;
    },
  );
  /**
   Complete standard output.
   */
  const output: Buffer = Buffer.concat(outputChunks,);
  /**
   Complete standard error, for the failure message only.
   */
  const errorChunksAll: Buffer = Buffer.concat(errorChunks,);
  /**
   Complete standard error, decoded for the failure message only.
   */
  const errorText: string = errorChunksAll.toString('utf8',);
  /**
   Exit status reported by the child, absent when a signal ended it.
   */
  const [status, signal,] = closeParts;
  if ((typeof status) !== 'number') {
    throw new Error(`${words.join(' ',)} ended without a status (${String(signal)}); stderr: ${errorText}`,);
  }
  if (output.length > MAX_OUTPUT_BYTES) {
    throw new Error(`${words.join(' ',)} printed past ${MAX_OUTPUT_BYTES} bytes`,);
  }
  return {
    status,
    bytes: output.length,
    firstLine: output.toString('utf8',)
      .split('\n',)[0]
      ?? '',
  };
}
