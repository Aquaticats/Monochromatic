import { createHash, } from 'node:crypto';
import {
  createServer,
  type Socket,
} from 'node:net';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  runCli,
} from './fixture.cli-harness.ts';

/**
 The word that selects the backend, spelled as a person types it.
 */
const BACKEND_FLAG = '--backend';

/**
 One fake server's answer, its received message fields and the promise that settles when it ends.
 */
type FakeMvmServer = {
  readonly answer: Promise<readonly Buffer[]>;
  readonly close: () => Promise<void>;
  readonly path: string;
};

/**
 Build the address of the account server the same way the connection library builds it
 (`package/connection-between-a-client-and-its-server/core-rust/src/connection_address_on_unix.rs`,
 fingerprint and the Linux abstract name).
 */
function serverPathOf({ folder, }: { readonly folder: string; }): string {
  const hash = createHash('sha256',)
    .update('mvm',)
    .update(Buffer.from([0,],),)
    .update(folder,)
    .digest('hex',);
  return `\u0000monochromatic-${hash}`;
}

/**
 Read one whole message of fields from a socket buffer, or `undefined` while it is short.
 */
function messageOf({ buffer, }: { readonly buffer: Buffer; }): readonly Buffer[] | undefined {
  if (buffer.length < 4)
    return undefined;
  const count = buffer.readUInt32LE(0,);
  const fields: Buffer[] = [];
  let at = 4;
  for (let index = 0; index < count; index += 1) {
    if (buffer.length < at + 4)
      return undefined;
    const length = buffer.readUInt32LE(at,);
    at += 4;
    if (buffer.length < at + length)
      return undefined;
    fields.push(buffer.subarray(at, at + length,),);
    at += length;
  }
  return fields;
}

/**
 Write one message of fields in the connection library's framing.
 */
function encodeMessage({ fields, }: { readonly fields: readonly string[]; }): Buffer {
  const parts: Buffer[] = [];
  const count = Buffer.alloc(4,);
  count.writeUInt32LE(fields.length, 0,);
  parts.push(count,);
  for (const field of fields) {
    const bytes = Buffer.from(field,);
    const length = Buffer.alloc(4,);
    length.writeUInt32LE(bytes.length, 0,);
    parts.push(length, bytes,);
  }
  return Buffer.concat(parts,);
}

/**
 Start a fake account server at the address the given runtime folder names, answering `same`.
 */
async function startFakeServer({ folder, }: { readonly folder: string; }): Promise<FakeMvmServer> {
  const path = serverPathOf({ folder, },);
  const sockets = new Set<Socket>();
  const received: Buffer[] = [];
  let resolveFirst: ((fields: readonly Buffer[]) => void) | undefined;
  const answer = new Promise<readonly Buffer[]>((resolve,) => {
    resolveFirst = resolve;
  },);
  const server = createServer(function onConnection(socket,) {
    sockets.add(socket,);
    socket.on('close', () => {
      sockets.delete(socket,);
    },);
    let buffer = Buffer.alloc(0,);
    socket.on('data', function onData(chunk: Buffer) {
      buffer = Buffer.concat([buffer, chunk,],);
      const fields = messageOf({ buffer, },);
      if (fields === undefined)
        return;
      received.push(...fields,);
      resolveFirst?.(fields,);
      resolveFirst = undefined;
      socket.end(encodeMessage({ fields: ['answer', 'same',], },),);
    },);
  },);
  await new Promise<void>((resolve,) => {
    server.listen(path, resolve,);
  },);
  return {
    answer,
    close: async function close(): Promise<void> {
      for (const socket of sockets)
        socket.destroy();
      sockets.clear();
      await new Promise<void>((resolve,) => {
        server.close(() => {
          resolve();
        },);
      },);
    },
    path,
  };
}

/**
 Await the fake server's first message within a bound so a call that never connects fails.
 */
async function answerWithin({
  fake,
  milliseconds,
}: {
  readonly fake: FakeMvmServer;
  readonly milliseconds: number;
},): Promise<readonly Buffer[]> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([
      fake.answer,
      new Promise<never>((_resolve, reject,) => {
        timer = setTimeout(() => {
          reject(new Error('the shutdown call never reached the fake server',),);
        }, milliseconds,);
      },),
    ],);
  }
  finally {
    if (timer !== undefined)
      clearTimeout(timer,);
  }
}

/**
 The question of one line: trimming whitespace must leave one non-empty line.
 */
function assertOneLine({ text, }: { readonly text: string; }): string {
  const trimmed = text.trim();
  expect(trimmed.includes('\n',),).toBe(false,);
  expect(trimmed.length,).toBeGreaterThan(0,);
  return trimmed;
}

await describe({
  name: 'mvm shutdown',
  concurrency: 1,
  children: [
    it({
      name: 'refuses --backend in words for shutdown',
      fn: async () => {
        const sandbox = await createSandbox({},);
        const result = await runCli({
          args: ['shutdown', BACKEND_FLAG, 'gcloud',],
          backendWords: [],
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stdout,).toBe('',);
        expect(result.stderr,).toContain('--backend has no meaning for shutdown',);
      },
    },),
    it({
      name: 'says no server runs and succeeds when none listens',
      fn: async () => {
        const sandbox = await createSandbox({},);
        const result = await runCli({
          args: ['shutdown',],
          backendWords: [],
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        const line = assertOneLine({ text: result.stdout, },);
        expect(line,).toContain('no server',);
      },
    },),
    it({
      name: 'asks a fake server to end and says the server ends',
      fn: async () => {
        const sandbox = await createSandbox({},);
        const folder = sandbox.home;
        const fake = await startFakeServer({ folder, },);
        try {
          const result = await runCli({
            args: ['shutdown',],
            backendWords: [],
            sandbox,
          },);
          const fields = await answerWithin({ fake, milliseconds: 3000, },);
          expect(fields[0]?.toString('utf8',),).toBe('ask-to-end',);
          expect(fields[1]?.toString('utf8',),).toBe('1',);
          expect(result.exitCode,).toBe(0,);
          const line = assertOneLine({ text: result.stdout, },);
          expect(line,).toContain('server ends',);
          expect(line,).toContain('waits for',);
        }
        finally {
          await fake.close();
        }
      },
    },),
  ],
},);
