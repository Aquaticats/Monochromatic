/**
 A stand-in IAP tunnel server speaking the frame layout mvm's own tunnel
 implements, made for tests and not a capture of Google's service.

 It accepts one WebSocket per connection, answers connect with a session id,
 echoes DATA frames back, acknowledges received bytes, keeps a session's sent
 bytes for reconnect, and can refuse a token, never answer, or cut a connection.

 @module
 */

import { createHash, } from 'node:crypto';
import { createServer, } from 'node:http';
import type { Duplex, } from 'node:stream';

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
 Server-side session state for reconnect.
 */
type Session = {
  sid: Uint8Array;
  received: number;
  sent: Uint8Array[];
};

const GUID = '258EAFA5-E914-47DA-95CA-C5AB0DC85B11';

function unmaskedFrame(opcode: number, payload: Uint8Array,): Buffer {
  const header = payload.length <= 125
    ? Buffer.from([
      0x80 | opcode,
      payload.length,
    ],)
    : Buffer.from([
      0x80 | opcode,
      126,
      (payload.length >> 8) & 0xFF,
      payload.length & 0xFF,
    ],);
  return Buffer.concat([
    header,
    Buffer.from(payload,),
  ],);
}

function serverDataFrame(data: Uint8Array,): Buffer {
  const payload = Buffer.alloc(6 + data.length,);
  payload.writeUInt16BE(
    0x0004,
    0,
  );
  payload.writeUInt32BE(
    data.length,
    2,
  );
  Buffer.from(data,)
    .copy(payload, 6,);
  return unmaskedFrame(
    2,
    payload,
  );
}

function serverAckFrame(bytes: number,): Buffer {
  const payload = Buffer.alloc(10,);
  payload.writeUInt16BE(
    0x0007,
    0,
  );
  payload.writeBigUInt64BE(
    BigInt(bytes,),
    2,
  );
  return unmaskedFrame(
    2,
    payload,
  );
}

function serverSidFrame(sid: Uint8Array,): Buffer {
  const payload = Buffer.alloc(6 + sid.length,);
  payload.writeUInt16BE(
    0x0001,
    0,
  );
  payload.writeUInt32BE(
    sid.length,
    2,
  );
  Buffer.from(sid,)
    .copy(payload, 6,);
  return unmaskedFrame(
    2,
    payload,
  );
}

function serverReconnectAckFrame(bytes: number,): Buffer {
  const payload = Buffer.alloc(10,);
  payload.writeUInt16BE(
    0x0002,
    0,
  );
  payload.writeBigUInt64BE(
    BigInt(bytes,),
    2,
  );
  return unmaskedFrame(
    2,
    payload,
  );
}

function parseClientFrames(
  socket: Duplex,
  onFrame: (tag: number, rest: Buffer,) => void,
  onClose: () => void,
): void {
  let pending = Buffer.alloc(0,);
  socket.on(
    'data',
    function received(chunk: Buffer,) {
      pending = Buffer.concat([
        pending,
        chunk,
      ],);
      for (;;) {
        if (pending.length < 2)
          return;
        const first = pending[0] ?? 0;
        const second = pending[1] ?? 0;
        const opcode = first & 0x0F;
        const masked = (second & 0x80) !== 0;
        let length = second & 0x7F;
        let offset = 2;
        if (length === 126) {
          if (pending.length < 4)
            return;
          length = pending.readUInt16BE(2,);
          offset = 4;
        }
        if (masked) {
          offset += 4;
        }
        if (pending.length < offset + length)
          return;
        const mask = masked
          ? pending.subarray(
            offset - 4,
            offset,
          )
          : undefined;
        const payload = Buffer.from(pending.subarray(
          offset,
          offset + length,
        ),);
        pending = pending.subarray(offset + length,);
        if (mask !== undefined) {
          for (let index = 0; index < payload.length; index += 1)
            payload[index] = (payload[index] ?? 0) ^ (mask[index % 4] ?? 0);
        }
        if (opcode === 0x8) {
          onClose();
          return;
        }
        if (opcode === 0x2) {
          onFrame(
            payload.readUInt16BE(0,),
            payload.subarray(2,),
          );
        }
      }
    },
  );
}

