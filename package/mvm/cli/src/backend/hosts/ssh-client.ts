/**
 Running `ssh` for the host backends: captured streams, a deadline, and the
 client's own messages kept apart from the remote command's.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  randomUUID,
} from 'node:crypto';
import {
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { runCommandKeepingItsOutput, } from '../running-a-command-keeping-its-output.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 What one `ssh` call answered.
 */
export type HostSshAnswer = {
  readonly status?: number;
  readonly stdout: string;
  readonly stderr: string;
  readonly timedOut: boolean;
  readonly messages: string;
};

/**
 Runs `ssh` once with both streams captured and its messages in a file of their
 own.

 @param args - words after `ssh`'s own, leading words of the configured command included

 @param deadlineMs - milliseconds it may run

 @param folder - folder the messages' file stands in

 @param input - text handed to its standard input, when any

 @param program - ssh program to run

 @param signal - abort signal that stops the ssh process

 @returns status, streams, and the client's own messages
 
 @example
 ```ts
 const answer = await runHostSsh({ args: ['-V'], deadlineMs: 5000, folder: '/a' });
 ```
 */
export async function runHostSsh({
  program = 'ssh',
  leading = [],
  args,
  deadlineMs,
  folder,
  input,
  signal,
}: {
  readonly program?: string;
  readonly leading?: readonly string[];
  readonly args: readonly string[];
  readonly deadlineMs: number;
  readonly folder: string;
  readonly input?: string;
  readonly signal?: AbortSignal;
},): Promise<HostSshAnswer> {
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
   When this call started, used to tell a deadline stop from a signal stop.
   */
  const startedAt = Date.now();
  try {
    /**
     What ssh answered, with both streams kept byte for byte.
     */
    const answer = await runCommandKeepingItsOutput({
      args: [
        ...leading,
        '-E',
        log,
        ...args,
      ],
      executable: program,
      ...(input === undefined ? {} : { input, }),
      killSignal: 'SIGKILL',
      ...(signal === undefined ? {} : { signal, }),
      timeoutMs: deadlineMs,
    },);
    return {
      messages: await messagesIn(log,),
      ...(answer.status === undefined ? {} : { status: answer.status, }),
      stderr: answer.stderr,
      stdout: answer.stdout,
      timedOut: answer.timedOut || ((Date.now() - startedAt) >= (deadlineMs - 100)),
    };
  }
  catch (error: unknown) {
    tagged({
      tag: runHostSsh.name,
      l,
    },)
      .debug(`ssh could not be started: ${caughtValueText(error,)}`,);
    return {
      messages: await messagesIn(log,),
      stderr: '',
      stdout: '',
      timedOut: false,
    };
  }
}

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
  signal,
}: {
  readonly program?: string;
  readonly leading?: readonly string[];
  readonly args: readonly string[];
  readonly folder: string;
  readonly input?: string;
  readonly onStdoutLine: (line: string,) => void;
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
   Whether any standard output arrived already.
   */
  const received = { stdout: false, };
  /**
   Partial line waiting for its newline.
   */
  const pending = { text: '', };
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
  child.stdout
    .setEncoding('utf8',);
  child.stdout
    .on(
    'data',
    function got(chunk: string,): void {
      received.stdout = true;
      pending.text += chunk;
      let newlineAt = pending.text.indexOf('\n',);
      while (newlineAt !== (-1)) {
        emit(pending.text.slice(0, newlineAt,),);
        pending.text = pending.text.slice(newlineAt + 1,);
        newlineAt = pending.text.indexOf('\n',);
      }
    },
  );
  child.stderr
    .setEncoding('utf8',);
  child.stderr
    .on(
    'data',
    function got(chunk: string,): void {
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
   Exit status Node reports when ssh closes.
   */
  const closed = await new Promise<number | undefined>(function closedPromise(resolve,) {
    /**
     Whether this promise already answered.
     */
    const settled = { flag: false, };
    /**
     Timer that stops waiting for a stream a kept connection's master process
     still holds open after ssh itself exited or was stopped.
     */
    let exitTimer: ReturnType<typeof setTimeout> | undefined;
    /**
     Answers this promise once.

     @param code - exit status ssh reported, when any
     */
    function settle(code: number | undefined,): void {
      if (settled.flag)
        return;
      settled.flag = true;
      if (exitTimer !== undefined)
        clearTimeout(exitTimer,);
      resolve(code,);
    }
    child.once(
      'close',
      function onClose(code: number | null,): void {
        settle(code ?? undefined,);
      },
    );
    child.once(
      'exit',
      function onExit(code: number | null,): void {
        exitTimer = setTimeout(
          function stopWaitingForPipes(): void {
            stopReading();
            settle(code ?? undefined,);
          },
          300,
        );
      },
    );
    child.once(
      'error',
      function onError(): void {
        settle(undefined,);
      },
    );
  },);
  signal?.removeEventListener(
    'abort',
    onAbort,
  );
  if (pending.text !== '')
    emit(pending.text,);
  return {
    ...(closed === undefined ? {} : { status: closed, }),
    aborted: aborted.flag,
    messages: await messagesIn(log,),
    receivedStdout: received.stdout,
    stderr: stderrPieces.join('',),
  };
}

/**
 What `ssh -E` wrote, empty when it wrote no file.

 @param log - file the messages went to

 @returns the messages
 */
async function messagesIn(log: string,): Promise<string> {
  try {
    return await readFile(
      log,
      'utf8',
    );
  }
  catch (error: unknown) {
    tagged({
      tag: messagesIn.name,
      l,
    },)
      .debug(`ssh wrote no messages: ${caughtValueText(error,)}`,);
    return '';
  }
}

/**
 Messages OpenSSH writes when the call never reached the far side: no socket, or
 the server would open no more sessions on the kept connection.
 */
const NEVER_SENT_MARKERS: readonly string[] = [
  'session request failed',
  'Control socket connect(',
  '" does not exist',
];

/**
 Whether the client's messages say the call never reached the server.

 @param messages - client messages

 @returns whether it did not
 
 @example
 ```ts
 hostWasNeverSent('Control socket connect(x)'); // true
 ```
 */
export function hostWasNeverSent(messages: string,): boolean {
  return NEVER_SENT_MARKERS.some(function said(marker,) {
    return messages.includes(marker,);
  },);
}

/**
 Messages OpenSSH writes when a connection it had broke before answering.
 */
const BROKEN_MARKERS: readonly string[] = [
  'client_loop: send disconnect',
  'Connection closed by',
  'Connection reset by',
  'Broken pipe',
  'Timeout, server',
];

/**
 Whether the client's messages say a connection it had broke.

 @param messages - client messages

 @returns whether it broke
 
 @example
 ```ts
 hostConnectionBroke('Connection closed by x'); // true
 ```
 */
export function hostConnectionBroke(messages: string,): boolean {
  return BROKEN_MARKERS.some(function said(marker,) {
    return messages.includes(marker,);
  },);
}
