/**
 A stand-in IAP tunnel server speaking the frame layout mvm's own tunnel
 implements, on the `ws` library. It is made for tests and is not a capture of
 Google's service: it answers connect with a session id, echoes DATA frames,
 acknowledges received bytes, and can refuse a token, never answer or cut a
 connection.

 @module
 */

import {
  createServer,
  type IncomingMessage,
} from 'node:http';
import type { Duplex, } from 'node:stream';

import {
  WebSocketServer,
  type WebSocket,
} from 'ws';

//region Constants

/**
 Tag of the connect answer holding the session id.
 */
const TAG_SID = 0x00_01;

/**
 Tag of the reconnect answer holding the confirmed byte count.
 */
const TAG_RECONNECT_ACK = 0x00_02;

/**
 Tag of a DATA frame.
 */
const TAG_DATA = 0x00_04;

/**
 Tag of an ack frame holding the cumulative received byte count.
 */
const TAG_ACK = 0x00_07;

/**
 Bytes of a frame tag.
 */
const TAG_BYTES = 2;

/**
 Bytes of a length or count field.
 */
const FIELD_BYTES = 4;

/**
 Bytes of a 64-bit count field.
 */
const COUNT_BYTES = 8;

/**
 Bytes before a payload: tag and length.
 */
const PAYLOAD_HEADER_BYTES = TAG_BYTES + FIELD_BYTES;

/**
 Bytes before a count: tag and count.
 */
const COUNT_HEADER_BYTES = TAG_BYTES + COUNT_BYTES;

/**
 WebSocket close code and reason IAP sends for an instance it does not know
 yet (Google Cloud IAP FAQ, error codes 4047; seen on 2026-12-26).
 */
const UNKNOWN_INSTANCE_CLOSE_CODE = 4_047;

/**
 Close reason IAP sends with code 4047.
 */
const UNKNOWN_INSTANCE_CLOSE_REASON = 'Failed to lookup instance';

//endregion Constants

//region Shapes

/**
 Options one stand-in server runs with.
 */
export type IapTunnelServerOptions = {
  /**
   Bearer token the server accepts.
   */
  readonly token?: string;
  /**
   Whether the server never answers the connect.
   */
  readonly neverAnswer?: boolean;
  /**
   Number of DATA frames before the server cuts the connection.
   */
  readonly cutAfterDataFrames?: number;
  /**
   Number of connect asks answered with close code 4047 before one is
   accepted, as IAP does for an instance it does not know yet.
   */
  readonly unknownInstanceTimes?: number;
};

/**
 A running stand-in tunnel server.
 */
export type RunningIapTunnelServer = AsyncDisposable & {
  /**
   Base WebSocket URL of the server.
   */
  readonly url: string;
  /**
   Number of connections accepted so far.
   */
  readonly connections: () => number;
  /**
   Authorization headers received.
   */
  readonly tokens: readonly string[];
  /**
   DATA payloads received.
   */
  readonly sent: readonly Uint8Array[];
};

/**
 Session state kept for reconnect.
 */
type Session = {
  received: number;
  sent: Uint8Array[];
};

/**
 Counters of one stand-in server.
 */
type ServerState = {
  connections: number;
  readonly sessions: Map<string, Session>;
  readonly sockets: Set<Duplex>;
  readonly tokens: string[];
  readonly sent: Uint8Array[];
  unknownCloses: number;
};

//endregion Shapes

//region Frames

/**
 Builds one protocol frame with a length-prefixed payload.

 @param tag - frame tag

 @param payload - payload bytes

 @returns frame bytes
 */
function payloadFrame({
  payload,
  tag,
}: {
  readonly payload: Uint8Array;
  readonly tag: number;
},): Buffer {
  /**
   Whole frame.
   */
  const frame = Buffer.alloc(PAYLOAD_HEADER_BYTES + payload.length,);
  frame.writeUInt16BE(
    tag,
    0,
  );
  frame.writeUInt32BE(
    payload.length,
    TAG_BYTES,
  );
  Buffer.from(payload,)
    .copy(
    frame,
    PAYLOAD_HEADER_BYTES,
    );
  return frame;
}

/**
 Builds one protocol frame with a 64-bit count.

 @param tag - frame tag

 @param bytes - count

 @returns frame bytes
 */
function countFrame({
  bytes,
  tag,
}: {
  readonly bytes: number;
  readonly tag: number;
},): Buffer {
  /**
   Whole frame.
   */
  const frame = Buffer.alloc(COUNT_HEADER_BYTES,);
  frame.writeUInt16BE(
    tag,
    0,
  );
  frame.writeBigUInt64BE(
    BigInt(bytes,),
    TAG_BYTES,
  );
  return frame;
}

//endregion Frames

//region Session

/**
 Reads DATA payloads from one socket and echoes them back.

 @param socket - open WebSocket

 @param options - behaviour switches

 @param state - server counters and sessions

 @param session - session state of this socket
 */
