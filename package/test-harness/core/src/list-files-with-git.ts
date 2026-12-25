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
 sparse checkout left out.

 @module
 */

import { execFile, } from 'node:child_process';
import { existsSync, } from 'node:fs';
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
 Status tag `git ls-files -t --deleted` puts before a path that is in the index
 and not in the working folder.
 */
const TAG_OF_A_DELETED_FILE = 'R';

/**
 Status tag before a path the index marks as not to be looked for in the
 working folder, as a sparse checkout marks what it leaves out. Such a path may
 still be there, so it is looked for.
 */
const TAG_OF_A_SKIPPED_FILE = 'S';

/**
 Characters of a record before its path: the tag and the space after it.
 */
const TAG_AND_SPACE = 2;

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
   One record to a path: its tag, a space, the path, and a null character.
   */
  const { stdout, } = await run(
    'git',
    [
      '-C',
      repositoryRoot,
      'ls-files',
      '-z',
      '-t',
      '--cached',
      '--deleted',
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
  /**
   Records of the listing, without the empty text after the last one.
   */
  const records = stdout.split('\0',)
    .filter(function holdsAPath(record,): boolean {
      return record !== '';
    },);
  /**
   Paths Git names that the working folder does not hold.
   */
  const absent = new Set(
    records
      .filter(function isAbsent(record,): boolean {
        /**
         Status tag of the record.
         */
        const tag = record.charAt(0,);
        return (tag === TAG_OF_A_DELETED_FILE)
          || ((tag === TAG_OF_A_SKIPPED_FILE) && (!existsSync(join(
            repositoryRoot,
            pathOfRecord(record,),
          ),)));
      },)
      .map(pathOfRecord,),
  );
  // A path with several stages of a merge is named once for each.
  return [...new Set(records.map(pathOfRecord,),),]
    .filter(function isPresent(path,): boolean {
      return !absent.has(path,);
    },)
    .toSorted();
}

/**
 Path of one record of the listing.

 @param record - Tag, space and path

 @returns The path

 @example
 ```ts
 pathOfRecord('H package/a/b/BUILD',); // 'package/a/b/BUILD'
 ```
 */
function pathOfRecord(record: string,): string {
  return record.slice(TAG_AND_SPACE,);
}

//endregion Listing
