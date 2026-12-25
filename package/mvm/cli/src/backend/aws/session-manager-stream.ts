/**
 Streaming one `ssh` command over a Session Manager connection: the job's output
 arrives byte for byte, what the `aws` command says of the connection is masked,
 and the whole process group of `ssh` ends when the run is interrupted or its
 deadline passes.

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
 Byte that ends a line.
 */
const LINE_FEED = 0x0A;

/**
 Words that show a line of standard error to be the `aws` command's own: it
 opens the connection, and what it says of a refusal may name the account.
 */
const AWS_COMMAND_WORDS: readonly string[] = [
  'An error occurred (',
  'arn:aws',
];

/**
 One line of standard error as it may be shown. A line of the job stays byte for
 byte what the job wrote; a line of the `aws` command loses what names the
 account.

 @param line - the line's bytes, with the byte that ends it when it has one

 @returns what is written

 @example
 ```ts
 shownErrorLine(Buffer.from('  warning: 123456789012\\n',)); // the same bytes
 ```
 */
function shownErrorLine(line: Buffer,): Buffer | string {
  /**
   The line as text, read only to see whose it is.
   */
  const text = line.toString('utf8',);
  return AWS_COMMAND_WORDS.some(function isThere(word,) {
    return text.includes(word,);
  },)
    ? `${maskAwsText(text,)}\n`
    : line;
}

/**
 Gathers standard error into lines, however its bytes arrive, and writes each
 once it is whole. Every byte is looked at once.

 @returns what takes the bytes, and what writes a last line without an end

 @example
 ```ts
 const lines = errorLinesAsTheyArrive();
 lines.take(Buffer.from('a',));
 lines.end();
 ```
 */
function errorLinesAsTheyArrive(): {
  readonly end: () => void;
  readonly take: (chunk: Buffer,) => void;
} {
  /**
   Bytes of the line that has not ended yet.
   */
  const pending: Buffer[] = [];
  /**
   Writes the gathered line and begins the next.
   */
  function show(): void {
    if (pending.length === 0)
      return;
    process.stderr
      .write(shownErrorLine(Buffer.concat(pending,),),);
    pending.length = 0;
  }
  return {
    end: show,
    take(chunk: Buffer,): void {
      for (let from = 0; from < chunk.length;) {
        /**
         Where the line being read ends in this chunk, when it does.
         */
        const at = chunk.indexOf(
          LINE_FEED,
          from,
        );
        /**
         End of what belongs to that line here.
         */
        const end = (at === (-1)) ? chunk.length : at + 1;
        pending.push(chunk.subarray(
          from,
          end,
        ),);
        if (at !== (-1))
          show();
        from = end;
      }
    },
  };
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
        'inherit',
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
   Standard error, gathered into lines so an identifier split across chunks stays whole.
   */
  const errorLines = errorLinesAsTheyArrive();
  child.stderr
    .on(
    'data',
    errorLines.take,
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
  errorLines.end();
  return {
    ...(((typeof closed[0]) === 'number') ? { status: closed[0], } : {}),
    timedOut: stopped.deadline,
  };
}

//endregion Streaming