function handleData({
  options,
  session,
  socket,
  state,
}: {
  readonly options: IapTunnelServerOptions;
  readonly session: Session;
  readonly socket: WebSocket;
  readonly state: ServerState;
},): void {
  /**
   Number of DATA frames received on this socket.
   */
  const frames = { count: 0, };
  socket.on(
    'message',
    function message(
      data: Buffer,
      isBinary: boolean,
    ): void {
      if (!isBinary)
        return;
      if (data.readUInt16BE(0,) !== TAG_DATA)
        return;
      /**
       Payload length the frame names.
       */
      const length = data.readUInt32BE(TAG_BYTES,);
      /**
       Payload bytes of the frame.
       */
      const payload = data.subarray(
        PAYLOAD_HEADER_BYTES,
        PAYLOAD_HEADER_BYTES + length,
      );
      session.received += payload.length;
      session.sent
        .push(Buffer.from(payload,),);
      state.sent
        .push(Buffer.from(payload,),);
      frames.count += 1;
      if ((options.cutAfterDataFrames !== undefined) && (frames.count >= options.cutAfterDataFrames)) {
        socket.terminate();
        return;
      }
      socket.send(countFrame({
        bytes: session.received,
        tag: TAG_ACK,
      },),);
      socket.send(payloadFrame({
        payload,
        tag: TAG_DATA,
      },),);
    },
  );
}

//endregion Session

//region Server

/**
 Starts a stand-in tunnel server on 127.0.0.1 and stops it when the scope ends.

 @param options - token expected and behaviour switches

 @returns the running server

 @example
 ```ts
 await using server = await startIapTunnelServer({ token: 'test-token' });
 ```
 */
export async function startIapTunnelServer(options: IapTunnelServerOptions = {},): Promise<RunningIapTunnelServer> {
  /**
   Counters and sessions of this server.
   */
  const state: ServerState = {
    connections: 0,
    sent: [],
    sessions: new Map(),
    sockets: new Set(),
    tokens: [],
    unknownCloses: 0,
  };
  /**
   The HTTP server that upgrades WebSockets.
   */
  const server = createServer();
  /**
   WebSocket server upgrading connections.
   */
  const wss = new WebSocketServer({ noServer: true, },);
  wss.on(
    'connection',
    function connected(
      socket: WebSocket,
      request: IncomingMessage,
    ): void {
      /**
       Request URL with path and query.
       */
      const url = new URL(
        request.url ?? '/',
        'http://127.0.0.1',
      );
      if (options.neverAnswer === true)
        return;
      /**
       Whether this connection resumes a session.
       */
      const reconnecting = url.pathname
        .endsWith('/reconnect',);
      if ((!reconnecting) && (state.unknownCloses < (options.unknownInstanceTimes ?? 0))) {
        state.unknownCloses += 1;
        socket.close(
          UNKNOWN_INSTANCE_CLOSE_CODE,
          UNKNOWN_INSTANCE_CLOSE_REASON,
        );
        return;
      }
      if (reconnecting) {
        /**
         Session the reconnect names.
         */
        const session = state.sessions
          .get(url.searchParams
            .get('sid')
            ?? '',);
        if (session === undefined) {
          socket.close();
          return;
        }
        socket.send(countFrame({
          bytes: session.received,
          tag: TAG_RECONNECT_ACK,
        },),);
        handleData({
          options,
          session,
          socket,
          state,
        },);
        return;
      }
      /**
       New session id text.
       */
      const sidText = `stand-in-session-${String(state.connections,)}`;
      /**
       New session state.
       */
      const created: Session = {
        received: 0,
        sent: [],
      };
      state.sessions
        .set(
        sidText,
        created,
        );
      socket.send(payloadFrame({
        payload: new TextEncoder().encode(sidText,),
        tag: TAG_SID,
      },),);
      handleData({
        options,
        session: created,
        socket,
        state,
      },);
    },
  );
  server.on(
    'upgrade',
    function upgraded(
      request: IncomingMessage,
      socket: Duplex,
    ): void {
      state.sockets
        .add(socket,);
      socket.on(
        'close',
        function gone(): void {
          state.sockets
            .delete(socket,);
        },
      );
      state.connections += 1;
      /**
       Authorization header of the request.
       */
      const auth = request.headers
        .authorization
        ?? '';
      state.tokens
        .push(auth,);
      if (auth !== `Bearer ${options.token ?? 'test-token'}`) {
        socket.write('HTTP/1.1 401 Unauthorized\r\n\r\n',);
        socket.destroy();
        return;
      }
      wss.handleUpgrade(
        request,
        socket,
        Buffer.alloc(0,),
        function accepted(webSocket: WebSocket,): void {
          wss.emit(
            'connection',
            webSocket,
            request,
          );
        },
      );
    },
  );
  /**
   Settles when the server listens.
   */
  const listening = Promise.withResolvers<undefined>();
  server.listen(
    0,
    '127.0.0.1',
    function listeningNow(): void {
      listening.resolve(undefined,);
    },
  );
  await listening.promise;
  /**
   Address the server listens on.
   */
  const address = server.address();
  /**
   Port number, or 0 when the address is not a TCP one.
   */
  const port = ((address !== null) && ((typeof address) === 'object')) ? address.port : 0;
  return {
    connections: function connections(): number {
      return state.connections;
    },
    sent: state.sent,
    tokens: state.tokens,
    url: `ws://127.0.0.1:${String(port,)}/v4`,
    async [Symbol.asyncDispose](): Promise<void> {
      for (const socket of state.sockets)
        socket.destroy();
      for (const client of wss.clients)
        client.terminate();
      wss.close();
      server.closeAllConnections();
      /**
       Settles when the server closed.
       */
      const closed = Promise.withResolvers<undefined>();
      server.close(function closedNow(): void {
        closed.resolve(undefined,);
      },);
      await closed.promise;
    },
  };
}

//endregion Server
