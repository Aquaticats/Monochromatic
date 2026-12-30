/**
 The Windows pnpm archive checksum `mvm`'s Windows dev-tools recipe holds in `windows-pnpm-win32-x64.sha256.json`,
 and the daily update's writer for it.

 `chromapm.lock.json` records no Windows archive row, and pnpm publishes no checksum file beside its release archives. The
 writer keeps a checksum file that already names the locked pnpm release, and otherwise records the locked release's
 GitHub asset digest in it. A release whose digest cannot be read fails the step and leaves the file as it was.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { toolchainLockRow, } from './toolchain-lock-tool-row.ts';
import {
  isLowerHexSha256,
  type WindowsPnpmArchiveChecksum,
  type WindowsPnpmChecksumFetch,
  publishedPnpmWindowsSha256,
  WINDOWS_PNPM_CHECKSUM_PATH,
} from './windows-pnpm-release-digest.ts';

//region Names and shapes

/**
 Repository-relative path of `chromapm.lock.json`, whose `pnpm` row names the release.
 */
const LOCK_PATH = 'chromapm.lock.json';

/**
 Sentinel for a checksum file that does not exist yet.
 */
const NO_CHECKSUM_FILE = Symbol('no Windows pnpm checksum file');

/**
 What one write left: whether the file changed, and what it records now.
 */
export type WindowsPnpmChecksumWrite = {
  /**
   `wrote` when the file changed, `unchanged` when it already recorded the locked release's checksum.
   */
  readonly outcome: 'wrote' | 'unchanged';
  /**
   The release and checksum the file records now.
   */
  readonly checksum: WindowsPnpmArchiveChecksum;
};

//endregion Names and shapes

//region Reading the lock

/**
 Whether a value is an object whose fields can be read by name.

 @param value - the value to check

 @returns true when the value is a non-null object

 @example
 ```ts
 isRecord({ version: '1.0.0', }); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Reads the pnpm release the repository's lock records.

 @param lockText - the whole text of `chromapm.lock.json`

 @returns the release word, such as `12.31.0`

 @throws {@link Error} When the lock holds no pnpm row or records no version

 @example
 ```ts
 const release = pnpmReleaseFromLock(lockText);
 ```
 */
export function pnpmReleaseFromLock(lockText: string,): string {
  /**
   The lock's pnpm row.
   */
  const row = toolchainLockRow({
    lockText,
    tool: 'pnpm',
    absent: `${LOCK_PATH} holds no tools.pnpm row, so nothing names the pnpm release whose Windows archive checksum `
      + `${WINDOWS_PNPM_CHECKSUM_PATH} records`,
  },);
  /**
   The version the row records.
   */
  const { version, } = row;
  if (((typeof version) !== 'string') || (version === '')) {
    throw new Error(
      `${LOCK_PATH}'s tools.pnpm row holds no version, so nothing names the pnpm release whose Windows archive `
        + `checksum ${WINDOWS_PNPM_CHECKSUM_PATH} records`,
    );
  }
  return version;
}

//endregion Reading the lock

//region Reading and writing the checksum file

/**
 Parses one checksum file's text as JSON.

 @param text - the checksum file text

 @param path - path named in the refusal

 @returns the parsed value, whose shape the caller checks

 @throws {@link Error} When the text is not JSON
 */
function parsedChecksumFileOf({
  text,
  path,
}: {
  readonly text: string;
  readonly path: string;
},): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error: unknown) {
    throw new Error(
      `${path} is not JSON: ${String(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Parses one checksum file's text.

 @param text - the file's whole text

 @param path - path named in the refusal

 @returns the recorded release and checksum

 @throws {@link Error} When the text is not a JSON object with a release word and a SHA-256 digest

 @example
 ```ts
 const checksum = windowsPnpmChecksumFromText(text, WINDOWS_PNPM_CHECKSUM_PATH);
 ```
 */
export function windowsPnpmChecksumFromText({
  text,
  path = WINDOWS_PNPM_CHECKSUM_PATH,
}: {
  readonly text: string;
  readonly path?: string;
},): WindowsPnpmArchiveChecksum {
  /**
   The parsed file.
   */
  const parsed = parsedChecksumFileOf({
    text,
    path,
  },);
  if (!isRecord(parsed,)) {
    throw new Error(
      `${path} holds no checksum object; run the daily update's Windows pnpm checksum step to write it`,
    );
  }
  /**
   The release word the file records.
   */
  const { release, } = parsed;
  /**
   The checksum the file records.
   */
  const { sha256, } = parsed;
  if (((typeof release) !== 'string') || (release === '')) {
    throw new Error(
      `${path} holds no release word; run the daily update's Windows pnpm checksum step to write it`,
    );
  }
  if (((typeof sha256) !== 'string') || (!isLowerHexSha256(sha256,))) {
    throw new Error(
      `${path} holds no lowercase SHA-256 digest; run the daily update's Windows pnpm checksum step to write it`,
    );
  }
  return {
    release,
    sha256,
  };
}

