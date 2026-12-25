/**
 A network block device server that serves a file and takes as long for each request as the imitated disk would.
 The guest attaches it with `nbd-client`, so the file system and the page cache above it are the kernel's own.

 Run as `node block-server.ts <socket> <file> <bytes> <model file> <stats file>`. The model file holds one model
 name and is read again on `SIGHUP`, so a library can be copied in unslowed first.

 @packageDocumentation
 */

import {
  readFileSync,
  renameSync,
  writeFileSync,
} from 'node:fs';
import {
  open,
  type FileHandle,
} from 'node:fs/promises';
import {
  createServer,
  type Socket,
} from 'node:net';
import { setTimeout as pause, } from 'node:timers/promises';

import {
  DISK_MODELS,
  type DiskModel,
  type DiskState,
} from './disk-model.ts';
import {
  byteReader,
  handshake,
  PROTOCOL,
  replyTo,
  type Request,
  REQUEST_BYTES,
  requestOf,
} from './nbd-protocol.ts';

/**
 How often the counts are written out.
 */
const STATS_INTERVAL_MS = 200;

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
 What answering one request needs.
 */
type Asked = {
  readonly socket: Socket;
  readonly file: FileHandle;
  readonly current: { readonly model: DiskModel; };
  readonly state: DiskState;
  readonly request: Request;
  /**
   Bytes of a write.
   */
  readonly data: Buffer;
};

/**
 Waits as long as the disk would, then moves the bytes.

 @param asked - the request and what it is served with
 */
async function answer(asked: Asked,): Promise<void> {
  /**
   What the request is served with.
   */
  const {
    socket,
    file,
    current,
    state,
    request,
    data,
  } = asked;
  /**
   What the header said.
   */
  const {
    type,
    handle,
    offset,
    length,
  } = request;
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
    await pause(cost,);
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
  socket.write(replyTo({
    handle,
    data: out,
  },),);
}

/**
 Answers a request after the one before it, as a disk that serves one at a time does.

 @param before - answering of the request before

 @param asked - the request and what it is served with
 */
async function answerAfter(
  {
    before,
    asked,
  }: {
    readonly before: Promise<void>;
    readonly asked: Asked
  },
): Promise<void> {
  await before;
  await answer(asked,);
}

/**
 Serves one client until it disconnects.

 @param socket - connection of the client

 @param file - backing file

 @param size - bytes of the export

 @param current - disk imitated now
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
   The end of the chain a one-at-a-time disk serves requests in.
   */
  const queue = { tail: Promise.resolve(), };
  // TEMPORARY: what waits for a disk that sorts its queue, oldest first.
  const pending: { asked: Asked; at: number; }[] = [];
  let pumping = false;
  async function pump(): Promise<void> {
    pumping = true;
    while (pending.length > 0) {
      const now = Date.now();
      let best = 0;
      let bestCost = Infinity;
      // A request waiting half a second goes next, so that none starves.
      if (now - (pending[0]?.at ?? now) < 500) {
        pending.slice(0, current.model.queueDepth,).forEach(function cheaper({ asked: waiting, }, index,): void {
          const { type, offset, length, } = waiting.request;
          const cost = current.model.cost({ kind: type === PROTOCOL.commandRead ? 'read' : type === PROTOCOL.commandWrite ? 'write' : 'flush', offset, length, }, { ...state, }, now,);
          if (cost < bestCost) {
            best = index;
            bestCost = cost;
          }
        },);
      }
      const [next,] = pending.splice(best, 1,);
      if (next)
        await answer(next.asked,);
    }
    pumping = false;
  }
  for (;;) {
    /**
     What is asked.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- requests arrive in order
    const request = requestOf(await read(REQUEST_BYTES,),);
    if (request.type === PROTOCOL.commandDisconnect)
      return;
    /**
     Bytes of a write.
     */
    const data = request.type === PROTOCOL.commandWrite
      // oxlint-disable-next-line eslint/no-await-in-loop -- a write's bytes follow its header
      ? Buffer.from(await read(request.length,),)
      : Buffer.alloc(0,);
    /**
     The request with what it is served with.
     */
    const asked = {
      socket,
      file,
      current,
      state,
      request,
      data,
    };
    if (current.model.sorts) {
      pending.push({ asked, at: Date.now(), },);
      if (!pumping)
        void pump();
    }
    else if (current.model
      .queueDepth
      === 1)
      queue.tail = answerAfter({
        before: queue.tail,
        asked,
      },);
    else
      void answer(asked,);
  }
}

/**
 Tells whether a name is one of the imitated disks.

 @param name - word of the model file

 @returns whether it names a model
 */
function isModelName(name: string,): name is keyof typeof DISK_MODELS {
  return Object.hasOwn(
    DISK_MODELS,
    name,
  );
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

   @returns the model the file names
   */
  function model(): DiskModel {
    // Read while holding the event loop, so that no request is served between the signal and the switch.
    /**
     Word of the model file.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-sync -- the moment the disk model switches; see doc/synchronous-calls-in-the-imitated-storages.md
    const name = readFileSync(
      modelPath,
      'utf8',
    )
      .trim();
    if (!isModelName(name,))
      throw new Error(`no imitated disk is named ${name}; ${modelPath} has to name one`,);
    return DISK_MODELS[name];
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
      /**
       Where the counts are written before they get their name, so that a reader never finds half of them.
       */
      const unfinished = `${statsPath}.unfinished`;
      // oxlint-disable-next-line no-restricted-syntax/no-sync -- another process reads the counts at any moment; see doc/synchronous-calls-in-the-imitated-storages.md
      writeFileSync(
        unfinished,
        JSON.stringify(stats,),
      );
      // oxlint-disable-next-line no-restricted-syntax/no-sync -- another process reads the counts at any moment; see doc/synchronous-calls-in-the-imitated-storages.md
      renameSync(
        unfinished,
        statsPath,
      );
    },
    STATS_INTERVAL_MS,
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
