/**
 One WebSocket connection for the IAP tunnel, through the `ws` library: the
 handshake status arrives on its `unexpected-response` event, so a refused
 token is told apart from a dropped connection, and headers, origin and
 subprotocol are passed to its constructor (`node_modules/@types/ws/index.d.ts`).

 @module
 */

import type {
  ClientRequest,
  IncomingMessage,
} from 'node:http';

import type { ReadonlyDeep, } from 'type-fest';
import {
  WebSocket,
  type RawData,
} from 'ws';

//region Constants

/**
 Normal closing status of a WebSocket.
 */
const CLOSE_NORMAL = 1_000;

//endregion Constants

//region Types

/**
 Why a WebSocket handshake was refused.

 @internal
 */
export class IapWebSocketHandshakeError extends Error {
  /**
   Name a log prints beside the words.
   */
  override readonly name = 'IapWebSocketHandshakeError';

  /**
   HTTP status the server answered, or 0 when the connection failed before one.
   */
  readonly status: number;

  /**
   Binds the handshake failure to its status.

   @param status - HTTP status the server answered, 0 when none came

   @param message - words describing the refusal
   */
  constructor(
    status: number,
    message: string,
  ) {
    super(message,);
    this.status = status;
  }
}

/**
 One open WebSocket connection.
 */
export type IapWebSocket = {
  /**
   Sends one binary message.
   */
  readonly send: (data: Uint8Array,) => void;
  /**
   Starts the closing handshake.
   */
  readonly close: () => void;
};

/**
 Handlers one connection reports through.
 */
export type IapWebSocketHandlers = {
  /**
   Receives each binary message.
   */
  readonly onMessage: (data: Uint8Array,) => void;
  /**
   Called once when the connection ends, by close frame, error or socket end.
   */
  readonly onClose: (closed: {
    readonly closeCode: number;
    readonly reason: string;
  },) => void;
};

/**
 What one handshake passes to {@link openIapWebSocket}.
 */
export type IapWebSocketRequest = IapWebSocketHandlers & {
  /**
   Extra handshake headers, including the bearer token.
   */
  readonly headers: Readonly<Record<string, string>>;
  /**
   Origin header value.
   */
  readonly origin: string;
  /**
   WebSocket subprotocol name.
   */
  readonly subprotocol: string;
  /**
   Address to open.
   */
  readonly url: string;
};

//endregion Types

//region Connection

/**
 Opens one WebSocket connection and resolves once the server accepted it.

 @param headers - handshake headers including the bearer token

 @param onClose - receiver of the connection ending

 @param onMessage - receiver of each binary message

 @param origin - Origin header value

 @param subprotocol - WebSocket subprotocol name

 @param url - address to open

 @returns the open connection

 @throws {@link IapWebSocketHandshakeError} when the handshake fails or is refused

 @example
 ```ts
 const socket = await openIapWebSocket({ headers: {}, origin: 'o', onClose() {}, onMessage() {}, subprotocol: 's', url: 'ws://127.0.0.1:1/' });
 ```
 */
export async function openIapWebSocket({
  headers,
  onClose,
  onMessage,
  origin,
  subprotocol,
  url,
}: IapWebSocketRequest,): Promise<IapWebSocket> {
  /**
   What the handshake settles with.
   */
  const opened = Promise.withResolvers<IapWebSocket>();
  /**
   Mutable state of this connection.
   */
  const state = {
    closed: false,
    opened: false,
  };
  /**
   The `ws` connection; its binary messages arrive as Node buffers.
   */
  const socket = new WebSocket(
    url,
    [subprotocol,],
    {
      headers,
      origin,
      perMessageDeflate: false,
    },
  );
  socket.binaryType = 'nodebuffer';
  /**
   Called once when an open connection ends.

   @param closeCode - WebSocket close code the server sent, or 0 when none came

   @param reason - why it ended
   */
  function finish({
    closeCode,
    reason,
  }: {
    readonly closeCode: number;
    readonly reason: string;
  },): void {
    if (state.closed || (!state.opened))
      return;
    state.closed = true;
    onClose({
      closeCode,
      reason,
    },);
  }
  socket.on(
    'unexpected-response',
    function refused(
      _request: ClientRequest,
      response: IncomingMessage,
    ): void {
      /**
       HTTP status the server answered.
       */
      const status = response.statusCode ?? 0;
      response.resume();
      opened.reject(new IapWebSocketHandshakeError(
        status,
        `the tunnel handshake was answered HTTP ${String(status,)}`,
      ),);
      socket.terminate();
    },
  );
  socket.on(
    'open',
    function ready(): void {
      state.opened = true;
      opened.resolve({
        close(): void {
          if (!state.closed)
            socket.close(CLOSE_NORMAL,);
        },
        send(data: Uint8Array,): void {
          socket.send(data,);
        },
      },);
    },
  );
  socket.on(
    'message',
    function received(
      data: RawData,
      isBinary: boolean,
    ): void {
      if (!isBinary)
        return;
      if (Array.isArray(data,)) {
        onMessage(Buffer.concat(data,),);
        return;
      }
      if (data instanceof ArrayBuffer) {
        onMessage(new Uint8Array(data,),);
        return;
      }
      onMessage(new Uint8Array(
        data.buffer,
        data.byteOffset,
        data.byteLength,
      ),);
    },
  );
  socket.on(
    'error',
    function failed(error: ReadonlyDeep<Error>,): void {
      if (!state.opened)
        opened.reject(new IapWebSocketHandshakeError(
          0,
          `the tunnel connection failed: ${error.message}`,
        ),);
    },
  );
  socket.on(
    'close',
    function closedNow(
      code: number,
      reason: Buffer,
    ): void {
      /**
       Reason text, empty when the close frame carried none.
       */
      const detail = (reason.length === 0)
        ? ''
        : `: ${reason.toString('utf8',)}`;
      finish({
        closeCode: code,
        reason: `the tunnel connection closed with code ${String(code,)}${detail}`,
      },);
    },
  );
  return await opened.promise;
}

//endregion Connection
