/**
 Unit tests for the nested compositor control socket client.
 
 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type Socket,
} from 'node:net';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  expectOkControlCommand,
  sendControlCommand,
  waitForPath,
} from '../dist/final/node/index.mjs';

/**
 First response chunk split across two socket writes: answer text before the newline.
 */
const splitResponseFirstChunk = 'o';

/**
 Second response chunk split across two socket writes: the newline that ends the line.
 */
const splitResponseSecondChunk = 'k\n';

/**
 Command length larger than the socket send buffer, so a request is still
 pending when the server answers and closes.
 */
const pendingRequestCharacterCount = 1_000_000;

/**
 Delay between the two response chunks, in milliseconds.
 
 Longer than one event-loop turn so the receiver sees two data events, and far
 below the control response deadline.
 */
const splitResponseDelayMs = 20;

/**
 Deadline for the non-ENOENT path case: long enough that the fixed wait fails
 at once, short enough that an unfixed wait's deadline ends the test quickly.
 */
const nonEnoentWaitDeadlineMs = 500;

/**
 Delay before the appearing-path fixture creates the path under test.
 */
const appearingPathDelayMs = 10;

/**
 Deadline for the appearing-path case, much longer than its creation delay.
 */
const appearingPathDeadlineMs = 1_000;

/**
 Disposable filesystem fixture root.
 */
