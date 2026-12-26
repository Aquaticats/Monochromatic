/**
 What the cached build of the nested compositor (`package/nested-wayland-session/cli`) depends on, and the GitHub
 Actions cache key made from it. Every part a changed build reads stands in the key: its own source, every Cargo path
 dependency, its lock file, the locked Rust toolchain, the system libraries it links and the runner image. A part that
 changes therefore never restores an older binary.

 Imports only `node:` modules and sibling modules that do, because the push-checks job runs it with the runner's own Node.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
  posix,
  relative,
  sep,
} from 'node:path';

import { WINDOW_COMPOSITOR_CRATE, } from './ci-push-checks-rust-tests-other-checks.ts';

//region Constants

/**
 Where the release build of the compositor lies under the checkout, which is both the cached path and the program the
 window tests start.
 */
export const NESTED_COMPOSITOR_BINARY_PATH: string =
  `${WINDOW_COMPOSITOR_CRATE}/target/release/monochromatic-nested-wayland-session`;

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
 Controls whether the compositor builds on the host or in its container, and which libraries the build links against.
 */
const LIBRARY_VERSION_SEPARATOR = '=';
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
 One file of a source tree, by its checkout-relative path and the digest of its bytes.
 */
export type NestedCompositorFileDigest = {
  /**
   Checkout-relative path with `/` separators.
   */
  readonly path: string;
  /**
   SHA-256 hex digest of the file's bytes.
   */
  readonly digest: string;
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
  readonly pathDependencies: readonly {
    /**
     Checkout-relative path of the dependency folder.
     */
    readonly folder: string;
    /**
     Its manifest and source files, sorted by path.
     */
    readonly files: readonly NestedCompositorFileDigest[];
  }[];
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

//region Reading the lock and the manifests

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
  const parsed = JSON.parse(lockText,) as {
    readonly tools?: {
      readonly rust?: {
        readonly version?: unknown;
      };
    };
  };
  /**
   The version the lock records.
   */
  const version = parsed.tools?.rust?.version;
  if (typeof version !== 'string' || version === '') {
    throw new Error(`the toolchain lock has no rust version at tools.rust.version: ${JSON.stringify(parsed.tools?.rust,)}`,);
  }
  return version;
}

/**
 Whether a Cargo.toml table holds dependencies.

 @param section - Table name without brackets

 @returns Whether a `path` key in it names a dependency

 @example
 ```ts
 isDependencySection('dev-dependencies'); // true
 ```
 */
function isDependencySection(section: string,): boolean {
  return section === 'dependencies'
    || section === 'dev-dependencies'
    || section === 'build-dependencies'
    || section.startsWith('dependencies.',)
    || section.endsWith('.dependencies',)
    || section.endsWith('.dev-dependencies',)
    || section.endsWith('.build-dependencies',);
}

// oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one Cargo manifest line holds a quoted `path` value; input-bound: one manifest line; backtracking-safety: anchored on the key name and one character class, no nested repetition.
const PATH_KEY = /\bpath\s*=\s*"(?<path>[^"]+)"/u;

/**
 The path dependencies a Cargo manifest names, relative to the manifest's folder.

 @param manifestText - Contents of a `Cargo.toml`

 @returns Each `path` value in a dependency table, in manifest order

 @example
 ```ts
 pathDependencyPathsOf({ manifestText: '[dev-dependencies]\na = { path = "../a" }' }); // ['../a']
 ```
 */
export function pathDependencyPathsOf({ manifestText, }: { readonly manifestText: string; },): readonly string[] {
  /**
   The dependency paths found so far.
   */
  const found: string[] = [];
  /**
   Whether the current table holds dependencies.
   */
  let inDependencies = false;
  for (const rawLine of manifestText.split('\n',)) {
    /**
     The line without surrounding whitespace.
     */
    const line = rawLine.trim();
    if (line.startsWith('[',) && line.endsWith(']',)) {
      inDependencies = isDependencySection(line.slice(
        1,
        -1,
      )
        .trim(),);
      continue;
    }
    if (!inDependencies) continue;
    /**
     The path the line names, when it names one.
     */
    const path = PATH_KEY.exec(line,)?.groups?.path;
    if (path !== undefined) found.push(path,);
  }
  return found;
}

