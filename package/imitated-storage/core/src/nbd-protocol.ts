/**
 The network block device protocol as far as the block server speaks it: the fixed newstyle one of
 <https://github.com/NetworkBlockDevice/nbd/blob/master/doc/proto.md>.

 @packageDocumentation
 */

import type { Socket, } from 'node:net';

/**
 Bytes of a 16-bit field.
 */
const U16 = 2;

/**
 Bytes of a 32-bit field.
 */
const U32 = 4;

/**
 Bytes of a 64-bit field.
 */
const U64 = 8;

/**
 Bytes of one request header: magic, flags, type, the client's handle, offset and length.
 */
export const REQUEST_BYTES: number = U32 + U16
  + U16
  + U64
  + U64
  + U32;

/**
 Where the fields of a request header stand.
 */
const REQUEST_AT = {
  type: U32 + U16,
  handle: U32 + U16
    + U16,
  offset: U32 + U16
    + U16
    + U64,
  length: U32 + U16
    + U16
    + U64
    + U64,
} as const;

/**
 Bytes of an option header: magic, option number, length.
 */
const OPTION_BYTES = U64 + U32
  + U32;

/**
 Bytes of the export's description: the kind of the information, the size and the transmission flags.
 */
const EXPORT_INFO_BYTES = U16 + U64
  + U16;

/**
 Magic numbers and codes of the protocol, from its document.
 */
export const PROTOCOL = {
  greeting: 0x4E_42_44_4D_41_47_49_43n,
  option: 0x49_48_41_56_45_4F_50_54n,
  optionReply: 0x00_03_E8_89_04_55_65_A9n,
  requestMagic: 0x25_60_95_13,
  replyMagic: 0x67_44_66_98,
  handshakeFlags: 3,
  transmissionFlags: 13,
  exportName: 1,
  go: 7,
  acknowledge: 1,
  info: 3,
  unsupported: 0x80_00_00_01,
  commandRead: 0,
  commandWrite: 1,
  commandDisconnect: 2,
  commandFlush: 3,
} as const;

/**
 One request of the client, as its header says it.
 */
export type Request = {
  readonly type: number;
  /**
   The client's name for the request.
   */
  readonly handle: Buffer;
  readonly offset: number;
  readonly length: number;
};

/**
 Reads exact byte counts from a socket.
 */
export type ExactRead = (count: number,) => Promise<Buffer>;

/**
 Reads exact byte counts from a socket.

 @param socket - connection of one client

 @returns the reading function, which fails when the client closed

 @example
 ```ts
 const read = byteReader(socket,);
 ```
 */
export function byteReader(socket: AsyncIterable<unknown>,): ExactRead {
  /**
   Bytes received and not yet taken.
   */
  const held = { bytes: Buffer.alloc(0,), };
  /**
   Chunks of the socket in order.
   */
  const chunks = socket[Symbol.asyncIterator]();
  return async function read(count: number,): Promise<Buffer> {
    if (held.bytes
      .length
      >= count) {
      /**
       The wanted bytes already held.
       */
      const taken = held.bytes
        .subarray(
        0,
        count,
        );
      held.bytes = held.bytes
        .subarray(count,);
      return taken;
    }
    /**
     Chunks received for this read, so the buffer is built once.
     */
    const received: Buffer[] = [held.bytes,];
    /**
     Bytes received for this read so far.
     */
    const receivedBytes = {
      count: held.bytes
        .length,
    };
    while (receivedBytes.count < count) {
      /**
       The stream's next chunk.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- a stream is read in order
      const next: IteratorResult<unknown> = await chunks.next();
      if (next.done === true)
        throw new Error('the block client closed the connection',);
      if (!Buffer.isBuffer(next.value,))
        throw new TypeError('the block client connection gave something that is not bytes',);
      /**
       Bytes of the stream's next chunk.
       */
      const chunk = next.value;
      received.push(chunk,);
      receivedBytes.count += chunk.length;
    }
    /**
     Bytes of this read gathered once.
     */
    const all = Buffer.concat(
      received,
      receivedBytes.count,
    );
    /**
     The wanted bytes.
     */
    const taken = all.subarray(
      0,
      count,
    );
    held.bytes = all.subarray(count,);
    return taken;
  };
}

