/**
 A small RFC 6455 WebSocket client over Node's own `http` and `https` modules,
 just enough for the IAP tunnel: binary messages both ways, ping answers and a
 close handshake, with the handshake status kept so a refused token is told
 apart from a dropped connection.

 Node's built-in `WebSocket` gives no handshake status, and a refused token
 must be named as one.

 @module
 */

import { createHash, randomBytes, } from 'node:crypto';
import { request as httpRequest, } from 'node:http';
import { request as httpsRequest, } from 'node:https';
import type { Duplex, } from 'node:stream';

//region Constants

/**
 Key RFC 6455 section 1.3 accepts mixed with the client key.
 */
const WEBSOCKET_GUID = '258EAFA5-E914-47DA-95CA-C5AB0DC85B11';

/**
 Mask key length in bytes.
 */
const MASK_BYTES = 4;

/**
 Payload length that fits in seven bits.
 */
const SHORT_PAYLOAD_MAX = 125;

/**
 Payload length marker for a sixteen-bit length.
 */
const MEDIUM_PAYLOAD_MARKER = 126;

/**
 Payload length marker for a sixty-four-bit length.
 */
const LONG_PAYLOAD_MARKER = 127;

/**
 Opcode of a continuation frame.
 */
const OPCODE_CONTINUATION = 0x0;

/**
 Opcode of a text frame.
 */
const OPCODE_TEXT = 0x1;

/**
 Opcode of a binary frame.
 */
const OPCODE_BINARY = 0x2;

/**
 Opcode of a close frame.
 */
const OPCODE_CLOSE = 0x8;

/**
 Opcode of a ping frame.
 */
const OPCODE_PING = 0x9;

/**
 Opcode of a pong frame.
 */
const OPCODE_PONG = 0xA;

//endregion Constants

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
   Receives each complete binary message.
   */
  readonly onMessage: (data: Uint8Array,) => void;
  /**
   Called once when the connection ends, by close frame, error or socket end.
   */
  readonly onClose: (reason: string,) => void;
};

//endregion Types

//region Frames

/**
 Builds one masked client frame.

 @param opcode - frame opcode

 @param payload - frame payload

 @returns frame bytes
 */
function clientFrame(opcode: number, payload: Uint8Array,): Buffer {
  /**
   Mask key, fresh for every frame as RFC 6455 requires.
   */
  const mask = randomBytes(MASK_BYTES,);
  /**
   Length of the payload.
   */
  const length = payload.length;
  /**
   Bytes before the payload.
   */
  const headerLength = 2 + (length <= SHORT_PAYLOAD_MAX
    ? 0
    : (length <= 0xFFFF ? 2 : 8)) + MASK_BYTES;
  /**
   Whole frame.
   */
  const frame = Buffer.alloc(headerLength + length,);
  frame[0] = 0x80 | opcode;
  if (length <= SHORT_PAYLOAD_MAX) {
    frame[1] = 0x80 | length;
  }
  else if (length <= 0xFFFF) {
    frame[1] = 0x80 | MEDIUM_PAYLOAD_MARKER;
    frame.writeUInt16BE(
      length,
      2,
    );
  }
  else {
    frame[1] = 0x80 | LONG_PAYLOAD_MARKER;
    frame.writeBigUInt64BE(
      BigInt(length,),
      2,
    );
  }
  mask.copy(
    frame,
    headerLength - MASK_BYTES,
  );
  for (let index = 0; index < length; index += 1)
    frame[headerLength + index] = (payload[index] ?? 0) ^ (mask[index % MASK_BYTES] ?? 0);
  return frame;
}

/**
 Reads frames off one stream and reports complete binary messages.

 @param handlers - message and close receivers

 @returns an object with the buffered writer and the frame parser
 */