/**
 Renders the checksum file's text.

 @param checksum - the release and SHA-256 to record

 @returns the file text with one trailing newline

 @example
 ```ts
 const text = windowsPnpmChecksumFileText({ release: '12.31.0', sha256, });
 ```
 */
export function windowsPnpmChecksumFileText(checksum: WindowsPnpmArchiveChecksum,): string {
  /**
   The checksum object shown as indented JSON.
   */
  const json = JSON.stringify(
    checksum,
    undefined,
    2,
  );
  return `${json}\n`;
}

/**
 Reads the checksum file's text, or returns the sentinel when there is no file.

 @param path - absolute path of the checksum file

 @param repository - repository root named in the refusal

 @returns the file text or `NO_CHECKSUM_FILE`

 @throws {@link Error} When the file exists but cannot be read
 */
async function checksumFileTextOrAbsent({
  path,
  repository,
}: {
  readonly path: string;
  readonly repository: string;
},): Promise<string | typeof NO_CHECKSUM_FILE> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error: unknown) {
    if (isRecord(error,) && (error.code === 'ENOENT')) return NO_CHECKSUM_FILE;
    throw new Error(
      `${WINDOWS_PNPM_CHECKSUM_PATH} could not be read under ${repository}: ${String(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Reads the recorded checksum when it names the wanted release, and otherwise asks GitHub for it and writes it.

 When the file already records the locked release, no request is made and the file is left byte for byte.

 @param repository - repository root the lock and checksum file are joined onto

 @param fetchImpl - fetch implementation, defaulting to Node's own `fetch`

 @param timeoutMs - longest the GitHub request may take

 @returns whether the file changed and what it records now

 @throws {@link Error} When the lock names no pnpm version, or the release's digest cannot be read; the file is left as
 it was

 @example
 ```ts
 const result = await writeWindowsPnpmChecksumFromLock({ repository: '/repo', });
 ```
 */
export async function writeWindowsPnpmChecksumFromLock({
  repository,
  fetchImpl,
  timeoutMs,
}: {
  readonly repository: string;
  readonly fetchImpl?: WindowsPnpmChecksumFetch;
  readonly timeoutMs?: number;
},): Promise<WindowsPnpmChecksumWrite> {
  /**
   The lock's whole text.
   */
  const lockText = await readFile(
    join(
      repository,
      LOCK_PATH,
    ),
    'utf8',
  );
  /**
   The pnpm release the lock names.
   */
  const release = pnpmReleaseFromLock(lockText,);
  /**
   Absolute path of the checksum file.
   */
  const path = join(
    repository,
    WINDOWS_PNPM_CHECKSUM_PATH,
  );
  /**
   The file's text before this run, or the absent sentinel when there is no file.
   */
  const before = await checksumFileTextOrAbsent({
    path,
    repository,
  },);
  if (before !== NO_CHECKSUM_FILE) {
    /**
     The checksum the file records.
     */
    const recorded = windowsPnpmChecksumFromText({
      text: before,
      path: WINDOWS_PNPM_CHECKSUM_PATH,
    },);
    if (recorded.release === release) {
      return {
        outcome: 'unchanged',
        checksum: recorded,
      };
    }
  }
  /**
   The locked release's archive digest, fetched from GitHub.
   */
  const sha256 = await publishedPnpmWindowsSha256({
    release,
    ...(fetchImpl === undefined ? {} : { fetchImpl, }),
    ...(timeoutMs === undefined ? {} : { timeoutMs, }),
  },);
  /**
   The checksum the file records after this run.
   */
  const checksum: WindowsPnpmArchiveChecksum = {
    release,
    sha256,
  };
  /**
   The file's text after this run.
   */
  const text = windowsPnpmChecksumFileText(checksum,);
  if (text === before) {
    return {
      outcome: 'unchanged',
      checksum,
    };
  }
  await writeFile(
    path,
    text,
    'utf8',
  );
  return {
    outcome: 'wrote',
    checksum,
  };
}

//endregion Reading and writing the checksum file
