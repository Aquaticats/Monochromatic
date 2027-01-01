/**
 The test runner of the gate image: a prebuilt, statically linked `cargo-nextest`, read from the repository lock's
 `tools.cargo:cargo-nextest` row for `linux-x64-musl`.

 The image has no network, and a binary built on the host links the host's newer C library, so the runner is the
 project's own musl release asset. The host downloads it once, verifies the lock's checksum before anything is
 extracted, and copies the executable into the build context.

 The gate and end-to-end images of the Git wrapper no longer use it: they install `cargo-nextest` from pacman (owner
 decision, 2026-11-04, `doc/planning/git-policy-cli-cachyos-test-containers.md`). It stays for the images of
 `package/git-policy/cli.fuzz` and `package/linter/monochromatic-lint(.fuzz)`, which take their base from the CachyOS
 image the resolver names and install no Rust toolchain of their own: the compiler is mounted read-only when the
 targets are built.
 */
import { createHash, } from 'node:crypto';
import {
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

import { fetchDownloadWithRetries, } from '@monochromatic-dev/download-retry-core/ts';
import {
  LockedToolBuildArgumentsError,
  lockedToolArchiveFromText,
} from '@monochromatic-dev/test-harness-core-matrix/ts/locked-tool-build-arguments.ts';
import {
  LOCK_FILE_NAME,
  NO_LOCK_IN_DIRECTORY,
  readLockIn,
} from '@monochromatic-dev/test-harness-core-matrix/ts/reading-the-lock-file.ts';

import {
  NativeVerificationError,
  runCommand,
} from './native-verification-process.ts';

/**
 Lock row of the cargo-nextest release in `chromapm.lock.json`.
 */
const NEXTEST_LOCK_ROW = 'cargo:cargo-nextest';

/**
 Lock platform of the statically linked x86-64 musl runner the images carry.
 */
const NEXTEST_LOCK_PLATFORM = 'linux-x64-musl';

/**
 Command that records the current releases in `chromapm.lock.json`.
 */
const LOCK_UPDATE_COMMAND = 'pants --no-pantsd run //:chromapm.update';

/**
 The cargo-nextest release, archive address and SHA-256 one lock records.

 @example
 ```ts
 const release: NextestRelease = { version: '9.8.7', url: 'https://example.invalid/archive.tar.gz', sha256: 'abc', };
 ```
 */
export type NextestRelease = {
  /**
   Release version the lock records.
   */
  readonly version: string;
  /**
   Archive download address the lock records.
   */
  readonly url: string;
  /**
   Lowercase hexadecimal SHA-256 the lock records.
   */
  readonly sha256: string;
};

/**
 File name of the executable in the build context and in the image.
 */
const contextFileName = 'cargo-nextest';

/**
 Containerfile lines that install the runner on `PATH`, where `cargo nextest` resolves it.

 The line checks the runner itself rather than `cargo nextest --version`: the images these lines go into carry no Rust
 toolchain of their own, and the `cargo` that runs the controls is the host's mounted toolchain.

 @returns lines to place after the base image is chosen, then check that the runner starts

 @example
 ```ts
 const lines = nextestCopyLines();
 ```
 */
export function nextestCopyLines(): string[] {
  return [
    `COPY ${contextFileName} /usr/local/bin/cargo-nextest`,
    'RUN ["cargo-nextest", "--version"]',
  ];
}

/**
 Reads the cargo-nextest release from a directory's lock file, when that directory holds one.

 @param directory - directory whose `chromapm.lock.json` is read

 @returns the lock text, or {@link NO_LOCK_IN_DIRECTORY} when the directory has no lock

 @throws NativeVerificationError when a present lock file cannot be read
 */
async function readLockTextIn(directory: string,): Promise<string | typeof NO_LOCK_IN_DIRECTORY> {
  /**
   Path of the lock file checked in this directory.
   */
  const lockPath = join(
    directory,
    LOCK_FILE_NAME,
  );
  try {
    return await readLockIn(directory,);
  }
  catch (error) {
    throw new NativeVerificationError(`${lockPath}: ${String(error,)}`,);
  }
}

/**
 Finds the nearest `chromapm.lock.json` at or above a directory.

 @param directory - directory whose lock file is checked

 @param start - directory the search began in, named in the error when no ancestor holds a lock

 @returns the lock text and the path of the lock file found

 @throws NativeVerificationError when no ancestor holds a lock or a present lock file cannot be read
 */
async function nearestLockTextAbove({
  directory,
  start,
}: {
  readonly directory: string;
  readonly start: string;
},): Promise<{
  readonly lockText: string;
  readonly lockPath: string;
}> {
  /**
   Path of the lock file checked in this directory.
   */
  const lockPath = join(
    directory,
    LOCK_FILE_NAME,
  );
  /**
   Lock text or the sentinel for a directory without a lock file.
   */
  const lockText = await readLockTextIn(directory,);
  if (lockText !== NO_LOCK_IN_DIRECTORY) {
    return {
      lockText,
      lockPath,
    };
  }
  /**
   Next directory up, equal to this one at the filesystem root.
   */
  const parent = dirname(directory,);
  if (parent === directory) {
    throw new NativeVerificationError(
      `no ${LOCK_FILE_NAME} in ${start} or any directory above it, so the images cannot read the locked cargo-nextest; run from inside the repository that holds the lock`,
    );
  }
  return await nearestLockTextAbove({
    directory: parent,
    start,
  },);
}

/**
 Reads the cargo-nextest release, address and SHA-256 from the nearest `chromapm.lock.json` at or above a working directory.

 @param workingDirectory - directory to start from, the process working directory by default

 @returns the locked release, archive address and checksum

 @throws NativeVerificationError when no ancestor holds a lock or the lock lacks the complete row

 @example
 ```ts
 const release = await nextestReleaseForWorkingDirectory({ workingDirectory: process.cwd(), });
 ```
 */
export async function nextestReleaseForWorkingDirectory({
  workingDirectory = process.cwd(),
}: {
  readonly workingDirectory?: string;
} = {},): Promise<NextestRelease> {
  /**
   Absolute spelling of the working directory the search starts from.
   */
  const start = resolve(workingDirectory,);
  /**
   The nearest lock file and its text.
   */
  const {
    lockText,
    lockPath,
  } = await nearestLockTextAbove({
    directory: start,
    start,
  },);
  /**
   Sentence a lock without the complete cargo-nextest musl row refuses with.
   */
  const absent = `${lockPath} names no complete tools.${NEXTEST_LOCK_ROW} row with a ${NEXTEST_LOCK_PLATFORM} url and sha256; run \`${LOCK_UPDATE_COMMAND}\` to record the cargo-nextest release and commit the lock`;
  try {
    return lockedToolArchiveFromText({
      lockText,
      tool: 'cargo-nextest',
      platform: NEXTEST_LOCK_PLATFORM,
      absent,
    },);
  }
  catch (error) {
    if (!(error instanceof LockedToolBuildArgumentsError)) throw error;
    throw new NativeVerificationError(error.message,);
  }
}

/**
 Download the locked release asset once into `target/` below the working directory, verify its checksum, and place the
 executable in the build context.

 @param context - build context directory receiving the executable

 @param workingDirectory - directory whose nearest lock names the release and below which `target/` holds the cache

 @throws NativeVerificationError when the lock lacks the complete row, the download fails or its checksum differs from the locked one

 @example
 ```ts
 await copyNextest({ context });
 ```
 */
export async function copyNextest({
  context,
  workingDirectory = process.cwd(),
}: {
  readonly context: string;
  readonly workingDirectory?: string;
},): Promise<void> {
  /**
   Release the lock above the working directory names.
   */
  const release = await nextestReleaseForWorkingDirectory({ workingDirectory, },);
  /**
   Download cache below the working directory's `target/`, which Cargo's clean leaves alone and Git ignores.
   */
  const cache = resolve(
    workingDirectory,
    'target/verification',
    'nextest-cache',
  );
  await mkdir(
    cache,
    { recursive: true },
  );
  /**
   File name of the cached archive.
   */
  const archiveName = `cargo-nextest-${release.version}-musl.tar.gz`;
  /**
   Path of the cached archive.
   */
  const archive = join(
    cache,
    archiveName,
  );
  // No cached copy yet when the name is absent; the download below fills it. Any read failure of a present copy is real.
  /**
   Content of the cached archive, or nothing when no copy exists yet.
   */
  const cached = (await readdir(cache)).includes(archiveName)
    ? await readFile(archive)
    : undefined;
  if ((cached === undefined) || (sha256Of(cached) !== release.sha256))
    await downloadNextestArchive({
      archive,
      version: release.version,
      url: release.url,
      sha256: release.sha256,
    },);
  await runCommand({
    command: 'tar',
    args: [
      '--extract',
      '--gzip',
      `--file=${archive}`,
      `--directory=${context}`,
      contextFileName,
    ],
    capture: true,
  });
}

/**
 Settings of one nextest archive download.
 */
export type NextestArchiveDownload = {
  /**
   Cache path to write.
   */
  readonly archive: string;
  /**
   Release version named in the checksum refusal.
   */
  readonly version: string;
  /**
   Address to download, the locked release asset's address.
   */
  readonly url: string;
  /**
   SHA-256 the archive must have, the lock's digest for the release asset.
   */
  readonly sha256: string;
  /**
   Milliseconds to wait between attempts, the shared retry delay by default.
   */
  readonly retryDelayMilliseconds?: number;
};

/**
 Download the locked archive into the cache after checking its checksum.

 A failed connection tries again through the shared download retry policy, while a resolved HTTP error fails at once.

 @param archive - cache path to write

 @param version - release version named in the checksum refusal

 @param url - address to download

 @param sha256 - digest the archive must have

 @param retryDelayMilliseconds - milliseconds to wait between attempts

 @throws NativeVerificationError when the download fails or its checksum differs from the locked one

 @example
 ```ts
 await downloadNextestArchive({
   archive: 'target/verification/nextest-cache/archive.tgz',
   version: '9.8.7',
   url: 'https://example.invalid/archive.tar.gz',
   sha256: 'abc',
 },);
 ```
 */
export async function downloadNextestArchive({
  archive,
  version,
  url,
  sha256,
  retryDelayMilliseconds,
}: NextestArchiveDownload,): Promise<void> {
  /**
   The release asset's HTTP response.
   */
  const response = await fetchDownloadWithRetries({
    url,
    ...(retryDelayMilliseconds === undefined ? {} : { retryDelayMilliseconds, }),
  },);
  if (!response.ok)
    throw new NativeVerificationError(`Downloading ${url} failed with status ${String(response.status)}.`);
  /**
   The downloaded archive.
   */
  const bytes = Buffer.from(await response.arrayBuffer());
  /**
   Digest of the downloaded archive, compared with the locked one before anything is written.
   */
  const actual = sha256Of(bytes);
  if (actual !== sha256)
    throw new NativeVerificationError(
      `The cargo-nextest ${version} archive has SHA-256 ${actual}, not the pinned ${sha256}; nothing was extracted.`,
    );
  await writeFile(
    archive,
    bytes,
  );
}

/**
 Digest an archive for comparison with the locked checksum.

 @param bytes - archive content
 
 @returns lowercase hexadecimal SHA-256
 */
function sha256Of(bytes: Uint8Array): string {
  return createHash('sha256')
    .update(bytes)
    .digest('hex');
}
