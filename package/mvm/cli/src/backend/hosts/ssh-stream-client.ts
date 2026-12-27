/**
 Streaming `ssh` for the host backends: one long-lived call with no deadline,
 handing each completed standard output line to a sink as it arrives and
 keeping the client's own messages apart from the output.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  randomUUID,
} from 'node:crypto';
import {
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { messagesIn, } from './ssh-client.ts';

//region Constants

/**
 Milliseconds without new output after ssh exited that end the wait for its
 output pipes to close. A kept connection's master process may hold them open for
 as long as it lives, so their end alone cannot be waited for; output that still
 arrives begins the wait anew.
 */
const PIPE_QUIET_WAIT_MS = 300;

/**
 Unique sentinel a streaming ssh wait answers when Node reported no exit
 status: ssh was ended by a signal or never started.
 */
const NO_EXIT_STATUS: unique symbol = Symbol('ssh exited without a numeric status',);

//endregion Constants

/**
 What one streaming `ssh` call answered.
 */
export type HostSshStreamAnswer = {
  readonly status?: number;
  readonly messages: string;
  readonly stderr: string;
  readonly aborted: boolean;
  readonly receivedStdout: boolean;
};

/**
 Runs one long-lived `ssh` call with no deadline, handing each completed line
 of its standard output to a sink as it arrives, and keeping ssh's own
 messages in a file of their own.

 @param args - words after `ssh`'s own, leading words of the configured command included

 @param folder - folder the messages' file stands in

 @param input - text handed to its standard input, when any

 @param onStdoutLine - sink receiving each completed line without its line ending

 @param program - ssh program to run

 @param pipeQuietWaitMs - milliseconds without output after ssh exited that end the wait for its pipes

 @param signal - abort signal that stops the ssh process

 @returns status, the client's messages, stderr and whether it was aborted

 @example
 ```ts
 await runHostSshStream({ args: ['-T', 'a-host', 'true'], folder: '/a', onStdoutLine: () => {} });
 ```
 */
