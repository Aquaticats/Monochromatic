/**
 The crates.io version request retries a lost connection through the shared policy and takes a clear 404 answer at once.
 */

import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import {
  createServer,
  type Server,
} from 'node:http';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { buildCratesIoArguments, } from './service-arguments.ts';

/**
 The real curl program, not a stand-in, so curl itself exercises the shared retry flags.
 */
const CURL_PROGRAM = '/usr/bin/curl';

/**
 Number of connections the server drops before answering.
 */
const FAILED_CONNECTIONS = 2;

/**
 HTTP status of a successful answer.
 */
const HTTP_OK = 200;

/**
 HTTP status of a missing version, answered with the API's error body.
 */
const HTTP_NOT_FOUND = 404;

/**
 A body crates.io answers for a version that exists.
 */
const PRESENT_BODY = '{"version":{"created_at":"2026-11-11T01:30:00+00:00"}}';

/**
 A body crates.io answers for a version that does not exist.
 */
const MISSING_BODY = '{"errors":[{"detail":"crate not found"}]}';

/**
 Runs one curl invocation with a disposable home and no inherited curl configuration.

 @param args - curl arguments

 @param home - disposable home and working folder

 @returns curl status and both output streams

 @example
 ```ts
 await runCurl({ args: ['--version'], home: directory });
 ```
 */
async function runCurl({
  args,
  home,
}: {
  readonly args: readonly string[];
  readonly home: string;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await new Promise<{
    readonly status: number;
    readonly stdout: string;
    readonly stderr: string;
  }>(function resolveWithOutput(resolve,) {
    execFile(
      CURL_PROGRAM,
      [...args,],
      {
        cwd: home,
        env: { PATH: '/usr/bin:/bin', HOME: home, },
        encoding: 'utf8',
      },
      function done(
        error: unknown,
        stdout: string,
        stderr: string,
      ) {
        resolve({
          status: error === null
            ? 0
            : (((typeof error) === 'object')
              && ((typeof Reflect.get(error, 'code',)) === 'number')
              ? Reflect.get(error, 'code',) as number
              : (-1)),
          stdout,
          stderr,
        },);
      },
    );
  },);
}

/**
 A loopback server that drops some first connections and then answers a status and body.

 @param failures - connections to drop before answering

 @param status - status to answer after the dropped connections

 @param body - body to answer after the dropped connections

 @returns server address, request log and disposal

 @example
 ```ts
 await using server = await loopbackServerAnswering({ failures: 2, status: 200, body: '{}' });
 ```
 */
async function loopbackServerAnswering({
  failures,
  status,
  body,
}: {
  readonly failures: number;
  readonly status: number;
  readonly body: string;
}): Promise<{
  readonly url: string;
  readonly requests: readonly string[];
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Paths requested so far.
   */
  const requests: string[] = [];
  /**
   The server.
   */
  const server: Server = createServer(function answer(request, response,) {
    requests.push(request.url ?? '',);
    if (requests.length <= failures) {
      request.socket.destroy();
      return;
    }
    response.writeHead(status, { 'content-type': 'application/json', },);
    response.end(body,);
  },);
  await new Promise<void>(function listening(resolve,) {
    server.listen(
      0,
      '127.0.0.1',
      resolve,
    );
  },);
  /**
   Where the server listens.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the loopback server has no port',);
  return {
    url: `http://127.0.0.1:${String(address.port,)}/api/v1/crates/c/1.0.0`,
    requests,
    async [Symbol.asyncDispose]() {
      server.closeAllConnections();
      await new Promise<void>(function closed(resolve,) {
        server.close(function done() {
          resolve();
        },);
      },);
    },
  };
}

/**
 The crates.io request arguments changed to ask the loopback server instead.

 @param url - local server address

 @returns curl arguments of the real request builder, targeting the local server

 @example
 ```ts
 argumentsToLocalServer('http://127.0.0.1:1234/x');
 ```
 */
function argumentsToLocalServer(url: string,): readonly string[] {
  /**
   The real arguments, which end with the crates.io address.
   */
  const args = [...buildCratesIoArguments({
    crateName: 'c',
    version: '1.0.0',
    userAgent: 'crate-release-check',
    maxTimeSeconds: 30,
  }),];
  args[args.length - 1] = url;
  return args;
}

await describe({
  name: 'the crates.io version request',
  children: [
    it({
      name: 'retries dropped connections and prints the published version answer',
      timeout: 30_000,
      fn: async function retriesDroppedConnections() {
        /**
         Scratch folder of this test.
         */
        const scratch = join(
          homedir(),
          'temp',
          'agent',
        );
        await mkdir(scratch, { recursive: true, mode: 0o700, },);
        /**
         Disposable home folder of curl.
         */
        const directory = await mkdtemp(join(scratch, 'crate-release-curl-retry-',),);
        await using cleanup = {
          async [Symbol.asyncDispose]() {
            await rm(directory, { recursive: true, force: true, },);
          },
        };
        await using server = await loopbackServerAnswering({
          failures: FAILED_CONNECTIONS,
          status: HTTP_OK,
          body: PRESENT_BODY,
        },);
        const result = await runCurl({
          args: argumentsToLocalServer(server.url,),
          home: directory,
        },);
        expect(result.status,).toBe(0,);
        expect(result.stdout,).toBe(PRESENT_BODY,);
        expect(server.requests,).toHaveLength(FAILED_CONNECTIONS + 1,);
      },
    },),
    it({
      name: 'takes a clear 404 answer at once without trying again',
      fn: async function missingFailsAtOnce() {
        /**
         Scratch folder of this test.
         */
        const scratch = join(
          homedir(),
          'temp',
          'agent',
        );
        await mkdir(scratch, { recursive: true, mode: 0o700, },);
        /**
         Disposable home folder of curl.
         */
        const directory = await mkdtemp(join(scratch, 'crate-release-curl-404-',),);
        await using cleanup = {
          async [Symbol.asyncDispose]() {
            await rm(directory, { recursive: true, force: true, },);
          },
        };
        await using server = await loopbackServerAnswering({
          failures: 0,
          status: HTTP_NOT_FOUND,
          body: MISSING_BODY,
        },);
        const result = await runCurl({
          args: argumentsToLocalServer(server.url,),
          home: directory,
        },);
        expect(result.status,).toBe(0,);
        expect(result.stdout,).toBe(MISSING_BODY,);
        expect(server.requests,).toHaveLength(1,);
      },
    },),
  ],
},);
