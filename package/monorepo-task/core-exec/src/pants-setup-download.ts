/**
 Fetching a file for `.github/actions/pants-setup` and checking it against the SHA-256 recorded for it.

 The hash is computed here and not by `sha256sum` or `shasum`: the action runs on Linux, macOS and Windows, which do not
 all carry the same one. Imports only `node:` modules and sibling files that do, because the action runs before any
 dependency is installed.

 @module
 */

import { createHash, } from 'node:crypto';
import { createReadStream, } from 'node:fs';
import { basename, } from 'node:path';

import {
  failWith,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import { download, } from './repo-tools-setup-release-archive.ts';

/**
 Downloads a file with `curl`, and names the address when it fails, which `curl` does not.

 @param url - Address to fetch

 @param output - File to write

 @throws {@link StepExitError} With curl's status when the download fails

 @example
 ```ts
 await fetchFile({ url: 'https://nodejs.org/dist/v26.15.1/SHASUMS256.txt', output, },);
 ```
 */
export async function fetchFile(
  {
    url,
    output,
  }: {
    readonly url: string;
    readonly output: string;
  },
): Promise<void> {
  try {
    await download({
      url,
      output,
    },);
  }
  catch (error) {
    sayOnStandardError(
      `::error::pants-setup: could not download ${url} (${String(error,)}). The line from curl above says why.`,
    );
    throw error;
  }
}

/**
 The SHA-256 of a file, read piece by piece so an archive is never held whole in memory.

 @param path - File to hash

 @returns Lowercase hex digest

 @example
 ```ts
 const digest = await sha256Of('/tmp/node.tar.gz',);
 ```
 */
async function sha256Of(path: string,): Promise<string> {
  /**
   The running hash.
   */
  const hash = createHash('sha256',);
  for await (const chunk of createReadStream(path,))
    hash.update(chunk as Buffer,);
  return hash.digest('hex',);
}

/**
 Ends the step unless a file has the SHA-256 recorded for it, and says which record it was checked against.

 @param path - Downloaded file

 @param expected - Recorded digest

 @param recordedBy - Where the digest is recorded, for the message

 @throws {@link StepExitError} With status 1 when the file differs

 @example
 ```ts
 await requireSha256({ path, expected, recordedBy: 'chromapm.lock.json', },);
 ```
 */
export async function requireSha256(
  {
    path,
    expected,
    recordedBy,
  }: {
    readonly path: string;
    readonly expected: string;
    readonly recordedBy: string;
  },
): Promise<void> {
  /**
   What the downloaded bytes hash to.
   */
  const actual = await sha256Of(path,);
  if (actual !== expected.toLowerCase())
    failWith({
      message: `::error::pants-setup: ${basename(path,)} has SHA-256 ${actual}, but ${recordedBy} records ${expected}. The download is damaged or is not the recorded file, so nothing from it was installed.`,
      status: 1,
    },);
  say(`pants-setup: ${basename(path,)} has the SHA-256 that ${recordedBy} records`,);
}

/**
 Finds a file's digest in a list of `<sha256>  <file name>` lines, such as the `SHASUMS256.txt` of a Node release.

 @param list - Text of the list

 @param fileName - File to find

 @returns Its digest, empty when the list does not name the file

 @example
 ```ts
 const digest = listedSha256({ list, fileName: 'node-v26.15.1-win-x64.zip', },);
 ```
 */
export function listedSha256(
  {
    list,
    fileName,
  }: {
    readonly list: string;
    readonly fileName: string;
  },
): string {
  /**
   The line that ends with the file's name.
   */
  const line = list.split('\n',)
    .find(function namesFile(candidate: string,) {
      return candidate.trimEnd()
        .endsWith(`  ${fileName}`,);
    },);
  return line === undefined ? '' : line.slice(
    0,
    line.indexOf(' ',),
  );
}
