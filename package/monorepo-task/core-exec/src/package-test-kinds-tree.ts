/**
 The files of a checkout, as the package test kinds check reads them.

 A tree is a list of repository-relative paths and a way to read one. The check takes a tree rather than a folder, so its
 tests plant packages in memory and its program reads the working copy. It imports `node:` builtins only, so the
 push-checks quick job can run it before any dependency is installed.

 @module
 */

import { isCiPath, } from './ci-repository-paths.ts';
import {
  lstat,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { runProgram, } from './ci-push-checks-program-run.ts';

//region The tree

/**
 One checkout as the check reads it.
 */
export type CheckoutTree = {
  /**
   Every tracked file, as a path from the repository root with forward slashes.
   */
  readonly paths: readonly string[];
  /**
   Reads one of those files.
   */
  readonly textOf: (path: string,) => Promise<string>;
};

/**
 How many files are read side by side, so a walk of thousands of files stays under the open file limit.
 */
const FILES_READ_SIDE_BY_SIDE = 64;

/**
 The `git ls-files --stage` modes that are files to read: a symbolic link and a submodule are not.
 */
const FILE_MODES: ReadonlySet<string> = new Set([
  '100644',
  '100755',
],);

/**
 The text of several files of a tree, read a bounded number at a time.

 @param tree - the checkout

 @param paths - the files to read

 @returns each path with its text

 @example
 ```ts
 await textsOf({ tree, paths: ['BUILD'] });
 ```
 */
export async function textsOf({
  tree,
  paths,
}: {
  readonly tree: CheckoutTree;
  readonly paths: readonly string[];
},): Promise<ReadonlyMap<string, string>> {
  /**
   The texts read so far.
   */
  const texts = new Map<string, string>();
  for (let at = 0; at < paths.length; at += FILES_READ_SIDE_BY_SIDE) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one bounded batch at a time is the point of this loop.
    await Promise.all(paths.slice(
      at,
      at + FILES_READ_SIDE_BY_SIDE,
    )
      .map(async function readOne(path,): Promise<void> {
        texts.set(
          path,
          await tree.textOf(path,),
        );
      },),);
  }
  return texts;
}

/**
 The paths of a `git ls-files --stage -z` listing that are files to read.

 @param listing - the listing, one `<mode> <object> <stage>\t<path>` record per NUL

 @returns each file's path

 @example
 ```ts
 trackedFilePathsOf({ listing: '100644 abc 0\ta.ts\0' }); // ['a.ts']
 ```
 */
export function trackedFilePathsOf({ listing, }: { readonly listing: string; },): readonly string[] {
  return listing.split('\0',)
    .flatMap(function pathOfRecord(record,): string[] {
      /**
       Where the record's path begins.
       */
      const tabAt = record.indexOf('\t',);
      if ((tabAt === (-1)) || (!FILE_MODES.has(record.slice(
        0,
        record.indexOf(' ',),
      ),))) return [];
      return [record.slice(tabAt + 1,),];
    },);
}

/**
 The files of a checkout on disk as a commit of everything would hold them: the tracked ones still there and the untracked
 ones Git does not ignore, read from the working copy. A new package is judged before it is added.

 @param root - the checkout's root folder

 @returns the tree

 @example
 ```ts
 await trackedTreeOf({ root: process.cwd() });
 ```
 */
export async function checkoutTreeOf({ root, }: { readonly root: string; },): Promise<CheckoutTree> {
  /**
   What one `git ls-files` call prints.

   @param flags - which files to list

   @returns the listing

   @example
   ```ts
   await listed(['--stage']);
   ```
   */
  async function listed(flags: readonly string[],): Promise<string> {
    /**
     The finished call.
     */
    const answer = await runProgram({
      program: 'git',
      args: [
        '-C',
        root,
        'ls-files',
        '-z',
        ...flags,
      ],
    },);
    if (answer.code !== 0) throw new Error(`git ls-files in ${root} ended with ${String(answer.code,)}: ${answer.stderr}`,);
    return answer.stdout;
  }
  /**
   The tracked entries with their modes, those deleted from the working copy, and the untracked files.
   */
  const [tracked, deleted, untracked,] = await Promise.all([
    listed(['--stage',],),
    listed(['--deleted',],),
    listed([
      '--others',
      '--exclude-standard',
    ],),
  ],);
  /**
   The files deleted from the working copy.
   */
  const gone = new Set(deleted.split('\0',),);
  /**
   The untracked paths that are files: a symbolic link or a nested repository is listed too.
   */
  const added = await Promise.all(untracked.split('\0',)
    .filter(function isNamed(path,): boolean {
      return (path !== '') && isCiPath(path,);
    },)
    .map(async function fileOrNothing(path,): Promise<readonly string[]> {
      return (await lstat(join(
        root,
        path,
      ),)).isFile()
        ? [path,]
        : [];
    },),);
  return {
    paths: [
      ...trackedFilePathsOf({ listing: tracked, },)
        .filter(function isThere(path,): boolean {
          return isCiPath(path,) && (!gone.has(path,));
        },),
      ...added.flat(),
    ],
    textOf: async function textOfCheckedOut(path,): Promise<string> {
      return await readFile(
        join(
          root,
          path,
        ),
        'utf8',
      );
    },
  };
}

/**
 A tree held in memory, for planting packages.

 @param files - each file's text by its path

 @returns the tree

 @example
 ```ts
 plantedTreeOf({ files: { 'package/a/b/package.json': '{}' } });
 ```
 */
export function plantedTreeOf({ files, }: { readonly files: Readonly<Record<string, string>>; },): CheckoutTree {
  return {
    paths: Object.keys(files,),
    textOf: async function textOfPlanted(path,): Promise<string> {
      /**
       The planted text.
       */
      const text = files[path];
      if (text === undefined) throw new Error(`no planted file at ${path}`,);
      return await Promise.resolve(text,);
    },
  };
}

//endregion The tree
