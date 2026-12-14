/**
 The Rust toolchain a `chromapm.lock.json` records, for container builds that install Rust themselves.

 Rationale: the Containerfiles of `package/terminal/app`, `package/nested-wayland-session/cli`,
 `package/music-player/desktop-app` and `package/forbidden-strings/core` once carried a hand-kept copy of the lock's
 nightly that went stale; they now take it as a build argument from their callers, and this module is where callers read it.

 The lock is read under every name of `LOCK_FILE_NAMES`: `chromapm.lock.json`, the name the renamed tool writes, and
 `toolchain.lock.json`, the name an install older than the rename left.
 */

import { dirname, } from 'node:path';

import {
  LOCK_FILE_NAMES,
  NO_LOCK_IN_DIRECTORY,
  readLockIn,
} from './reading-the-lock-file.ts';

/**
 Name of the build argument the Containerfiles declare for the Rust toolchain.
 */
export const RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME = 'RUST_TOOLCHAIN';

/**
 Thrown when no lock file is found above a directory or the lock carries no Rust toolchain.
 */
export class LockedRustToolchainError extends Error {
  /**
   Builds the error.

   @param message - what was missing and where it was looked for
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'LockedRustToolchainError';
  }
}

/**
 Parses the lock's text.

 @param lockFileName - name of the file the text was read from, named in a refusal

 @param lockText - contents of the lock

 @returns the parsed document, whose shape is not yet checked

 @throws LockedRustToolchainError when the text is not JSON
 */
function parseLock({
  lockFileName,
  lockText,
}: {
  readonly lockFileName: string;
  readonly lockText: string;
},): unknown {
  try {
    return JSON.parse(lockText,);
  }
  catch (error) {
    throw new LockedRustToolchainError(`${lockFileName} is not JSON: ${String(error,)}`,);
  }
}

/**
 Reads one property of a value that may not be an object.

 @param value - any parsed JSON value

 @param key - property name to read

 @returns the property, or `undefined` when the value is not an object
 */
function childOf({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string;
},): unknown {
  return (((typeof value) === 'object') && (value !== null)) ? Reflect.get(
    value,
    key,
  ) : undefined;
}

/**
 Reads the Rust toolchain name out of a lock's text, naming the file it came from in a refusal.

 @param lockFileName - name of the file the text was read from, named in a refusal

 @param lockText - contents of the lock

 @returns the dated toolchain name, for example `nightly-2026-11-07`

 @throws LockedRustToolchainError when the text is not JSON or `tools.rust.version` is not a non-empty string
 */
function lockedRustToolchainTextIn({
  lockFileName,
  lockText,
}: {
  readonly lockFileName: string;
  readonly lockText: string;
},): string {
  /**
   The `tools.rust.version` value of the parsed lock, `undefined` along any missing step.
   */
  const version: unknown = childOf({
    value: childOf({
      value: childOf({
        value: parseLock({
          lockFileName,
          lockText,
        },),
        key: 'tools',
      },),
      key: 'rust',
    },),
    key: 'version',
  },);
  if (((typeof version) !== 'string') || (version === '')) {
    throw new LockedRustToolchainError(`${lockFileName} has no tools.rust.version string`,);
  }
  return version;
}

/**
 Reads the Rust toolchain name out of the lock's text.

 A refusal names `chromapm.lock.json`, the file the renamed tool writes, because text alone does not say which name it
 was read under; {@link readLockedRustToolchain} names the file it opened instead.

 @param lockText - contents of the lock

 @returns the dated toolchain name, for example `nightly-2026-11-07`

 @throws LockedRustToolchainError when the text is not JSON or `tools.rust.version` is not a non-empty string

 @example
 ```ts
 lockedRustToolchainFromText('{"tools":{"rust":{"version":"nightly-2026-11-07"}}}',);
 // 'nightly-2026-11-07'
 ```
 */
export function lockedRustToolchainFromText(lockText: string,): string {
  return lockedRustToolchainTextIn({
    lockFileName: LOCK_FILE_NAMES[0],
    lockText,
  },);
}

/**
 Reads the locked Rust toolchain from the nearest lock at or above a directory.

 @param directory - directory being tried

 @param startDirectory - directory the search began in, named in the error when nothing is found

 @returns the dated toolchain name

 @throws LockedRustToolchainError when no ancestor holds a lock or the lock has no Rust toolchain
 */
async function readFromNearestLock({
  directory,
  startDirectory,
}: {
  readonly directory: string;
  readonly startDirectory: string;
},): Promise<string> {
  /**
   The lock in this directory, {@link NO_LOCK_IN_DIRECTORY} when the directory holds neither of its names.
   */
  const lock = await readLockIn(directory,);
  if (lock !== NO_LOCK_IN_DIRECTORY) {
    return lockedRustToolchainTextIn(lock,);
  }

  /**
   Next directory up, equal to this one at the filesystem root.
   */
  const parent = dirname(directory,);
  if (parent === directory) {
    throw new LockedRustToolchainError(
      `no ${LOCK_FILE_NAMES.join(' or ',)} in ${startDirectory} or any directory above it`,
    );
  }
  return readFromNearestLock({
    directory: parent,
    startDirectory,
  },);
}

/**
 Reads the locked Rust toolchain from the nearest lock above a directory.

 @param startDirectory - directory to start from, usually the caller's working directory

 @returns the dated toolchain name

 @throws LockedRustToolchainError when no ancestor holds a lock or the lock has no Rust toolchain

 @example
 ```ts
 await readLockedRustToolchain(process.cwd(),);
 // 'nightly-2026-11-07'
 ```
 */
export function readLockedRustToolchain(startDirectory: string,): Promise<string> {
  return readFromNearestLock({
    directory: startDirectory,
    startDirectory,
  },);
}
