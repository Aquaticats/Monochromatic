/**
 Running `ssh` and `scp` for the kept connection.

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

import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  ExecutableNotFoundError,
  isMissingExecutable,
} from '../../spawn-errors.ts';
import {
  GCLOUD_REMEDY,
  GCLOUD_SCP_COMMAND_ENV,
  GCLOUD_SSH_COMMAND_ENV,
  gcloudOpenSshCommand,
} from './config.ts';
import type { GcloudAnswer, } from './runner.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Environment OpenSSH runs in: `ProxyCommand` is read by `$SHELL`, so it is a
 POSIX shell whatever the account logs in with.

 @returns the environment

 @example
 ```ts
 const env = sshEnvironment();
 ```
 */
export function sshEnvironment(): NodeJS.ProcessEnv {
  return {
    ...process.env,
    SHELL: '/bin/sh',
  };
}

/**
 Runs `ssh` or `scp` once with both streams captured.

 @param program - which of the two

 @param args - words after the program's own

 @param deadlineMs - milliseconds it may run

 @param forwardStdin - whether it reads this process's own standard input

 @param input - text handed to its standard input, when any

 @param outOfSignalReach - whether it runs in a session of its own, where the
 interrupt a terminal sends to every process of this group does not end it

 @returns the status and both streams

 @throws {@link ExecutableNotFoundError} when the program cannot be started

 @example
 ```ts
 await runClient({ program: 'ssh', args: ['-V'], deadlineMs: 5000, forwardStdin: false });
 ```
 */
export async function runClient({
  program,
  args,
  deadlineMs,
  forwardStdin,
  input,
  outOfSignalReach = false,
}: {
  readonly program: 'scp' | 'ssh';
  readonly args: readonly string[];
  readonly deadlineMs: number;
  readonly forwardStdin: boolean;
  readonly input?: string;
  readonly outOfSignalReach?: boolean;
},): Promise<GcloudAnswer> {
  /**
   Command mvm runs for this program.
   */
  const [executable, ...leading] = gcloudOpenSshCommand({
    program,
    variable: (program === 'ssh') ? GCLOUD_SSH_COMMAND_ENV : GCLOUD_SCP_COMMAND_ENV,
  },);
  /**
   When this call started, used to tell a deadline stop from a signal stop.
   */
  const startedAt = Date.now();
  try {
    /**
     What the successful command printed.
     */
    const result = await nanoSpawn(
      executable,
      [
        ...leading,
        ...args,
      ],
      {
        detached: outOfSignalReach,
        env: sshEnvironment(),
        killSignal: 'SIGKILL',
        ...((input === undefined)
          ? { stdin: forwardStdin ? 'inherit' : 'ignore', }
          : { input, }),
        timeout: deadlineMs,
      },
    );
    return {
      status: 0,
      stderr: result.stderr,
      stdout: result.stdout,
      timedOut: false,
    };
  }
  catch (error: unknown) {
    if (isMissingExecutable(error,)) {
      throw new ExecutableNotFoundError({
        cause: error,
        executable,
        remedy: GCLOUD_REMEDY,
      },);
    }
    if (error instanceof SubprocessError) {
      return {
        ...(error.exitCode === undefined ? {} : { status: error.exitCode, }),
        stderr: error.stderr,
        stdout: error.stdout,
        timedOut: (Date.now() - startedAt) >= deadlineMs,
      };
    }
    throw error;
  }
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
 Messages without the debug lines the caller never asked for.

 @param messages - what the client wrote

 @returns the other lines

 @example
 ```ts
 withoutDebugLines('debug1: x\r\nWarning: y'); // 'Warning: y'
 ```
 */
export function withoutDebugLines(messages: string,): string {
  return messages.split('\n',)
    .filter(function ofCaller(line,) {
      return !line.startsWith('debug1:',);
    },)
    .join('\n',)
    .trimEnd();
}

/**
 Runs `ssh` with its own messages written apart from the remote command's, so
 that nothing a remote command prints is read as the client's word.

 @param folder - folder the messages' file stands in

 @param args - words after `ssh`'s own

 @param deadlineMs - milliseconds it may run

 @param forwardStdin - whether it reads this process's own standard input

 @param input - text handed to its standard input, when any

 @returns the answer, the client's messages appended to standard error, and the
 messages alone

 @example
 ```ts
 await runSshKeepingItsMessagesApart({ folder, args, deadlineMs: 5000, forwardStdin: false });
 ```
 */
export async function runSshKeepingItsMessagesApart({
  folder,
  args,
  deadlineMs,
  forwardStdin,
  input,
}: {
  readonly folder: string;
  readonly args: readonly string[];
  readonly deadlineMs: number;
  readonly forwardStdin: boolean;
  readonly input?: string;
},): Promise<{
  readonly answer: GcloudAnswer;
  readonly messages: string;
}> {
  /**
   File `ssh -E` appends its messages to.
   */
  const log = join(
    folder,
    `log-${randomUUID()}`,
  );
  /**
   Removes the file when an interrupt ends this process before the file is
   read, then lets the interrupt end it.

   @param signal - signal that arrived
   */
  async function removeThenEnd(signal: NodeJS.Signals,): Promise<void> {
    await rm(
      log,
      { force: true, },
    );
    forget();
    if (process.listenerCount(signal,) === 0) {
      process.kill(
        process.pid,
        signal,
      );
    }
  }
  /**
   Starts {@link removeThenEnd}.

   @param signal - signal that arrived
   */
  function onSignal(signal: NodeJS.Signals,): void {
    void removeThenEnd(signal,);
  }
  /**
   Removes the listeners.
   */
  function forget(): void {
    process.removeListener(
      'SIGINT',
      onSignal,
    );
    process.removeListener(
      'SIGTERM',
      onSignal,
    );
  }
  process.on(
    'SIGINT',
    onSignal,
  );
  process.on(
    'SIGTERM',
    onSignal,
  );
  /**
   Removes the file once it is read.
   */
  await using _cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      forget();
      await rm(
        log,
        { force: true, },
      );
    },
  };
  /**
   What the command answered.
   */
  const answer = await runClient({
    args: [
      '-E',
      log,
      ...args,
    ],
    deadlineMs,
    forwardStdin,
    ...(input === undefined ? {} : { input, }),
    program: 'ssh',
  },);
  /**
   The client's messages, none when it wrote no file.
   */
  const messages = await messagesIn(log,);
  return {
    answer: {
      ...answer,
      stderr: [
        answer.stderr,
        withoutDebugLines(messages,),
      ].filter(function said(text,) {
        return text !== '';
      },)
        .join('\n',),
    },
    messages,
  };
}