type FilesystemFixture = {
  /** Directory the fixture can create files and paths under. */
  readonly root: string;
  /** Removes the fixture directory recursively. */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a disposable directory for filesystem path tests.

 @returns fixture root and its disposer
 */
async function makeFilesystemFixture(): Promise<FilesystemFixture> {
  /**
   Fixture directory holding paths the test creates.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'electron-infra-wayland-path-',
  ),);

  return {
    root,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        root,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 Control-socket fixture that answers every command with the split response.
 */
type SplitResponseServer = {
  /** Socket path the client connects to. */
  readonly socketPath: string;
  /** Closes the server and removes the fixture directory. */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Starts a fake compositor that splits its response line across two writes.
 
 @returns Disposable fixture for the split-response case.
 
 @example
 ```ts
 await using server = await makeSplitResponseServer();
 ```
 */
async function makeSplitResponseServer(): Promise<SplitResponseServer> {
  /**
   Fixture directory holding the control socket.
   */
  const fixtureRoot = await mkdtemp(join(
    scratchRoot(),
    'electron-infra-wayland-control-',
  ),);
  /**
   Socket path the client connects to.
   */
  const socketPath = join(
    fixtureRoot,
    'control.sock',
  );
  /**
   Server accepting control-socket connections.
   */
  const server = createServer();
  /**
   Accepted connections still open, so shutdown releases them.
   */
  const openConnections = new Set<Socket>();

  server.on('connection', function serveConnection(connection: Socket,): void {
    openConnections.add(connection,);
    connection.on('close', function forgetConnection(): void {
      openConnections.delete(connection,);
    },);
    connection.setEncoding('utf8',);
    connection.once('data', function answerCommand(): void {
      connection.write(splitResponseFirstChunk,);
      setTimeout(function writeResponseEnd(): void {
        connection.end(splitResponseSecondChunk,);
      }, splitResponseDelayMs,);
    },);
  },);

  server.listen(socketPath,);
  await once(server, 'listening',);

  return {
    socketPath,
    [Symbol.asyncDispose]: async function cleanup(): Promise<void> {
      /**
       Settlement of the server shutdown before its directory disappears.
       */
      const closed = once(server, 'close',);
      server.close();
      for (const connection of openConnections)
        connection.destroy();
      await closed;
      await rm(
        fixtureRoot,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

await describe({
  name: waitForPath.name,
  children: [
    it({
      name: 'throws a non-ENOENT access failure at once with the path and its cause',
      fn: async () => {
        await using fixture = await makeFilesystemFixture();
        /**
         Regular file where a directory is expected, so access fails with ENOTDIR.
         */
        const blockingFile = join(fixture.root, 'not-a-directory',);
        await writeFile(blockingFile, 'blocks a path below it\n', 'utf8',);
        /**
         Path under the regular file whose access fails with ENOTDIR.
         */
        const path = join(blockingFile, 'socket',);
        /**
         Error raised by the wait.
         */
        let caught: unknown;
        try {
          await waitForPath({
            path,
            deadlineMs: nonEnoentWaitDeadlineMs,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain(path,);
        expect((caught as Error).message,).toContain('failed before it appeared',);
        expect((caught as { readonly cause?: unknown; }).cause,).toBeInstanceOf(Error,);
        expect(((caught as { readonly cause?: NodeJS.ErrnoException; }).cause)?.code,).toBe('ENOTDIR',);
      },
    },),
    it({
      name: 'keeps waiting while the path is absent and resolves once it appears',
      fn: async () => {
        await using fixture = await makeFilesystemFixture();
        /**
         Path the fixture creates after the first missing read.
         */
        const path = join(fixture.root, 'socket',);
        /**
         Timer that creates the path while the wait polls.
         */
        const timer = setTimeout(function createPath() {
          void writeFile(path, 'ready\n', 'utf8',);
        }, appearingPathDelayMs,);
        using _timerGuard = {
          [Symbol.dispose](): void {
            clearTimeout(timer,);
          },
        };

        await waitForPath({
          path,
          deadlineMs: appearingPathDeadlineMs,
        },);
        expect(await readFile(path, 'utf8',),).toBe('ready\n',);
      },
    },),
    it({
      name: 'names the path and elapsed bound when the deadline ends the wait',
      fn: async () => {
        await using fixture = await makeFilesystemFixture();
        /**
         Path that never appears.
         */
        const path = join(fixture.root, 'never-appears',);
        /**
         Bound the wait is given, zero so the loop exits without polling.
         */
        const deadlineMs = 0;
        /**
         Error raised by the wait.
         */
        let caught: unknown;
        try {
          await waitForPath({
            path,
            deadlineMs,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect((caught as Error).message,).toBe(`Timed out waiting for ${path} after ${String(deadlineMs,)}ms`,);
      },
    },),
  ],
},);

await describe({
  name: expectOkControlCommand.name,
  children: [
    it({
      name: 'accepts a response whose newline arrives in a later data event',
      fn: async () => {
        await using server = await makeSplitResponseServer();

        await expectOkControlCommand({
          socketPath: server.socketPath,
          command: 'ping',
        },);
      },
    },),
  ],
},);

/**
 Control-socket fixture that answers on the first command byte and then closes
 while a large command write is still pending.
 */
type ClosingResponseServer = {
  /** Socket path the client connects to. */
  readonly socketPath: string;
  /** Closes the server and removes the fixture directory. */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Starts a fake compositor that destroys the connection after writing its reply.
 
 @returns Disposable fixture that leaves the client with a pending write error.
 
 @example
 ```ts
 await using server = await makeClosingResponseServer();
 ```
 */
async function makeClosingResponseServer(): Promise<ClosingResponseServer> {
  /**
   Fixture directory holding the control socket.
   */
  const fixtureRoot = await mkdtemp(join(
    scratchRoot(),
    'electron-infra-wayland-control-close-',
  ),);
  /**
   Socket path the client connects to.
   */
  const socketPath = join(
    fixtureRoot,
    'control.sock',
  );
  /**
   Server accepting control-socket connections.
   */
  const server = createServer();
  /**
   Accepted connections still open, so shutdown releases them.
   */
  const openConnections = new Set<Socket>();

  server.on('connection', function serveConnection(connection: Socket,): void {
    openConnections.add(connection,);
    connection.on('close', function forgetConnection(): void {
      openConnections.delete(connection,);
    },);
    connection.once('data', function answerAndClose(): void {
      connection.write('ok\n', function destroyAfterReply(): void {
        connection.destroy();
      },);
    },);
  },);

  server.listen(socketPath,);
  await once(server, 'listening',);

  return {
    socketPath,
    [Symbol.asyncDispose]: async function cleanup(): Promise<void> {
      /**
       Settlement of the server shutdown before its directory disappears.
       */
      const closed = once(server, 'close',);
      server.close();
      for (const connection of openConnections)
        connection.destroy();
      await closed;
      await rm(
        fixtureRoot,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 Longest the child of a write-after-close case holds its event loop for the server to close the connection.
 */
const serverCloseDeadlineMs = 8_000;

/**
 Longest a write-after-close case waits for its child, beyond which the child is killed.
 */
const writeAfterCloseExitDeadlineMs = 10_000;

/**
 Child program source that asks for a command to be sent, holds its event loop until the server has closed the
 connection, and only then lets the command be written: the answer the server gave is waiting unread and the write fails.
 It prints what came of the command as one JSON object.

 Arguments: built package entry, control socket, the file the server makes once it closed, and the longest hold.
 */
const writeAfterCloseChildSource = [
  "const { existsSync } = await import('node:fs');",
  'const { sendControlCommand } = await import(process.argv[1]);',
  "const reply = sendControlCommand({ socketPath: process.argv[2], command: 'ping' });",
  'const pause = new Int32Array(new SharedArrayBuffer(4));',
  'const deadline = Date.now() + Number(process.argv[4]);',
  'while (!existsSync(process.argv[3])) {',
  "  if (Date.now() > deadline) throw new Error('the server never closed the connection');",
  '  Atomics.wait(pause, 0, 0, 5);',
  '}',
  'try {',
  '  process.stdout.write(JSON.stringify({ reply: await reply }));',
  '}',
  'catch (error) {',
  '  const { message, cause } = error.cause;',
  '  process.stdout.write(JSON.stringify({ failure: message, writeFailureCode: cause?.code }));',
  '}',
].join('\n',);

/**
 What came of one command whose write met a connection the server had closed.
 */
type OutcomeAfterClose = {
  /** Response line the client returned. */
  readonly reply?: string;
  /** Message of what the client gave as the cause of its failure. */
  readonly failure?: string;
  /** Code of the failed write that cause names in turn. */
  readonly writeFailureCode?: string;
};

/**
 Sends one command to a server that answers and closes on connect without reading, writing it only after that close.

 The server runs in this process and the client in a child, so the child can hold its own event loop while the server
 works.

 @param serverAnswer - bytes the server writes before it closes; empty for a server that closes without answering

 @returns what came of the command in the child

 @throws When the child ends with a status other than zero or prints no outcome

 @example
 ```ts
 const outcome = await sendAfterServerClosed({ serverAnswer: 'ok\n', });
 ```
 */
async function sendAfterServerClosed({ serverAnswer, }: { readonly serverAnswer: string; },): Promise<OutcomeAfterClose> {
  await using fixture = await makeFilesystemFixture();
  /**
   Socket path the client connects to.
   */
  const socketPath = join(
    fixture.root,
    'control.sock',
  );
  /**
   File made once the server's end of the connection is closed.
   */
  const closedPath = join(
    fixture.root,
    'server-closed',
  );
  /**
   Server that answers and closes without reading a byte of the command.
   */
  const server = createServer(function answerAndCloseAtOnce(connection: Socket,): void {
    connection.on('close', function markClosed(): void {
      void writeFile(closedPath, '', 'utf8',);
    },);
    connection.write(serverAnswer, function destroyAfterAnswer(): void {
      connection.destroy();
    },);
  },);
  server.listen(socketPath,);
  await once(server, 'listening',);
  /**
   Cleanup guard closing the server.
   */
  await using _serverGuard = {
    async [Symbol.asyncDispose](): Promise<void> {
      /**
       Settlement of the server shutdown before its directory disappears.
       */
      const closed = once(server, 'close',);
      server.close();
      await closed;
    },
  };
  /**
   Child program sending the command.
   */
  const child = spawn(
    process.execPath,
    [
      '--input-type=module-typescript',
      '--eval',
      writeAfterCloseChildSource,
      new URL(
        '../dist/final/node/index.mjs',
        import.meta.url,
      ).href,
      socketPath,
      closedPath,
      String(serverCloseDeadlineMs,),
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
      timeout: writeAfterCloseExitDeadlineMs,
    },
  );
  const [output, exitEvent,] = await Promise.all([
    text(child.stdout,),
    once(child, 'exit',),
  ],);
  if (exitEvent[0] !== 0)
    throw new Error(`the sending child ended with status ${String(exitEvent[0],)} and signal ${String(exitEvent[1],)}`,);
  return JSON.parse(output,) as OutcomeAfterClose;
}

await describe({
  name: sendControlCommand.name,
  children: [
    it({
      name: 'returns a reply that had arrived before the write of the command failed',
      timeout: writeAfterCloseExitDeadlineMs,
      fn: async () => {
        expect(await sendAfterServerClosed({ serverAnswer: 'ok\n', },),).toStrictEqual({ reply: 'ok', },);
      },
    },),
    it({
      name: 'names the failed write when the server closed without a reply',
      timeout: writeAfterCloseExitDeadlineMs,
      fn: async () => {
        expect(await sendAfterServerClosed({ serverAnswer: '', },),).toStrictEqual({
          failure: 'Control socket closed before sending a response line.',
          writeFailureCode: 'EPIPE',
        },);
      },
    },),
  ],
},);

/**
 Child program source that sends one large command, waits for a late socket error,
 and exits successfully only if no uncaught error ended it.
 */
const lateSocketErrorChildSource = [
  "const { sendControlCommand } = await import(process.argv[1]);",
  'await sendControlCommand({',
  '  socketPath: process.argv[2],',
  "  command: 'x'.repeat(Number(process.argv[3])),",
  '});',
  'await new Promise(function settle(resolve) { setTimeout(resolve, 200); });',
].join('\n',);

await describe({
  name: sendControlCommand.name,
  children: [
    it({
      name: 'survives a socket write error after the response line arrives',
      timeout: 10_000,
      fn: async () => {
        await using server = await makeClosingResponseServer();
        /**
         Built package entry imported by the child program.
         */
        const builtEntryUrl = new URL(
          '../dist/final/node/index.mjs',
          import.meta.url,
        ).href;
        /**
         Child program sending the command against the fake compositor.
         */
        const child = spawn(
          process.execPath,
          [
            '--input-type=module-typescript',
            '--eval',
            lateSocketErrorChildSource,
            builtEntryUrl,
            server.socketPath,
            String(pendingRequestCharacterCount,),
          ],
          {
            stdio: [
              'ignore',
              'inherit',
              'inherit',
            ],
          },
        );
        /**
         Cleanup guard stopping the child if the test fails before exit.
         */
        await using childGuard = {
          async [Symbol.asyncDispose](): Promise<void> {
            if ((child.exitCode !== null) || (child.signalCode !== null))
              return;
            /**
             Exit event settlement before the guard ends.
             */
            const exited = once(
              child,
              'exit',
            );
            child.kill('SIGKILL',);
            await exited;
          },
        };

        /**
         Exit event payload of the child program: code and signal.
         */
        const exitEvent = await once(
          child,
          'exit',
          { signal: AbortSignal.timeout(5_000,), },
        ) as readonly unknown[];

        expect(exitEvent[0],).toBe(0,);
        expect(exitEvent[1],).toBeNull();
      },
    },),
  ],
},);
