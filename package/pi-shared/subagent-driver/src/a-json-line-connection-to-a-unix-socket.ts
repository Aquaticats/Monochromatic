/**
 A newline-delimited JSON-RPC connection to a Unix socket: the bounded connect, whole-line reading and one request with its
 response by id that the landing uses to speak to the per-worktree file-enforcer server.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { once, } from 'node:events';
import {
  createConnection,
  type Socket,
} from 'node:net';
import { createInterface, } from 'node:readline';
import { setTimeout as wait, } from 'node:timers/promises';
import type { PiRecord, } from './driver-types.ts';
import { isRecord, } from './read-pi-fields.ts';

/**
 The sentinel that says a wait for a line passed its bound.
 */
const TIMED_OUT: unique symbol = Symbol('the socket line wait passed its bound',);

/**
 One request of the JSON-RPC connection.
 */
export type JsonLineRequest = {
  /**
   The request id.
   */
  readonly id: number;

  /**
   The method name.
   */
  readonly method: string;

  /**
   Its parameters.
   */
  readonly params: unknown;
};

/**
 One open JSON line connection.
 */
export type JsonLineConnection = {
  /**
   Sends one request and answers the response with the same id.
   */
  readonly request: (request: JsonLineRequest) => Promise<PiRecord>;

  /**
   Closes the connection.
   */
  readonly close: () => void;
};

/**
 Waits for a socket to connect, bounded in time.

 @param socket - the connecting socket
 
 @param timeoutMilliseconds - how long the connect may take

 @returns the connected socket

 @example
 ```ts
 const socket = await connectedSocket({ socket, timeoutMilliseconds: 5_000, });
 ```
 */
async function connectedSocket({
  socket,
  timeoutMilliseconds,
}: {
  readonly socket: Socket;
  readonly timeoutMilliseconds: number;
},): Promise<Socket> {
  socket.setEncoding('utf8',);
  socket.setTimeout(
    timeoutMilliseconds,
    function timedOut(): void {
      socket.destroy(new Error(`the socket did not connect within ${String(timeoutMilliseconds,)} ms`,),);
    },
  );
  await once(
    socket,
    'connect',
  );
  socket.setTimeout(0,);
  return socket;
}

/**
 Opens a connected socket to a Unix path, bounded in time.

 @param path - the socket path
 
 @param timeoutMilliseconds - how long the connect may take

 @returns the connected socket

 @example
 ```ts
 const socket = await openConnectedSocket({ path: '/run/user/1/x.sock', timeoutMilliseconds: 5_000, });
 ```
 */
export async function openConnectedSocket({
  path,
  timeoutMilliseconds,
}: {
  readonly path: string;
  readonly timeoutMilliseconds: number;
},): Promise<Socket> {
  return await connectedSocket({
    socket: createConnection({ path, },),
    timeoutMilliseconds,
  },);
}

/**
 Reads the next line or the bound's sentinel within a bound.

 @param iterator - the socket's line iterator
 
 @param timeoutMilliseconds - how long one line may take

 @returns the iterator's result, or the bound's sentinel

 @throws Error when the line wait passed its bound

 @example
 ```ts
 const outcome = await nextLineOutcome({ iterator, timeoutMilliseconds: 5_000, });
 ```
 */
async function nextLineOutcome({
  iterator,
  timeoutMilliseconds,
}: {
  readonly iterator: AsyncIterator<string>;
  readonly timeoutMilliseconds: number;
},): Promise<IteratorResult<string> | typeof TIMED_OUT> {
  /**
   The controller that stops the timer when the line arrives.
   */
  const controller = new AbortController();
  /**
   The signal the timer aborts.
   */
  const { signal, } = controller;
  /**
   The timer that ends a wait that gets no line.
   */
  const timer = setTimeout(
    function abort(): void {
      controller.abort();
    },
    timeoutMilliseconds,
  );
  try {
    /**
     What the line iterator or the bound answered.
     */
    const outcome = await Promise.race([
      iterator.next(),
      wait(
        timeoutMilliseconds,
        TIMED_OUT,
        { signal, },
      ),
    ],);
    clearTimeout(timer,);
    controller.abort();
    return outcome;
  }
  catch (error) {
    clearTimeout(timer,);
    if (signal.aborted) {
      throw new Error(
        `the socket sent no line within ${String(timeoutMilliseconds,)} ms`,
        { cause: error, },
      );
    }
    controller.abort();
    throw error;
  }
}

