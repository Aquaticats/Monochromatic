/**
 Asking the process behind a kept connection's socket whether it still carries
 calls, and ending it.

 @module
 */

import {
  readdir,
  rm,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  runClient,
  runSshKeepingItsMessagesApart,
} from './kept-ssh-connection-client.ts';
import { GCLOUD_CONNECTION_PROBE_ENV, } from './config.ts';
import {
  gcloudSocketFolder,
  gcloudSocketNamePrefix,
  NO_SOCKET_FOLDER,
} from './kept-ssh-connection-socket.ts';
import {
  KEPT_DESTINATION,
  keptOptions,
} from './kept-ssh-connection-way.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Longest the `true` that shows a kept connection alive, or an `ssh -O`, may take:
 several round trips to the far side of the world on a loaded computer. A live
 connection taken for dead only costs a new one.
 */
const PROBE_TIMEOUT_MS = 5_000;

/**
 Words of OpenSSH's client (`muxclient` and `mux_client_request_session` in
 `mux.c`) that each say the call never reached the server: the server would open
 no more sessions on the kept connection, or the socket took no client, gone or
 with nobody listening. The last is written at `LogLevel=DEBUG1`.
 */
export const NEVER_SENT_MARKERS: readonly string[] = [
  'session request failed',
  'Control socket connect(',
  '" does not exist',
];

/**
 Whether the client's own messages say the call never reached the server.

 @param messages - what the client wrote about itself

 @returns whether it did not

 @example
 ```ts
 wasNeverSent('Control socket "/run/s" does not exist'); // true
 ```
 */
export function wasNeverSent(messages: string,): boolean {
  return NEVER_SENT_MARKERS.some(function said(marker,) {
    return messages.includes(marker,);
  },);
}

/**
 Longest the `true` or an `ssh -O` may take, from the environment or the default.

 @returns milliseconds
 */
function probeTimeoutMs(): number {
  /**
   Value a test names, `NaN` when it names none.
   */
  const named = Number(process.env[GCLOUD_CONNECTION_PROBE_ENV] ?? '',);
  return (Number.isFinite(named,) && (named > 0)) ? named : PROBE_TIMEOUT_MS;
}

/**
 Whether a path holds anything.

 @param path - path to look at

 @returns whether it does

 @example
 ```ts
 await standsAt('/run/user/1000/mvm-gcloud-ssh/a-b');
 ```
 */
export async function standsAt(path: string,): Promise<boolean> {
  try {
    await stat(path,);
    return true;
  }
  catch (error: unknown) {
    tagged({
      tag: standsAt.name,
      l,
    },)
      .debug(`nothing stands at ${path}: ${caughtValueText(error,)}`,);
    return false;
  }
}

/**
 Asks the kept connection to run `true`.

 @param folder - folder of the sockets

 @param socket - the connection's socket

 @returns `alive`; `full` when the server would open no more sessions on it;
 `dead` when no answer came

 @example
 ```ts
 await askKeptConnection({ folder, socket }); // 'alive'
 ```
 */
export async function askKeptConnection({
  folder,
  socket,
}: {
  readonly folder: string;
  readonly socket: string;
},): Promise<'alive' | 'dead' | 'full'> {
  /**
   What the `true` answered.
   */
  const {
    answer,
    messages,
  } = await runSshKeepingItsMessagesApart({
    args: [
      ...keptOptions(socket,),
      '-T',
      KEPT_DESTINATION,
      '--',
      'true',
    ],
    deadlineMs: probeTimeoutMs(),
    folder,
    forwardStdin: false,
  },);
  if ((!answer.timedOut) && (answer.status === 0))
    return 'alive';
  return messages.includes('session request failed',) ? 'full' : 'dead';
}

/**
 Tells the process behind one socket to end, and removes the socket.

 @param socket - the connection's socket

 @param operation - `stop` takes no new call and lets running ones finish;
 `exit` ends them too

 @example
 ```ts
 await endKeptConnection({ socket, operation: 'stop' });
 ```
 */
export async function endKeptConnection({
  socket,
  operation,
}: {
  readonly socket: string;
  readonly operation: 'exit' | 'stop';
},): Promise<void> {
  /**
   What `ssh -O` answered; a connection already gone answers a failure.
   */
  const answer = await runClient({
    args: [
      '-F',
      '/dev/null',
      '-o',
      `ControlPath=${socket}`,
      '-O',
      operation,
      KEPT_DESTINATION,
    ],
    deadlineMs: probeTimeoutMs(),
    forwardStdin: false,
    // A run that removes its machine after an interrupt keeps its `gcloud`
    // out of the reach of the next one; ending the connection stays out too.
    outOfSignalReach: true,
    program: 'ssh',
  },);
  tagged({
    tag: endKeptConnection.name,
    l,
  },)
    .debug(`ssh -O ${operation} exited ${String(answer.status,)}`,);
  await rm(
    socket,
    { force: true, },
  );
}

/**
 Ends every kept connection whose socket carries one machine's name.

 @param name - VM name without the mvm- prefix
 */
async function endConnectionsOf(name: string,): Promise<void> {
  /**
   Folder of the sockets, when one can be used.
   */
  const folder = await gcloudSocketFolder();
  if (folder === NO_SOCKET_FOLDER)
    return;
  /**
   Start of every socket name of this machine.
   */
  const prefix = gcloudSocketNamePrefix(name,);
  await Promise.all((await readdir(folder,))
    .filter(function ofThisMachine(entry,) {
      return entry.startsWith(prefix,);
    },)
    .map(async function end(entry,) {
      await endKeptConnection({
        operation: 'exit',
        socket: join(
          folder,
          entry,
        ),
      },);
    },),);
}

/**
 Ends at once every kept connection to one machine, as a destroy does.

 @param name - VM name without the mvm- prefix

 @example
 ```ts
 await closeGcloudConnections({ name: 'dev-01' });
 ```
 */
export async function closeGcloudConnections({ name, }: { readonly name: string; },): Promise<void> {
  try {
    await endConnectionsOf(name,);
  }
  catch (error: unknown) {
    tagged({
      tag: closeGcloudConnections.name,
      l,
    },)
      .warn(`a kept connection to ${name} was not ended and ends by itself: ${caughtValueText(error,)}`,);
  }
}
