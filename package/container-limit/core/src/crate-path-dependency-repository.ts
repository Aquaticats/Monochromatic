/**
 Repository files a crate dependency reader asks about, backed by a checkout or by an in-memory fixture.
 */

import type { Dirent, } from 'node:fs';
import {
  existsSync,
  readFileSync,
  readdirSync,
} from 'node:fs';
import {
  join,
  posix,
  relative,
  sep,
} from 'node:path';

/* oxlint-disable no-restricted-syntax/no-sync -- Structurally synchronous boundary: container tasks and the bounded argv builder build their argument list synchronously; see package/container-limit/core/DECISION.sync-crate-path-dependency-reads.md. */

//region Constants

/**
 Text that says no file exists at a repository path.
 */
export const ABSENT_FILE: unique symbol = Symbol('the repository holds no file at this path');

/**
 Directory names a crate's own sources never need read from.
 */
const SKIPPED_DIRECTORY_NAMES: ReadonlySet<string> = new Set([
  '.git',
  'dist',
  'node_modules',
  'target',
]);

//endregion Constants

//region Shapes

/**
 The files of a repository the reader can ask about, by repository-relative path.
 */
export type CrateRepository = {
  /**
   Read one file's text, or {@link ABSENT_FILE} when it does not exist.
   */
  readonly readText: (path: string,) => string | typeof ABSENT_FILE;
  /**
   Every file below one folder, by repository-relative path.
   */
  readonly filesUnder: (folder: string,) => readonly string[];
  /**
   Whether one file exists.
   */
  readonly hasFile: (path: string,) => boolean;
};

//endregion Shapes

//region Paths

/**
 Normalize a repository-relative path to `/` separators with no `.` or `..` segments.

 @param path - path with either host separators or `/`

 @returns normalized repository-relative path, empty for the repository root

 @example
 ```ts
 const crate = repositoryPathOf('package\\container-limit/core/');
 ```
 */
export function repositoryPathOf(path: string,): string {
  /**
   Paths in inputs may use the host separator already.
   */
  const slashPath = path.split(sep,)
    .join('/',);
  /**
   Normalized path, with a leading `./` removed.
   */
  const normalized = posix.normalize(slashPath,);
  return normalized === '.'
    ? ''
    : (normalized.startsWith('./',)
      ? normalized.slice(2,)
      : normalized);
}

/**
 Whether a folder is an ancestor of a path or the same folder.

 @param ancestor - repository-relative folder

 @param path - repository-relative path

 @returns true when the path lies at or under the folder

 @example
 ```ts
 const covered = folderCovers({ ancestor: 'package/app', path: 'package/app/src/lib.rs' });
 ```
 */
export function folderCovers({
  ancestor,
  path,
}: {
  readonly ancestor: string;
  readonly path: string;
},): boolean {
  if (ancestor === '') return true;
  return (path === ancestor) || path.startsWith(`${ancestor}/`,);
}

//endregion Paths

//region Repository implementations

/**
 Read the entries of one directory, or none when it cannot be listed.

 @param directory - absolute directory path

 @returns its entries, empty when the directory is unreadable
 */
function directoryEntriesAt(directory: string,): readonly Dirent[] {
  try {
    return readdirSync(
      directory,
      { withFileTypes: true, },
    );
  }
  catch (error: unknown) {
    void String(error,);
    return [];
  }
}

/**
 Read a checkout's files from disk.

 @param root - absolute repository root

 @returns a repository backed by the checkout

 @example
 ```ts
 const repository = diskCrateRepository({ root: '/repository' });
 ```
 */