export async function runHostSshStream({
  program = 'ssh',
  leading = [],
  args,
  folder,
  input,
  onStdoutLine,
  pipeQuietWaitMs = PIPE_QUIET_WAIT_MS,
  signal,
}: {
  readonly program?: string;
  readonly leading?: readonly string[];
  readonly args: readonly string[];
  readonly folder: string;
  readonly input?: string;
  readonly onStdoutLine: (line: string,) => void;
  readonly pipeQuietWaitMs?: number;
  readonly signal?: AbortSignal;
},): Promise<HostSshStreamAnswer> {
  /**
   File `ssh -E` appends its messages to.
   */
  const log = join(
    folder,
    `log-${randomUUID()}`,
  );
  /**
   Removes the messages file when this scope ends.
   */
  await using cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        log,
        { force: true, },
      );
    },
  };
  /**
   Whether the abort signal ended this call.
   */
  const aborted = { flag: false, };
  /**
   Whether any standard output arrived already, and how many chunks both streams brought.
   */
  const received = {
    chunks: 0,
    stdout: false,
  };
  /**
   Pieces of a standard output line whose newline has not arrived yet.
   */
  const pendingPieces: string[] = [];
  /**
   Standard error text received.
   */
  const stderrPieces: string[] = [];
  /**
   Child running ssh.
   */
  const child = spawn(
    program,
    [
      ...leading,
      '-E',
      log,
      ...args,
    ],
    {
      stdio: [
        input === undefined ? 'ignore' : 'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  if ((child.stdout === null) || (child.stderr === null))
    throw new Error('the host ssh process has no pipes for its streams',);
  /**
   Hands one completed line to the sink.

   @param line - line without its line ending
   */
  function emit(line: string,): void {
    onStdoutLine(line.endsWith('\r',) ? line.slice(
      0,
      -1,
    ) : line,);
  }
  /**
   Splits one chunk at its newlines, joining the earlier pieces of a line the
   chunk completes, and keeps an unterminated tail for the next chunk.

   @param chunk - text that just arrived
   */
  function pushStdoutChunk(chunk: string,): void {
    received.stdout = true;
    /**
     Parts of the chunk split at its newlines; only the last may be incomplete.
     */
    const parts = chunk.split('\n',);
    if (parts.length === 1) {
      pendingPieces.push(chunk,);
      return;
    }
    emit(pendingPieces.join('',) + (parts[0] ?? ''),);
    pendingPieces.length = 0;
    for (const part of parts.slice(
      1,
      -1,
    ))
      emit(part,);
    /**
     Tail after the last newline, absent when the chunk ended at a newline.
     */
    const tail = parts.at(-1,);
    if ((tail !== undefined) && (tail !== ''))
      pendingPieces.push(tail,);
  }
  child.stdout
    .setEncoding('utf8',);
  child.stdout
    .on(
    'data',
    function got(chunk: string,): void {
      received.chunks += 1;
      pushStdoutChunk(chunk,);
    },
    );
  child.stderr
    .setEncoding('utf8',);
  child.stderr
    .on(
    'data',
    function got(chunk: string,): void {
      received.chunks += 1;
      stderrPieces.push(chunk,);
    },
    );
  if ((input !== undefined) && (child.stdin !== null)) {
    /* The child may close its input early; that is not this call's failure. */
    child.stdin
      .on(
      'error',
      function ignored(): void {
        // The host closed its input before the forwarded text ended.
      },
      );
    child.stdin
      .end(input,);
  }
  /**
   Closes this call's local stream ends and kills its ssh process.
   */
  function stopReading(): void {
    child.stdin
      ?.destroy();
    child.stdout
      ?.destroy();
    child.stderr
      ?.destroy();
  }
  /**
   Turns this call around when the abort signal fires.
   */
  function onAbort(): void {
    aborted.flag = true;
    child.kill('SIGKILL',);
    stopReading();
  }
  signal?.addEventListener(
    'abort',
    onAbort,
    { once: true, },
  );
  if (signal?.aborted === true)
    onAbort();
  /**
   Answered once with the exit status ssh reported, or {@link NO_EXIT_STATUS} when it reported none.
   */
  const ended = Promise.withResolvers<number | typeof NO_EXIT_STATUS>();
  /**
   Reads the exit status out of what Node hands an exit listener.

   @param code - value Node reported

   @returns the numeric status, or {@link NO_EXIT_STATUS}
   */
  function statusOf(code: unknown,): number | typeof NO_EXIT_STATUS {
    return (typeof code) === 'number' ? code : NO_EXIT_STATUS;
  }
  /**
   Timer of the wait for quiet pipes.
   */
  const quietWait: { timer?: ReturnType<typeof setTimeout>; } = {};
  /**
   Waits until the pipes of an ssh that exited were quiet for the whole wait, then stops reading them.

   The look goes through {@link setImmediate}, which runs after Node read what
   stands in the pipes: when this process itself was held up for longer than the
   wait, the output that arrived meanwhile is counted before the pipes are given up.

   @param code - exit status ssh reported
   */
  function waitForQuietPipes(code: number | typeof NO_EXIT_STATUS,): void {
    /**
     Chunks that had arrived when this wait began.
     */
    const chunksBefore = received.chunks;
    quietWait.timer = setTimeout(
      function readWhatStandsThere(): void {
        setImmediate(function judge(): void {
          if (received.chunks !== chunksBefore) {
            waitForQuietPipes(code,);
            return;
          }
          stopReading();
          ended.resolve(code,);
        },);
      },
      pipeQuietWaitMs,
    );
  }
  child.once(
    'close',
    function onClose(code: unknown,): void {
      ended.resolve(statusOf(code,),);
    },
  );
  child.once(
    'exit',
    function onExit(code: unknown,): void {
      waitForQuietPipes(statusOf(code,),);
    },
  );
  child.once(
    'error',
    function onError(): void {
      ended.resolve(NO_EXIT_STATUS,);
    },
  );
  /**
   Exit status ssh reported, when it reported a numeric one.
   */
  const closed = await ended.promise;
  if (quietWait.timer !== undefined)
    clearTimeout(quietWait.timer,);
  signal?.removeEventListener(
    'abort',
    onAbort,
  );
  if (pendingPieces.length > 0)
    emit(pendingPieces.join('',),);
  return {
    ...(closed === NO_EXIT_STATUS ? {} : { status: closed, }),
    aborted: aborted.flag,
    messages: await messagesIn(log,),
    receivedStdout: received.stdout,
    stderr: stderrPieces.join('',),
  };
}