//endregion Reading the lock and the manifests

//region Hashing files

/**
 The SHA-256 hex digest of bytes or text.

 @param bytes - Bytes or UTF-8 text to hash

 @returns Lowercase hexadecimal digest

 @example
 ```ts
 digestOf(''); // 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855'
 ```
 */
function digestOf(bytes: string | Uint8Array,): string {
  return createHash('sha256',)
    .update(bytes,)
    .digest('hex',);
}

/**
 A path with `/` separators, as keys are written on every runner.

 @param path - A filesystem or relative path

 @returns The same path with `/` separators

 @example
 ```ts
 slashPath('a\\b'); // 'a/b'
 ```
 */
function slashPath(path: string,): string {
  return path.split(sep,)
    .join(posix.sep,);
}

/**
 Every file below one folder, relative to the checkout.

 @param cwd - The checkout root

 @param folder - Folder to walk, absolute or checkout-relative

 @returns The files' checkout-relative paths, sorted

 @example
 ```ts
 await filePathsUnder({ cwd: process.cwd(), folder: 'package/a/src' });
 ```
 */
async function filePathsUnder({
  cwd,
  folder,
}: {
  readonly cwd: string;
  readonly folder: string;
},): Promise<readonly string[]> {
  /**
   The folder's absolute path, which readdir opens.
   */
  const absolute = join(
    cwd,
    folder,
  );
  /**
   The paths found so far.
   */
  const found: string[] = [];
  /**
   The directories still to read, starting at the folder itself.
   */
  const pending: string[] = [absolute,];
  while (pending.length > 0) {
    /**
     The directory this pass reads.
     */
    const directory = pending.pop();
    if (directory === undefined) break;
    /**
     Its entries, which readdir gives in no guaranteed order.
     */
    const entries = await readdir(
      directory,
      { withFileTypes: true, },
    );
    for (const entry of entries) {
      /**
       The entry's absolute path.
       */
      const entryPath = join(
        directory,
        entry.name,
      );
      if (entry.isDirectory()) pending.push(entryPath,);
      else if (entry.isFile()) found.push(slashPath(relative(
        cwd,
        entryPath,
      ),),);
    }
  }
  return found.toSorted(function byPath(left: string, right: string,): number {
    return left.localeCompare(right,);
  },);
}

/**
 Reads and hashes one sorted list of files.

 @param cwd - The checkout root

 @param paths - Checkout-relative file paths

 @returns Each file's path and digest, in the given order

 @example
 ```ts
 await fileDigestsOf({ cwd: process.cwd(), paths: ['Cargo.toml'] });
 ```
 */
async function fileDigestsOf({
  cwd,
  paths,
}: {
  readonly cwd: string;
  readonly paths: readonly string[];
},): Promise<readonly NestedCompositorFileDigest[]> {
  /**
   The digests in the given order.
   */
  const digests: NestedCompositorFileDigest[] = [];
  for (const path of paths) {
    digests.push({
      path,
      digest: digestOf(await readFile(
        join(
          cwd,
          path,
        ),
      ),),
    },);
  }
  return digests;
}

/**
 Whether a file exists as a regular file.

 @param path - Absolute path to ask about

 @returns Whether it is a file

 @example
 ```ts
 await isFile(join(process.cwd(), 'Cargo.toml'));
 ```
 */
async function isFile(path: string,): Promise<boolean> {
  try {
    await readFile(path,);
    return true;
  }
  catch {
    return false;
  }
}

/**
 A crate's own manifest and source files: its `Cargo.toml`, its `build.rs` when it has one and every file below `src/`.

 @param cwd - The checkout root

 @param crateFolder - Checkout-relative crate folder

 @returns Checkout-relative file paths, sorted

 @example
 ```ts
 await crateSourcePathsOf({ cwd: process.cwd(), crateFolder: 'package/nested-wayland-session/cli' });
 ```
 */
