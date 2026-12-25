/**
 The files of a repository as Git lists them, for a test or a tool that would
 otherwise walk folders to find them.

 A walk below `package/` lists every source folder there, every build output it
 is not told to leave out, and every installed dependency when it is told
 nothing. Git answers from its index instead. Asked for tracked files it lists
 no folder. Asked for new files too it lists every folder it does not ignore
 under the fixed beginning of the pathspecs, which below `package/` is
 thousands of folders: ask for new files only where a file must count before it
 is added. Where every file sought is at one depth, a glob of that depth lists
 fewer folders than that.

 Which of the two a caller asks for changes what it sees, so each call says:

 - `'tracked'`: what Git holds. A file that was written and not yet added is
   not there.
 - `'tracked-and-new'`: also new files that no ignore rule covers, which is
   what a check wants that should fail before the file is added.

 Neither holds an ignored file, a file deleted from the working folder, or one a
 sparse checkout left out. That is looked up here, a path at a time, and not
 asked of Git: with `--deleted`, Git stats every file of its index below the
 fixed beginning its pathspecs share, before it matches any, once one of them
 excludes: 40,247 stats for 317 `BUILD` files below `package/` on 2026-12-25.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { lstat, } from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

//region Listing

/**
 Which files Git is asked for.
 */
export type FilesAskedFor = 'tracked' | 'tracked-and-new';

/**
 Variables that would turn Git from the folder it is given to another
 repository or index, as they are set for the programs a Git hook starts.
 */
const VARIABLES_THAT_REDIRECT_GIT: ReadonlySet<string> = new Set([
  'GIT_COMMON_DIR',
  'GIT_DIR',
  'GIT_INDEX_FILE',
  'GIT_OBJECT_DIRECTORY',
  'GIT_WORK_TREE',
],);

/**
 Codes of a lookup that finds nothing at a path: no such entry, or a folder on
 the way to it that is a file now.
 */
const CODES_OF_NOTHING_THERE: ReadonlySet<string> = new Set([
  'ENOENT',
  'ENOTDIR',
],);

/**
 This process's environment without the variables that redirect Git.

 @returns Environment the listing runs in

 @example
 ```ts
 environmentOfTheListing();
 ```
 */
function environmentOfTheListing(): NodeJS.ProcessEnv {
  /**
   Copy the listing may change.
   */
  const environment: NodeJS.ProcessEnv = { ...process.env, };
  for (const name of VARIABLES_THAT_REDIRECT_GIT) {
    Reflect.deleteProperty(
      environment,
      name,
    );
  }
  return environment;
}

/**
 What `git ls-files -z` prints in a working tree.

 @param repositoryRoot - Absolute path of the top folder of the working tree

 @param args - Arguments after `ls-files -z`

 @returns Each path followed by a null character

 @throws Error when Git cannot start or ends with another status than 0

 @example
 ```ts
 await listingGitPrints({ repositoryRoot: '/repo', args: ['--cached',], },);
 ```
 */
async function listingGitPrints({
  repositoryRoot,
  args,
}: {
  readonly repositoryRoot: string;
  readonly args: readonly string[];
},): Promise<string> {
  /**
   Git listing.
   */
  const child = spawn(
    'git',
    [
      '-C',
      repositoryRoot,
      'ls-files',
      '-z',
      ...args,
    ],
    {
      env: environmentOfTheListing(),
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Both streams, read while the run ends, which rejects when Git cannot start.
   */
  const [listing, complaint,] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  if (child.exitCode !== 0) {
    throw new Error(
      `git ls-files in ${repositoryRoot} ended with status ${String(child.exitCode,)} `
        .concat(`and signal ${String(child.signalCode,)}: ${complaint}`,),
    );
  }
  return listing;
}

/**
 Whether a lookup failed because nothing is at the path.

 @param reason - What the lookup was rejected with

 @returns Whether nothing is there

 @example
 ```ts
 isNothingThere(reason,);
 ```
 */
function isNothingThere(reason: unknown,): boolean {
  return Error.isError(reason,)
    && ('code' in reason)
    && ((typeof reason.code) === 'string')
    && CODES_OF_NOTHING_THERE.has(reason.code,);
}

/**
 The listed paths the working folder holds. A link counts as itself, so a
 tracked link that leads nowhere is held.

 @param repositoryRoot - Absolute path of the top folder of the working tree

 @param paths - Paths relative to it

 @returns Those with something at them, in the order given

 @throws Error when a path cannot be looked up for another reason

 @example
 ```ts
 await pathsHeld({ repositoryRoot: '/repo', paths: ['package/a/b/BUILD',], },);
 ```
 */
async function pathsHeld({
  repositoryRoot,
  paths,
}: {
  readonly repositoryRoot: string;
  readonly paths: readonly string[];
},): Promise<readonly string[]> {
  /**
   One lookup for each path.
   */
  const lookups = await Promise.allSettled(paths.map(async function lookUp(path: string,): Promise<string> {
    await lstat(join(
      repositoryRoot,
      path,
    ),);
    return path;
  },),);
  return lookups.flatMap(function held(lookup,): readonly string[] {
    if (lookup.status === 'fulfilled')
      return [lookup.value,];
    if (isNothingThere(lookup.reason,))
      return [];
    throw new Error(
      `cannot look up a path Git lists in ${repositoryRoot}`,
      { cause: lookup.reason, },
    );
  },);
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
   Each path the index or the folders hold, a null character after it.
   */
  const listing = await listingGitPrints({
    repositoryRoot,
    args: [
      '--cached',
      ...((filesAskedFor === 'tracked-and-new') ? [
        '--others',
        '--exclude-standard',
      ] : []),
      '--',
      ...pathspecs,
    ],
  },);
  // A path with several stages of a merge is named once for each.
  return (await pathsHeld({
    repositoryRoot,
    paths: [...new Set(listing.split('\0',),),]
      .filter(function isPath(path,): boolean {
        return path !== '';
      },),
  },))
    .toSorted();
}

//endregion Listing
