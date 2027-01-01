/**
 What a Pants task declares it reads, as the generated `BUILD` files say it: the test support of the suites that compare a
 check's selection with what its tasks declare.

 The reader follows `execution_dependencies` from the task's target and collects every `sources` and
 `workspace_invalidation_sources` glob on the way, with the push checks' own reader of `BUILD` files.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  addressOf,
  closureInputsOf,
  targetsIn,
  type BuildTarget,
  type TargetAddress,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

/**
 The targets of the root `BUILD` file and of every package's, by folder, the root's under the empty folder.

 @param root - the checkout's own folder

 @returns each folder's targets

 @example
 ```ts
 await targetsOfCheckout(process.cwd());
 ```
 */
async function targetsOfCheckout(root: string,): Promise<ReadonlyMap<string, ReadonlyMap<string, BuildTarget>>> {
  /**
   The package category folders.
   */
  const categories = await readdir(
    join(
      root,
      'package',
    ),
    { withFileTypes: true, },
  );
  /**
   Every package folder.
   */
  const folders = (await Promise.all(categories.filter(function isFolder(entry,): boolean {
    return entry.isDirectory();
  },)
    .map(async function foldersOfCategory(category,): Promise<readonly string[]> {
      /**
       The entries of one category.
       */
      const entries = await readdir(
        join(
          root,
          'package',
          category.name,
        ),
        { withFileTypes: true, },
      );
      return entries.filter(function isFolder(entry,): boolean {
        return entry.isDirectory();
      },)
        .map(function folderOfEntry(entry,): string {
          return `package/${category.name}/${entry.name}`;
        },);
    },),)).flat();
  return new Map(
    await Promise.all([
      '',
      ...folders,
    ].map(async function targetsOfFolder(folder: string,): Promise<readonly [
      string,
      ReadonlyMap<string, BuildTarget>
    ]> {
    /**
     The folder's own entries, which say whether it holds a `BUILD` file.
     */
      const entries = await readdir(join(
        root,
        folder,
      ),);
      return [
        folder,
        entries.includes('BUILD',)
          ? targetsIn(await readFile(
            join(
              root,
              folder,
              'BUILD',
            ),
            'utf8',
          ),)
          : new Map<string, BuildTarget>(),
      ];
    },),),);
}

/**
 The checkouts already read, so a suite that asks about many tasks reads each `BUILD` file once.
 */
const readCheckouts = new Map<string, Promise<ReadonlyMap<string, ReadonlyMap<string, BuildTarget>>>>();

/**
 Every glob a set of tasks declares as input, as repository-relative globs.

 @param root - the checkout's own folder

 @param tasks - task addresses as the workflow writes them, such as `//package/logger/core:test:unit`

 @returns each glob once

 @throws {@link Error} when a task or one of its dependencies names no target

 @example
 ```ts
 await declaredInputsOf({ root, tasks: ['//package/logger/core:build'] });
 ```
 */
export async function declaredInputsOf({
  root,
  tasks,
}: {
  readonly root: string;
  readonly tasks: readonly string[];
},): Promise<readonly string[]> {
  /**
   This checkout's targets, read once.
   */
  const read = readCheckouts.get(root,) ?? targetsOfCheckout(root,);
  readCheckouts.set(
    root,
    read,
  );
  /**
   The targets by folder.
   */
  const targets = await read;
  return closureInputsOf({
    starts: tasks.map(function targetOfTask(task: string,): TargetAddress {
      /**
       The task's address, whose name may hold further colons.
       */
      const address = addressOf({
        from: '',
        address: task,
      },);
      // A task's own name joins its parts with a dot in its target's name.
      return {
        folder: address.folder,
        name: address.name
          .replaceAll(
          ':',
          '.',
          ),
      };
    },),
    targetsOf: function targetsOfFolder(folder: string,): ReadonlyMap<string, BuildTarget> {
      return targets.get(folder,) ?? new Map<string, BuildTarget>();
    },
  },);
}