function frameReader(handlers: IapWebSocketHandlers, socket: Duplex,): {
  readonly read: (chunk: Buffer,) => void;
  readonly parts: Uint8Array[];
  readonly state: { messageOpcode: number; closed: boolean; };
} {
  /**
   Buffer holding bytes not yet parsed.
   */
  let pending: Buffer = Buffer.alloc(0,);
  /**
   Pieces of a fragmented message being assembled.
   */
  const parts: Uint8Array[] = [];
  /**
   Opcode of the fragmented message being assembled.
   */
  const state = {
    closed: false,
    messageOpcode: 0,
  };
  /**
   Parses one frame from the front of the buffer.

   @param socket - stream to write pong and close frames to

   @returns whether another frame may be parsed

   @throws Error when a server frame is invalid or masked
   */
  function parseOne(): boolean {
    if (pending.length < 2)
      return false;
    /**
     First header byte.
     */
    const first = pending[0] ?? 0;
    /**
     Second header byte.
     */
    const second = pending[1] ?? 0;
    /**
     Whether the frame is the last fragment of a message.
     */
    const final = (first & 0x80) !== 0;
    /**
     Frame opcode.
     */
    const opcode = first & 0x0F;
    if ((second & 0x80) !== 0)
      throw new Error('server sent a masked WebSocket frame',);
    /**
     Payload length, or the marker for a longer field.
     */
    let length = second & 0x7F;
    /**
     Bytes the header occupies before the payload.
     */
    let offset = 2;
    if (length === MEDIUM_PAYLOAD_MARKER) {
      if (pending.length < 4)
        return false;
      length = pending.readUInt16BE(2,);
      offset = 4;
    }
    else if (length === LONG_PAYLOAD_MARKER) {
      if (pending.length < 10)
        return false;
      length = Number(pending.readBigUInt64BE(2,),);
      offset = 10;
    }
    if (pending.length < offset + length)
      return false;
    /**
     Complete payload.
     */
    const payload = pending.subarray(
      offset,
      offset + length,
    );
    pending = pending.subarray(offset + length,);
    if (opcode === OPCODE_CLOSE) {
      state.closed = true;
      socket.write(clientFrame(OPCODE_CLOSE, Buffer.alloc(0,),),);
      socket.end();
      handlers.onClose('the tunnel server closed the WebSocket',);
      return false;
    }
    if (opcode === OPCODE_PING) {
      socket.write(clientFrame(OPCODE_PONG, payload,),);
      return true;
    }
    if (opcode === OPCODE_PONG)
      return true;
    if ((opcode !== OPCODE_BINARY) && (opcode !== OPCODE_TEXT) && (opcode !== OPCODE_CONTINUATION))
      throw new Error(`server sent unknown WebSocket opcode ${String(opcode,)}`,);
    if (opcode !== OPCODE_CONTINUATION)
      state.messageOpcode = opcode;
    parts.push(Buffer.from(payload,),);
    if (!final)
      return true;
    /**
     Whole message bytes.
     */
    const message = Buffer.concat(parts,);
    parts.length = 0;
    if (state.messageOpcode === OPCODE_BINARY)
      handlers.onMessage(new Uint8Array(message.buffer, message.byteOffset, message.byteLength,),);
    return true;
  }
  return {
    parts,
    read(chunk: Buffer,): void {
      pending = (pending.length === 0)
        ? chunk
        : Buffer.concat([
          pending,
          chunk,
        ],);
      // oxlint-disable-next-line no-bitwise -- WebSocket frame parsing reads bit fields
      while (!state.closed && parseOne()) {
        // One frame at a time until the buffer holds less than a header.
      }
    },
    state,
  };
}

//endregion Frames

//region Connection

/**
 Opens one WebSocket connection and resolves once the server accepted it.

 @param options - URL, handshake headers, subprotocol and handlers

 @returns the open connection

 @throws {@link IapWebSocketHandshakeError} when the handshake fails or is refused
 */
