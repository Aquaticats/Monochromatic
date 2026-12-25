/**
 The nextest archive download retries a lost connection through the shared policy, verifies the pinned checksum, and fails
 a resolved HTTP error or a wrong checksum at once.
 */

import { createHash, } from 'node:crypto';
import {
  readFile,
  stat,
} from 'node:fs/promises';
import {
  createServer,
  type Server,
} from 'node:http';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { downloadNextestArchive, } from './native-nextest-snapshot.ts';
import { NativeVerificationError, } from './native-verification-process.ts';

/**
 A payload the loopback server serves.
 */
const BODY_TEXT = 'archive bytes\n';

/**
 Number of connections the server drops before answering.
 */
const FAILED_CONNECTIONS = 2;

/**
 A short wait between retrying attempts so the test runs quickly.
 */
const SHORT_RETRY_DELAY_MILLISECONDS = 25;

/**
 HTTP status of a successful answer.
 */
const HTTP_OK = 200;

/**
 HTTP status of a missing resource.
 */
const HTTP_NOT_FOUND = 404;

/**
 Digest of the served bytes, computed independently of the module under test.

 @param bytes - text to digest

 @returns lowercase hexadecimal SHA-256

 @example
 ```ts
 sha256OfText('archive');
 ```
 */
function sha256OfText(bytes: string,): string {
  return createHash('sha256',)
    .update(bytes,)
    .digest('hex',);
}

/**
 Runs a download that must fail and returns the caught value.

 @param action - download call expected to throw

 @returns the thrown value

 @example
 ```ts
 const caught = await caughtOf(async () => { await downloadNextestArchive({ archive }); });
 ```
 */
async function caughtOf(action: () => Promise<void>,): Promise<unknown> {
  try {
    await action();
    return undefined;
  }
  catch (error) {
    return error;
  }
}

/**
 A loopback server that destroys some first connections and then answers a status and body.

 @param failures - connections to drop before answering

 @param answer - status and body after the dropped connections

 @returns server address, request count and disposal

 @example
 ```ts
 await using server = await loopbackServerDroppingFirst({ failures: 2, answer: { status: 200, body: 'a', } });
 ```
 */
async function loopbackServerDroppingFirst({
  failures,
  answer,
}: {
  readonly failures: number;
  readonly answer: {
    readonly status: number;
    readonly body: string;
  };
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
  const server: Server = createServer(function answerRequest(request, response,) {
    requests.push(request.url ?? '',);
    if (requests.length <= failures) {
      request.socket.destroy();
      return;
    }
    response.writeHead(answer.status, { 'content-type': 'application/octet-stream', },);
    response.end(answer.body,);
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
    url: `http://127.0.0.1:${String(address.port,)}/cargo-nextest.tar.gz`,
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

await describe({
  name: downloadNextestArchive.name,
  children: [
    it({
      name: 'retries dropped connections and writes the archive whose checksum matches',
      fn: async function retriesDroppedConnections() {
        await using directory = await usingTempDirectory({ prefix: 'nextest-download-', },);
        await using server = await loopbackServerDroppingFirst({
          failures: FAILED_CONNECTIONS,
          answer: {
            status: HTTP_OK,
            body: BODY_TEXT,
          },
        },);
        /**
         Where the verified archive lands.
         */
        const archive = join(directory.path, 'cargo-nextest-musl.tar.gz',);
        await downloadNextestArchive({
          archive,
          url: server.url,
          sha256: sha256OfText(BODY_TEXT,),
          retryDelayMilliseconds: SHORT_RETRY_DELAY_MILLISECONDS,
        },);
        expect(await readFile(archive, 'utf8',),).toBe(BODY_TEXT,);
        expect(server.requests,).toHaveLength(FAILED_CONNECTIONS + 1,);
      },
    },),
    it({
      name: 'fails a resolved 404 at once without trying again',
      fn: async function missingFailsAtOnce() {
        await using directory = await usingTempDirectory({ prefix: 'nextest-missing-', },);
        await using server = await loopbackServerDroppingFirst({
          failures: 0,
          answer: {
            status: HTTP_NOT_FOUND,
            body: '',
          },
        },);
        /**
         Where the download would write.
         */
        const archive = join(directory.path, 'cargo-nextest-musl.tar.gz',);
        const caught = await caughtOf(async function downloadMissing() {
          await downloadNextestArchive({
            archive,
            url: server.url,
            sha256: sha256OfText(BODY_TEXT,),
            retryDelayMilliseconds: SHORT_RETRY_DELAY_MILLISECONDS,
          },);
        },);
        expect(caught,).toBeInstanceOf(NativeVerificationError,);
        expect(server.requests,).toHaveLength(1,);
      },
    },),
    it({
      name: 'refuses an archive whose checksum differs and writes no file',
      fn: async function wrongChecksumRefused() {
        await using directory = await usingTempDirectory({ prefix: 'nextest-checksum-', },);
        await using server = await loopbackServerDroppingFirst({
          failures: 0,
          answer: {
            status: HTTP_OK,
            body: BODY_TEXT,
          },
        },);
        /**
         Where the download would write.
         */
        const archive = join(directory.path, 'cargo-nextest-musl.tar.gz',);
        const caught = await caughtOf(async function downloadWrongChecksum() {
          await downloadNextestArchive({
            archive,
            url: server.url,
            sha256: sha256OfText('other bytes\n',),
            retryDelayMilliseconds: SHORT_RETRY_DELAY_MILLISECONDS,
          },);
        },);
        expect(caught,).toBeInstanceOf(NativeVerificationError,);
        expect((await stat(archive, { throwIfNoEntry: false, },)) === undefined,).toBe(true,);
      },
    },),
  ],
},);
