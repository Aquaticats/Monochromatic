/**
 A stand-in IAP tunnel server speaking the frame layout mvm's own tunnel
 implements, on the `ws` library. It is made for tests and is not a capture of
 Google's service: it answers connect with a session id, echoes DATA frames,
 acknowledges received bytes, and can refuse a token, never answer or cut a
 connection.

 @module
 */

import type { IncomingMessage, } from 'node:http';
import { createServer, } from 'node:http';
import type { Duplex, } from 'node:stream';

import { WebSocketServer, } from 'ws';

/**
 Options one stand-in server runs with.
 */
export type IapTunnelServerOptions = {
  readonly token?: string;
  readonly neverAnswer?: boolean;
  readonly cutAfterDataFrames?: number;
};

/**
 A running stand-in tunnel server.
 */
export type RunningIapTunnelServer = AsyncDisposable & {
  readonly url: string;
  readonly connections: () => number;
  readonly tokens: readonly string[];
  readonly sent: readonly Uint8Array[];
};

/**
 The `ws` server the stand-in upgrades connections through.
 */
function makeServer(): WebSocketServer {
  return new WebSocketServer({ noServer: true, },);
}

/**
 Builds a server DATA frame carrying bytes.

 @param data - payload bytes

 @returns frame bytes
 */
function serverDataFrame(data: Uint8Array,): Buffer {
  const payload = Buffer.alloc(6 + data.length,);
  payload.writeUInt16BE(
    0x00_04,
    0,
  );
  payload.writeUInt32BE(
    data.length,
    2,
  );
  Buffer.from(data,)
    .copy(
      payload,
      6,
    );
  return payload;
}

/**
 Builds one server frame with a 64-bit count.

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
  const payload = Buffer.alloc(10,);
  payload.writeUInt16BE(
    tag,
    0,
  );
  payload.writeBigUInt64BE(
    BigInt(bytes,),
    2,
  );
  return payload;
}

/**
 Builds the connect answer carrying the session id.

 @param sid - session id bytes

 @returns frame bytes
 */
function sidFrame(sid: Uint8Array,): Buffer {
  const payload = Buffer.alloc(6 + sid.length,);
  payload.writeUInt16BE(
    0x00_01,
    0,
  );
  payload.writeUInt32BE(
    sid.length,
    2,
  );
  Buffer.from(sid,)
    .copy(
      payload,
      6,
    );
  return payload;
}

/**
 Sends one binary protocol message through a WebSocket.

 @param socket - open WebSocket

 @param message - frame payload

 @returns nothing once queued
 */
function sendFrame(
  socket: { send: (data: Buffer,) => void },
  message: Buffer,
): void {
  socket.send(message,);
}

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
   Sessions kept for reconnect, keyed by their id text.
   */
  const sessions = new Map<string, {
    received: number;
    sent: Uint8Array[]
  }>();
  /**
   Authorization headers received.
   */
  const tokens: string[] = [];
  /**
   Data payloads the server received.
   */
  const sent: Uint8Array[] = [];
  /**
   Upgrade sockets the server holds, so disposal ends them.
   */
  const sockets = new Set<Duplex>();
  /**
   Connections accepted.
   */
  const state = { connections: 0, };
  const wss = makeServer();
  const server = createServer();
  wss.on(
    'connection',
    function connected(
      socket,
      request: IncomingMessage,
    ) {
      const url = new URL(
        request.url ?? '/',
        'http://127.0.0.1',
      );
      if (options.neverAnswer === true)
        return;
      let dataFrames = 0;
      if (url.pathname
        .endsWith('/reconnect')) {
        const session = sessions.get(url.searchParams
          .get('sid')
          ?? '',);
        if (session === undefined) {
          socket.close();
          return;
        }
        sendFrame(
          socket,
          countFrame({
            bytes: session.received,
            tag: 0x00_02,
          },),
        );
      }
      else {
        const sid = Buffer.from(`stand-in-session-${String(state.connections,)}`,);
        sessions.set(
          sid.toString('utf8',),
          {
          received: 0,
          sent: [],
        },
        );
        sendFrame(
          socket,
          sidFrame(sid,),
        );
      }
      socket.on(
        'message',
        function message(
          data: Buffer,
          isBinary: boolean,
        ) {
          if (!isBinary)
            return;
          const tag = data.readUInt16BE(0,);
          if (tag !== 0x00_04)
            return;
          const length = data.readUInt32BE(2,);
          const payload = data.subarray(
            6,
            6 + length,
          );
          const session = sessions.get(url.pathname
            .endsWith('/reconnect')
            ? (url.searchParams
              .get('sid')
              ?? '')
            : `stand-in-session-${String(state.connections,)}`,);
          if (session === undefined)
            return;
          session.received += payload.length;
          session.sent
            .push(Buffer.from(payload,),);
          sent.push(Buffer.from(payload,),);
          dataFrames += 1;
          if ((options.cutAfterDataFrames !== undefined) && (dataFrames >= options.cutAfterDataFrames)) {
            socket.terminate();
            return;
          }
          sendFrame(
            socket,
            countFrame({
              bytes: session.received,
              tag: 0x00_07,
            },),
          );
          sendFrame(
            socket,
            serverDataFrame(payload,),
          );
        },
      );
    },
  );
  server.on(
    'upgrade',
    function upgraded(
      request,
      socket,
    ) {
      sockets.add(socket,);
      socket.on(
        'close',
        function gone() {
          sockets.delete(socket,);
        },
      );
      state.connections += 1;
      const auth = request.headers
        .authorization
        ?? '';
      tokens.push(auth,);
      if (auth !== `Bearer ${options.token ?? 'test-token'}`) {
        socket.write('HTTP/1.1 401 Unauthorized\r\n\r\n',);
        socket.destroy();
        return;
      }
      wss.handleUpgrade(
        request,
        socket,
        Buffer.alloc(0,),
        function accepted(webSocket,) {
          wss.emit(
            'connection',
            webSocket,
            request,
          );
        },
      );
    },
  );
  await new Promise<void>(function listening(resolve,) {
    server.listen(
      0,
      '127.0.0.1',
      () => {
        resolve();
      },
    );
  },);
  const address = server.address();
  const port = ((address !== null) && ((typeof address) === 'object')) ? address.port : 0;
  return {
    connections: () => state.connections,
    sent,
    tokens,
    url: `ws://127.0.0.1:${String(port,)}/v4`,
    async [Symbol.asyncDispose](): Promise<void> {
      for (const socket of sockets)
        socket.destroy();
      for (const client of wss.clients)
        client.terminate();
      wss.close();
      server.closeAllConnections();
      await new Promise<void>(function closed(resolve,) {
        server.close(() => {
          resolve();
        },);
      },);
    },
  };
}
