/**
 Fetching a Zig release archive from the community mirrors Zig's makers ask automated users to prefer, with the lock's
 SHA-256 as the judge and ziglang.org as the last resort.

 The mirror list is `https://ziglang.org/download/community-mirrors.txt` and each archive is asked for as
 `mirror/filename?source=monochromatic-repo-tools-setup` as the makers' page recommends. A mirror's answer counts only
 when its SHA-256 equals the lock's; otherwise the next mirror is tried, and the lock's own address is asked last.

 @module
 */

import {
  createHash,
  randomInt,
} from 'node:crypto';
import {
  readFile,
  rm,
} from 'node:fs/promises';
import { basename, } from 'node:path';

import { runProgram, } from './github-actions-step-support.ts';
import { loadDownloadRetry, } from './load-download-retry.ts';
import { download, } from './repo-tools-setup-release-archive.ts';

//region Names and constants

/**
 Prefix of the download addresses on Zig's own site.
 */
const ZIG_DOWNLOAD_PREFIX = 'https://ziglang.org/download/';

/**
 The makers' list of community mirrors, one HTTPS address per line.
 */
const COMMUNITY_MIRRORS_URL = `${ZIG_DOWNLOAD_PREFIX}community-mirrors.txt`;

/**
 Query parameter the makers ask automation to send, and our name in it.
 */
const SOURCE_QUERY = '?source=monochromatic-repo-tools-setup';

/**
 The curl words shared by a mirror attempt and the mirror list request.
 */
const BASE_FLAGS = [
  '--fail',
  '--silent',
  '--show-error',
  '--location',
] as const;

/**
 Seconds a server may take to accept a connection, and seconds it may then send nothing, before it is left.

 Without them `curl` waits five minutes for a connection and has no end for one that stays open and sends nothing. The
 mirrors are other people's servers taken in random order, so one that is silent would hold up a job now and then. The
 outage of ziglang.org that this module is for lasted three seconds (2026-12-25).
 */
const SILENCE_SECONDS = '10';

/**
 The `curl` words that leave a server after that silence.
 */
const LEAVE_A_SILENT_SERVER = [
  '--connect-timeout',
  SILENCE_SECONDS,
  '--speed-limit',
  '1',
  '--speed-time',
  SILENCE_SECONDS,
] as const;

//endregion Names and constants

//region Mirror list

/**
 Reads a text file and removes it afterwards.

 @param path - File to read and remove

 @returns Its whole text

 @throws The read failure, after removing the file when it existed

 @example
 ```ts
 const text = await readAndRemoveText('/work/mirrors.txt',);
 ```
 */
async function readAndRemoveText(path: string,): Promise<string> {
  try {
    /**
     The file's whole text.
     */
    const text = await readFile(
      path,
      'utf8',
    );
    await rm(
      path,
      { force: true, },
    );
    return text;
  }
  catch (error) {
    await rm(
      path,
      { force: true, },
    );
    throw error;
  }
}

/**
 Reads the makers' community mirror list, empty when the list cannot be fetched.

 @param path - File that receives the downloaded list

 @returns The mirror addresses, without blank or non-HTTPS lines

 @example
 ```ts
 const mirrors = await communityMirrors('/work/mirrors.txt',);
 ```
 */
async function communityMirrors(path: string,): Promise<readonly string[]> {
  /**
   The shared download retry policy.
   */
  const { curlDownloadRetryFlags, } = await loadDownloadRetry();
  /**
   The list request, written to a file so curl's progress never mixes with the list.
   */
  const answer = await runProgram({
    file: 'curl',
    args: [
      ...BASE_FLAGS,
      ...curlDownloadRetryFlags(),
      ...LEAVE_A_SILENT_SERVER,
      '--output',
      path,
      COMMUNITY_MIRRORS_URL,
    ],
    cwd: process.cwd(),
    discardStderr: true,
  },);
  if (answer.status !== 0) {
    await rm(
      path,
      { force: true, },
    );
    return [];
  }
  return (await readAndRemoveText(path,))
    .split('\n',)
    .map(function trimmed(line: string,) {
      return line.trim();
    },)
    .filter(function isHttpsMirror(line: string,) {
      return line.startsWith('https://',);
    },);
}

