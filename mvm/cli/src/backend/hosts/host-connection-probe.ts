/**
 Asking the process behind one host's kept connection whether it still carries
 calls, and ending it.

 @module
 */

import { rm, } from 'node:fs/promises';

import {
  hostKeptOnlyOptions,
  hostProbeTimeoutMs,
} from './ssh-command.ts';
import {
  dropKeptConnection,
  runSsh,
} from './ssh-command-run.ts';
import {
  hostSocketFolder,
  hostSocketPath,
  NO_HOST_SOCKET_FOLDER,
} from './socket.ts';

/**
 Asks the kept connection to one host to run a no-op command every host shell has.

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
      'echo',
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
