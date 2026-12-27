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
  hostKeptOnlyOptions,
  hostKeptOptions,
  hostProbeTimeoutMs,
  hostSshCommand,
} from './ssh-command.ts';
import {
  hostConnectionBroke,
  hostWasNeverSent,
  runHostSsh,
  runHostSshStream,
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
  signal,
}: {
  readonly args: readonly string[];
  readonly deadlineMs: number;
  readonly folder: string;
  readonly input?: string;
  readonly signal?: AbortSignal;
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
    ...(signal === undefined ? {} : { signal, }),
  },);
}

/**
 Tells the master behind one kept connection to end and removes its socket, so
 a connection that no longer answers is dropped.

 @param alias - SSH alias of the host

 @param folder - folder message files stand in

 @param socket - the kept connection's socket

 @example
 ```ts
 await dropKeptConnection({ alias: 'a-host', folder: '/run/user/1000', socket: '/run/user/1000/socket' });
 ```
 */
async function dropKeptConnection({
  alias,
  folder,
  socket,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly socket: string;
},): Promise<void> {
  await runSsh({
    args: [
      '-o',
      `ControlPath=${socket}`,
      '-O',
      'exit',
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

/**
 Runs one command on a host, its words passed to the host's shell.

 @param alias - SSH alias of the host

 @param words - command words for the host

 @param deadlineMs - milliseconds the command may take, default the configured bound

 @param input - text handed to its standard input, when any

 @param signal - abort signal that stops the ssh process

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
  signal,
}: {
  readonly alias: string;
  readonly words: readonly string[];
  readonly deadlineMs?: number;
  readonly input?: string;
  readonly signal?: AbortSignal;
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
   Socket of the kept connection.
   */
  const socket = await hostSocketPath({
    alias,
    folder,
  },);
  /**
   Options of this call: the kept connection's.
   */
  const options = hostKeptOptions(socket,);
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
    ...(signal === undefined ? {} : { signal, }),
  },);
  if (answer.timedOut) {
    throw new HostNoAnswerError({
      alias,
      timeoutMs: deadlineMs,
    },);
  }
  if (hostWasNeverSent(answer.messages,)) {
    rl.warn(`the kept SSH connection to host ${alias} no longer answered, so mvm dropped it and made it again once`,);
    await dropKeptConnection({
      alias,
      folder,
      socket,
    },);
    /**
     What the call on the connection made again answered.
     */
    const fresh = await runSsh({
      args: [
        ...options,
        '-T',
        alias,
        ...words,
      ],
      deadlineMs,
      folder,
      ...(input === undefined ? {} : { input, }),
      ...(signal === undefined ? {} : { signal, }),
    },);
    if (fresh.timedOut) {
      throw new HostNoAnswerError({
        alias,
        timeoutMs: deadlineMs,
      },);
    }
    if ((fresh.status === undefined) || hostConnectionBroke(fresh.messages,)) {
      throw new HostConnectionBrokeError({ alias, },);
    }
    return {
      retried: true,
      status: fresh.status,
      stderr: fresh.stderr,
      stdout: fresh.stdout,
    };
  }
  if ((answer.status === undefined) || hostConnectionBroke(answer.messages,)) {
    rl.warn(`the kept SSH connection to host ${alias} broke, so mvm dropped it for the next call to make again`,);
    await dropKeptConnection({
      alias,
      folder,
      socket,
    },);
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
 Runs one long-lived command on a host with no deadline, handing each line its
 standard output writes to a sink as it arrives. A call the kept connection
 never handed over is tried once on a fresh connection, because nothing ran;
 a connection that breaks after a command was sent raises
 {@link HostConnectionBrokeError}, never a wrong result.

 @param alias - SSH alias of the host

 @param words - command words for the host

 @param input - text handed to its standard input, when any

 @param onStdoutLine - sink receiving each completed line without its line ending

 @param signal - abort signal that stops the ssh process

 @returns status and the client's own messages and stderr

 @throws {@link HostConnectionBrokeError} when a sent command's connection broke

 @example
 ```ts
 await runOnHostLines({ alias: 'a-host', onStdoutLine: () => {}, words: ['powershell', '-File', 'x.ps1'] });
 ```
 */
export async function runOnHostLines({
  alias,
  words,
  input,
  onStdoutLine,
  signal,
}: {
  readonly alias: string;
  readonly words: readonly string[];
  readonly input?: string;
  readonly onStdoutLine: (line: string,) => void;
  readonly signal?: AbortSignal;
},): Promise<{
  readonly status?: number;
  readonly messages: string;
  readonly stderr: string;
  readonly aborted: boolean;
  readonly retried: boolean;
}> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({
    tag: runOnHostLines.name,
    l,
  },);
  /**
   Folder sockets and message files stand in, when one can be used.
   */
  const folder = await hostSocketFolder();
  if ((typeof folder) !== 'string') {
    throw new Error('no runtime folder can hold SSH message files: set XDG_RUNTIME_DIR to an absolute path',);
  }
  /**
   Folder sockets and message files stand in, narrowed for the closure below.
   */
  const folderPath: string = folder;
  /**
   Socket of the kept connection.
   */
  const socket = await hostSocketPath({
    alias,
    folder: folderPath,
  },);
  /**
   Options of this call: the kept connection's.
   */
  const options = hostKeptOptions(socket,);
  /**
   Program and leading words that run ssh.
   */
  const [program, ...leading] = hostSshCommand();
  /**
   Runs the streaming ssh call once.

   @returns what the call answered
   */
  async function once(): Promise<Awaited<ReturnType<typeof runHostSshStream>>> {
    return await runHostSshStream({
      args: [
        ...options,
        '-T',
        alias,
        ...words,
      ],
      folder: folderPath,
      leading,
      ...(input === undefined ? {} : { input, }),
      onStdoutLine,
      program,
      ...(signal === undefined ? {} : { signal, }),
    },);
  }
  /**
   What the call over the kept connection answered.
   */
  const answer = await once();
  if (answer.aborted) {
    return {
      ...(answer.status === undefined ? {} : { status: answer.status, }),
      aborted: true,
      messages: answer.messages,
      retried: false,
      stderr: answer.stderr,
    };
  }
  if ((!answer.receivedStdout) && hostWasNeverSent(answer.messages,)) {
    rl.warn(`the kept SSH connection to host ${alias} no longer answered, so mvm dropped it and made it again once`,);
    await dropKeptConnection({
      alias,
      folder,
      socket,
    },);
    /**
     What the call on the connection made again answered.
     */
    const fresh = await once();
    if (fresh.aborted) {
      return {
        ...(fresh.status === undefined ? {} : { status: fresh.status, }),
        aborted: true,
        messages: fresh.messages,
        retried: true,
        stderr: fresh.stderr,
      };
    }
    if ((fresh.status === undefined) || hostConnectionBroke(fresh.messages,)) {
      await dropKeptConnection({
        alias,
        folder,
        socket,
      },);
      throw new HostConnectionBrokeError({ alias, },);
    }
    return {
      ...(fresh.status === undefined ? {} : { status: fresh.status, }),
      aborted: false,
      messages: fresh.messages,
      retried: true,
      stderr: fresh.stderr,
    };
  }
  if ((answer.status === undefined) || hostConnectionBroke(answer.messages,)) {
    rl.warn(`the kept SSH connection to host ${alias} broke, so mvm dropped it for the next call to make again`,);
    await dropKeptConnection({
      alias,
      folder,
      socket,
    },);
    throw new HostConnectionBrokeError({ alias, },);
  }
  return {
    ...(answer.status === undefined ? {} : { status: answer.status, }),
    aborted: false,
    messages: answer.messages,
    retried: false,
    stderr: answer.stderr,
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
  if (operation === 'exit') {
    await dropKeptConnection({
      alias,
      folder,
      socket,
    },);
    return;
  }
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