// oxlint-disable-next-line promise/avoid-new -- a socket handshake is a callback API; this bridge resolves once, which PP1 allows at a callback-API boundary.
export function openIapWebSocket({
  headers,
  onClose,
  onMessage,
  subprotocol,
  url,
}: {
  readonly headers: Readonly<Record<string, string>>;
  readonly onClose: (reason: string,) => void;
  readonly onMessage: (data: Uint8Array,) => void;
  readonly subprotocol: string;
  readonly url: string;
},): Promise<IapWebSocket> {
  return new Promise(function connect(resolve, reject,) {
    /**
     Parsed target URL.
     */
    const target = new URL(url,);
    /**
     Key sent in `Sec-WebSocket-Key`.
     */
    const key = randomBytes(16,)
      .toString('base64',);
    /**
     Request function for the URL's scheme.
     */
    const requestFor = target.protocol === 'wss:'
      ? httpsRequest
      : httpRequest;
    /**
     Handshake request.
     */
    const request = requestFor({
      headers: {
        Connection: 'Upgrade',
        'Sec-WebSocket-Key': key,
        'Sec-WebSocket-Protocol': subprotocol,
        'Sec-WebSocket-Version': '13',
        Upgrade: 'websocket',
        ...headers,
      },
      hostname: target.hostname,
      method: 'GET',
      path: `${target.pathname}${target.search}`,
      port: ((target.port === '') ? undefined : Number(target.port,)),
    },);
    /**
     The upgrade socket, set once the server answers 101.
     */
    let socket: Duplex | undefined;
    /**
     Whether the connection has already reported its close.
     */
    let closed = false;
    /**
     Called once when the connection ends.

     @param reason - why it ended
     */
    function finish(reason: string,): void {
      if (closed)
        return;
      closed = true;
      onClose(reason,);
    }
    request.on(
      'response',
      function refused(response,) {
        /**
         HTTP status the server answered.
         */
        const status = response.statusCode ?? 0;
        response.resume();
        reject(new IapWebSocketHandshakeError(
          status,
          `the tunnel handshake was answered HTTP ${String(status,)}`,
        ),);
      },
    );
    request.on(
      'error',
      function failed(error,) {
        reject(new IapWebSocketHandshakeError(
          0,
          `the tunnel connection failed: ${error.message}`,
        ),);
      },
    );
    request.on(
      'upgrade',
      function upgraded(response, upgradeSocket, head,) {
        /**
         Expected `Sec-WebSocket-Accept` value.
         */
        const expected = createHash('sha1',)
          .update(`${key}${WEBSOCKET_GUID}`,)
          .digest('base64',);
        if (response.headers['sec-websocket-accept'] !== expected) {
          upgradeSocket.destroy();
          reject(new IapWebSocketHandshakeError(
            response.statusCode ?? 0,
            'the tunnel server answered a wrong WebSocket accept value',
          ),);
          return;
        }
        socket = upgradeSocket;
        /**
         Frame parser for this socket.
         */
        const reader = frameReader({
          onClose: finish,
          onMessage,
        }, upgradeSocket,);
        socket.on(
          'data',
          function fromServer(chunk: Buffer,) {
            try {
              reader.read(chunk,);
            }
            catch (error: unknown) {
              finish(Error.isError(error,)
                ? error.message
                : 'the tunnel server sent an invalid WebSocket frame',);
              socket?.destroy();
            }
          },
        );
        socket.on(
          'close',
          function ended() {
            finish('the tunnel connection closed',);
          },
        );
        socket.on(
          'error',
          function socketFailed(error,) {
            finish(`the tunnel connection failed: ${error.message}`,);
          },
        );
        if (head.length > 0) {
          try {
            reader.read(head,);
          }
          catch (error: unknown) {
            finish(Error.isError(error,)
              ? error.message
              : 'the tunnel server sent an invalid WebSocket frame',);
            socket.destroy();
            return;
          }
        }
        resolve({
          close(): void {
            if ((socket !== undefined) && (!closed)) {
              try {
                socket.write(clientFrame(OPCODE_CLOSE, Buffer.alloc(0,),),);
              }
              catch (error: unknown) {
                finish(Error.isError(error,)
                  ? error.message
                  : 'the tunnel connection could not be closed',);
              }
              socket.end();
            }
          },
          send(data: Uint8Array,): void {
            if (socket === undefined)
              throw new Error('the tunnel WebSocket is not open',);
            socket.write(clientFrame(OPCODE_BINARY, data,),);
          },
        },);
      },
    );
    request.end();
  },);
}

//endregion Connection
