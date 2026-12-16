/**
 Reading the main checkout a linked worktree belongs to, so the history the check reads describes the tree the daily
 update's timer actually updates.

 The install task refuses a linked worktree for the same reason (`daily-update-timer-install-logic.ts`): the units name
 one absolute path, and that path is the main checkout. The walk here reads the filesystem only, never a Git command,
 because an agent's `git` is a wrapper whose own notices would then have to be parsed out of the answer.

 @module
 */

import {
  readFile,
  stat,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

//region Constants

/**
 The entry that names a checkout or points at one.
 */
const GIT_ENTRY = '.git';

/**
 Prefix of the pointer file a linked worktree carries instead of a directory.
 */
const GITDIR_PREFIX = 'gitdir: ';

/**
 Path segment that marks a worktree's own git directory inside the common one.
 */
const WORKTREES_SEGMENT = '/worktrees/';

/**
 Suffix of the common git directory itself, which the main checkout's path ends before.
 */
const GIT_DIRECTORY_SUFFIX = '/.git';

//endregion

//region What one directory says

/**
 What a directory's `.git` entry is.
 */
type GitEntry =
  | {
    readonly kind: 'directory';
  }
    | {
      readonly kind: 'pointer';
    /**
     What the pointer file names.
     */
      readonly gitdir: string;
    }
    | {
      readonly kind: 'none';
    };

/**
 Reads a checkout's `.git` entry, telling a directory from a pointer file.

 @param directory - the directory whose entry is read

 @returns which of the three it is, and the path a pointer names

 @throws Error when the entry exists but cannot be read, which is neither absent nor a pointer
 */
async function gitEntryOf(directory: string,): Promise<GitEntry> {
  /**
   The entry's own path.
   */
  const entry = join(
    directory,
    GIT_ENTRY,
  );
  /**
   Which of the three things the entry is.
   */
  const kind = await entryKindOf(entry,);
  if (kind === 'none')
    return { kind: 'none', };
  if (kind === 'directory')
    return { kind: 'directory', };
  /**
   The pointer file's text.
   */
  const text = await readFile(
    entry,
    'utf8',
  );
  for (const line of text.split('\n',)) {
    /**
     The line without the padding a writer may leave.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith(GITDIR_PREFIX,))
      continue;
    /**
     The path the pointer names.
     */
    const gitdir = trimmed.slice(GITDIR_PREFIX.length,)
      .trim();
    if (gitdir !== '')
      return {
        kind: 'pointer',
        gitdir,
      };
  }
  return { kind: 'none', };
}

/**
 Tells whether a failed filesystem call found nothing there.

 @param error - the value the call rejected with

 @returns true only for the operating system's own "no such file or directory"
 */
function isMissingPath(error: unknown,): boolean {
  return ((typeof error) === 'object') && (error !== null)
    && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 Tells whether a path is a directory, a file, or nothing at all.

 @param path - the path to look at

 @returns which of the three it is

 @throws Error when the path exists but cannot be inspected, which is neither absent nor a file
 */
async function entryKindOf(path: string,): Promise<'directory' | 'file' | 'none'> {
  try {
    /**
     What the path is, as the filesystem reports it.
     */
    const stats = await stat(path,);
    return stats.isDirectory() ? 'directory' : 'file';
  }
  catch (error) {
    if (!isMissingPath(error,))
      throw error;
    return 'none';
  }
}

/**
 Reads the main checkout a git directory belongs to.

 A worktree's git directory is `<main>/<.git>/worktrees/<name>`, so the path before the worktree segment is the main
 checkout. A git directory that is not a worktree's own, `<main>/<.git>`, is the main checkout's, so its parent is.

 @param gitdir - the path the pointer names, already resolved

 @returns the main checkout, or the empty string when the path is neither shape
 */
function mainCheckoutFromGitdir(gitdir: string,): string {
  /**
   Where the worktree segment starts, or -1 when the path has none.
   */
  const worktreesAt = gitdir.indexOf(WORKTREES_SEGMENT,);
  /**
   The common git directory the checkout's path ends before, which is also where a worktree's git directory sits.
   */
  const common = (worktreesAt === (-1))
    ? gitdir
    : (function commonOfWorktree(): string {
      /**
       What follows the worktree segment, which is the worktree's name and nothing more.
       */
      const name = gitdir.slice(worktreesAt + WORKTREES_SEGMENT.length,);
      return ((name === '') || name.includes('/',)) ? '' : gitdir.slice(
        0,
        worktreesAt,
      );
    })();
  if (!common.endsWith(GIT_DIRECTORY_SUFFIX,))
    return '';
  return common.slice(
    0,
    common.length - GIT_DIRECTORY_SUFFIX.length,
  );
}

//endregion

//region The walk

/**
 Walks up from one directory, answering the main checkout the first usable `.git` entry names.

 @param directory - where this step of the walk stands

 @returns the main checkout, or the empty string when the walk reaches the filesystem root without one
 */
async function checkoutAt(directory: string,): Promise<string> {
  /**
   What this directory's `.git` entry is.
   */
  const entry = await gitEntryOf(directory,);
  if (entry.kind === 'directory')
    return directory;
  if (entry.kind === 'pointer') {
    /**
     The main checkout the pointer names, or the empty string when it names another shape.
     */
    const main = mainCheckoutFromGitdir(resolve(
      directory,
      entry.gitdir,
    ),);
    if (main !== '')
      return main;
  }
  /**
   The directory above this one, which is this one at the filesystem root.
   */
  const parent = dirname(directory,);
  return (parent === directory) ? '' : await checkoutAt(parent,);
}

/**
 Reads the main checkout that holds a linked worktree, so the history read describes the tree the timer updates.

 @param start - the path to start from, a worktree or the main checkout itself

 @returns the main checkout, or the start itself when no `.git` entry is met

 @throws Error when a `.git` entry exists but cannot be read

 @example
 ```ts
 await mainCheckoutOf({ start: '/r/.claude/worktrees/wt' }); // '/r'
 ```
 */
export async function mainCheckoutOf({ start, }: {
  /**
   The path to start the walk from.
   */
  readonly start: string;
},): Promise<string> {
  /**
   The absolute path the walk starts at.
   */
  const beginning = resolve(start,);
  /**
   The main checkout the walk found, or the empty string when it found none.
   */
  const main = await checkoutAt(beginning,);
  return (main === '') ? beginning : main;
}

//endregion