/**
 Starts a stand-in tunnel server on 127.0.0.1 and stops it when the scope ends.

 @param options - token expected and behaviour switches

 @returns the running server
 */
export async function startIapTunnelServer(options: IapTunnelServerOptions = {},): Promise<RunningIapTunnelServer> {
  const sessions = new Map<string, Session>();
  const tokens: string[] = [];
  const sent: Uint8Array[] = [];
  let connections = 0;
  const sockets = new Set<Duplex>();
  const server = createServer();
  server.on(
    'upgrade',
    function upgraded(request, socket,) {
      connections += 1;
      sockets.add(socket,);
      socket.on(
        'close',
        () => {
          sockets.delete(socket,);
        },
      );
      const auth = request.headers.authorization ?? '';
      tokens.push(auth,);
      const expectedToken = options.token ?? 'test-token';
      if (auth !== `Bearer ${expectedToken}`) {
        socket.write('HTTP/1.1 401 Unauthorized\r\n\r\n',);
        socket.destroy();
        return;
      }
      if (options.neverAnswer === true) {
        const key = request.headers['sec-websocket-key'] ?? '';
        const accept = createHash('sha1',)
          .update(`${key}${GUID}`,)
          .digest('base64',);
        socket.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${accept}\r\nSec-WebSocket-Protocol: relay.tunnel.cloudproxy.app\r\n\r\n`,);
        return;
      }
      const key = request.headers['sec-websocket-key'] ?? '';
      const accept = createHash('sha1',)
        .update(`${key}${GUID}`,)
        .digest('base64',);
      socket.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${accept}\r\nSec-WebSocket-Protocol: relay.tunnel.cloudproxy.app\r\n\r\n`,);
      const url = new URL(
        request.url ?? '/',
        'http://127.0.0.1',
      );
      let dataFrames = 0;
      if (url.pathname.endsWith('/reconnect')) {
        const sidText = url.searchParams.get('sid') ?? '';
        const session = sessions.get(sidText);
        if (session === undefined) {
          socket.destroy();
          return;
        }
        socket.write(serverReconnectAckFrame(session.received,),);
        parseClientFrames(
          socket,
          (tag, rest) => {
            if (tag === 0x0004) {
              incoming += rest.readUInt32BE(0,);
              session.received += rest.readUInt32BE(0,);
              const data = rest.subarray(4, 4 + rest.readUInt32BE(0,));
              session.sent.push(data,);
              sent.push(data,);
              socket.write(serverAckFrame(session.received,),);
              socket.write(serverDataFrame(data,),);
            }
          },
          () => {
            socket.destroy();
          },
        );
        return;
      }
      const sid = Buffer.from(`stand-in-session-${String(connections,)}`,);
      const session: Session = {
        received: 0,
        sent: [],
        sid,
      };
      sessions.set(Buffer.from(sid,)
        .toString('latin1',), session,);
      socket.write(serverSidFrame(sid,),);
      parseClientFrames(
        socket,
        (tag, rest) => {
          if (tag !== 0x0004)
            return;
          const length = rest.readUInt32BE(0,);
          const data = rest.subarray(
            4,
            4 + length,
          );
          session.received += data.length;
          session.sent.push(Buffer.from(data,),);
          sent.push(Buffer.from(data,),);
          socket.write(serverAckFrame(session.received,),);
          dataFrames += 1;
          if ((options.cutAfterDataFrames !== undefined) && (dataFrames >= options.cutAfterDataFrames)) {
            socket.destroy();
            return;
          }
          socket.write(serverDataFrame(data,),);
        },
        () => {
          socket.destroy();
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
    connections: () => connections,
    sent,
    tokens,
    url: `ws://127.0.0.1:${String(port,)}/v4`,
    async [Symbol.asyncDispose](): Promise<void> {
      for (const socket of sockets)
        socket.destroy();
      server.closeAllConnections();
      await new Promise<void>(function closed(resolve,) {
        server.close(() => {
          resolve();
        },);
      },);
    },
  };
}
