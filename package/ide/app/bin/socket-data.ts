// Typed socket data waits for the IDE inspection scripts.

import type { Socket } from 'node:net';

/**
 Wait for the next data chunk on a socket.

 @param socket - The connected socket.

 @param bound - An optional signal whose abort rejects the wait.

 @returns The received buffer chunk.

 @internal
 */
export function nextSocketData({
  socket,
  bound
}: {
  readonly socket: Socket;
  readonly bound?: { readonly signal: AbortSignal }
}): Promise<Buffer> {
  /**
   The settled data promise.
   */
  const {
    promise,
    resolve,
    reject
  } = Promise.withResolvers<Buffer>();
  /**
   The abort listener, when a timeout bound is given.
   */
  const abort = bound?.signal;
  if ((abort !== undefined) && abort.aborted) throw new Error('waiting for socket data was already aborted');
  /**
   Clears the abort listener once data arrives.
   */
  function removeAbort(): void {
    if (abort !== undefined) abort.removeEventListener(
      'abort',
      onAbort
    );
  }
  /**
   Rejects a timed-out socket data wait.
   */
  function onAbort(): void {
    socket.off(
      'data',
      onData
    );
    reject(new Error('waiting for socket data timed out'));
  }
  /**
   Resolves the wait with the socket chunk.

   @param chunk - The received socket chunk.
   */
  function onData(chunk: Buffer): void {
    removeAbort();
    resolve(chunk);
  }
  socket.once(
    'data',
    onData
  );
  if (abort !== undefined) abort.addEventListener(
    'abort',
    onAbort,
    { once: true }
  );
  return promise;
}
