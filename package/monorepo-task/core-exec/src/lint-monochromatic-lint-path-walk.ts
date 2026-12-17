/**
 Finds the `.rs` files one `lint:monochromatic-lint` invocation selects from its path arguments.

 The linter reads supported source from an explicit file, from a directory walked under Git's ignore sources and its
 `--ignore-pattern` and `--ignore-path` exclusions, or from an unmatched glob expanded against its literal root. This
 module follows those three intakes and keeps only `.rs` files, because only those can select a Cargo package for the
 closure check that reads the offline cache.
 */

import spawn, { SubprocessError, } from 'nano-spawn';
import type { Dirent, } from 'node:fs';
import {
  readdir,
  stat,
} from 'node:fs/promises';
import {
  extname,
  join,
  matchesGlob,
  relative,
  resolve,
} from 'node:path';

/**
 Tells whether a file name ends in the extension the linter reads as Rust.

 @param path - path or file name

 @returns true when its extension is exactly `.rs`

 @example
 ```ts
 isRustPath('src/main.rs'); // true
 ```
 */
export function isRustPath(path: string,): boolean {
  return (path !== '') && (extname(path,) === '.rs');
}

/**
 Tells whether a path token carries one of the four glob punctuation characters the linter expands.

 @param token - path word from the command line

 @returns true when the linter would try to expand the word as a glob

 @example
 ```ts
 hasGlob('src/*.rs'); // true
 ```
 */
export function hasGlob(token: string,): boolean {
  return [
    '*',
    '?',
    '[',
    '{',
  ].some(function present(character,) {
    return token.includes(character,);
  },);
}

/**
 Expands a trailing-slash exclusion and removes its leading slash so it matches a relative path.

 @param pattern - exclusion pattern as written

 @returns the pattern in the relative form matchesGlob expects

 @example
 ```ts
 relativePatternOf('generated/'); // 'generated/**'
 ```
 */
function relativePatternOf(pattern: string,): string {
  /**
   The pattern with a trailing slash expanded to the directory's descendants.
   */
  const expanded = pattern.endsWith('/',) ? `${pattern}**` : pattern;
  return expanded.startsWith('/',) ? expanded.slice(1,) : expanded;
}

/**
 Tells whether one file is excluded by the walk's traversal patterns.

 @param file - absolute file path

 @param cwd - working directory the patterns are relative to

 @param patterns - exclusion globs

 @returns true when the linter's walk would skip the file

 @example
 ```ts
 isIgnoredByPattern({ file: '/repo/node_modules/x.rs', cwd: '/repo', patterns: ['generated'] }); // false
 ```
 */
export function isIgnoredByPattern({
  file,
  cwd,
  patterns,
}: {
  readonly file: string;
  readonly cwd: string;
  readonly patterns: readonly string[];
},): boolean {
  return patterns.some(function matches(pattern,) {
    return matchesGlob(
      relative(
        cwd,
        file,
      ),
      relativePatternOf(pattern,),
    );
  },);
}

/**
 Reads a directory's entries, treating an unreadable directory as empty.

 @param directory - absolute directory path

 @returns the entries, or an empty list when the directory cannot be read

 @example
 ```ts
 await directoryEntriesOf('/repo/package/wg/cli-quicker-exempt');
 ```
 */
async function directoryEntriesOf(directory: string,): Promise<Dirent[]> {
  try {
    return await readdir(
      directory,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    if (Error.isError(error,)) return [];
    throw error;
  }
}

/**
 Lists one directory's files through Git, which applies the repository's ignore sources.

 @param directory - absolute directory to list

 @param pathspec - Git pathspec, `.` for the directory's files or a glob pathspec for a pattern

 @returns NUL-separated listing entries

 @throws {@link SubprocessError} When Git cannot list the directory

 @example
 ```ts
 await gitListingOf({ directory: '/repo/package/wg/cli-quicker-exempt', pathspec: '.' });
 ```
 */
export async function gitListingOf({
  directory,
  pathspec,
}: {
  readonly directory: string;
  readonly pathspec: string;
},): Promise<readonly string[]> {
  /**
   Git's NUL-separated output, read from the directory so relative paths need no translation.
   */
  const listing = await spawn(
    'git',
    [
      'ls-files',
      '-z',
      '--cached',
      '--others',
      '--exclude-standard',
      '--',
      pathspec,
    ],
    { cwd: directory, },
  );
  return listing.stdout
    .split('\0',);
}

/**
 Lists the `.rs` files under one directory through Git's ignore sources.

 @param directory - absolute directory to list

 @returns absolute `.rs` paths Git reports as tracked or untracked but not ignored

 @throws {@link SubprocessError} When Git cannot list the directory

 @example
 ```ts
 await gitRustFiles({ directory: '/repo/package/wg/cli-quicker-exempt' });
 ```
 */
async function gitRustFiles({ directory, }: { readonly directory: string; },): Promise<readonly string[]> {
  return (await gitListingOf({
    directory,
    pathspec: '.',
  },))
    .filter(function rust(path,) {
      return isRustPath(path,);
    },)
    .map(function absolutePath(path,) {
      return resolve(
        directory,
        path,
      );
    },);
}

/**
 Walks a directory without Git, skipping `.git`, and `node_modules` unless traversal ignores are off.

 @param directory - absolute directory to walk

 @param noIgnore - whether the linter disabled its standard traversal filters

 @returns absolute `.rs` paths under the directory

 @example
 ```ts
 await walkRustFiles({ directory: '/repo/package/wg/cli-quicker-exempt', noIgnore: false });
 ```
 */
async function walkRustFiles({
  directory,
  noIgnore,
}: {
  readonly directory: string;
  readonly noIgnore: boolean;
},): Promise<readonly string[]> {
  return (await Promise.all(
    (await directoryEntriesOf(directory,)).map(async function entryFiles(entry,) {
      if ((entry.name === '.git') || ((!noIgnore) && (entry.name === 'node_modules'))) return [];
      if (entry.isDirectory()) {
        return await walkRustFiles({
          directory: join(
            directory,
            entry.name,
          ),
          noIgnore,
        },);
      }
      return entry.isFile() && isRustPath(entry.name,) ? [join(
        directory,
        entry.name,
      ),] : [];
    },),
  )).flat();
}

/**
 Lists the `.rs` files of one directory input, using Git before falling back to its own walk.

 @param directory - absolute directory input

 @param noIgnore - whether the linter disabled its standard traversal filters

 @param patterns - exclusion globs the walk applies

 @param cwd - working directory the exclusion patterns are relative to

 @returns absolute `.rs` paths the linter's walk would select

 @example
 ```ts
 await rustFilesInDirectory({ directory, noIgnore: false, patterns: [], cwd: '/repo' });
 ```
 */
export async function rustFilesInDirectory({
  directory,
  noIgnore,
  patterns,
  cwd,
}: {
  readonly directory: string;
  readonly noIgnore: boolean;
  readonly patterns: readonly string[];
  readonly cwd: string;
},): Promise<readonly string[]> {
  if (noIgnore) return await walkRustFiles({
    directory,
    noIgnore: true,
  },);
  try {
    return (await gitRustFiles({ directory, },)).filter(function notIgnored(file,) {
      return !isIgnoredByPattern({
        file,
        cwd,
        patterns,
      },);
    },);
  }
  catch (error) {
    if (!(error instanceof SubprocessError)) throw error;
    return (await walkRustFiles({
      directory,
      noIgnore: false,
    },)).filter(function notIgnored(file,) {
      return !isIgnoredByPattern({
        file,
        cwd,
        patterns,
      },);
    },);
  }
}
