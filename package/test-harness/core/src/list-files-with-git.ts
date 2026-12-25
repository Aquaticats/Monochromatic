/**
 The files of a repository as Git lists them, for a test or a tool that would
 otherwise walk folders to find them.

 A walk below `package/` lists every folder of every installed dependency and
 build tree there before it can leave any of them out. Git answers from its
 index instead. Asked for tracked files it lists no folder. Asked for new files
 too it lists every folder it does not ignore under the fixed beginning of the
 pathspecs, which below `package/` is thousands of folders: ask for new files
 only where a file must count before it is added. Where every file sought is at
 one depth, a glob of that depth lists fewer folders than that.

 Which of the two a caller asks for changes what it sees, so each call says:

 - `'tracked'`: what Git holds. A file that was written and not yet added is
   not there.
 - `'tracked-and-new'`: also new files that no ignore rule covers, which is
   what a check wants that should fail before the file is added.

 Neither holds an ignored file, a file deleted from the working folder, or one a
 sparse checkout left out. That is looked up here, a path at a time, and not
 asked of Git: with `--deleted` and a pathspec that excludes, Git stats every
 file of its index before it matches any, 40,247 stats for 317 `BUILD` files
 below `package/` on 2026-12-25.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { execFile, } from 'node:child_process';
import { lstatSync, } from 'node:fs';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

//region Listing

/**
 Which files Git is asked for.
 */
export type FilesAskedFor = 'tracked' | 'tracked-and-new';

/**
 Most characters of one listing: far more than the paths of a repository of a
 million files take.
 */
const LONGEST_LISTING = 1 << 28;

/**
 Variables that would turn Git from the folder it is given to another
 repository or index, as they are set for the programs a Git hook starts.
 */
const VARIABLES_THAT_REDIRECT_GIT: readonly string[] = [
  'GIT_COMMON_DIR',
  'GIT_DIR',
  'GIT_INDEX_FILE',
  'GIT_OBJECT_DIRECTORY',
  'GIT_WORK_TREE',
];

/**
 Logger of the listings.
 */
const loggerForListing = tagged({ tag: 'files Git lists', },);

/**
 Runs Git and waits for what it prints.
 */
const run = promisify(execFile,);

/**
 This process's environment without the variables that redirect Git.

 @returns Environment the listing runs in

 @example
 ```ts
 environmentOfTheListing();
 ```
 */
function environmentOfTheListing(): NodeJS.ProcessEnv {
  return Object.fromEntries(
    Object.entries(process.env,)
      .filter(function keepsGitWhereAsked([name,],): boolean {
        return !VARIABLES_THAT_REDIRECT_GIT.includes(name,);
      },),
  );
}

/**
 Whether a caught value is a file system error with a code.

 @param error - Caught value

 @returns Whether it has one

 @example
 ```ts
 isNodeError(error,);
 ```
 */
function isNodeError(error: unknown,): error is NodeJS.ErrnoException {
  return Error.isError(error,) && ('code' in error);
}

/**
 Whether the working folder holds something at a path Git listed. A link counts
 as itself, so a tracked link that leads nowhere is held.

 @param path - Absolute path

 @returns Whether something is there

 @throws Error when the path cannot be looked up for another reason

 @example
 ```ts
 isInWorkingFolder('/repo/package/a/b/BUILD',);
 ```
 */
function isInWorkingFolder(path: string,): boolean {
  try {
    return lstatSync(
      path,
      { throwIfNoEntry: false, },
    ) !== undefined;
  }
  catch (error) {
    // A folder on the way to the path is a file now.
    if (!(isNodeError(error,) && (error.code === 'ENOTDIR')))
      throw error;
    loggerForListing.debug(`Git lists ${path}, and nothing is there: ${error.message}`,);
    return false;
  }
}

/**
 Lists files of a repository as Git knows them.

 @param repositoryRoot - Absolute path of the top folder of the working tree

 @param filesAskedFor - Tracked files only, or also new files no ignore rule covers

 @param pathspecs - Git pathspecs that narrow the listing, such as
 `:(glob)package/**\/BUILD`; none lists every file

 @returns Paths relative to the repository root, with `/` between folders, sorted

 @throws Error when the folder is not in a working tree or Git cannot list it

 @example
 ```ts
 await listFilesWithGit({
   repositoryRoot: '/repo',
   filesAskedFor: 'tracked',
   pathspecs: [':(glob)package/*\/*\/BUILD',],
 },);
 ```
 */
export async function listFilesWithGit({
  repositoryRoot,
  filesAskedFor,
  pathspecs = [],
}: {
  readonly repositoryRoot: string;
  readonly filesAskedFor: FilesAskedFor;
  readonly pathspecs?: readonly string[];
},): Promise<readonly string[]> {
  /**
   One path, and a null character after it.
   */
  const { stdout, } = await run(
    'git',
    [
      '-C',
      repositoryRoot,
      'ls-files',
      '-z',
      '--cached',
      ...((filesAskedFor === 'tracked-and-new') ? [
        '--others',
        '--exclude-standard',
      ] : []),
      '--',
      ...pathspecs,
    ],
    {
      encoding: 'utf8',
      env: environmentOfTheListing(),
      maxBuffer: LONGEST_LISTING,
    },
  );
  // A path with several stages of a merge is named once for each.
  return [...new Set(stdout.split('\0',),),]
    .filter(function isHeld(path,): boolean {
      return (path !== '') && isInWorkingFolder(join(
        repositoryRoot,
        path,
      ),);
    },)
    .toSorted();
}

//endregion Listing