/**
 Builds a buffer of big-endian fields.

 @param parts - each field's width in bytes and value, in order

 @returns the fields side by side
 */
function fields(parts: readonly (readonly [
  bytes: number,
  value: bigint | number,
])[],): Buffer {
  return Buffer.concat(parts.map(function field([bytes, value,],): Buffer {
    /**
     The field alone.
     */
    const buffer = Buffer.alloc(bytes,);
    if (bytes === U64)
      buffer.writeBigUInt64BE(BigInt(value,),);
    else
      buffer.writeUIntBE(
        Number(value,),
        0,
        bytes,
      );
    return buffer;
  },),);
}

/**
 Agrees on the export with the client.

 @param socket - connection of the client

 @param read - exact reads of the same connection

 @param size - bytes of the export

 @example
 ```ts
 await handshake({ socket, read, size: 4096, },);
 ```
 */
export async function handshake(
  {
    socket,
    read,
    size,
  }: {
    readonly socket: Socket;
    readonly read: ExactRead;
    readonly size: number
  },
): Promise<void> {
  socket.write(fields([
    [
      U64,
      PROTOCOL.greeting,
    ],
    [
      U64,
      PROTOCOL.option,
    ],
    [
      U16,
      PROTOCOL.handshakeFlags,
    ],
  ],),);
  // The client's flags.
  await read(U32,);
  for (;;) {
    /**
     Option header.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- options come one after another
    const header = await read(OPTION_BYTES,);
    /**
     Option number.
     */
    const option = header.readUInt32BE(U64,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- the data follows its header
    await read(header.readUInt32BE(U64 + U32,),);
    if (option === PROTOCOL.exportName) {
      socket.write(fields([
        [
          U64,
          size,
        ],
        [
          U16,
          PROTOCOL.transmissionFlags,
        ],
      ],),);
      return;
    }
    if (option === PROTOCOL.go) {
      socket.write(fields([
        [
          U64,
          PROTOCOL.optionReply,
        ],
        [
          U32,
          option,
        ],
        [
          U32,
          PROTOCOL.info,
        ],
        [
          U32,
          EXPORT_INFO_BYTES,
        ],
        [
          U16,
          0,
        ],
        [
          U64,
          size,
        ],
        [
          U16,
          PROTOCOL.transmissionFlags,
        ],
      ],),);
      socket.write(fields([
        [
          U64,
          PROTOCOL.optionReply,
        ],
        [
          U32,
          option,
        ],
        [
          U32,
          PROTOCOL.acknowledge,
        ],
        [
          U32,
          0,
        ],
      ],),);
      return;
    }
    socket.write(fields([
      [
        U64,
        PROTOCOL.optionReply,
      ],
      [
        U32,
        option,
      ],
      [
        U32,
        PROTOCOL.unsupported,
      ],
      [
        U32,
        0,
      ],
    ],),);
  }
}

/**
 Takes a request header apart.

 @param header - the header's bytes

 @returns what is asked

 @example
 ```ts
 requestOf(Buffer.alloc(REQUEST_BYTES,),);
 ```
 */
export function requestOf(header: Buffer,): Request {
  return {
    type: header.readUInt16BE(REQUEST_AT.type,),
    handle: Buffer.from(header.subarray(
      REQUEST_AT.handle,
      REQUEST_AT.offset,
    ),),
    offset: Number(header.readBigUInt64BE(REQUEST_AT.offset,),),
    length: header.readUInt32BE(REQUEST_AT.length,),
  };
}

/**
 Builds the answer to a request: success, the request's handle, then the bytes read.

 @param handle - the client's name for the request

 @param data - bytes of a read, else empty

 @returns the reply

 @example
 ```ts
 replyTo({ handle: Buffer.alloc(8,), data: Buffer.alloc(0,), },);
 ```
 */
export function replyTo({
  handle,
  data,
}: {
  readonly handle: Buffer;
  readonly data: Buffer
},): Buffer {
  return Buffer.concat([
    fields([
      [
        U32,
        PROTOCOL.replyMagic,
      ],
      [
        U32,
        0,
      ],
    ],),
    handle,
    data,
  ],);
}
