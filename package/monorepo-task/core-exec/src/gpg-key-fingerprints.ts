/**
 Reads the primary key fingerprints of a binary or armored GnuPG public key file, with `gpg --with-colons --show-keys`.

 Shared by the Rust tests prepare-runner steps that trust an APT repository key and by the player's published-release
 checks, so it names no player file and imports only `node:` modules and sibling files that do.

 @module
 */

import { runProgram, } from './github-actions-step-support.ts';
import { shortErrorText, } from './short-error-text.ts';

//region Fingerprints from GnuPG colon output

/**
 Column of the fingerprint in a GnuPG colon record.
 */
const FINGERPRINT_COLUMN = 9;

/**
 Extracts primary key fingerprints from `gpg --with-colons --show-keys` output.

 @param text - GnuPG colon listing

 @returns Fingerprints in listing order, uppercased

 @example
 ```ts
 const fingerprints = primaryFingerprintsFromGpg(listing);
 ```
 */
export function primaryFingerprintsFromGpg(text: string,): readonly string[] {
  /**
   Listing lines.
   */
  const lines = text.split('\n',);
  /**
   Fingerprints found so far.
   */
  const fingerprints: string[] = [];
  for (const [index, line,] of lines.entries()) {
    if (!line.startsWith('fpr:',)) continue;
    /**
     Record directly before the fingerprint; only a primary key's fingerprint counts.
     */
    const previous = lines[index - 1] ?? '';
    if (!previous.startsWith('pub:',)) continue;
    /**
     Fingerprint field of the colon record.
     */
    const fingerprint = line.split(':',)[FINGERPRINT_COLUMN] ?? '';
    if (fingerprint !== '') fingerprints.push(fingerprint.toUpperCase(),);
  }
  return fingerprints;
}

//endregion Fingerprints from GnuPG colon output

//region Fingerprints of a key file

/**
 The primary key fingerprints a GnuPG-readable key file holds.

 @param keyFile - Binary or armored public key file

 @param cwd - Directory gpg runs in

 @returns Fingerprints, uppercased, and an empty error when gpg succeeded

 @example
 ```ts
 const read = await fingerprintsOfKeyFile({ keyFile, cwd });
 ```
 */
export async function fingerprintsOfKeyFile(
  {
    keyFile,
    cwd,
  }: {
    readonly keyFile: string;
    readonly cwd: string;
  },
): Promise<{
  readonly fingerprints: readonly string[];
  readonly error: string;
}> {
  /**
   What gpg left.
   */
  const run = await runProgram({
    file: 'gpg',
    args: [
      '--batch',
      '--with-colons',
      '--show-keys',
      keyFile,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd,
  },);
  if (run.status !== 0) {
    return {
      fingerprints: [],
      error: `gpg exited ${String(run.status,)}: ${shortErrorText(run.stderr || run.stdout,)}`,
    };
  }
  return {
    fingerprints: primaryFingerprintsFromGpg(run.stdout,),
    error: '',
  };
}

//endregion Fingerprints of a key file
