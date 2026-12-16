/**
 Host-side list of the repository files a shard container copies into its
 work tree.
 
 Copying the whole checkout fails once ignored build output and nested
 agent worktrees push it past the container's work-tree tmpfs, so the host
 asks git which files are source: tracked files plus untracked files that
 are not ignored (uncommitted edits stay under test).
 
 @example
 ```ts
 const list = await listSourceFiles({ repoRoot });
 ```
 */

import spawn from 'nano-spawn';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { RSYNC_EXCLUDES, } from '../container/worktree.ts';

/**
 Module logger for the source file list.
 */
const l = tagged({ tag: 'mutation-test', },);

/**
 Directory names the shard rsync excludes, derived from its patterns so both
 sides agree on what a listed path may not sit under.
 */
const EXCLUDED_DIRECTORY_NAMES: ReadonlySet<string> = new Set(
  RSYNC_EXCLUDES.map(function directoryName(pattern,): string {
    return pattern.split('/')
      .at(-1,)
      ?? pattern;
  },),
);

/**
 Finds every excluded directory segment in a repository-relative path.
 
 @param path - Listed repository-relative source path.
 
 @returns Excluded directory segments in order, empty when none matches.
 
 @example
 ```ts
 excludedDirectoriesOf('package/a/output/file.ts');
 // ['output']
 ```
 */
function excludedDirectoriesOf(path: string,): readonly string[] {
  return path.split('/')
    .filter(function isExcluded(segment,): boolean {
      return EXCLUDED_DIRECTORY_NAMES.has(segment,);
    },);
}

/**
 Computes the NUL-separated list of source files under a repository root.
 
 Tracked files deleted in the working tree stay listed, because git reports
 the index; the copy step tolerates missing entries. NUL separation keeps
 paths holding spaces or newlines intact. Paths that are not valid UTF-8 are
 lossy in the decoded output and end up missing from the copy.
 
 @param options - Repository root to list.
 
 @returns Repository-root-relative paths, each followed by one NUL byte;
 empty when the repository holds no source files.
 
 @throws SubprocessError when `git ls-files` fails, for example when the root
 is not a git repository.

 @throws Error when a listed path lies under a directory the shard copy excludes.
 
 @example
 ```ts
 const list = await listSourceFiles({ repoRoot: '/repo' });
 ```
 */
export async function listSourceFiles(options: {
  readonly repoRoot: string;
},): Promise<string> {
  /**
   Logger scoped to this listing.
   */
  const rl = tagged({
    tag: listSourceFiles.name,
    l,
  },);
  rl.debug(`listing source files under ${options.repoRoot}`,);
  /**
   Subprocess result holding git's NUL-separated paths.
   */
  const result = await spawn(
    'git',
    [
      '-C',
      options.repoRoot,
      'ls-files',
      '-z',
      '--cached',
      '--others',
      '--exclude-standard',
    ],
    { cwd: options.repoRoot, },
  );
  /**
   Split output: every path ends in a NUL, so the last segment is empty.
   */
  const entries = result.stdout
    .split('\0',);
  /**
   First listed path whose directory would be dropped by the shard copy.
   */
  const conflict = entries
    .find(function underExcludedDirectory(path,): boolean {
      /**
       Excluded directory segments in this listed path.
       */
      const excluded = excludedDirectoriesOf(path,);
      return (path !== '') && (excluded.at(0,) !== undefined);
    },);

  if (conflict !== undefined)
    throw new Error(
      `source path ${conflict} lies under excluded directory ${excludedDirectoriesOf(conflict,)
        .join(', ',)}; the shard work-tree copy would drop it, so move the path out of that directory before running mutation tests`,
    );

  rl.info(`${String(entries.length - 1,)} source files listed under ${options.repoRoot}`,);
  return result.stdout;
}
