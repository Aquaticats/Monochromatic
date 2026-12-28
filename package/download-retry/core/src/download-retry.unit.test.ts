/**
 The shared curl retry options, and that real curl retries a failed connection and waits the short delay a test hands in
 against a loopback server or a closed loopback port.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { execFile, } from 'node:child_process';
import { readFile, } from 'node:fs/promises';
import {
  createServer,
  type Server,
} from 'node:http';
import {
  createServer as createNetServer,
  type AddressInfo,
  type Server as NetServer,
} from 'node:net';
import { join, } from 'node:path';

import {
  DOWNLOAD_RETRY_COUNT,
  DOWNLOAD_RETRY_DELAY_SECONDS,
  curlDownloadRetryFlags,
  curlExistenceRetryFlags,
  fetchDownloadWithRetries,
  retryWithGrowingWaits,
} from './index.ts';

//region Fixtures

/**
 The real curl program, not a stand-in, so the retry flags are exercised by curl itself.
 */
const CURL_PROGRAM = '/usr/bin/curl';

/**
 A short delay handed to curl so the test can sit through and time the wait.
 */
const SHORT_RETRY_DELAY_SECONDS = 1;

/**
 A short wait handed to a fetch download so the test can sit through and time it.
 */
const SHORT_FETCH_RETRY_DELAY_MILLISECONDS = 200;

/**
 Milliseconds in one second, for timing the wait.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 How early a timer may fire by the wall clock before the wait still counts.
 */
const TIMER_TOLERANCE_MILLISECONDS = 100;

/**
 A payload the loopback server serves.
 */
const BODY_TEXT = 'the downloaded bytes\n';

/**
 Path the loopback server answers.
 */
const ARCHIVE_PATH = '/archive.tgz';

/**
 HTTP status of a successful answer.
 */
const HTTP_OK = 200;

/**
 HTTP status of a missing resource.
 */
const HTTP_NOT_FOUND = 404;

/**
 Number of requests the failing server destroys before serving the body.
 */
const FAILED_ATTEMPTS = 2;

/**
 Curl exit status for an HTTP error under `--fail`.
 */
const CURL_HTTP_ERROR_EXIT = 22;

/**
 Curl exit status for a failed connection, from the incident line `curl: (7) Failed to connect` of 2026-12-25.
 */
const CURL_CONNECTION_FAILED_EXIT = 7;

/**
 A loopback server whose first requests fail and that then answers.

 @param requestCount - Number of requests to fail before answering

 @param status - HTTP status to answer after the failures

 @param body - Body to answer after the failures

 @returns The server's address, its request log and its disposal

 @example
 ```ts
 await using server = await loopbackServerAnswering({ requestCount: 2, status: 200, body: 'a', });
 ```
 */
