/**
 One command on a host computer, over the kept SSH connection when there is one.

 A host that does not answer costs a bounded moment and is named. When a kept
 connection breaks after a command was sent, the command may still run there:
mvm says so and never takes the broken connection for the command's result.

 @module
 */

import { rm, } from 'node:fs/promises';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  hostCommandTimeoutMs,
  hostDirectOptions,
  hostKeptOnlyOptions,
  hostKeptOptions,
  hostProbeTimeoutMs,
  hostSshCommand,
} from './ssh-command.ts';
import {
  hostConnectionBroke,
  hostWasNeverSent,
  runHostSsh,
} from './ssh-client.ts';
import {
  hostSocketFolder,
  hostSocketPath,
  NO_HOST_SOCKET_FOLDER,
} from './socket.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Raised when a host did not answer in time: asleep, off the network, or its lid
 closed.
 */
export class HostNoAnswerError extends Error {
  /**
   Alias of the host that did not answer.
   */
  readonly alias: string;

  /**
   @param alias - SSH alias of the host

   @param timeoutMs - how long the call was given
   */
  constructor({
    alias,
    timeoutMs,
  }: {
    readonly alias: string;
    readonly timeoutMs: number;
  },) {
    super(`host ${alias} did not answer within ${String(timeoutMs,)} ms; it may be asleep, off the network, or have its lid closed`,);
    this.name = 'HostNoAnswerError';
    this.alias = alias;
  }
}

/**
 Raised when a kept connection broke after a command was sent: the command may
 still run on the host, and the client's silence is not its result.
 */
export class HostConnectionBrokeError extends Error {
  /**
   Alias of the host whose connection broke.
   */
  readonly alias: string;

  /**
   @param alias - SSH alias of the host
   */
  constructor({ alias, }: { readonly alias: string; },) {
    super(`the kept SSH connection to host ${alias} broke before the command answered; the command may still be running there, and its result is unknown`,);
    this.name = 'HostConnectionBrokeError';
    this.alias = alias;
  }
}

/**
 What one host command answered.
 */
export type HostCommandAnswer = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
  /**
   Whether the kept connection was gone and the call made its own.
   */
  readonly retried: boolean;
};

/**
 Runs ssh with its configured leading words.

 @param args - words after ssh's own

 @param deadlineMs - bound of the call

 @param folder - folder message files stand in

 @param input - text handed to standard input, when any

 @returns what the call answered
 */
async function runSsh({
  args,
  deadlineMs,
  folder,
  input,
}: {
  readonly args: readonly string[];
  readonly deadlineMs: number;
  readonly folder: string;
  readonly input?: string;
},): Promise<Awaited<ReturnType<typeof runHostSsh>>> {
  /**
   Command mvm runs for ssh.
   */
  const [program, ...leading] = hostSshCommand();
  return await runHostSsh({
    args,
    deadlineMs,
    folder,
    leading,
    program,
    ...(input === undefined ? {} : { input, }),
  },);
}

/**
 Runs one command on a host, its words passed to the host's shell.

 @param alias - SSH alias of the host

 @param words - command words for the host

 @param deadlineMs - milliseconds the command may take, default the configured bound

 @param input - text handed to its standard input, when any

 @returns status and both streams

 @throws {@link HostNoAnswerError} when the host did not answer in time

 @throws {@link HostConnectionBrokeError} when a sent command's kept connection broke

 @example
 ```ts
 await runOnHost({ alias: 'a-host', words: ['powershell', '-NoProfile', '-Command', 'Get-VM'] });
 ```
 */