/**
 Reads the next whole line within a bound.

 @param iterator - the socket's line iterator
 
 @param timeoutMilliseconds - how long one line may take
 
 @param failure - what the socket reported failing, if anything

 @returns the line

 @throws Error when the socket closed, failed or passed the bound

 @example
 ```ts
 const line = await nextLineWithin({ iterator, timeoutMilliseconds: 5_000, failure: {}, });
 ```
 */
export async function nextLineWithin({
  iterator,
  timeoutMilliseconds,
  failure,
}: {
  readonly iterator: AsyncIterator<string>;
  readonly timeoutMilliseconds: number;
  readonly failure: { readonly error?: Error };
},): Promise<string> {
  /**
   What the line iterator or the bound answered.
   */
  const outcome = await nextLineOutcome({
    iterator,
    timeoutMilliseconds,
  },);
  if (outcome === TIMED_OUT) {
    throw new Error(`the socket sent no line within ${String(timeoutMilliseconds,)} ms`,);
  }
  if (outcome.done === true) {
    throw failure.error ?? new Error('the socket closed before the response arrived',);
  }
  return outcome.value;
}

/**
 Opens a newline-delimited JSON-RPC connection and answers its request function.

 @param path - the Unix socket path
 
 @param timeoutMilliseconds - the bound on connecting and on each response line

 @returns the connection

 @example
 ```ts
 const connection = await openJsonLineConnection({ path: '/run/user/1/x.sock', timeoutMilliseconds: 5_000, });
 ```
 */
export async function openJsonLineConnection({
  path,
  timeoutMilliseconds,
}: {
  readonly path: string;
  readonly timeoutMilliseconds: number;
},): Promise<JsonLineConnection> {
  /**
   The connected socket.
   */
  const socket = await openConnectedSocket({
    path,
    timeoutMilliseconds,
  },);
  /**
   The socket's failure, when it reports one.
   */
  const failure: { error?: Error } = {};
  socket.on(
    'error',
    function failed(error: unknown,): void {
      failure.error = new Error(caughtValueText(error,),);
    },
  );
  /**
   The line reader over the socket.
   */
  const lines = createInterface({
    input: socket,
    crlfDelay: Number.POSITIVE_INFINITY,
  },);
  /**
   The iterator over whole lines.
   */
  const iterator: AsyncIterator<string> = lines[Symbol.asyncIterator]();

  /**
   Sends one request and answers its response object.

   @param id - the request id

   @param method - the request method

   @param params - the request parameters

   @returns the response with the same id

   @throws Error when the response never arrives
   */
  async function request({
    id,
    method,
    params,
  }: JsonLineRequest,): Promise<PiRecord> {
    socket.write(`${JSON.stringify({
      jsonrpc: '2.0',
      id,
      method,
      params,
    },)}\n`,);
    /* oxlint-disable eslint/no-await-in-loop -- a notification without this id may arrive before the response, and each one is
       read in turn from the same stream. See doc/lint/sequential-awaits.md. */
    for (;;) {
      /**
       The next line the socket sent.
       */
      const line = await nextLineWithin({
        iterator,
        timeoutMilliseconds,
        failure,
      },);
      /**
       What that line parsed to.
       */
      const parsed: unknown = JSON.parse(line,);
      if (isRecord(parsed,) && (Reflect.get(
        parsed,
        'id',
      ) === id)) {
        return parsed;
      }
    }
    /* oxlint-enable eslint/no-await-in-loop */
  }

  /**
   Closes the connection and its line reader.
   */
  function close(): void {
    lines.close();
    socket.destroy();
  }

  return {
    request,
    close,
  };
}
