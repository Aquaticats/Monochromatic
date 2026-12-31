/**
 One command on a host computer, over the kept SSH connection when there is one.

 A host that does not answer costs a bounded moment and is named. When a kept
 connection breaks after a command was sent, the command may still run there:
mvm says so and never takes the broken connection for the command's result.

 @module
 */

import { rm, } from 'node:fs/promises';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { hostReach, } from './host-address-that-answers.ts';
import {
  openHostConnection,
  hostConnectionStands,
} from './open-host-connection.ts';
import {
  hostCommandTimeoutMs,
  hostDirectOptions,
  hostKeptOnlyOptions,
  hostProbeTimeoutMs,
  hostSshCommand,
} from './ssh-command.ts';
import {
  hostConnectionBroke,
  hostWasNeverSent,
  runHostSsh,
  type HostSshAnswer,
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
 Returned when a socket already stands, so the call may travel the connection
 without opening it.
 */
const NO_OPEN_NEEDED: unique symbol = Symbol('a socket already stands, so no ssh process opens it',);

/**
 Returned when the call may go on over the kept connection.
 */
const CALL_GOES_ON: unique symbol = Symbol('a kept connection carries this command',);

/**
 Sockets whose successful opener left no socket behind, so this process stops
 asking them to open a kept connection and runs directly.
 */
const NO_KEPT_CONNECTION_SOCKETS = new Set<string>();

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

   @param answeredAt - address of the host name that answered, when one did
   */
  constructor({
    alias,
    answeredAt,
    timeoutMs,
  }: {
    readonly alias: string;
    readonly answeredAt?: string;
    readonly timeoutMs: number;
  },) {
    super((answeredAt === undefined)
      ? `host ${alias} did not answer within ${String(timeoutMs,)} ms; it may be asleep, off the network, or have its lid closed`
      : `host ${alias} answered at ${answeredAt} but did not answer the command within ${String(timeoutMs,)} ms`,);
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

 @example
 ```ts
 await runSsh({ args: ['-V'], deadlineMs: 5000, folder: '/a' });
 ```
 */
export async function runSsh({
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
export async function dropKeptConnection({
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
   Runtime folder narrowed for the closures below.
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
   Options of this call: it only travels the kept connection.
   */
  const options = hostKeptOnlyOptions(socket,);
  /**
   Address of the host name that answered during this call, empty when none is
   known.
   */
  const answered = { address: '', };
  /**
   Runs this call directly, when no kept connection can be made.

   @param retried - whether this call followed a kept connection that was gone

   @returns what the call answered
   */
  async function sendDirectly(retried: boolean,): Promise<HostCommandAnswer> {
    /**
     When asking the host's address started.
     */
    const reachStartedAt = Date.now();
    /**
     What reaching the host came to.
     */
    const reach = await hostReach({
      alias,
      deadlineMs,
      ...(signal === undefined ? {} : { signal, }),
    },);
    if ((reach.kind === 'none-answered') || (reach.kind === 'aborted')) {
      throw new HostNoAnswerError({
        alias,
        timeoutMs: deadlineMs,
      },);
    }
    /**
     Milliseconds left of this call's bound after reaching the host.
     */
    const remaining = deadlineMs - (Date.now() - reachStartedAt);
    if (remaining <= 0) {
      throw new HostNoAnswerError({
        alias,
        ...(reach.kind === 'answered' ? { answeredAt: reach.address, } : {}),
        timeoutMs: deadlineMs,
      },);
    }
    /**
     What the direct call answered.
     */
    const direct = await runSsh({
      args: [
        ...hostDirectOptions(),
        ...reach.options,
        '-T',
        alias,
        ...words,
      ],
      deadlineMs: remaining,
      folder: folderPath,
      ...(input === undefined ? {} : { input, }),
      ...(signal === undefined ? {} : { signal, }),
    },);
    if (direct.timedOut) {
      throw new HostNoAnswerError({
        alias,
        ...(reach.kind === 'answered' ? { answeredAt: reach.address, } : {}),
        timeoutMs: deadlineMs,
      },);
    }
    if ((direct.status === undefined) || hostConnectionBroke(direct.messages,)) {
      throw new HostConnectionBrokeError({ alias, },);
    }
    return {
      retried,
      status: direct.status,
      stderr: direct.stderr,
      stdout: direct.stdout,
    };
  }
  if (NO_KEPT_CONNECTION_SOCKETS.has(socket,))
    return await sendDirectly(false,);
  /**
   Sends this call over the kept connection.

   @returns what the call answered
   */
  async function sendOverKept(): Promise<HostSshAnswer> {
    return await runSsh({
      args: [
        ...options,
        '-T',
        alias,
        ...words,
      ],
      deadlineMs,
      folder: folderPath,
      ...(input === undefined ? {} : { input, }),
      ...(signal === undefined ? {} : { signal, }),
    },);
  }
  /**
   Opens the kept connection when its socket is not there.

   @returns what the opener answered, or undefined when a socket stands
   */
  async function openWhenAbsent(): Promise<HostSshAnswer | typeof NO_OPEN_NEEDED> {
    if (await hostConnectionStands(socket,))
      return NO_OPEN_NEEDED;
    return await openHostConnection({
      alias,
      deadlineMs,
      folder: folderPath,
      ...(signal === undefined ? {} : { signal, }),
      socket,
    },);
  }
  /**
   Answers a call from what opening the connection answered, or undefined when
   the opener succeeded and the call may travel it.

   @param opened - what the opener answered

   @param retried - whether this opener followed a connection that was never
   sent this call

   @returns the call's answer, or {@link CALL_GOES_ON} to go on
   */
  async function openedAnswer({
    opened,
    retried,
  }: {
    readonly opened: HostSshAnswer | typeof NO_OPEN_NEEDED;
    readonly retried: boolean;
  },): Promise<HostCommandAnswer | typeof CALL_GOES_ON> {
    if ((typeof opened) === 'symbol')
      return CALL_GOES_ON;
    if (opened.addressThatAnswered !== undefined)
      answered.address = opened.addressThatAnswered;
    if (opened.timedOut) {
      throw new HostNoAnswerError({
        alias,
        ...(answered.address === '' ? {} : { answeredAt: answered.address, }),
        timeoutMs: deadlineMs,
      },);
    }
    if ((opened.status === undefined) || hostConnectionBroke(opened.messages,)) {
      rl.warn(`the kept SSH connection to host ${alias} broke, so mvm dropped it for the next call to make again`,);
      await dropKeptConnection({
        alias,
        folder: folderPath,
        socket,
      },);
      throw new HostConnectionBrokeError({ alias, },);
    }
    if (opened.status !== 0) {
      return {
        retried,
        status: opened.status,
        stderr: opened.stderr,
        stdout: opened.stdout,
      };
    }
    return CALL_GOES_ON;
  }
  /**
   Answer of the first opener, when one ran.
   */
  const firstOpened = await openedAnswer({
    opened: await openWhenAbsent(),
    retried: false,
  },);
  if (firstOpened !== CALL_GOES_ON)
    return firstOpened;
  if (!await hostConnectionStands(socket,)) {
    NO_KEPT_CONNECTION_SOCKETS.add(socket,);
    return await sendDirectly(false,);
  }
  /**
   What the call over the kept connection answered.
   */
  const answer = await sendOverKept();
  if (answer.timedOut) {
    throw new HostNoAnswerError({
      alias,
      ...(answered.address === '' ? {} : { answeredAt: answered.address, }),
      timeoutMs: deadlineMs,
    },);
  }
  if (hostWasNeverSent(answer.messages,)) {
    rl.warn(`the kept SSH connection to host ${alias} no longer answered, so mvm dropped it and made it again once`,);
    await dropKeptConnection({
      alias,
      folder: folderPath,
      socket,
    },);
    /**
     Answer of the opener that made the connection anew, when one ran.
     */
    const reopenedAnswer = await openedAnswer({
      opened: await openWhenAbsent(),
      retried: true,
    },);
    if (reopenedAnswer !== CALL_GOES_ON)
      return reopenedAnswer;
    if (!await hostConnectionStands(socket,)) {
      NO_KEPT_CONNECTION_SOCKETS.add(socket,);
      return await sendDirectly(true,);
    }
    /**
     What the call on the connection made again answered.
     */
    const fresh = await sendOverKept();
    if (fresh.timedOut) {
      throw new HostNoAnswerError({
        alias,
        ...(answered.address === '' ? {} : { answeredAt: answered.address, }),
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
      folder: folderPath,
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