export async function runOnHost({
  alias,
  words,
  deadlineMs = hostCommandTimeoutMs(),
  input,
}: {
  readonly alias: string;
  readonly words: readonly string[];
  readonly deadlineMs?: number;
  readonly input?: string;
},): Promise<HostCommandAnswer> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({
    tag: runOnHost.name,
    l,
  },);
  /**
   Folder sockets and message files stand in, when one can be used.
   */
  const folder = await hostSocketFolder();
  if (folder === NO_HOST_SOCKET_FOLDER) {
    throw new Error('no runtime folder can hold SSH message files: set XDG_RUNTIME_DIR to an absolute path',);
  }
  /**
   Options of this call: the kept connection's.
   */
  const options = hostKeptOptions(await hostSocketPath({
    alias,
    folder,
  },),);
  /**
   What the call over the kept connection answered.
   */
  const answer = await runSsh({
    args: [
      ...options,
      '-T',
      alias,
      ...words,
    ],
    deadlineMs,
    folder,
    ...(input === undefined ? {} : { input, }),
  },);
  if (answer.timedOut) {
    throw new HostNoAnswerError({
      alias,
      timeoutMs: deadlineMs,
    },);
  }
  if (hostWasNeverSent(answer.messages,)) {
    rl.warn(`the kept SSH connection to host ${alias} was gone, so the call made its own`,);
    /**
     What the call with its own connection answered.
     */
    const direct = await runSsh({
      args: [
        ...hostDirectOptions(),
        '-T',
        alias,
        ...words,
      ],
      deadlineMs,
      folder,
      ...(input === undefined ? {} : { input, }),
    },);
    if (direct.timedOut) {
      throw new HostNoAnswerError({
        alias,
        timeoutMs: deadlineMs,
      },);
    }
    if ((direct.status === undefined) || hostConnectionBroke(direct.messages,)) {
      throw new HostConnectionBrokeError({ alias, },);
    }
    return {
      retried: true,
      status: direct.status,
      stderr: direct.stderr,
      stdout: direct.stdout,
    };
  }
  if ((answer.status === undefined) || hostConnectionBroke(answer.messages,)) {
    throw new HostConnectionBrokeError({ alias, },);
  }
  return {
    retried: false,
    status: answer.status,
    stderr: answer.stderr,
    stdout: answer.stdout,
  };
}

/**
 Asks the kept connection to one host to run `true`.

 @param alias - SSH alias of the host

 @returns `alive`; `full` when the server would open no more sessions; `dead` when no answer came
 
 @example
 ```ts
 const state = await askHostConnection({ alias: 'a-host' });
 ```
 */
export async function askHostConnection({ alias, }: { readonly alias: string; },): Promise<'alive' | 'dead' | 'full'> {
  /**
   Folder sockets stand in, when one can be used.
   */
  const folder = await hostSocketFolder();
  if (folder === NO_HOST_SOCKET_FOLDER)
    return 'dead';
  /**
   Socket of this host.
   */
  const socket = await hostSocketPath({
    alias,
    folder,
  },);
  /**
   What the probe answered.
   */
  const answer = await runSsh({
    args: [
      ...hostKeptOnlyOptions(socket,),
      '-T',
      alias,
      'true',
    ],
    deadlineMs: hostProbeTimeoutMs(),
    folder,
  },);
  if ((!answer.timedOut) && (answer.status === 0))
    return 'alive';
  return answer.messages
    .includes('session request failed',) ? 'full' : 'dead';
}

/**
 Tells the process behind one host's socket to end, and removes the socket.

 @param alias - SSH alias of the host

 @param operation - `stop` lets running calls finish; `exit` ends them too
 
 @example
 ```ts
 await endHostConnection({ alias: 'a-host', operation: 'exit' });
 ```
 */
export async function endHostConnection({
  alias,
  operation,
}: {
  readonly alias: string;
  readonly operation: 'exit' | 'stop';
},): Promise<void> {
  /**
   Folder sockets stand in, when one can be used.
   */
  const folder = await hostSocketFolder();
  if (folder === NO_HOST_SOCKET_FOLDER)
    return;
  /**
   Socket of this host.
   */
  const socket = await hostSocketPath({
    alias,
    folder,
  },);
  await runSsh({
    args: [
      '-o',
      `ControlPath=${socket}`,
      '-O',
      operation,
      alias,
    ],
    deadlineMs: hostProbeTimeoutMs(),
    folder,
  },);
  await rm(
    socket,
    { force: true, },
  );
}
