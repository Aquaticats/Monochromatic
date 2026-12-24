/**
 Fetching a file for `.github/actions/pants-setup`: which archive `chromapm.lock.json` records for a tool, and checking
 what arrived against the SHA-256 recorded for it, before anything is unpacked.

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
  readJsonFile,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import {
  LOCK_PATH,
  lockText,
} from './pants-setup-values.ts';
import { download, } from './repo-tools-setup-release-archive.ts';

//region What to download

/**
 Where one archive is, and the digest it must have.
 */
export type ArchiveSource = {
  /**
   Address of the archive.
   */
  readonly url: string;
  /**
   SHA-256 it must have.
   */
  readonly sha256: string;
  /**
   Where that digest is recorded.
   */
  readonly recordedBy: string;
};

/**
 The archive the lock records for a tool on one platform, when the version asked for is the pinned one.

 @param tool - Name of the tool's row in the lock

 @param version - Version to install

 @param lockPlatform - The platform's id in the lock, absent where the lock records no archive at all

 @returns The one source, or none when the lock cannot answer: another version than the pinned one, or no platform id

 @throws {@link StepExitError} With status 1 when the pinned version has no address or SHA-256 for the platform

 @example
 ```ts
 const [source,] = await lockedArchives({ tool: 'node', version: '26.15.1', lockPlatform: 'linux-x64', },);
 ```
 */
export async function lockedArchives(
  {
    tool,
    version,
    lockPlatform,
  }: {
    readonly tool: string;
    readonly version: string;
    readonly lockPlatform?: string | undefined;
  },
): Promise<readonly ArchiveSource[]> {
  if (lockPlatform === undefined)
    return [];
  /**
   The lock.
   */
  const lock = await readJsonFile(LOCK_PATH,);
  if (version !== lockText({
    lock,
    keys: [
      'tools',
      tool,
      'version',
    ],
  },))
    return [];
  /**
   Keys that lead to this platform's archive row.
   */
  const row = [
    'tools',
    tool,
    'artifacts',
    lockPlatform,
  ];
  /**
   Address the lock records.
   */
  const url = lockText({
    lock,
    keys: [
      ...row,
      'url',
    ],
  },);
  /**
   Digest the lock records.
   */
  const sha256 = lockText({
    lock,
    keys: [
      ...row,
      'sha256',
    ],
  },);
  if ((url === '') || (sha256 === ''))
    failWith({
      message: `::error::pants-setup: ${LOCK_PATH} has no ${tool} url and sha256 for ${lockPlatform}; run 'chromapm update'.`,
      status: 1,
    },);
  return [
    {
      url,
      sha256,
      recordedBy: LOCK_PATH,
    },
  ];
}

//endregion What to download

//region Fetching and checking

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

//endregion Fetching and checking
