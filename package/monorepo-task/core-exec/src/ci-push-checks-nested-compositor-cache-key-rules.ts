/**
 The parts a cached build of the nested compositor (`package/nested-wayland-session/cli`) depends on, and the GitHub
 Actions cache key made from them: its own source, every Cargo path dependency, its lock file, the locked Rust
 toolchain, the system libraries it links and the runner image. A part that changes therefore never restores an older
 binary.

 Imports only `node:` modules and sibling modules that do, because the push-checks job runs it with the runner's own Node.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  crateSourcePathsOf,
  digestOf,
  fileDigestsOf,
  pathDependencyDigestsOf,
  type NestedCompositorFileDigest,
  type NestedCompositorPathDependency,
} from './ci-push-checks-nested-compositor-cache-key-files.ts';
import { WINDOW_COMPOSITOR_CRATE, } from './ci-push-checks-rust-tests-other-checks.ts';

export {
  pathDependencyPathsOf,
  type NestedCompositorFileDigest,
} from './ci-push-checks-nested-compositor-cache-key-files.ts';

//region Constants

/**
 Where the release build of the compositor lies under the checkout, which is both the cached path and the program the
 window tests start.
 */
export const NESTED_COMPOSITOR_BINARY_PATH: string =
  `${WINDOW_COMPOSITOR_CRATE}/target/release/monochromatic-nested-wayland-session`;

/**
 The marker a verified cached binary leaves beside it, which the build target checks so the window test's dependency
 does not compile the compositor again.
 */
export const NESTED_COMPOSITOR_CACHE_VERIFIED_MARKER: string =
  `${WINDOW_COMPOSITOR_CRATE}/target/release/.from-the-github-cache-verified`;

/**
 The family prefix of the compositor's cache keys, followed by the runner's operating system and the digest of every
 part. `cache-prune-rules.ts` recognizes this shape.
 */
export const NESTED_COMPOSITOR_CACHE_KEY_PREFIX = 'nested-compositor-v1';

/**
 The lock file that pins the Rust toolchain the build runs with.
 */
export const NESTED_COMPOSITOR_TOOLCHAIN_LOCK_PATH = 'chromapm.lock.json';

/**
 The pkg-config modules of the system libraries the compositor links, which its `BUILD` file also asks for before it
 builds on the host.
 */
export const NESTED_COMPOSITOR_LINKED_LIBRARY_MODULES: readonly string[] = [
  'wayland-server',
  'xkbcommon',
  'libdrm',
];

/**
 Joins a library name and the version or reason word pkg-config answered for it.
 */
const LIBRARY_VERSION_SEPARATOR = '=';

/**
 Starts the library version entry of a module pkg-config could not answer for.
 */
const UNAVAILABLE_LIBRARY_PREFIX = 'unavailable';

//endregion Constants

//region The parts of a key

/**
 What identifies the runner image a build ran on.
 */
export type NestedCompositorRunnerImage = {
  /**
   Operating system label the runner reports, such as `Linux`.
   */
  readonly os: string;
  /**
   Processor architecture label the runner reports, such as `X64`.
   */
  readonly arch: string;
  /**
   Image operating-system identifier the runner reports, such as `ubuntu24`.
   */
  readonly imageOs: string;
  /**
   Image version the runner reports.
   */
  readonly imageVersion: string;
};

/**
 Every part the cache key hashes.
 */
export type NestedCompositorCacheParts = {
  /**
   Runner image the build ran on.
   */
  readonly runnerImage: NestedCompositorRunnerImage;
  /**
   Locked Rust toolchain version.
   */
  readonly toolchainVersion: string;
  /**
   Versions of the system libraries the program links, by pkg-config module.
   */
  readonly systemLibraries: Readonly<Record<string, string>>;
  /**
   Digest of the compositor's `Cargo.lock`.
   */
  readonly lockFileDigest: string;
  /**
   The compositor's own source files, sorted by path.
   */
  readonly ownSource: readonly NestedCompositorFileDigest[];
  /**
   Each Cargo path dependency's files, sorted by the dependency folder.
   */
  readonly pathDependencies: readonly NestedCompositorPathDependency[];
};

/**
 The key a restore and save step uses, and the digest inside it.
 */
export type NestedCompositorCacheKey = {
  /**
   Full GitHub Actions cache key.
   */
  readonly key: string;
  /**
   SHA-256 hex digest of the parts.
   */
  readonly digest: string;
};

//endregion The parts of a key

//region Building the key

/**
 Whether a value is a plain object whose properties can be read by name.

 @param value - A parsed JSON value

 @returns Whether it is a non-null object

 @example
 ```ts
 isRecord(JSON.parse('{}')); // true
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  if ((typeof value) !== 'object') return false;
  return value !== null;
}

/**
 Reads the locked Rust toolchain version from the toolchain lock's text.

 @param lockText - Contents of `chromapm.lock.json`

 @returns The toolchain version the lock names

 @throws {@link Error} When the lock holds no Rust version

 @example
 ```ts
 toolchainVersionOf({ lockText: '{"tools":{"rust":{"version":"nightly-2026-12-26"}}}' });
 ```
 */
