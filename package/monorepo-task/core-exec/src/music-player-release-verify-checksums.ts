/**
 The "Verify every attachment byte against the checksums from this run" step of the `release` job of
 `.github/workflows/music-player-release.yml`: hashes the downloaded release files with `sha256sum`, in byte order of their
 names, and compares the output byte for byte with the `SHA256SUMS` the `checksums` job wrote.

 `sha256sum` does the hashing rather than the program that wrote the file, so the two readings are independent.

 Imports only `node:` modules and sibling files that do, because the workflow runs it before any dependency is
 installed.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  annotationDataOf,
  failWith,
  runProgram,
  StepExitError,
} from './github-actions-step-support.ts';
import { CHECKSUMS_RELEASE_FILE, } from './music-player-release-platforms.ts';

/**
 The first line of the checksums file that differs from what `sha256sum` printed, to name in the complaint.

 @param actual - What `sha256sum` printed

 @param recorded - Text of the checksums file

 @returns The first differing pair of lines, described

 @example
 ```ts
 const where = firstDifference({ actual: 'a  x\n', recorded: 'b  x\n', },);
 ```
 */
export function firstDifference(
  {
    actual,
    recorded,
  }: {
    readonly actual: string;
    readonly recorded: string;
  },
): string {
  /**
   Lines the files have now.
   */
  const actualLines = actual.split('\n',);
  /**
   Lines the checksums file recorded.
   */
  const recordedLines = recorded.split('\n',);
  /**
   Where the two first differ.
   */
  const at = Array.from(
    { length: Math.max(
      actualLines.length,
      recordedLines.length,
    ), },
    function indexOf(
      _unused: unknown,
      index: number,
    ): number {
      return index;
    },
  )
    .find(function differs(index: number,): boolean {
      return actualLines[index] !== recordedLines[index];
    },);
  if (at === undefined)
    return 'the two are the same';
  return `line ${String(at + 1,)} is "${actualLines[at] ?? ''}" for the files and "${recordedLines[at] ?? ''}" in ${CHECKSUMS_RELEASE_FILE}`;
}

/**
 Runs the whole step.

 @throws {@link StepExitError} With status 1 when no release file is there or the checksums differ, or with
 `sha256sum`'s status when a file cannot be hashed

 Every file of the folder but the checksums file itself is hashed, whatever its name: the Flatpak's carries no
 `music-player-` start.

 @example
 ```ts
 await verifyReleaseChecksums();
 ```
 */
export async function verifyReleaseChecksums(): Promise<void> {
  /**
   Folder the release files were downloaded into.
   */
  const assets = process.env
    .ASSETS
    ?? 'assets';
  /**
   The release files, in byte order of their names, the order the checksums file lists them in.
   */
  const names = (await readdir(assets,))
    .filter(function isReleaseFile(name: string,): boolean {
      return name !== CHECKSUMS_RELEASE_FILE;
    },)
    .toSorted();
  if (names.length === 0) {
    failWith({
      message: `::error::${assets} holds no release file, so there is nothing to compare with ${CHECKSUMS_RELEASE_FILE}.`,
      status: 1,
    },);
  }
  /**
   What `sha256sum` printed for the files.
   */
  const hashed = await runProgram({
    file: 'sha256sum',
    args: [
      '--',
      ...names,
    ],
    captureStdout: true,
    cwd: assets,
  },);
  if (hashed.status !== 0)
    throw new StepExitError(hashed.status,);
  /**
   What the `checksums` job recorded.
   */
  const recorded = await readFile(
    join(
      assets,
      CHECKSUMS_RELEASE_FILE,
    ),
    'utf8',
  );
  if (hashed.stdout !== recorded) {
    failWith({
      message: `::error::The release files do not match ${CHECKSUMS_RELEASE_FILE}: ${annotationDataOf({ text: firstDifference({
        actual: hashed.stdout,
        recorded,
      },), },)}. Nothing is released.`,
      status: 1,
    },);
  }
}