async function loopbackServerAnswering(
  {
    requestCount,
    status,
    body,
  }: {
    readonly requestCount: number;
    readonly status: number;
    readonly body: string;
  },
): Promise<{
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
    if (requests.length <= requestCount) {
      request.socket.destroy();
      return;
    }
    response.writeHead(status, { 'content-type': 'application/octet-stream', },);
    response.end(body,);
  },);
  await listenOnLoopback(server,);
  /**
   Where it listens.
   */
  const port = portOf(server.address(),);
  return {
    url: `http://127.0.0.1:${String(port,)}${ARCHIVE_PATH}`,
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
 The port a loopback server listens on.

 @param address - What the server reports

 @returns Its port

 @throws {@link Error} When the server is not listening on a TCP port

 @example
 ```ts
 const port = portOf(server.address(),);
 ```
 */
// Node's `Server.address()` returns `string | AddressInfo | null`; the null form is mirrored only to narrow it here.
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors node:net Server.address()'s return type.
function portOf(address: AddressInfo | string | null,): number {
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the loopback server has no port',);
  return address.port;
}

/**
 Waits until a server listens on a loopback port.

 @param server - Server to listen with

 @example
 ```ts
 await listenOnLoopback(server,);
 ```
 */
async function listenOnLoopback(server: Server | NetServer,): Promise<void> {
  await new Promise<void>(function listening(resolve,) {
    server.listen(
      0,
      '127.0.0.1',
      resolve,
    );
  },);
}

/**
 Reserves and closes a loopback port so connecting to it fails with a refused connection.

 @returns The closed port

 @example
 ```ts
 const port = await closedLoopbackPort();
 ```
 */
async function closedLoopbackPort(): Promise<number> {
  /**
   The probe server that finds a free port.
   */
  const probe = createNetServer();
  await listenOnLoopback(probe,);
  /**
   Free port the probe held.
   */
  const port = portOf(probe.address(),);
  await new Promise<void>(function closed(resolve,) {
    probe.close(function done() {
      resolve();
    },);
  },);
  return port;
}

/**
 Runs real curl with a disposable home and no inherited curl configuration.

 @param args - Arguments of curl

 @param home - Disposable home folder, which is also the working folder

 @returns The status and the two output streams

 @example
 ```ts
 const result = await runCurl({ args: ['--version',], home: directory.path, });
 ```
 */
async function runCurl(
  {
    args,
    home,
  }: {
    readonly args: readonly string[];
    readonly home: string;
  },
): Promise<{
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
 Delays asserted by checking that curl waited at least this many milliseconds minus a small timer tolerance.

 @param milliseconds - Expected wait

 @returns Minimum elapsed time

 @example
 ```ts
 const minimum = atLeast(1_000,);
 ```
 */
function atLeast(milliseconds: number,): number {
  return milliseconds - TIMER_TOLERANCE_MILLISECONDS;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: curlDownloadRetryFlags.name,
      children: [
        it({
          name: 'sets the shared retry count and delay with --retry-all-errors',
          fn: async function downloadFlags() {
            expect(curlDownloadRetryFlags(),).toEqual([
              '--retry',
              String(DOWNLOAD_RETRY_COUNT,),
              '--retry-delay',
              String(DOWNLOAD_RETRY_DELAY_SECONDS,),
              '--retry-all-errors',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: curlExistenceRetryFlags.name,
      children: [
        it({
          name: 'sets the shared retry count and delay with --retry-connrefused, without --retry-all-errors',
          fn: async function existenceFlags() {
            expect(curlExistenceRetryFlags(),).toEqual([
              '--retry',
              String(DOWNLOAD_RETRY_COUNT,),
              '--retry-delay',
              String(DOWNLOAD_RETRY_DELAY_SECONDS,),
              '--retry-connrefused',
            ],);
          },
        },),
      ],
    },),
    it({
      name: 'retries a refused connection and waits the short delay handed in',
      fn: async function retriesRefusedConnection() {
        await using directory = await usingTempDirectory({ prefix: 'curl-retry-refused-', },);
        const port = await closedLoopbackPort();
        /**
         Where the output would be written.
         */
        const output = join(directory.path, 'out.bin',);
        const started = performance.now();
        const result = await runCurl({
          args: [
            '--silent',
            '--show-error',
            '--location',
            '--output',
            output,
            ...curlDownloadRetryFlags({
              retryCount: 1,
              retryDelaySeconds: SHORT_RETRY_DELAY_SECONDS,
            },),
            `http://127.0.0.1:${String(port,)}${ARCHIVE_PATH}`,
          ],
          home: directory.path,
        },);
        expect(result.status,).toBe(CURL_CONNECTION_FAILED_EXIT,);
        expect(performance.now() - started,).toBeGreaterThanOrEqual(
          atLeast(SHORT_RETRY_DELAY_SECONDS * MILLISECONDS_PER_SECOND,),
        );
      },
    },),
    it({
      name: 'retries a refused connection for an existence question too',
      fn: async function retriesRefusedConnectionExistence() {
        await using directory = await usingTempDirectory({ prefix: 'curl-retry-existence-', },);
        const port = await closedLoopbackPort();
        /**
         Where the output would be written.
         */
        const output = join(directory.path, 'out.bin',);
        const started = performance.now();
        const result = await runCurl({
          args: [
            '--silent',
            '--show-error',
            '--location',
            '--output',
            output,
            ...curlExistenceRetryFlags({
              retryCount: 1,
              retryDelaySeconds: SHORT_RETRY_DELAY_SECONDS,
            },),
            `http://127.0.0.1:${String(port,)}${ARCHIVE_PATH}`,
          ],
          home: directory.path,
        },);
        expect(result.status,).toBe(CURL_CONNECTION_FAILED_EXIT,);
        expect(performance.now() - started,).toBeGreaterThanOrEqual(
          atLeast(SHORT_RETRY_DELAY_SECONDS * MILLISECONDS_PER_SECOND,),
        );
      },
    },),
    it({
      name: 'downloads after the first attempts fail and times the waits',
      fn: async function downloadsAfterFailures() {
        await using directory = await usingTempDirectory({ prefix: 'curl-retry-success-', },);
        await using server = await loopbackServerAnswering({
          requestCount: FAILED_ATTEMPTS,
          status: HTTP_OK,
          body: BODY_TEXT,
        },);
        /**
         Where the downloaded bytes land.
         */
        const output = join(directory.path, 'out.bin',);
        const started = performance.now();
        const result = await runCurl({
          args: [
            '--silent',
            '--show-error',
            '--location',
            '--output',
            output,
            ...curlDownloadRetryFlags({
              retryDelaySeconds: SHORT_RETRY_DELAY_SECONDS,
            },),
            server.url,
          ],
          home: directory.path,
        },);
        expect(result.status,).toBe(0,);
        expect(await readFile(output, 'utf8',),).toBe(BODY_TEXT,);
        expect(server.requests,).toHaveLength(FAILED_ATTEMPTS + 1,);
        expect(performance.now() - started,).toBeGreaterThanOrEqual(
          atLeast(FAILED_ATTEMPTS * SHORT_RETRY_DELAY_SECONDS * MILLISECONDS_PER_SECOND,),
        );
      },
    },),
    it({
      name: 'fails in the same scenario without the retry flags',
      fn: async function failsWithoutRetryFlags() {
        await using directory = await usingTempDirectory({ prefix: 'curl-no-retry-', },);
        await using server = await loopbackServerAnswering({
          requestCount: FAILED_ATTEMPTS,
          status: HTTP_OK,
          body: BODY_TEXT,
        },);
        /**
         Where the download would write.
         */
        const output = join(directory.path, 'out.bin',);
        const result = await runCurl({
          args: [
            '--silent',
            '--show-error',
            '--location',
            '--output',
            output,
            server.url,
          ],
          home: directory.path,
        },);
        expect(result.status,).not.toBe(0,);
        expect(server.requests,).toHaveLength(1,);
      },
    },),
    it({
      name: 'fails a 404 at once with the existence flags',
      fn: async function missingFailsAtOnce() {
        await using directory = await usingTempDirectory({ prefix: 'curl-retry-404-', },);
        await using server = await loopbackServerAnswering({
          requestCount: 0,
          status: HTTP_NOT_FOUND,
          body: '',
        },);
        /**
         Where the answer would write.
         */
        const output = join(directory.path, 'out.bin',);
        const result = await runCurl({
          args: [
            '--silent',
            '--show-error',
            '--fail',
            '--output',
            output,
            ...curlExistenceRetryFlags({
              retryDelaySeconds: SHORT_RETRY_DELAY_SECONDS,
            },),
            server.url,
          ],
          home: directory.path,
        },);
        expect(result.status,).toBe(CURL_HTTP_ERROR_EXIT,);
        expect(server.requests,).toHaveLength(1,);
      },
    },),
    it({
      name: 'fetchDownloadWithRetries downloads after the first attempts fail and times the waits',
      fn: async function fetchRetriesAfterFailures() {
        await using server = await loopbackServerAnswering({
          requestCount: FAILED_ATTEMPTS,
          status: HTTP_OK,
          body: BODY_TEXT,
        },);
        const started = performance.now();
        const response = await fetchDownloadWithRetries({
          url: server.url,
          retryDelayMilliseconds: SHORT_FETCH_RETRY_DELAY_MILLISECONDS,
        },);
        expect(response.status,).toBe(HTTP_OK,);
        expect(await response.text(),).toBe(BODY_TEXT,);
        expect(server.requests,).toHaveLength(FAILED_ATTEMPTS + 1,);
        expect(performance.now() - started,).toBeGreaterThanOrEqual(
          atLeast(FAILED_ATTEMPTS * SHORT_FETCH_RETRY_DELAY_MILLISECONDS,),
        );
      },
    },),
    it({
      name: 'retryWithGrowingWaits doubles each pause and succeeds on a later attempt',
      fn: async function growingWaitsUntilSuccess() {
        /**
         The pauses the stand-in wait recorded.
         */
        const pauses: number[] = [];
        const result = await retryWithGrowingWaits({
          operation: async function question(attempt: number,) {
            if (attempt < 3) throw new Error(`attempt ${String(attempt,)} failed`,);
            return 'answered';
          },
          firstWaitMilliseconds: 10,
          maximumTotalWaitMilliseconds: 100,
          waitImpl: async function record(pause: number,) {
            pauses.push(pause,);
          },
        },);
        expect(result,).toBe('answered',);
        expect(pauses,).toStrictEqual([10, 20, 40,],);
      },
    },),
    it({
      name: 'retryWithGrowingWaits stops before a pause would pass the bound and throws the last failure',
      fn: async function growingWaitsWithinBound() {
        /**
         The pauses the stand-in wait recorded.
         */
        const pauses: number[] = [];
        /**
         The last failure, which is thrown after the bound is reached.
         */
        const failure = new Error('the server kept failing',);
        const caught = await (async function captureFailure(): Promise<unknown> {
          try {
            await retryWithGrowingWaits({
              operation: async function question() {
                throw failure;
              },
              firstWaitMilliseconds: 10,
              maximumTotalWaitMilliseconds: 50,
              waitImpl: async function record(pause: number,) {
                pauses.push(pause,);
              },
            },);
          }
          catch (error) {
            return error;
          }
          return undefined;
        })();
        expect(pauses,).toStrictEqual([10, 20,],);
        expect(caught,).toBe(failure,);
      },
    },),
    it({
      name: 'retryWithGrowingWaits refuses a schedule that cannot grow',
      fn: async function growingWaitsSchedule() {
        await expect(retryWithGrowingWaits({
          operation: async function question() {
            return 1;
          },
          firstWaitMilliseconds: 0,
          maximumTotalWaitMilliseconds: 100,
        },),).rejects.toThrow(RangeError,);
        await expect(retryWithGrowingWaits({
          operation: async function question() {
            return 1;
          },
          firstWaitMilliseconds: 10,
          maximumTotalWaitMilliseconds: 100,
          growthFactor: 1,
        },),).rejects.toThrow(RangeError,);
      },
    },),
    it({
      name: 'fetchDownloadWithRetries returns a 404 at once without trying again',
      fn: async function fetchReturnsMissingAtOnce() {
        await using server = await loopbackServerAnswering({
          requestCount: 0,
          status: HTTP_NOT_FOUND,
          body: '',
        },);
        const response = await fetchDownloadWithRetries({
          url: server.url,
          retryDelayMilliseconds: SHORT_FETCH_RETRY_DELAY_MILLISECONDS,
        },);
        expect(response.status,).toBe(HTTP_NOT_FOUND,);
        expect(server.requests,).toHaveLength(1,);
      },
    },),
  ],
},);
