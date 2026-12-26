/**
 Unknown HTTP requests the published-release check makes as a stranger: no GitHub token, no workflow artifact, only the
 public addresses a person can open. `curl` does each request, so the tests can answer it with the stand-in `curl` of the
 workflow step fixture.

 @module
 */

import { loadDownloadRetry, } from './load-download-retry.ts';
import {
  runProgram,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import { loadDownloadRetry, } from './load-download-retry.ts';

/**
 HTTP status of a successful request.
 */
export const HTTP_OK_STATUS = 200;

/**
 What one HTTP request left.

 @example
 ```ts
 const answer = await probeHttp({ url, scratchFile, cwd });
 ```
 */
export type HttpAnswer = {
  /**
   HTTP status curl read, or 0 when the request never got an answer.
   */
  readonly httpStatus: number;
  /**
   Exit status of curl, nonzero for a transport failure.
   */
  readonly exitStatus: number;
  /**
   What curl printed on standard error.
   */
  readonly stderr: string;
};

/**
 Reads curl's `%{http_code}` output, or 0 when it is not a whole number.

 @param text - Standard output curl printed

 @returns The HTTP status

 @example
 ```ts
 const status = httpStatusOf('404\n'); // 404
 ```
 */
function httpStatusOf(text: string,): number {
  /**
   Output without trailing line breaks.
   */
  const withoutEnd = withoutTrailingLineBreaks(text,);
  /**
   Output without surrounding spaces.
   */
  const trimmed = withoutEnd.trim();
  /**
   What curl wrote about the status.
   */
  const read = Number(trimmed,);
  return Number.isInteger(read,) ? read : 0;
}

/**
 Asks one public address for its HTTP status, writing any body into a scratch file the caller discards.

 @param url - Address to request

 @param scratchFile - File curl may write the body into

 @param cwd - Directory curl runs in

 @returns The HTTP status, curl's exit status and its error text

 @example
 ```ts
 const answer = await probeHttp({ url: 'https://github.com/owner/repository', scratchFile: 'probe', cwd: process.cwd(), },);
 ```
 */
export async function probeHttp(
  {
    url,
    scratchFile,
    cwd,
  }: {
    readonly url: string;
    readonly scratchFile: string;
    readonly cwd: string;
  },
): Promise<HttpAnswer> {
  /**
<<<<<<< HEAD
   The shared download retry policy.
   */
  const { curlDownloadRetryFlags, } = await loadDownloadRetry();
  /**
   What curl left.
=======
   The shared retry flags; loaded by source path, because the job may not have its packages installed.
   */
  const { curlExistenceRetryFlags, } = await loadDownloadRetry();
  /**
   What curl left. A connection that fails is tried again, and an HTTP answer such as a 404 comes back at once.
>>>>>>> perf/push-checks-a-changed-program-that-runs-oxlint-or-the-browser-tests-is-tried-on-a-sample
   */
  const run = await runProgram({
    file: 'curl',
    args: [
<<<<<<< HEAD
      ...curlDownloadRetryFlags(),
=======
      ...curlExistenceRetryFlags(),
>>>>>>> perf/push-checks-a-changed-program-that-runs-oxlint-or-the-browser-tests-is-tried-on-a-sample
      '--silent',
      '--show-error',
      '--location',
      '--output',
      scratchFile,
      '--write-out',
      '%{http_code}',
      url,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd,
  },);
  return {
    httpStatus: httpStatusOf(run.stdout,),
    exitStatus: run.status,
    stderr: run.stderr,
  };
}

/**
 Downloads one public file, failing on an HTTP error status.

 @param url - Address to download

 @param output - File to write the body into

 @param cwd - Directory curl runs in

 @returns What curl left

 @example
 ```ts
 const answer = await downloadPublicFile({ url, output: 'assets/a', cwd: process.cwd(), },);
 ```
 */
export async function downloadPublicFile(
  {
    url,
    output,
    cwd,
  }: {
    readonly url: string;
    readonly output: string;
    readonly cwd: string;
  },
): Promise<HttpAnswer> {
  /**
<<<<<<< HEAD
   The shared download retry policy.
   */
  const { curlDownloadRetryFlags, } = await loadDownloadRetry();
  /**
   What curl left.
=======
   The shared retry flags; loaded by source path, because the job may not have its packages installed.
   */
  const { curlDownloadRetryFlags, } = await loadDownloadRetry();
  /**
   What curl left. The caller checks the bytes, so every failed attempt is tried again.
>>>>>>> perf/push-checks-a-changed-program-that-runs-oxlint-or-the-browser-tests-is-tried-on-a-sample
   */
  const run = await runProgram({
    file: 'curl',
    args: [
      ...curlDownloadRetryFlags(),
      '--fail',
      '--silent',
      '--show-error',
      '--location',
      '--output',
      output,
      '--write-out',
      '%{http_code}',
      url,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd,
  },);
  return {
    httpStatus: httpStatusOf(run.stdout,),
    exitStatus: run.status,
    stderr: run.stderr,
  };
}

/**
 Whether a curl answer says the file arrived.

 @param answer - What curl left

 @returns true when curl ended with status 0 and the HTTP status was 200

 @example
 ```ts
 const arrived = arrivedAtHttp200(answer);
 ```
 */
export function arrivedAtHttp200(answer: HttpAnswer,): boolean {
  return (answer.exitStatus === 0) && (answer.httpStatus === HTTP_OK_STATUS);
}
