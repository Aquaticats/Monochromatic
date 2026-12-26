/**
 One WebSocket connection for the IAP tunnel, through the `ws` library: the
 handshake status arrives on its `unexpected-response` event, so a refused
 token is told apart from a dropped connection, and headers, origin and
 subprotocol are passed to its constructor (`node_modules/@types/ws/index.d.ts`).

 @module
 */

import type { IncomingMessage, } from 'node:http';
import type { ClientRequest, } from 'node:http';

import WebSocket from 'ws';

//region Types

/**
 Why a WebSocket handshake was refused.

 @internal
 */
export class IapWebSocketHandshakeError extends Error {
  override readonly name = 'IapWebSocketHandshakeError';

  /**
   HTTP status the server answered, or 0 when the connection failed before one.

   @param status - HTTP status
   *
   * @param message - words describing the refusal
   */
  readonly status: number;

  /**
   Binds the handshake failure to its status.

   @param status - HTTP status the server answered, 0 when none came

   @param message - words describing the refusal
   */
  constructor(status: number, message: string,) {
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
  readonly onClose: (reason: string,) => void;
};

//endregion Types

//region Connection

/**
 Opens one WebSocket connection and resolves once the server accepted it.

 @param options - URL, handshake headers, origin, subprotocol and handlers

 @returns the open connection

 @throws {@link IapWebSocketHandshakeError} when the handshake fails or is refused
 */
// oxlint-disable-next-line promise/avoid-new -- a WebSocket reports its handshake through events; this bridge resolves once, which PP1 allows at a callback-API boundary.
export function openIapWebSocket({
  headers,
  onClose,
  onMessage,
  origin,
  subprotocol,
  url,
}: {
  readonly headers: Readonly<Record<string, string>>;
  readonly onClose: (reason: string,) => void;
  readonly onMessage: (data: Uint8Array,) => void;
  readonly origin: string;
  readonly subprotocol: string;
  readonly url: string;
},): Promise<IapWebSocket> {
  return new Promise(function connect(resolve, reject,): void {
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
     Whether the connection has already reported its close.
     */
    let closed = false;
    /**
     Whether the handshake completed.
     */
    let opened = false;
    /**
     Called once when the connection ends.

     @param reason - why it ended
     */
    function finish(reason: string,): void {
      if (closed || !opened)
        return;
      closed = true;
      onClose(reason,);
    }
    socket.on(
      'unexpected-response',
      function refused(_request: ClientRequest, response: IncomingMessage,): void {
        /**
         HTTP status the server answered.
         */
        const status = response.statusCode ?? 0;
        response.resume();
        reject(new IapWebSocketHandshakeError(
          status,
          `the tunnel handshake was answered HTTP ${String(status,)}`,
        ),);
        socket.terminate();
      },
    );
    socket.on(
      'open',
      function ready() {
        opened = true;
        resolve({
          close(): void {
            if (!closed)
              socket.close(1000,);
          },
          send(data: Uint8Array,): void {
            socket.send(data,);
          },
        },);
      },
    );
    socket.on(
      'message',
      function received(data: WebSocket.RawData, isBinary: boolean,) {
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
        onMessage(new Uint8Array(data.buffer, data.byteOffset, data.byteLength,),);
      },
    );
    socket.on(
      'error',
      function failed(error: Error,) {
        if (!opened)
          reject(new IapWebSocketHandshakeError(0, `the tunnel connection failed: ${error.message}`,),);
      },
    );
    socket.on(
      'close',
      function closedNow(code: number, reason: Buffer,) {
        finish(`the tunnel connection closed with code ${String(code,)}${reason.length === 0 ? '' : `: ${reason.toString('utf8',)}`}`,);
      },
    );
  },);
}

//endregion Connection
