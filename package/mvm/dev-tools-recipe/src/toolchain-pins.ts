/**
 The releases one `run-commit` machine installs, read from the repository's
 lock file and the two downloads the repository records elsewhere.

 The versions and digests come from `chromapm.lock.json`, which owns the
 repository's tool pins, except the static `podman` release that
 `package/git-policy/cli.container-tests/src/remote_prepare_machine_constants.rs`
 already installs on its rented machines. Nothing here invents a version or
 a digest.

 @module
 */

import { createHash, } from 'node:crypto';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  downloadInLock,
  envValueInLock,
  packageNamesInLock,
  textInLock,
  TOOLCHAIN_LOCK_FILE_NAME,
  walkOf,
  type DownloadedRelease,
} from './toolchain-lock-read.ts';

export { TOOLCHAIN_LOCK_FILE_NAME, } from './toolchain-lock-read.ts';
export type { DownloadedRelease, } from './toolchain-lock-read.ts';

//region Constants

/**
 The lock row of Node.
 */
const NODE_ROW = 'node';

/**
 The lock row of pnpm.
 */
const PNPM_ROW = 'pnpm';

/**
 The lock row of Pants.
 */
const PANTS_ROW = 'pants';

/**
 The lock row of the Rust toolchain.
 */
const RUST_ROW = 'rust';

/**
 The lock row of `cargo-nextest`.
 */
const NEXTEST_ROW = 'cargo:cargo-nextest';

/**
 The lock row of the repository linter.
 */
const LINTER_ROW = 'cargo:monochromatic-lint';

/**
 The lock row of the JDK.
 */
const JAVA_ROW = 'java';

/**
 The lock row of the Android SDK.
 */
const ANDROID_SDK_ROW = 'android-sdk';

/**
 Hexadecimal characters kept from the preparation digest.
 */
const DIGEST_HEX_LENGTH = 32;

/**
 The release of the rustup install program the git-policy preparation records.
 */
export const RUSTUP_INIT_RELEASE = '1.29.3';

/**
 The address of that rustup install program.
 */
export const RUSTUP_INIT_URL: string =
  `https://static.rust-lang.org/rustup/archive/${RUSTUP_INIT_RELEASE}/x86_64-unknown-linux-gnu/rustup-init`;

/**
 The sha256 of that rustup install program, as the git-policy preparation records it.
 */
export const RUSTUP_INIT_SHA256 =
  'b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55';

/**
 The static podman release the git-policy preparation installs.
 */
export const PODMAN_RELEASE = '6.2.1';

/**
 The address of that static podman tarball.
 */
export const PODMAN_TARBALL_URL: string =
  `https://github.com/mgoltzsche/podman-static/releases/download/v${PODMAN_RELEASE}/podman-linux-amd64.tar.gz`;

/**
 The sha256 of that tarball, as the git-policy preparation records it.
 */
export const PODMAN_TARBALL_SHA256 =
  'e95435d3ad37be41ec00a6b10ea5063563c9f8b485da47fbb1cbc21eb102464f';

//endregion Constants

//region Shapes

/**
 The Android SDK release, its packages and the folders its lock entry names.
 */
export type AndroidSdkPins = DownloadedRelease & {
  /**
   Folder relative to the toolchain root that `ANDROID_HOME` names.
   */
  readonly home: string;
  /**
   Folder relative to the toolchain root that `ANDROID_SDK_ROOT` names.
   */
  readonly sdkRoot: string;
  /**
   SDK packages the lock entry asks `android sdk install` to place.
   */
  readonly packages: readonly string[];
};

/**
 The JDK release and the folder its lock entry names.
 */
export type JavaPins = DownloadedRelease & {
  /**
   Folder relative to the toolchain root that `JAVA_HOME` names.
   */
  readonly home: string;
};

/**
 The releases and digests a `run-commit` machine installs.
 */
export type ToolchainPins = {
  readonly node: DownloadedRelease;
  readonly pnpm: DownloadedRelease;
  readonly pants: DownloadedRelease;
  readonly podman: DownloadedRelease;
  readonly linter: DownloadedRelease;
  readonly java: JavaPins;
  readonly androidSdk: AndroidSdkPins;
  readonly rust: {
    readonly release: string;
    readonly components: readonly string[];
  };
  readonly nextest: {
    readonly release: string;
    readonly url: string;
  };
};

/**
 The pins read from one lock file and a digest of the lock text plus the
 releases this package pins itself.
 */
export type ReadToolchainPins = {
  readonly digest: string;
  readonly androidDigest: string;
  readonly javaDigest: string;
  readonly pins: ToolchainPins;
};

//endregion Shapes

//region Reading

/**
 Reads the repository's lock file from one folder.

 @param root - folder holding `chromapm.lock.json`

 @returns the lock file's text

 @throws Error naming the file and path when it cannot be read, and saying in words when it does not exist

 @example
 ```ts
 const text = await repositoryLockTextOf('/work/monochromatic');
 ```
 */
async function repositoryLockTextOf(root: string,): Promise<string> {
  /**
   Path of the lock file in the folder the recipe was read from.
   */
  const lockPath = join(
    root,
    TOOLCHAIN_LOCK_FILE_NAME,
  );
  try {
    return await readFile(
      lockPath,
      'utf8',
    );
  }
  catch (error: unknown) {
    /**
     Whether the file is absent rather than unreadable.
     */
    const missing = Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT');
    /**
     What the failure says about the file.
     */
    const reason = missing
      ? `the file ${lockPath} does not exist`
      : `reading ${lockPath} failed: ${caughtValueText(error,)}`;
    throw new Error(
      `could not read the toolchain lock file: ${reason}`,
      { cause: error, },
    );
  }
}

