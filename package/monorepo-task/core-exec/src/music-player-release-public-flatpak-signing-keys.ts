/**
 The signing keys the player's Flatpak repository description files name, and the keyrings GnuPG reads: the description
 files' base64 `GPGKey`, the installed remote's trusted keyring, and the fingerprints both must match.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  arrivedAtHttp200,
  downloadPublicFile,
} from './music-player-release-public-http.ts';
import {
  failureRecorder,
  type ReleaseCheckFailure,
} from './music-player-release-public-result.ts';
import { fingerprintsOfKeyFile, } from './gpg-key-fingerprints.ts';

/**
 Repository description file name.
 */
export const FLATPAKREPO_FILE = 'music-player.flatpakrepo';

/**
 Application description file name the documented install command reads.
 */
export const FLATPAKREF_FILE = 'music-player.flatpakref';

/**
 Marker returned when a published description's key cannot be read.
 */
export const PUBLISHED_KEY_UNREADABLE: unique symbol = Symbol('published Flatpak signing key unreadable',);

/**
 Signing keys the two repository description files name.
 */
export type PublishedFlatpakKeys = {
  /**
   Keys named by `music-player.flatpakrepo`, uppercased.
   */
  readonly repoKeys: readonly string[];
  /**
   Keys named by `music-player.flatpakref`, uppercased.
   */
  readonly refKeys: readonly string[];
};

/**
 Reads a `key=value` line from a Flatpak description file.

 @param text - Description file text

 @param key - Key to look for

 @returns The value without surrounding spaces, or the empty string when the line is absent

 @example
 ```ts
 const key = descriptionValue({ text, key: 'GPGKey', });
 ```
 */
export function descriptionValue(
  {
    text,
    key,
  }: {
    readonly text: string;
    readonly key: string;
  },
): string {
  /**
   Prefix a line of the key starts with.
   */
  const prefix = `${key}=`;
  /**
   The first matching line.
   */
  const line = text.split('\n',)
    .find(function hasKey(candidate: string,): boolean {
      return candidate.trim()
        .startsWith(prefix,);
    },);
  if (line === undefined) return '';
  return line.trim()
    .slice(prefix.length,);
}

/**
 Writes a description file's base64 `GPGKey` as a binary key file and lists its fingerprints.

 @param descriptionName - Description file name for error messages

 @param text - Description file text

 @param workDir - Scratch folder

 @param failures - Failure list the check collects into

 @returns Fingerprints named by the description, or {@link PUBLISHED_KEY_UNREADABLE} when none could be read

 @example
 ```ts
 const keys = await publishedKeyFingerprints({ descriptionName, text, workDir, failures });
 ```
 */
async function publishedKeyFingerprints(
  {
    descriptionName,
    text,
    workDir,
    failures,
  }: {
    readonly descriptionName: string;
    readonly text: string;
    readonly workDir: string;
    readonly failures: ReleaseCheckFailure[];
  },
): Promise<readonly string[] | typeof PUBLISHED_KEY_UNREADABLE> {
  /**
   Records failures for this check.
   */
  const recordFailure = failureRecorder(failures,);
  /**
   Base64 key line of the description.
   */
  const encoded = descriptionValue({
    text,
    key: 'GPGKey',
  },);
  if (encoded === '') {
    recordFailure(`${descriptionName} of the player's Flatpak repository has no GPGKey line, so its signing key cannot be checked.`,);
    return PUBLISHED_KEY_UNREADABLE;
  }
  /**
   Folder for the decoded key.
   */
  const keyDir = join(
    workDir,
    'flatpak-description-key',
  );
  await mkdir(
    keyDir,
    { recursive: true, },
  );
  /**
   Path of the decoded key file.
   */
  const keyFile = join(
    keyDir,
    descriptionName,
  );
  await writeFile(
    keyFile,
    Buffer.from(
      encoded.trim(),
      'base64',
    ),
  );
  /**
   Keys gpg read from the description.
   */
  const read = await fingerprintsOfKeyFile({
    keyFile,
    cwd: workDir,
  },);
  if (read.error !== '') {
    recordFailure(`${descriptionName} carries a GPGKey that gpg could not read: ${read.error}`,);
    return PUBLISHED_KEY_UNREADABLE;
  }
  /**
   Fingerprints gpg found in the description's key.
   */
  const { fingerprints } = read;
  if (fingerprints.length === 0) {
    recordFailure(`${descriptionName} carries a GPGKey that holds no public key.`,);
    return PUBLISHED_KEY_UNREADABLE;
  }
  return read.fingerprints;
}

/**
 Downloads both description files and reads the signing keys they name.

 @param baseUrl - Repository origin with no trailing slash

 @param workDir - Scratch folder

 @param failures - Failure list the check collects into

 @returns The two key lists, or {@link PUBLISHED_KEY_UNREADABLE} when a description or key could not be read

 @example
 ```ts
 const keys = await publishedFlatpakKeys({ baseUrl, workDir, failures });
 ```
 */
export async function publishedFlatpakKeys(
  {
    baseUrl,
    workDir,
    failures,
  }: {
    readonly baseUrl: string;
    readonly workDir: string;
    readonly failures: ReleaseCheckFailure[];
  },
): Promise<PublishedFlatpakKeys | typeof PUBLISHED_KEY_UNREADABLE> {
  /**
   Records failures for this check.
   */
  const recordFailure = failureRecorder(failures,);
  /**
   Description names to fetch.
   */
  const names = [
    FLATPAKREPO_FILE,
    FLATPAKREF_FILE,
  ];
  /**
   Download answers by description name.
   */
  const answers = await Promise.all(names.map(async function downloadOne(name: string,) {
    /**
     Public address of one description file.
     */
    const url = `${baseUrl}/${name}`;
    /**
     Where it is saved.
     */
    const output = join(
      workDir,
      name,
    );
    /**
     How the download ended.
     */
    const answer = await downloadPublicFile({
      url,
      output,
      cwd: workDir,
    },);
    return {
      name,
      url,
      answer,
    };
  },),);
  for (const entry of answers) {
    /**
     The download's answer.
     */
    const { answer } = entry;
    /**
     Description file name.
     */
    const { name } = entry;
    /**
     Description file URL.
     */
    const { url } = entry;
    if (!arrivedAtHttp200(answer,)) {
      recordFailure(`The Flatpak description file ${name} could not be downloaded from ${url} (curl exit ${String(answer.exitStatus,)}, HTTP ${String(answer.httpStatus,)}).`,);
      return PUBLISHED_KEY_UNREADABLE;
    }
  }
  /**
   Description texts read in order.
   */
  const texts = await Promise.all(names.map(async function readDescription(name: string,) {
    return await readFile(
      join(
        workDir,
        name,
      ),
      'utf8',
    );
  },),);
  /**
   Fingerprints named by the repository description.
   */
  const repoKeys = await publishedKeyFingerprints({
    descriptionName: FLATPAKREPO_FILE,
    text: texts[0] ?? '',
    workDir,
    failures,
  },);
  /**
   Fingerprints named by the app description the install reads.
   */
  const refKeys = await publishedKeyFingerprints({
    descriptionName: FLATPAKREF_FILE,
    text: texts[1] ?? '',
    workDir,
    failures,
  },);
  if ((repoKeys === PUBLISHED_KEY_UNREADABLE) || (refKeys === PUBLISHED_KEY_UNREADABLE)) {
    return PUBLISHED_KEY_UNREADABLE;
  }
  return {
    repoKeys,
    refKeys,
  };
}
