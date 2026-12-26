/**
 Comparing a public release's downloaded files with its `SHA256SUMS`, naming every file whose digest differs and every
 entry that does not match the published set.

 @module
 */

import {
  createHash,
} from 'node:crypto';
import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  pathFacts,
} from './github-actions-step-support.ts';
import {
  failureRecorder,
  type ReleaseCheckFailure,
} from './music-player-release-public-result.ts';
import {
  CHECKSUMS_RELEASE_FILE,
} from './music-player-release-platforms.ts';

/**
 Length of a SHA-256 digest in hexadecimal characters.
 */
const SHA256_HEX_LENGTH = 64;

/**
 Characters a lowercase hexadecimal digest uses.
 */
const LOWER_HEX_DIGITS = '0123456789abcdef';

/**
 Whether text consists only of lowercase hexadecimal digits.

 @param text - Text to check

 @returns true for one or more lowercase hex digits

 @example
 ```ts
 isLowerHex('0a'.repeat(32),); // true
 ```
 */
function isLowerHex(text: string,): boolean {
  for (const character of text) {
    if (!LOWER_HEX_DIGITS.includes(character,)) return false;
  }
  return true;
}

/**
 Parses one line of a `SHA256SUMS` file.

 @param line - One line without its line break

 @returns The digest and name, or the problem

 @example
 ```ts
 const parsed = parseChecksumLine('a'.repeat(64) + '  music-player-0.2.0-linux-x64.tar.gz');
 ```
 */
export function parseChecksumLine(line: string,): {
  /**
   Digest recorded on the line, lowercase hexadecimal.
   */
  readonly digest?: string;
  /**
   File name recorded on the line.
   */
  readonly name?: string;
  /**
   Why the line is not a checksum line, when it is not.
   */
  readonly problem?: string;
} {
  /**
   Where the two spaces separate digest and name.
   */
  const separator = line.indexOf('  ',);
  if (separator === (-1)) return { problem: 'is not "<sha256>  <file name>"', };
  /**
   Digest part of the line.
   */
  const digest = line.slice(
    0,
    separator,
  );
  /**
   File name part of the line.
   */
  const name = line.slice(separator + 2,);
  if ((digest.length !== SHA256_HEX_LENGTH) || (!isLowerHex(digest,))) {
    return { problem: `has a digest that is not ${String(SHA256_HEX_LENGTH,)} lowercase hex characters`, };
  }
  if (name === '') return { problem: 'has no file name', };
  return {
    digest,
    name,
  };
}

/**
 The SHA-256 of one file as lowercase hex.

 @param path - File to hash

 @returns Its digest

 @example
 ```ts
 const digest = await sha256File('assets/a');
 ```
 */
export async function sha256File(path: string,): Promise<string> {
  return createHash('sha256',)
    .update(await readFile(path,),)
    .digest('hex',);
}

/**
 Compares the downloaded release files with `SHA256SUMS`, naming every file whose digest differs and every entry that
 does not match the published set.

 @param downloads - Folder holding the downloaded release files

 @param published - File names the release page lists, `SHA256SUMS` included

 @param failures - Failure list the check collects into

 @example
 ```ts
 await compareDownloadedFiles({ downloads, published, failures });
 ```
 */
export async function compareDownloadedFiles(
  {
    downloads,
    published,
    failures,
  }: {
    readonly downloads: string;
    readonly published: readonly string[];
    readonly failures: ReleaseCheckFailure[];
  },
): Promise<void> {
  /**
   Records failures for this check.
   */
  const recordFailure = failureRecorder(failures,);
  /**
   Path of `SHA256SUMS`.
   */
  const sumsPath = join(
    downloads,
    CHECKSUMS_RELEASE_FILE,
  );
  if (!(await pathFacts(sumsPath,)).isFile) {
    recordFailure(`${CHECKSUMS_RELEASE_FILE} was not downloaded, so the release files could not be compared with their recorded SHA-256.`,);
    return;
  }
  /**
   Lines of `SHA256SUMS`.
   */
  const lines = (await readFile(
    sumsPath,
    'utf8',
  )).split('\n',)
    .filter(function notEmpty(line: string,): boolean {
      return line !== '';
    },);
  /**
   Recorded digests by file name.
   */
  const recorded = new Map<string, string>();
  for (const [index, line,] of lines.entries()) {
    /**
     What one line holds.
     */
    const parsed = parseChecksumLine(line,);
    /**
     File name parsed from the line.
     */
    const parsedName = parsed.name ?? '';
    if (parsed.problem !== undefined) {
      recordFailure(`${CHECKSUMS_RELEASE_FILE} line ${String(index + 1,)} ${parsed.problem}: "${line}".`,);
      continue;
    }
    if (recorded.has(parsedName,)) {
      recordFailure(`${CHECKSUMS_RELEASE_FILE} lists ${parsedName} more than once.`,);
      continue;
    }
    recorded.set(
      parsedName,
      parsed.digest ?? '',
    );
  }
  for (const name of published) {
    if (name === CHECKSUMS_RELEASE_FILE) continue;
    /**
     Digest recorded for this file.
     */
    const digest = recorded.get(name,);
    if (digest === undefined) {
      recordFailure(`${CHECKSUMS_RELEASE_FILE} does not list ${name}, though the release publishes it.`,);
      continue;
    }
    /**
     Path of the downloaded file.
     */
    const file = join(
      downloads,
      name,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- each file is checked one at a time so its failure names it in order.
    if (!(await pathFacts(file,)).isFile) {
      recordFailure(`${name} was not downloaded, so its SHA-256 could not be compared with ${CHECKSUMS_RELEASE_FILE}.`,);
      continue;
    }
    /**
     Digest of the downloaded bytes.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- hashing one file at a time keeps memory bounded to one file.
    const actual = await sha256File(file,);
    if (actual !== digest) {
      recordFailure(`The file ${name} does not match ${CHECKSUMS_RELEASE_FILE}: the downloaded bytes hash to ${actual}, and ${CHECKSUMS_RELEASE_FILE} records ${digest}.`,);
    }
  }
  for (const name of recorded.keys()) {
    if (!published.includes(name,)) {
      recordFailure(`${CHECKSUMS_RELEASE_FILE} lists ${name}, which the release page does not list.`,);
    }
  }
}