export function diskCrateRepository({ root, }: { readonly root: string; },): CrateRepository {
  /**
   Cached file text by repository-relative path.
   */
  const textCache = new Map<string, string | typeof ABSENT_FILE>();
  /**
   Cached file lists by folder.
   */
  const fileListCache = new Map<string, readonly string[]>();
  /**
   Read one file's text.

   @param path - repository-relative file path

   @returns file text, or {@link ABSENT_FILE} when the file is not there
   */
  function readText(path: string,): string | typeof ABSENT_FILE {
    /**
     Cached answer, when the path was read before.
     */
    const cached = textCache.get(path,);
    if (cached !== undefined) return cached;
    /**
     Absolute path on disk.
     */
    const absolute = join(
      root,
      path,
    );
    try {
      /**
       Text of the file.
       */
      const text = readFileSync(
        absolute,
        'utf8',
      );
      textCache.set(
        path,
        text,
      );
      return text;
    }
    catch (error: unknown) {
      void String(error,);
      textCache.set(
        path,
        ABSENT_FILE,
      );
      return ABSENT_FILE;
    }
  }
  /**
   List every file under a folder.

   @param folder - repository-relative folder

   @returns repository-relative paths of its files, sorted
   */
  function filesUnder(folder: string,): readonly string[] {
    /**
     Normalized folder.
     */
    const normalized = repositoryPathOf(folder,);
    /**
     Cached answer, when there is one.
     */
    const cached = fileListCache.get(normalized,);
    if (cached !== undefined) return cached;
    /**
     Files found.
     */
    const files: string[] = [];
    /**
     Walk a directory, adding its files.

     @param directory - absolute directory path
     */
    function walk(directory: string,): void {
      /**
       Entries of the directory, or none when it is not readable.
       */
      const entries = directoryEntriesAt(directory,);
      for (const entry of entries) {
        /**
         Repository-relative path of the entry.
         */
        const relativePath = repositoryPathOf(relative(
          root,
          join(
            directory,
            entry.name,
          ),
        ),);
        if (entry.isDirectory()) {
          if (SKIPPED_DIRECTORY_NAMES.has(entry.name,)) continue;
          walk(join(
            directory,
            entry.name,
          ),);
        }
        else if (entry.isFile()) files.push(relativePath,);
      }
    }
    /**
     Absolute folder to walk.
     */
    const start = join(
      root,
      normalized,
    );
    if (existsSync(start,)) walk(start,);
    files.sort();
    fileListCache.set(
      normalized,
      files,
    );
    return files;
  }
  return {
    readText,
    filesUnder,
    hasFile(path: string,): boolean {
      return existsSync(join(
        root,
        path,
      ),);
    },
  };
}

/**
 Repository files held in memory, for unit tests and fixtures.

 @param files - file text keyed by repository-relative path

 @returns a repository backed by the record

 @example
 ```ts
 const repository = inMemoryCrateRepository({ 'package/lib/Cargo.toml': '' });
 ```
 */
export function inMemoryCrateRepository(
  files: Readonly<Record<string, string>>,
): CrateRepository {
  /**
   Normalized keys.
   */
  const normalizedFiles: Record<string, string> = {};
  for (const [path, text,] of Object.entries(files,))
    normalizedFiles[repositoryPathOf(path,)] = text;
  /**
   Every path in the fixture.
   */
  const paths = Object.keys(normalizedFiles,);
  return {
    readText(path: string,): string | typeof ABSENT_FILE {
      /**
       Text stored for the normalized path, when the fixture holds one.
       */
      const text = normalizedFiles[repositoryPathOf(path,)];
      return text === undefined
        ? ABSENT_FILE
        : text;
    },
    filesUnder(folder: string,): readonly string[] {
      /**
       Normalized folder to filter by.
       */
      const normalized = repositoryPathOf(folder,);
      return paths.filter(function isUnder(path,): boolean {
        return folderCovers({
          ancestor: normalized,
          path,
        },);
      },);
    },
    hasFile(path: string,): boolean {
      return Object.hasOwn(
        normalizedFiles,
        repositoryPathOf(path,),
      );
    },
  };
}

//endregion Repository implementations

/* oxlint-enable no-restricted-syntax/no-sync */
