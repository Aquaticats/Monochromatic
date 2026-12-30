/**
 The nextest snapshot reads the release, address and SHA-256 from the nearest `chromapm.lock.json`, retries a lost
 connection through the shared policy, verifies the lock's checksum, and fails a resolved HTTP error, a wrong checksum
 or a lock without the complete row at once.
 */

import { createHash, } from 'node:crypto';
import {
  mkdir,
  readFile,
  stat,
  writeFile,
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

import {
  copyNextest,
  downloadNextestArchive,
  nextestReleaseForWorkingDirectory,
} from './native-nextest-snapshot.ts';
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
 Made-up cargo-nextest release version of the fixture locks; no released cargo-nextest carries it.
 */
const FIXTURE_NEXTEST_VERSION = '9.8.7';

/**
 Archive address the fixture lock records for the made-up release.
 */
const FIXTURE_NEXTEST_URL = `https://example.invalid/cargo-nextest-${FIXTURE_NEXTEST_VERSION}-musl.tar.gz`;

/**
 Lock row of cargo-nextest in `chromapm.lock.json`.
 */
const NEXTEST_LOCK_ROW = 'cargo:cargo-nextest';

/**
 Lock platform of the static x86-64 musl runner.
 */
const NEXTEST_LOCK_PLATFORM = 'linux-x64-musl';

/**
 Command that records a newer tool release in the lock.
 */
const LOCK_UPDATE_COMMAND = 'pants --no-pantsd run //:chromapm.update';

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
 Text of a lock that records a cargo-nextest release with the given archive.

 @param url - archive address the lock records

 @param sha256 - archive digest the lock records

 @returns the lock text

 @example
 ```ts
 lockTextOf({ url: FIXTURE_NEXTEST_URL, sha256: sha256OfText(BODY_TEXT), });
 ```
 */
function lockTextOf({
  url,
  sha256,
}: {
  readonly url: string;
  readonly sha256: string;
},): string {
  return JSON.stringify({
    tools: {
      [NEXTEST_LOCK_ROW]: {
        version: FIXTURE_NEXTEST_VERSION,
        artifacts: {
          [NEXTEST_LOCK_PLATFORM]: {
            url,
            sha256,
          },
        },
      },
    },
  },);
}

/**
 Sentence a lock without the complete cargo-nextest musl row refuses with.

 @param lockPath - path of the lock that was read

 @returns the refusal sentence

 @example
 ```ts
 absentNextestRowSentence('/repo/chromapm.lock.json',);
 ```
 */
function absentNextestRowSentence(lockPath: string,): string {
  return `${lockPath} names no complete tools.${NEXTEST_LOCK_ROW} row with a ${NEXTEST_LOCK_PLATFORM} url and sha256; run \`${LOCK_UPDATE_COMMAND}\` to record the cargo-nextest release and commit the lock`;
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
          version: FIXTURE_NEXTEST_VERSION,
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
            version: FIXTURE_NEXTEST_VERSION,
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
            version: FIXTURE_NEXTEST_VERSION,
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

await describe({
  name: nextestReleaseForWorkingDirectory.name,
  children: [
    it({
      name: 'reads the made-up release, address and digest from the nearest lock above the working folder',
      fn: async function releaseFromNearestLock() {
        await using directory = await usingTempDirectory({ prefix: 'nextest-lock-read-', },);
        /**
         Working folder two levels below the lock.
         */
        const workingDirectory = join(
          directory.path,
          'one',
          'two',
        );
        await mkdir(workingDirectory, { recursive: true, },);
        /**
         Digest the fixture lock records for the served bytes.
         */
        const sha256 = sha256OfText(BODY_TEXT,);
        /**
         Path of the fixture lock above the working folder.
         */
        const lockPath = join(directory.path, 'chromapm.lock.json',);
        await writeFile(lockPath, lockTextOf({ url: FIXTURE_NEXTEST_URL, sha256, },),);
        expect(await nextestReleaseForWorkingDirectory({ workingDirectory, },),).toEqual({
          version: FIXTURE_NEXTEST_VERSION,
          url: FIXTURE_NEXTEST_URL,
          sha256,
        },);
      },
    },),
    ...([
      ['a lock without the cargo-nextest row', JSON.stringify({ tools: {}, },),],
      ['a lock whose cargo-nextest row has no musl artifact', JSON.stringify({
        tools: {
          [NEXTEST_LOCK_ROW]: {
            version: FIXTURE_NEXTEST_VERSION,
            artifacts: {
              'linux-x64': {
                url: FIXTURE_NEXTEST_URL,
                sha256: sha256OfText(BODY_TEXT,),
              },
            },
          },
        },
      },),],
    ] as const).map(function missingRowTest([label, lockText,],) {
      return it({
        name: `refuses ${label} naming the lock, row, platform and update command`,
        fn: async function missingRowRefused() {
          await using directory = await usingTempDirectory({ prefix: 'nextest-lock-missing-', },);
          /**
           Working folder below the lock.
           */
          const workingDirectory = join(directory.path, 'nested',);
          await mkdir(workingDirectory, { recursive: true, },);
          /**
           Path of the fixture lock that lacks the complete row.
           */
          const lockPath = join(directory.path, 'chromapm.lock.json',);
          await writeFile(lockPath, lockText,);
          const caught = await caughtOf(async function readIncompleteLock() {
            await nextestReleaseForWorkingDirectory({ workingDirectory, },);
          },);
          expect(caught,).toBeInstanceOf(NativeVerificationError,);
          expect((caught as Error).message,).toBe(absentNextestRowSentence(lockPath,),);
        },
      },);
    },),
  ],
},);

await describe({
  name: copyNextest.name,
  children: [
    it({
      name: 'asks the lock address and compares the lock digest before extracting anything',
      fn: async function copyFromLockMismatch() {
        await using directory = await usingTempDirectory({ prefix: 'nextest-lock-copy-', },);
        await using server = await loopbackServerDroppingFirst({
          failures: 0,
          answer: {
            status: HTTP_OK,
            body: BODY_TEXT,
          },
        },);
        /**
         Working folder two levels below the lock.
         */
        const workingDirectory = join(
          directory.path,
          'one',
          'two',
        );
        await mkdir(workingDirectory, { recursive: true, },);
        /**
         Digest the fixture lock records, different from the served bytes.
         */
        const recordedSha256 = sha256OfText('other bytes\n',);
        await writeFile(
          join(directory.path, 'chromapm.lock.json',),
          lockTextOf({ url: server.url, sha256: recordedSha256, },),
        );
        /**
         Build context receiving nothing because the digest differs.
         */
        const context = join(directory.path, 'context',);
        await mkdir(context, { recursive: true, },);
        const caught = await caughtOf(async function copyMismatchedLock() {
          await copyNextest({ context, workingDirectory, },);
        },);
        expect(caught,).toBeInstanceOf(NativeVerificationError,);
        expect((caught as Error).message,).toContain(
          `The cargo-nextest ${FIXTURE_NEXTEST_VERSION} archive has SHA-256 ${sha256OfText(BODY_TEXT,)}`,
        );
        expect((caught as Error).message,).toContain(recordedSha256,);
        expect(server.requests,).toEqual(['/cargo-nextest.tar.gz',],);
      },
    },),
  ],
},);
