/**
 Unit tests for the nested compositor control socket client.
 
 @module
 */

import { once, } from 'node:events';
import {
  mkdtemp,
  rm,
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

import { expectOkControlCommand, } from '../dist/final/node/index.mjs';

/**
 First response chunk split across two socket writes: answer text before the newline.
 */
const splitResponseFirstChunk = 'o';

/**
 Second response chunk split across two socket writes: the newline that ends the line.
 */
const splitResponseSecondChunk = 'k\n';

/**
 Delay between the two response chunks, in milliseconds.
 
 Longer than one event-loop turn so the receiver sees two data events, and far
 below the control response deadline.
 */
const splitResponseDelayMs = 20;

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
