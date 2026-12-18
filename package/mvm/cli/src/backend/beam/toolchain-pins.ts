/**
 The releases one `run-commit` machine installs, read from the repository's
 lock file and the two downloads the repository records elsewhere.

 The versions and digests come from `chromapm.lock.json`, which owns the
 repository's tool pins, except the pinned `mise` and static `podman`
 releases that `package/git-policy/cli/bin/native-rented-machine-prepare.ts`
 already installs on its rented machines. Nothing here invents a version or
 a digest.

 @module
 */

import { createHash, } from 'node:crypto';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

//region Constants

/**
 The lock file that names the releases this repository pins.
 */
export const TOOLCHAIN_LOCK_FILE_NAME = 'chromapm.lock.json';

/**
 The lock row of Node.
 */
const NODE_ROW = 'node';

/**
 The lock row of pnpm.
 */
const PNPM_ROW = 'pnpm';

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
 The lock row of Pants.
 */
const PANTS_ROW = 'pants';

/**
 The Linux x64 artifact row of a download.
 */
const LINUX_X64 = 'linux-x64';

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
 The pinned `mise` release, the same release
 `package/git-policy/cli/bin/native-rented-machine-preparation-downloaded-releases.ts`
 installs and checks.
 */
export const MISE_RELEASE = '2026.12.10';

/**
 The address of that `mise` release's Linux tarball.
 */
export const MISE_TARBALL_URL: string =
  `https://github.com/jdx/mise/releases/download/v${MISE_RELEASE}/mise-v${MISE_RELEASE}-linux-x64.tar.gz`;

/**
 The sha256 of that tarball, as the git-policy preparation records it.
 */
export const MISE_TARBALL_SHA256 =
  '05e5e54d05d5babc491f7eae3173a55d73a17101c0391d0d9102b09578db1119';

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
 One release to download from a URL and check against a digest.
 */
export type DownloadedRelease = {
  /**
   The release's own version word.
   */
  readonly release: string;
  /**
   The address of its Linux x64 archive.
   */
  readonly url: string;
  /**
   The archive's sha256 digest.
   */
  readonly sha256: string;
};

/**
 The releases and digests a `run-commit` machine installs.
 */
export type ToolchainPins = {
  readonly node: DownloadedRelease;
  readonly pnpm: DownloadedRelease;
  readonly mise: DownloadedRelease;
  readonly podman: DownloadedRelease;
  readonly linter: DownloadedRelease;
  readonly pants: DownloadedRelease;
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
  readonly pins: ToolchainPins;
};

//endregion Shapes

//region Reading

/**
 Whether a parsed JSON value is a record.

 @param value - parsed value

 @returns whether it is an object and not an array

 @example
 ```ts
 isRecord({}); // true
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Reads one field of a record, throwing when it is absent.

 @param record - object to read

 @param key - field name

 @param what - description for the error

 @returns the field's value

 @throws Error when the field is absent
 */
function fieldOf({
  key,
  record,
  what,
}: {
  readonly key: string;
  readonly record: Readonly<Record<string, unknown>>;
  readonly what: string;
},): unknown {
  if (!Object.hasOwn(
    record,
    key,
  )) {
    throw new Error(`${what} names no field ${key} in ${TOOLCHAIN_LOCK_FILE_NAME}`,);
  }
  return record[key];
}

/**
 Reads nested fields of a parsed lock value.

 @param value - starting value

 @param names - field names to walk

 @param what - description for the error

 @returns the value at the path

 @throws Error when a field along the path is absent or not an object
 */
function walkOf({
  names,
  value,
  what,
}: {
  readonly names: readonly string[];
  readonly value: unknown;
  readonly what: string;
},): unknown {
  /**
   The value reached so far.
   */
  let current = value;
  for (const name of names) {
    if (!isRecord(current,))
      throw new Error(`${what} is not an object at ${name} in ${TOOLCHAIN_LOCK_FILE_NAME}`,);
    current = fieldOf({
      key: name,
      record: current,
      what,
    },);
  }
  return current;
}

/**
 Reads one text field of the lock.

 @param names - path of the field

 @param lock - parsed lock

 @param what - description for the error

 @returns the field's text

 @throws Error when the field is not text
 */
function textInLock({
  lock,
  names,
  what,
}: {
  readonly lock: unknown;
  readonly names: readonly string[];
  readonly what: string;
},): string {
  /**
   The field's value.
   */
  const value = walkOf({
    names,
    value: lock,
    what,
  },);
  if ((typeof value) !== 'string')
    throw new Error(`${what} is not text in ${TOOLCHAIN_LOCK_FILE_NAME}`,);
  return value;
}

/**
 Reads one download row of the lock.

 @param lock - parsed lock

 @param row - row name under `tools`

 @returns the release, URL and digest

 @throws Error when the row, its Linux x64 artifact, URL or digest is absent
 */
function downloadInLock({
  lock,
  row,
}: {
  readonly lock: unknown;
  readonly row: string;
},): DownloadedRelease {
  /**
   The row's prefix under the lock.
   */
  const base = [
    'tools',
    row,
  ] as const;
  /**
   The row's version.
   */
  const release = textInLock({
    lock,
    names: [
      ...base,
      'version',
    ],
    what: `the ${row} version`,
  },);
  /**
   The row's Linux x64 artifact.
   */
  const artifactPath = [
    ...base,
    'artifacts',
    LINUX_X64,
  ] as const;
  /**
   The artifact's URL.
   */
  const url = textInLock({
    lock,
    names: [
      ...artifactPath,
      'url',
    ],
    what: `the ${row} Linux x64 URL`,
  },);
  /**
   The artifact's digest.
   */
  const sha256 = textInLock({
    lock,
    names: [
      ...artifactPath,
      'sha256',
    ],
    what: `the ${row} Linux x64 sha256`,
  },);
  return {
    release,
    sha256,
    url,
  };
}

/**
 Reads the toolchain pins from one worktree's lock file.

 @param root - worktree holding `chromapm.lock.json`

 @returns the pins and their digest

 @throws Error when the lock cannot be read or lacks a field the preparation needs

 @example
 ```ts
 const { digest, pins } = await readToolchainPins({ root: process.cwd() });
 ```
 */
export async function readToolchainPins({ root, }: { readonly root: string; },): Promise<ReadToolchainPins> {
  /**
   The lock's own text.
   */
  const lockText = await readFile(
    join(
      root,
      TOOLCHAIN_LOCK_FILE_NAME,
    ),
    'utf8',
  );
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
   The pins this preparation installs.
   */
  const pins: ToolchainPins = {
    linter: downloadInLock({
      lock,
      row: LINTER_ROW,
    },),
    pants: downloadInLock({
      lock,
      row: PANTS_ROW,
    },),
    mise: {
      release: MISE_RELEASE,
      sha256: MISE_TARBALL_SHA256,
      url: MISE_TARBALL_URL,
    },
    nextest: {
      release: nextestRelease,
      url: `https://get.nexte.st/${nextestRelease}/linux`,
    },
    node: downloadInLock({
      lock,
      row: NODE_ROW,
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
   The digest of the lock text and the two releases pinned here.
   */
  const digest = createHash('sha256',)
    .update(lockText,)
    .update(JSON.stringify({
      mise: pins.mise,
      podman: pins.podman,
    },),)
    .digest('hex',)
    .slice(
    0,
    DIGEST_HEX_LENGTH,
    );
  return {
    digest,
    pins,
  };
}

//endregion Reading
