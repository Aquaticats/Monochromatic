/**
 A network block device server that serves a file and takes as long for each request as the imitated disk would.
 The guest attaches it with `nbd-client`, so the file system and the page cache above it are the kernel's own.

 Run as `node block-server.mjs <socket> <file> <bytes> <model file> <stats file>`. The model file holds one model
 name and is read again on `SIGHUP`, so a library can be copied in unslowed first.

 The protocol is the fixed newstyle one of
 <https://github.com/NetworkBlockDevice/nbd/blob/master/doc/proto.md>.

 @packageDocumentation
 */

import {
  open,
  type FileHandle,
} from 'node:fs/promises';
import {
  readFileSync,
  writeFileSync,
} from 'node:fs';
import {
  createServer,
  type Socket,
} from 'node:net';

import {
  DISK_MODELS,
  type DiskModel,
  type DiskState,
} from './disk-model.ts';

/**
 Bytes of one request header.
 */
const REQUEST_BYTES = 28;

/**
 Magic numbers and codes of the protocol, from its document.
 */
const PROTOCOL = {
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
 What the server counts.
 */
const stats = {
  reads: 0,
  writes: 0,
  flushes: 0,
  readBytes: 0,
  writtenBytes: 0,
  busyMs: 0,
};

/**
 Reads exact byte counts from a socket.
 */
function byteReader(socket: Socket,): (count: number,) => Promise<Buffer> {
  /**
   Bytes received and not yet taken.
   */
  const held = { bytes: Buffer.alloc(0,), };
  /**
   Chunks of the socket in order.
   */
  const chunks = socket[Symbol.asyncIterator]();
  return async function read(count: number,): Promise<Buffer> {
    while (held.bytes
      .length
      < count) {
      /**
       The stream's next chunk.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- a stream is read in order
      const next = await chunks.next();
      if (next.done === true)
        throw new Error('the block client closed the connection',);
      held.bytes = Buffer.concat([
        held.bytes,
        next.value as Buffer,
      ],);
    }
    /**
     The wanted bytes.
     */
    const taken = held.bytes
      .subarray(
      0,
      count,
      );
    held.bytes = held.bytes
      .subarray(count,);
    return taken;
  };
}

/**
 Builds a buffer of big-endian fields.
 */
function fields(parts: readonly (readonly [
  bytes: 2 | 4 | 8,
  value: bigint | number,
])[],): Buffer {
  return Buffer.concat(parts.map(function field([bytes, value,],): Buffer {
    /**
     The field alone.
     */
    const buffer = Buffer.alloc(bytes,);
    if (bytes === 8)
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
 */
async function handshake(
  {
    socket,
    read,
    size,
  }: {
    readonly socket: Socket;
    readonly read: (count: number,) => Promise<Buffer>;
    readonly size: number;
  },
): Promise<void> {
  socket.write(fields([
    [
      8,
      PROTOCOL.greeting,
    ],
    [
      8,
      PROTOCOL.option,
    ],
    [
      2,
      PROTOCOL.handshakeFlags,
    ],
  ],),);
  await read(4,);
  for (;;) {
    /**
     Option header: magic, option number, length.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- options come one after another
    const header = await read(16,);
    /**
     Option number.
     */
    const option = header.readUInt32BE(8,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- the data follows its header
    await read(header.readUInt32BE(12,),);
    if (option === PROTOCOL.exportName) {
      socket.write(fields([
        [
          8,
          size,
        ],
        [
          2,
          PROTOCOL.transmissionFlags,
        ],
      ],),);
      return;
    }
    if (option === PROTOCOL.go) {
      socket.write(fields([
        [
          8,
          PROTOCOL.optionReply,
        ],
        [
          4,
          option,
        ],
        [
          4,
          PROTOCOL.info,
        ],
        [
          4,
          12,
        ],
        [
          2,
          0,
        ],
        [
          8,
          size,
        ],
        [
          2,
          PROTOCOL.transmissionFlags,
        ],
      ],),);
      socket.write(fields([
        [
          8,
          PROTOCOL.optionReply,
        ],
        [
          4,
          option,
        ],
        [
          4,
          PROTOCOL.acknowledge,
        ],
        [
          4,
          0,
        ],
      ],),);
      return;
    }
    socket.write(fields([
      [
        8,
        PROTOCOL.optionReply,
      ],
      [
        4,
        option,
      ],
      [
        4,
        PROTOCOL.unsupported,
      ],
      [
        4,
        0,
      ],
    ],),);
  }
}

/**
 Serves one client until it disconnects.
 */
async function serve(
  {
    socket,
    file,
    size,
    current,
  }: {
    readonly socket: Socket;
    readonly file: FileHandle;
    readonly size: number;
    readonly current: { readonly model: DiskModel; };
  },
): Promise<void> {
  /**
   Exact reads of the connection.
   */
  const read = byteReader(socket,);
  await handshake({
    socket,
    read,
    size,
  },);
  /**
   Head position and idle time.
   */
  const state: DiskState = {
    head: 0,
    lastEndMs: Date.now(),
    writes: 0,
  };
  /**
   Requests being served, and the end of the chain a one-at-a-time disk serves them in.
   */
  const queue = {
    inFlight: 0,
    tail: Promise.resolve(),
  };
  for (;;) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- requests arrive in order
    const header = await read(REQUEST_BYTES,);
    /**
     What is asked.
     */
    const type = header.readUInt16BE(6,);
    if (type === PROTOCOL.commandDisconnect)
      return;
    /**
     The client's name for the request.
     */
    const handle = Buffer.from(header.subarray(
      8,
      16,
    ),);
    /**
     First byte.
     */
    const offset = Number(header.readBigUInt64BE(16,),);
    /**
     Byte count.
     */
    const length = header.readUInt32BE(24,);
    /**
     Bytes of a write.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- a write's bytes follow its header
    const data = type === PROTOCOL.commandWrite ? Buffer.from(await read(length,),) : Buffer.alloc(0,);

    /**
     Waits as long as the disk would, then moves the bytes.
     */
    async function answer(): Promise<void> {
      /**
       The request in the model's words.
       */
      const kind = type === PROTOCOL.commandRead ? 'read' : type === PROTOCOL.commandWrite ? 'write' : 'flush';
      /**
       What the disk takes.
       */
      const cost = current.model
        .cost(
        {
          kind,
          offset,
          length,
        },
        state,
        Date.now(),
        );
      stats.busyMs += cost;
      if (cost > 0)
        await new Promise(function later(resolve,): void {
          setTimeout(
            resolve,
            cost,
          );
        },);
      /**
       Bytes of a read.
       */
      const out = Buffer.alloc(kind === 'read' ? length : 0,);
      if (kind === 'read') {
        stats.reads += 1;
        stats.readBytes += length;
        await file.read(
          out,
          0,
          length,
          offset,
        );
      }
      else if (kind === 'write') {
        stats.writes += 1;
        stats.writtenBytes += length;
        await file.write(
          data,
          0,
          length,
          offset,
        );
      }
      else
        stats.flushes += 1;
      if (kind !== 'flush')
        state.head = offset + length;
      state.lastEndMs = Date.now();
      socket.write(Buffer.concat([
        fields([
          [
            4,
            PROTOCOL.replyMagic,
          ],
          [
            4,
            0,
          ],
        ],),
        handle,
        out,
      ],),);
    }

    if (current.model
      .queueDepth
      === 1)
      queue.tail = queue.tail
        .then(answer,);
    else
      void answer();
  }
}

/**
 Starts the server.
 */
async function main(): Promise<void> {
  /**
   Socket, backing file, size, model file and stats file.
   */
  const [socketPath = '', filePath = '', size = '0', modelPath = '', statsPath = '',] = process.argv
    .slice(2,);
  /**
   The backing file.
   */
  const file = await open(
    filePath,
    'r+',
  );

  /**
   Reads which disk to imitate.
   */
  function model(): DiskModel {
    // Read while holding the event loop, so that no request is served between the signal and the switch.
    // oxlint-disable-next-line no-restricted-syntax/no-sync -- the moment the disk model switches; see doc/synchronous-calls-in-the-imitated-storage-bench.md
    return DISK_MODELS[readFileSync(
      modelPath,
      'utf8',
    )
      .trim() as keyof typeof DISK_MODELS];
  }

  /**
   The disk imitated now.
   */
  const current = { model: model(), };
  process.on(
    'SIGHUP',
    function reload(): void {
      current.model = model();
    },
  );
  setInterval(
    function report(): void {
    // oxlint-disable-next-line no-restricted-syntax/no-sync -- another process reads the counts at any moment; see doc/synchronous-calls-in-the-imitated-storage-bench.md
      writeFileSync(
        statsPath,
        JSON.stringify(stats,),
      );
    },
    200,
  );
  createServer(function accept(socket,): void {
    void serve({
      socket,
      file,
      size: Number(size,),
      current,
    },);
  },)
    .listen(socketPath,);
}

if (process.argv[1]
  ?.endsWith('block-server.ts',)
  === true)
  await main();