/**
 Reads the toolchain pins from one worktree's lock file.

 @param root - worktree holding `chromapm.lock.json`

 @param lockText - lock text to read instead of the worktree's own file

 @returns the pins and their digests

 @throws Error when the lock cannot be read or lacks a field the preparation needs

 @example
 ```ts
 const { digest, pins } = await readToolchainPins({ root: process.cwd() });
 ```
 */
export async function readToolchainPins({
  root,
  lockText: givenLockText,
}: {
  readonly root: string;
  readonly lockText?: string;
},): Promise<ReadToolchainPins> {
  /**
   The lock's own text.
   */
  const lockText = givenLockText ?? await repositoryLockTextOf(root,);
  /**
   Parsed lock value.
   */
  const lock: unknown = JSON.parse(lockText,);
  /**
   The Rust toolchain release.
   */
  const rustRelease = textInLock({
    lock,
    names: [
      'tools',
      RUST_ROW,
      'version',
    ],
    what: 'the Rust toolchain version',
  },);
  /**
   The Rust components the lock names.
   */
  const componentsValue = walkOf({
    names: [
      'tools',
      RUST_ROW,
      'options',
      'rustComponents',
    ],
    value: lock,
    what: 'the Rust components',
  },);
  if (!Array.isArray(componentsValue,))
    throw new Error(`the Rust components are not a list in ${TOOLCHAIN_LOCK_FILE_NAME}`,);
  /**
   The Rust component names, each one text.
   */
  const components: string[] = [];
  for (const component of componentsValue) {
    if ((typeof component) !== 'string')
      throw new Error(`a Rust component is not text in ${TOOLCHAIN_LOCK_FILE_NAME}`,);
    components.push(component,);
  }
  /**
   The `cargo-nextest` release.
   */
  const nextestRelease = textInLock({
    lock,
    names: [
      'tools',
      NEXTEST_ROW,
      'version',
    ],
    what: 'the cargo-nextest version',
  },);
  /**
   The JDK release.
   */
  const javaRelease = downloadInLock({
    lock,
    row: JAVA_ROW,
  },);
  /**
   The Android SDK release.
   */
  const androidSdkRelease = downloadInLock({
    lock,
    row: ANDROID_SDK_ROW,
  },);
  /**
   The pins this preparation installs.
   */
  const pins: ToolchainPins = {
    androidSdk: {
      ...androidSdkRelease,
      home: envValueInLock({
        fallback: `${ANDROID_SDK_ROW}/${androidSdkRelease.release}`,
        lock,
        name: 'ANDROID_HOME',
        row: ANDROID_SDK_ROW,
      },),
      packages: packageNamesInLock({
        lock,
        names: [
          'tools',
          ANDROID_SDK_ROW,
          'options',
          'androidPackages',
        ],
        what: 'the Android SDK packages',
      },),
      sdkRoot: envValueInLock({
        fallback: `${ANDROID_SDK_ROW}/${androidSdkRelease.release}`,
        lock,
        name: 'ANDROID_SDK_ROOT',
        row: ANDROID_SDK_ROW,
      },),
    },
    java: {
      ...javaRelease,
      home: envValueInLock({
        fallback: `${JAVA_ROW}/${javaRelease.release}`,
        lock,
        name: 'JAVA_HOME',
        row: JAVA_ROW,
      },),
    },
    linter: downloadInLock({
      lock,
      row: LINTER_ROW,
    },),
    nextest: {
      release: nextestRelease,
      url: `https://get.nexte.st/${nextestRelease}/linux`,
    },
    node: downloadInLock({
      lock,
      row: NODE_ROW,
    },),
    pants: downloadInLock({
      lock,
      row: PANTS_ROW,
    },),
    podman: {
      release: PODMAN_RELEASE,
      sha256: PODMAN_TARBALL_SHA256,
      url: PODMAN_TARBALL_URL,
    },
    pnpm: downloadInLock({
      lock,
      row: PNPM_ROW,
    },),
    rust: {
      components,
      release: rustRelease,
    },
  };
  /**
   The digest of the lock text and the releases the preparation installs,
   naming `pants` so a template prepared before Pants was installed prepares
   again.
   */
  const digest = createHash('sha256',)
    .update(lockText,)
    .update(JSON.stringify({
      pants: pins.pants,
      podman: pins.podman,
    },),)
    .digest('hex',)
    .slice(
    0,
    DIGEST_HEX_LENGTH,
    );
  /**
   The digest of only the JDK and Android SDK pins, so a change to another
   tool does not download the SDK again.
   */
  const androidDigest = createHash('sha256',)
    .update(JSON.stringify({
      androidSdk: pins.androidSdk,
      java: pins.java,
    },),)
    .digest('hex',)
    .slice(
    0,
    DIGEST_HEX_LENGTH,
    );
  /**
   The digest of only the JDK pins, so a Java-only machine downloads the JDK
   again only when that release changes.
   */
  const javaDigest = createHash('sha256',)
    .update(JSON.stringify({ java: pins.java, },),)
    .digest('hex',)
    .slice(
    0,
    DIGEST_HEX_LENGTH,
    );
  return {
    androidDigest,
    digest,
    javaDigest,
    pins,
  };
}

//endregion Reading