/**
 Copies the mirror list in a random order, so load spreads over the mirrors.

 @param mirrors - Addresses from the makers' list

 @returns The same addresses in a random order

 @example
 ```ts
 const order = shuffledMirrors(['https://a', 'https://b',],);
 ```
 */
function shuffledMirrors(mirrors: readonly string[],): readonly string[] {
  /**
   The list copied so the caller's array stays unchanged.
   */
  const copy = [...mirrors,];
  for (let index = copy.length - 1; index > 0; index -= 1) {
    /**
     An index at or before this one.
     */
    const swap = randomInt(index + 1,);
    /**
     The address currently at this position.
     */
    const current = copy[index];
    /**
     The address at the swap position.
     */
    const other = copy[swap];
    if ((current === undefined) || (other === undefined))
      continue;
    copy[index] = other;
    copy[swap] = current;
  }
  return copy;
}

//endregion Mirror list

//region One archive

/**
 The SHA-256 of a file's bytes, as lowercase hex digits.

 @param path - File to hash

 @returns Its SHA-256

 @example
 ```ts
 const digest = await sha256OfFile('/path/archive.tar.xz',);
 ```
 */
async function sha256OfFile(path: string,): Promise<string> {
  return createHash('sha256',)
    .update(await readFile(path,),)
    .digest('hex',);
}

/**
 Downloads one Zig release archive, trying the community mirrors before the lock's ziglang.org address.

 @param url - The lock's address

 @param output - Where the archive lands

 @param sha256 - The SHA-256 the lock records, which a mirror's answer must match

 @throws {@link StepExitError} With the failing download's status when the lock's address cannot be fetched

 @example
 ```ts
 await downloadZigArchive({ url, output, sha256, },);
 ```
 */
export async function downloadZigArchive(
  {
    url,
    output,
    sha256,
  }: {
    readonly url: string;
    readonly output: string;
    readonly sha256: string;
  },
): Promise<void> {
  if (!url.startsWith(ZIG_DOWNLOAD_PREFIX,)) {
    await download({
      url,
      output,
    },);
    return;
  }
  /**
   The shared download retry policy.
   */
  const { curlExistenceRetryFlags, } = await loadDownloadRetry();
  /**
   The archive's file name on every mirror.
   */
  const name = basename(new URL(url,).pathname,);
  /**
   The makers' mirror list, shuffled to spread load.
   */
  const mirrors = shuffledMirrors(await communityMirrors(`${output}.community-mirrors.txt`,),);
  for (const mirror of mirrors) {
    /**
     This mirror's address for the archive, without a doubled slash at its end.
     */
    let base = mirror;
    while (base.endsWith('/',))
      base = base.slice(
        0,
        -1,
      );
    /**
     The address requested from this mirror.
     */
    const address = `${base}/${name}${SOURCE_QUERY}`;
    /* oxlint-disable eslint/no-await-in-loop -- the mirrors are tried in order until one succeeds. */
    /**
     How this mirror's request ended.
     */
    const attempt = await runProgram({
      file: 'curl',
      args: [
        ...BASE_FLAGS,
        // The next mirror is the next try.
        ...curlExistenceRetryFlags({ retryCount: 0, },),
        ...LEAVE_A_SILENT_SERVER,
        '--output',
        output,
        address,
      ],
      cwd: process.cwd(),
      discardStderr: true,
    },);
    /* oxlint-enable eslint/no-await-in-loop */
    if (attempt.status !== 0)
      continue;
    // A mirror is accepted only when its bytes match the lock's SHA-256.
    // oxlint-disable-next-line eslint/no-await-in-loop -- the digest is checked before trying the next mirror.
    if ((await sha256OfFile(output,)) === sha256.toLowerCase())
      return;
  }
  await download({
    url,
    output,
  },);
}

//endregion One archive