export function toolchainVersionOf({ lockText, }: { readonly lockText: string; },): string {
  /**
   The parsed lock.
   */
  const parsed: unknown = JSON.parse(lockText,);
  /**
   Its tools table, when it is one.
   */
  const tools = isRecord(parsed,) ? parsed.tools : undefined;
  /**
   Its rust row, when it is one.
   */
  const rust = isRecord(tools,) ? tools.rust : undefined;
  /**
   The version the lock records.
   */
  const version = isRecord(rust,) ? rust.version : undefined;
  if (!(((typeof version) === 'string') && (version !== ''))) {
    throw new Error(`the toolchain lock has no rust version at tools.rust.version: ${JSON.stringify(rust,)}`,);
  }
  return version;
}

/**
 The system-library versions in module order, so the key does not depend on object insertion order.

 @param versions - Versions by module name

 @returns The same entries, sorted by module name

 @example
 ```ts
 sortedLibraryVersionsOf({ versions: { xkbcommon: '1.13.3' } });
 ```
 */
function sortedLibraryVersionsOf({ versions, }: { readonly versions: Readonly<Record<string, string>>; },): Readonly<Record<string, string>> {
  /**
   The module names in order.
   */
  const modules = Object.keys(versions,)
    .toSorted(function byModule(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
  return Object.fromEntries(modules.map(function entryOf(moduleName: string,): readonly [
    string,
    string,
  ] {
    return [
      moduleName,
      versions[moduleName] ?? '',
    ];
  },),);
}

/**
 What the build of the nested compositor depends on, read from the checkout and the runner.

 @param cwd - The checkout root

 @param runnerImage - What identifies the runner image

 @param toolchainVersion - Locked Rust toolchain version

 @param libraryVersions - Versions of the linked system libraries by pkg-config module

 @returns Every part the cache key hashes

 @example
 ```ts
 await nestedCompositorCachePartsOf({ cwd: process.cwd(), runnerImage, toolchainVersion, libraryVersions });
 ```
 */
export async function nestedCompositorCachePartsOf({
  cwd,
  runnerImage,
  toolchainVersion,
  libraryVersions,
}: {
  readonly cwd: string;
  readonly runnerImage: NestedCompositorRunnerImage;
  readonly toolchainVersion: string;
  readonly libraryVersions: Readonly<Record<string, string>>;
},): Promise<NestedCompositorCacheParts> {
  return {
    runnerImage,
    toolchainVersion,
    systemLibraries: sortedLibraryVersionsOf({ versions: libraryVersions, },),
    lockFileDigest: digestOf(await readFile(
      join(
        cwd,
        WINDOW_COMPOSITOR_CRATE,
        'Cargo.lock',
      ),
      'utf8',
    ),),
    ownSource: await fileDigestsOf({
      cwd,
      paths: await crateSourcePathsOf({
        cwd,
        crateFolder: WINDOW_COMPOSITOR_CRATE,
      },),
    },),
    pathDependencies: await pathDependencyDigestsOf({
      cwd,
      crateFolder: WINDOW_COMPOSITOR_CRATE,
    },),
  };
}

/**
 The cache key and digest made from every part the build depends on.

 @param parts - Every part, as {@link nestedCompositorCachePartsOf} returns them

 @returns The cache key and the digest inside it

 @example
 ```ts
 nestedCompositorCacheKeyOf({ parts });
 ```
 */
export function nestedCompositorCacheKeyOf({ parts, }: { readonly parts: NestedCompositorCacheParts; },): NestedCompositorCacheKey {
  /**
   Hash over the canonical JSON of every part, so changing any part changes the key.
   */
  const digest = digestOf(JSON.stringify(parts,),);
  /**
   Operating system label used in the key, falling back when a caller runs without a runner label.
   */
  const { os: runnerOs, } = parts.runnerImage;
  /**
   Operating system label the key names, or `unknown` when the runner reported none.
   */
  const runner = runnerOs === ''
    ? 'unknown'
    : runnerOs;
  return {
    key: `${NESTED_COMPOSITOR_CACHE_KEY_PREFIX}-${runner}-${digest}`,
    digest,
  };
}

/**
 A library version entry for a pkg-config module the runner could not answer for.

 @param status - The exit status pkg-config gave, or a reason word

 @returns The version entry the key hashes

 @example
 ```ts
 unavailableLibraryVersionOf({ status: 127 }); // 'unavailable=127'
 ```
 */
export function unavailableLibraryVersionOf({ status, }: { readonly status: number | string; },): string {
  return `${UNAVAILABLE_LIBRARY_PREFIX}${LIBRARY_VERSION_SEPARATOR}${String(status,)}`;
}

//endregion Building the key
