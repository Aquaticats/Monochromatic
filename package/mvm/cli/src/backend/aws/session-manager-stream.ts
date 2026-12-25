/**
 Streaming one `ssh` command over a Session Manager connection, forwarding
 complete lines through the AWS masking and ending the whole process group of
 `ssh` when the run is interrupted or its deadline passes.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';

import { maskAwsText, } from './masking.ts';
import {
  AWS_SSH_COMMAND_ENV,
  awsToolCommand,
} from './machine-settings.ts';
import {
  connectionOptions,
  SUPERVISOR_SCRIPT,
} from './session-manager-connection.ts';

//region Shapes

/**
 How one streamed `ssh` run ended.
 */
export type StreamedConnection = {
  /**
   Exit status the command reported, absent when a signal ended it.
   */
  readonly status?: number;
  /**
   Whether this connection's own deadline stopped it.
   */
  readonly timedOut: boolean;
};

//endregion Shapes

//region Forwarding

/**
 Forwards complete lines through the AWS masking, keeping any partial tail.

 @param chunk - bytes that arrived

 @param rest - partial line from before

 @param sink - stream the lines go to

 @returns the new partial line

 @example
 ```ts
 forwardMaskedLines({ chunk: Buffer.from('a\\nb',), rest: '', sink: process.stdout }); // 'b'
 ```
 */
function forwardMaskedLines({
  chunk,
  rest,
  sink,
}: {
  readonly chunk: Buffer;
  readonly rest: string;
  readonly sink: { write: (text: string,) => unknown; };
},): string {
  /**
   Lines and the partial tail of this chunk.
   */
  const parts = `${rest}${chunk.toString('utf8',)}`.split('\n',);
  /**
   Text after the last newline.
   */
  const tail = parts.pop() ?? '';
  for (const line of parts)
    sink.write(`${maskAwsText(line)}\n`,);
  return tail;
}

//endregion Forwarding

//region Streaming

/**
 Runs one `ssh` command whose output streams to this process's own as lines
 arrive, ending the whole process group of `ssh` when this run is interrupted or
 its deadline passes.

 @param args - words after the options

 @param deadlineMs - longest it may take

 @param region - region of the machine

 @param signal - abort signal that stops it when this run is interrupted

 @returns how it ended

 @example
 ```ts
 const ended = await runConnectedStreaming({ args: ['ubuntu@i-0', 'true'], deadlineMs: 60_000, region: 'us-east-1' });
 ```
 */
export async function runConnectedStreaming({
  args,
  deadlineMs,
  region,
  signal,
}: {
  readonly args: readonly string[];
  readonly deadlineMs: number;
  readonly region: string;
  readonly signal?: AbortSignal;
},): Promise<StreamedConnection> {
  /**
   The program, or what a variable names instead.
   */
  const [executable, ...leading] = awsToolCommand({
    example: 'ssh',
    variable: AWS_SSH_COMMAND_ENV,
  },);
  /**
   Child running the supervisor that carries this `ssh` call.
   */
  const child = startProcess(
    process.execPath,
    [
      '-e',
      SUPERVISOR_SCRIPT,
      executable,
      String(deadlineMs,),
      ...leading,
      ...connectionOptions(region,),
      ...args,
    ],
    {
      env: {
        ...process.env,
        SHELL: '/bin/sh',
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Whether this connection's own deadline, rather than an interrupt, stopped it.
   */
  const stopped = {
    deadline: false,
  };
  /**
   Text of a line not ended yet, so an identifier split across chunks stays whole.
   */
  const resting = {
    stderr: '',
    stdout: '',
  };
  child.stdout
    ?.on(
    'data',
    function streamedOut(chunk: Buffer,): void {
      resting.stdout = forwardMaskedLines({
        chunk,
        rest: resting.stdout,
        sink: process.stdout,
      },);
    },
    );
  child.stderr
    ?.on(
    'data',
    function streamedErr(chunk: Buffer,): void {
      resting.stderr = forwardMaskedLines({
        chunk,
        rest: resting.stderr,
        sink: process.stderr,
      },);
    },
    );
  /**
   Asks the supervisor to end `ssh`'s whole process group.
   */
  function stop(): void {
    child.kill('SIGTERM',);
  }
  signal?.addEventListener(
    'abort',
    stop,
    { once: true, },
  );
  if (signal?.aborted === true)
    stop();
  /**
   Timer that ends a command that outlives its bound.
   */
  const deadline = setTimeout(
    function stopStuckCommand(): void {
      stopped.deadline = true;
      stop();
    },
    deadlineMs,
  );
  /**
   What the close event carried.
   */
  // oxlint-disable-next-line promise/avoid-new -- a child process reports its end through events; this bridge resolves once, which PP1 allows at a callback-API boundary.
  const closed: readonly unknown[] = await new Promise<readonly unknown[]>(function awaitStream(
    resolve,
  ) {
    child.once(
      'close',
      function closedStream(
        code: unknown,
        endedBy: unknown,
      ): void {
        resolve([
          code,
          endedBy,
        ],);
      },
    );
    child.once(
      'error',
      function failedToStart(): void {
        resolve([
          null,
          null,
        ],);
      },
    );
  },);
  clearTimeout(deadline,);
  signal?.removeEventListener(
    'abort',
    stop,
  );
  if (resting.stdout !== '')
    process.stdout
      .write(maskAwsText(resting.stdout,),);
  if (resting.stderr !== '')
    process.stderr
      .write(maskAwsText(resting.stderr,),);
  return {
    ...(((typeof closed[0]) === 'number') ? { status: closed[0], } : {}),
    timedOut: stopped.deadline,
  };
}

//endregion Streaming
