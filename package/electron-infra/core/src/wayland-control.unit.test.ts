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
