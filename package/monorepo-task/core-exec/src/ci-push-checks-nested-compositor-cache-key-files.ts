/**
 Reading and hashing the files a build of the nested compositor (`package/nested-wayland-session/cli`) compiles: its own
 manifest and source, and every Cargo path dependency's manifest and source. The cache key hashes these digests.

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

import { pathFacts, } from './github-actions-step-support.ts';

//region Hashing files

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
 One crate's path dependencies, each with the files it contributes to a build.
 */
export type NestedCompositorPathDependency = {
  /**
   Checkout-relative path of the dependency folder.
   */
  readonly folder: string;
  /**
   Its manifest and source files, sorted by path.
   */
  readonly files: readonly NestedCompositorFileDigest[];
};

/**
 The SHA-256 hex digest of bytes or text.

 @param bytes - Bytes or UTF-8 text to hash

 @returns Lowercase hexadecimal digest

 @example
 ```ts
 digestOf(''); // 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855'
 ```
 */
export function digestOf(bytes: string | Uint8Array,): string {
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
  /* oxlint-disable no-await-in-loop -- one directory listing feeds the next directory this walk reads. */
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
      else if (entry.isFile()) {
        /**
         The entry's path relative to the checkout.
         */
        const checkoutPath = slashPath(relative(
          cwd,
          entryPath,
        ),);
        found.push(checkoutPath,);
      }
    }
  }
  /* oxlint-enable no-await-in-loop */
  return found.toSorted(function byPath(
    left: string,
    right: string,
  ): number {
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
export async function fileDigestsOf({
  cwd,
  paths,
}: {
  readonly cwd: string;
  readonly paths: readonly string[];
},): Promise<readonly NestedCompositorFileDigest[]> {
  return await Promise.all(paths.map(async function digestOne(path: string,): Promise<NestedCompositorFileDigest> {
    return {
      path,
      digest: digestOf(await readFile(
        join(
          cwd,
          path,
        ),
      ),),
    };
  },),);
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
export async function crateSourcePathsOf({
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
  /**
   Whether the crate has a build script.
   */
  const buildScript = await pathFacts(join(
    cwd,
    crateFolder,
    'build.rs',
  ),);
  if (buildScript.isFile) paths.push(`${crateFolder}/build.rs`,);
  /**
   Whether the crate has a source folder.
   */
  const sourceFolder = await pathFacts(join(
    cwd,
    crateFolder,
    'src',
  ),);
  if (sourceFolder.exists) {
    paths.push(...await filePathsUnder({
      cwd,
      folder: `${crateFolder}/src`,
    },),);
  }
  return paths.toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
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
  return (section === 'dependencies')
    || (section === 'dev-dependencies')
    || (section === 'build-dependencies')
    || section.startsWith('dependencies.',)
    || section.endsWith('.dependencies',)
    || section.endsWith('.dev-dependencies',)
    || section.endsWith('.build-dependencies',);
}

/**
 Reads the one quoted `path` value of a Cargo manifest's dependency line.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one manifest line holds a quoted `path` value; input-bound: one line; backtracking-safety: one character class, no nested repetition.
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
    const path = PATH_KEY.exec(line,)
      ?.groups
      ?.path;
    if (path !== undefined) found.push(path,);
  }
  return found;
}

/**
 Each path dependency of a crate, including path dependencies of those, with the files each contributes to a build.

 @param cwd - The checkout root

 @param crateFolder - Checkout-relative crate folder

 @returns The dependency folders, sorted, each with its files

 @example
 ```ts
 await pathDependencyDigestsOf({ cwd: process.cwd(), crateFolder: 'package/nested-wayland-session/cli' });
 ```
 */
export async function pathDependencyDigestsOf({
  cwd,
  crateFolder,
}: {
  readonly cwd: string;
  readonly crateFolder: string;
},): Promise<readonly NestedCompositorPathDependency[]> {
  /**
   The dependencies found so far, by checkout-relative folder, in discovery order.
   */
  const folders = new Map<string, readonly string[]>();
  /**
   The crates whose manifests still have to be read, starting with the crate itself.
   */
  const pending: string[] = [crateFolder,];
  /* oxlint-disable no-await-in-loop -- one crate's manifest names the next crates whose manifests this walk reads. */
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
  /* oxlint-enable no-await-in-loop */
  /**
   The dependency folders, sorted by path.
   */
  const sortedFolders = [...folders.keys(),].toSorted(function byFolder(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
  return await Promise.all(sortedFolders.map(async function digestDependency(folder: string,) {
    return {
      folder,
      files: await fileDigestsOf({
        cwd,
        paths: folders.get(folder,)
          ?? [],
      },),
    };
  },),);
}

//endregion Hashing files
