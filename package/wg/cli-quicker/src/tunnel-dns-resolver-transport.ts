/**
 Varlink call and interface index reading for the tunnel DNS resolver.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { connect, } from 'node:net';

import { ResolverTimeoutError, } from './errors.ts';

/**
 Unix socket of the systemd-resolved varlink interface.
 */
export const RESOLVE_SOCKET_PATH = '/run/systemd/resolve/io.systemd.Resolve';

/**
 Milliseconds a whole varlink call may take before it is abandoned.
 This is a total deadline from the start of the call,
 not a limit on silence,
 because a peer that sends one byte every few seconds is never silent.
 */
const CALL_TIMEOUT_MS = 10_000;

/**
 Most bytes of one varlink reply that are read.
 A reply for one record is a few hundred bytes,
 so a larger one is not from a resolver that answers this question.
 */
export const MAX_REPLY_BYTES = 1_048_576;

/**
 Sends one varlink request and returns the reply text.
 */
export type VarlinkTransport = (call: { readonly payload: string; },) => Promise<string>;

/**
 Reads the kernel index of an interface.
 */
export type InterfaceIndexReader = (call: { readonly interfaceName: string; },) => Promise<number>;

/**
 Calls the resolver's varlink socket once.

 The request is a JSON object ended by a NUL byte,
 and the reply is read up to the next NUL byte.
 The call ends at a total deadline,
 and a reply longer than the cap is refused,
 so a stalled or hostile peer cannot hold the watcher or fill its memory.
 Each chunk is searched for the terminator once,
 and the pieces are joined once at the end.

 @param payload - JSON request text without the terminator.

 @param socketPath - Socket to call.

 @param timeoutMs - Milliseconds from the start of the call before it is abandoned.

 @param maxReplyBytes - Most reply bytes read.

 @returns Reply JSON text without the terminator.

 @throws When the socket cannot be reached,
 closes before a reply,
 does not finish answering in time,
 or sends a reply longer than the cap.

 @example
 ```ts
 await callVarlink({ payload: '{"method":"org.varlink.service.GetInfo"}' });
 ```
 */
export function callVarlink(
  {
    payload,
    socketPath = RESOLVE_SOCKET_PATH,
    timeoutMs = CALL_TIMEOUT_MS,
    maxReplyBytes = MAX_REPLY_BYTES,
  }: {
    readonly payload: string;
    readonly socketPath?: string;
    readonly timeoutMs?: number;
    readonly maxReplyBytes?: number;
  },
): Promise<string> {
  /**
   Promise capability settled by the socket events.
   */
  const {
    promise,
    resolve,
    reject,
  } = Promise.withResolvers<string>();
  /**
   Reply pieces received so far, and their total size.
   */
  const reply = {
    chunks: [] as Buffer[],
    bytes: 0,
  };
  /**
   Connection to the resolver.
   */
  const socket = connect(socketPath,);
  /**
   Total deadline of the call.
   */
  const deadline = setTimeout(
    function onDeadline(): void {
      socket.destroy(new ResolverTimeoutError(`${socketPath} did not finish answering within ${String(timeoutMs,)} ms`,),);
    },
    timeoutMs,
  );
  socket.once(
    'connect',
    function sendRequest(): void {
      socket.write(`${payload}\0`,);
    },
  );
  socket.on(
    'data',
    function collect(chunk: Buffer,): void {
      /**
       Position of the reply terminator in this chunk.
       */
      const end = chunk.indexOf(0,);
      /**
       Reply bytes this chunk adds.
       */
      const added = end === (-1) ? chunk.length : end;
      if ((reply.bytes + added) > maxReplyBytes) {
        socket.destroy(new Error(`${socketPath} sent a reply longer than ${String(maxReplyBytes,)} bytes`,),);
        return;
      }
      reply.bytes += added;
      reply.chunks
        .push(chunk.subarray(
          0,
          added,
        ),);
      if (end !== (-1)) {
        resolve(Buffer.concat(reply.chunks,)
          .toString('utf8',),);
        socket.destroy();
      }
    },
  );
  socket.once(
    'error',
    function fail(error: Error,): void {
      reject(error,);
    },
  );
  socket.once(
    'close',
    function closedEarly(): void {
      clearTimeout(deadline,);
      reject(new Error(`${socketPath} closed before it answered`,),);
    },
  );
  return promise;
}

/**
 Reads the kernel index of an interface from sysfs.

 @param interfaceName - Interface name.

 @param sysfsRoot - Directory that lists interfaces,
 replaceable in tests.

 @returns The index.

 @throws When the name could name another path or the index is not a number.

 @example
 ```ts
 await readInterfaceIndex({ interfaceName: 'wg0' });
 ```
 */
export async function readInterfaceIndex(
  {
    interfaceName,
    sysfsRoot = '/sys/class/net',
  }: {
    readonly interfaceName: string;
    readonly sysfsRoot?: string;
  },
): Promise<number> {
  if ((interfaceName === '') || interfaceName.includes('/',)
    || (interfaceName === '.')
    || (interfaceName === '..'))
    throw new Error(`${interfaceName} is not an interface name`,);
  /**
   Index file content.
   */
  const text = await readFile(
    `${sysfsRoot}/${interfaceName}/ifindex`,
    'utf8',
  );
  /**
   Parsed index.
   */
  const index = Math.trunc(
    Number(text.trim(),),
  );
  if ((!Number.isInteger(index,)) || (index < 1))
    throw new Error(`${interfaceName} has no usable interface index: ${text.trim()}`,);
  return index;
}
