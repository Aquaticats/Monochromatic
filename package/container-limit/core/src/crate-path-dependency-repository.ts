/**
 Repository files a crate dependency reader asks about, backed by a checkout or by an in-memory fixture.
 */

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

//region Shapes

/**
 The files of a repository the reader can ask about, by repository-relative path.
 */
export type CrateRepository = {
  /**
   Read one file's text, or nothing when it does not exist.
   */
  readonly readText: (path: string,) => string | undefined;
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
 Directory names a crate's own sources never need read from.
 */
const SKIPPED_DIRECTORY_NAMES: ReadonlySet<string> = new Set([
  '.git',
  'dist',
  'node_modules',
  'target',
]);

/**
 Normalize a repository-relative path to `/` separators with no `.` or `..` segments.

 @param path - path with either host separators or `/`

 @returns normalized repository-relative path, empty for the repository root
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
 Read a checkout's files from disk.

 @param root - absolute repository root

 @returns a repository backed by the checkout
 */
export function diskCrateRepository({ root, }: { readonly root: string; },): CrateRepository {
  /**
   Cached file text by repository-relative path.
   */
  const textCache = new Map<string, string | undefined>();
  /**
   Cached file lists by folder.
   */
  const fileListCache = new Map<string, readonly string[]>();
  /**
   Read one file's text.
   */
  function readText(path: string,): string | undefined {
    if (textCache.has(path,)) return textCache.get(path,);
    /**
     Absolute path on disk.
     */
    const absolute = join(root, path,);
    try {
      const text = readFileSync(absolute, 'utf8',);
      textCache.set(path, text,);
      return text;
    }
    catch (error: unknown) {
      void String(error,);
      textCache.set(path, undefined,);
      return undefined;
    }
  }
  /**
   List every file under a folder.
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
     */
    function walk(directory: string,): void {
      /**
       Entries of the directory, or none when it is not readable.
       */
      const entries = (function entriesOf(): readonly import('node:fs').Dirent[] {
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
      })();
      for (const entry of entries) {
        /**
         Repository-relative path of the entry.
         */
        const relativePath = repositoryPathOf(relative(
          root,
          join(directory, entry.name,),
        ),);
        if (entry.isDirectory()) {
          if (SKIPPED_DIRECTORY_NAMES.has(entry.name,)) continue;
          walk(join(directory, entry.name,),);
        }
        else if (entry.isFile()) files.push(relativePath,);
      }
    }
    /**
     Absolute folder to walk.
     */
    const start = join(root, normalized,);
    if (existsSync(start,)) walk(start,);
    files.sort();
    fileListCache.set(normalized, files,);
    return files;
  }
  return {
    readText,
    filesUnder,
    hasFile(path: string,): boolean {
      return existsSync(join(root, path,),);
    },
  };
}

/**
 Repository files held in memory, for unit tests and fixtures.

 @param files - file text keyed by repository-relative path

 @returns a repository backed by the record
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
    readText(path: string,): string | undefined {
      return normalizedFiles[repositoryPathOf(path,)];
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
