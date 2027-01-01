/**
 Running `ssh` for the host backends: captured streams, a deadline, and the
 client's own messages kept apart from the remote command's.

 @module
 */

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
  /**
   Address of the host name that answered before ssh was started, when one did.
   */
  readonly addressThatAnswered?: string;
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
 What `ssh -E` wrote, empty when it wrote no file.

 @param log - file the messages went to

 @returns the messages

 @example
 ```ts
 const messages = await messagesIn('/run/user/1000/log-1');
 ```
 */
export async function messagesIn(log: string,): Promise<string> {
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
