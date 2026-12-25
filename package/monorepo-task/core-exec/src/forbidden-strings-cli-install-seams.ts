/**
 The seams the forbidden-strings install runs programs and downloads through, and the types they answer with.

 @module
 */

import { loadDownloadRetry, } from './load-download-retry.ts';

//region What the install runs through

/**
 The status a release serves for an asset it holds.
 */
export const OK_STATUS = 200;

/**
 One program's answer, as far as the install reads it.
 */
export type ProgramAnswer = {
  /**
   The exit status the program ended with.
   */
  readonly status: number;
  /**
   Its standard output, captured.
   */
  readonly stdout: string;
};

/**
 One program to run, with no shell between the step and it.
 */
export type ProgramRequest = {
  /**
   The program's name, found on `PATH`, or its path.
   */
  readonly file: string;
  /**
   The arguments, each arriving as one argument.
   */
  readonly args: readonly string[];
  /**
   The directory to run in.
   */
  readonly cwd: string;
};

/**
 Runs one program.

 Injection is how the tests reach the install without `gh`, `tar` or a network: a stand-in answers instead.
 */
export type ProgramRunner = (request: ProgramRequest,) => Promise<ProgramAnswer>;

/**
 One download's answer.
 */
export type Download = {
  /**
   The HTTP status the release served.
   */
  readonly status: number;
  /**
   The archive's bytes, or nothing when the status is not 200.
   */
  readonly bytes?: Uint8Array;
};

/**
 Fetches one address.

 Injection is how a test answers a release without a network.
 */
export type Downloader = (url: string,) => Promise<Download>;

/**
 Fetches one address with `fetch`, which is Node's own and needs no dependency installed.

 @param url - the address to fetch

 @returns the status, and the bytes when the status is 200

 @example
 ```ts
 await fetchOf('https://example.invalid/archive.tar.gz');
 ```
 */
export async function fetchOf(url: string,): Promise<Download> {
  /**
   The shared download retry policy.
   */
  const { fetchDownloadWithRetries, } = await loadDownloadRetry();
  /**
   What the server answered.
   */
  const response = await fetchDownloadWithRetries({ url, },);
  if (response.status !== OK_STATUS) return { status: response.status, };
  return {
    status: response.status,
    bytes: new Uint8Array(await response.arrayBuffer(),),
  };
}

//endregion What the install runs through