async function crateSourcePathsOf({
  cwd,
  crateFolder,
}: {
  readonly cwd: string;
  readonly crateFolder: string;
},): Promise<readonly string[]> {
  /**
   The paths the crate reads when it compiles.
   */
  const paths: string[] = [`${crateFolder}/Cargo.toml`,];
  if (await isFile(join(
    cwd,
    crateFolder,
    'build.rs',
  ),)) paths.push(`${crateFolder}/build.rs`,);
  try {
    paths.push(...await filePathsUnder({
      cwd,
      folder: `${crateFolder}/src`,
    },),);
  }
  catch {
    // A crate without a source folder contributes its manifest alone.
  }
  return paths.toSorted(function byPath(left: string, right: string,): number {
    return left.localeCompare(right,);
  },);
}

/**
 Each path dependency of a crate, including path dependencies of those, with the files each contributes to a build.

 @param cwd - The checkout root

 @param crateFolder - Checkout-relative crate folder

 @returns The dependency folders, sorted, each with its files

 @example
 ```ts
 await pathDependencyDigestsOf({ cwd: process.cwd(), crateFolder: WINDOW_COMPOSITOR_CRATE });
 ```
 */
async function pathDependencyDigestsOf({
  cwd,
  crateFolder,
}: {
  readonly cwd: string;
  readonly crateFolder: string;
},): Promise<readonly {
  readonly folder: string;
  readonly files: readonly NestedCompositorFileDigest[];
}[]> {
  /**
   The dependencies found so far, by checkout-relative folder, in discovery order.
   */
  const folders = new Map<string, readonly string[]>();
  /**
   The crates whose manifests still have to be read, starting with the crate itself.
   */
  const pending: string[] = [crateFolder,];
  while (pending.length > 0) {
    /**
     The crate this pass reads.
     */
    const current = pending.shift();
    if (current === undefined) break;
    /**
     Its manifest text.
     */
    const manifestText = await readFile(
      join(
        cwd,
        current,
        'Cargo.toml',
      ),
      'utf8',
    );
    for (const dependency of pathDependencyPathsOf({ manifestText, },)) {
      /**
       The dependency folder relative to the checkout.
       */
      const folder = slashPath(relative(
        cwd,
        join(
          cwd,
          current,
          dependency,
        ),
      ),);
      if (folders.has(folder,)) continue;
      folders.set(
        folder,
        await crateSourcePathsOf({
          cwd,
          crateFolder: folder,
        },),
      );
      pending.push(folder,);
    }
  }
  /**
   Each dependency's files, hashing its manifest and source.
   */
  const dependencies: {
    readonly folder: string;
    readonly files: readonly NestedCompositorFileDigest[];
  }[] = [];
  for (const [folder, paths,] of [...folders,].toSorted(function byFolder(
    [left,],
    [right,],
  ): number {
    return left.localeCompare(right,);
  },)) {
    dependencies.push({
      folder,
      files: await fileDigestsOf({
        cwd,
        paths,
      },),
    },);
  }
  return dependencies;
}

//endregion Hashing files

//region Building the key

/**
 The canonical map of system-library versions, with one entry per pkg-config module.

 @param versions - Versions by module name

 @returns The same entries, sorted by module name

 @example
 ```ts
 sortedLibraryVersionsOf({ versions: { xkbcommon: '1.13.3' } });
 ```
 */
function sortedLibraryVersionsOf({ versions, }: { readonly versions: Readonly<Record<string, string>>; },): Readonly<Record<string, string>> {
  return Object.fromEntries(Object.entries(versions,)
    .toSorted(function byModule(
      [left,],
      [right,],
    ): number {
      return left.localeCompare(right,);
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
  const runner = parts.runnerImage.os === '' ? 'unknown' : parts.runnerImage.os;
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
