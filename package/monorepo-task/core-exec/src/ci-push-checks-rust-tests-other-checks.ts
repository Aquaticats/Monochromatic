/**
 Which crate test targets another check of the catalogue already runs, so the Rust tests check leaves them to it.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only.

 @module
 */

import {
  addressOf,
  targetsIn,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import type { PushCheck, } from './ci-push-checks-types.ts';
import { pantsTargetAddressOf, } from './pants-task-invocation.ts';

/**
 The name of a crate's test target in a generated `BUILD` file.
 */
export const CRATE_TEST_TARGET_NAME = 'test';

//region What another check runs

/**
 Reads each folder's targets once, however many tasks run after them.

 @param buildFiles - each package folder's `BUILD` text

 @param rootBuildText - the root `BUILD` file's text

 @returns the targets of one folder's `BUILD` file, the root's under the empty folder

 @example
 ```ts
 targetsReaderOf({ buildFiles, rootBuildText: '' })('package/a/core');
 ```
 */
export function targetsReaderOf({
  buildFiles,
  rootBuildText,
}: {
  readonly buildFiles: ReadonlyMap<string, string>;
  readonly rootBuildText: string;
},): (folder: string,) => ReadonlyMap<string, BuildTarget> {
  /**
   The folders read so far.
   */
  const parsed = new Map<string, ReadonlyMap<string, BuildTarget>>();
  return function targetsOf(folder: string,): ReadonlyMap<string, BuildTarget> {
    /**
     The targets an earlier read of this folder gave.
     */
    const held = parsed.get(folder,);
    if (held !== undefined) return held;
    /**
     This folder's targets.
     */
    const targets = targetsIn(folder === '' ? rootBuildText : buildFiles.get(folder,) ?? '',);
    parsed.set(
      folder,
      targets,
    );
    return targets;
  };
}

/**
 Every target one task runs, as `folder:name`: its own, and through its execution dependencies the ones those run.

 @param task - a task reference, as `//package/a/core:test:unit`

 @param targetsOf - reads the targets of one folder's `BUILD` file

 @returns every target the task runs, itself included

 @example
 ```ts
 targetsRunBy({ task: '//package/a/core:test:unit', targetsOf });
 ```
 */
export function targetsRunBy({
  task,
  targetsOf,
}: {
  readonly task: string;
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
},): ReadonlySet<string> {
  /**
   The targets reached so far.
   */
  const reached = new Set<string>();
  /**
   The targets still to follow.
   */
  const pending = [addressOf({
    from: '',
    address: pantsTargetAddressOf({ task, },),
  },),];
  while (pending.length > 0) {
    /**
     The next target to follow.
     */
    const next = pending.pop();
    if (next === undefined) break;
    /**
     The target's full name, which is how it is remembered as followed.
     */
    const key = `${next.folder}:${next.name}`;
    if (reached.has(key,)) continue;
    reached.add(key,);
    for (const dependency of targetsOf(next.folder,)
      .get(next.name,)
      ?.dependencies
      ?? []) {
      pending.push(addressOf({
        from: next.folder,
        address: dependency,
      },),);
    }
  }
  return reached;
}

/**
 Whether a check is started by a change in a folder, which the folder patterns it reads say.

 @param check - one check of the catalogue

 @param folder - the package folder

 @returns whether one of its folder patterns holds the folder

 @example
 ```ts
 isStartedByFolder({ check, folder: 'package/a/core' });
 ```
 */
function isStartedByFolder({
  check,
  folder,
}: {
  readonly check: PushCheck;
  readonly folder: string;
},): boolean {
  return check.reads
    .some(function holds(pattern: string,): boolean {
      return pattern.endsWith('/',) && `${folder}/`.startsWith(pattern,);
    },);
}

/**
 The crate folders whose test target another check runs and is started for: the check's task runs the target, and a change
 in the crate's folder starts that check.

 @param targetsOf - reads the targets of one folder's `BUILD` file

 @param otherChecks - the catalogue's other checks

 @returns the folders another check already tests

 @example
 ```ts
 foldersTestedByOtherChecks({ targetsOf, otherChecks: CHECK_CATALOGUE });
 ```
 */
export function foldersTestedByOtherChecks({
  targetsOf,
  otherChecks,
}: {
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
  readonly otherChecks: readonly PushCheck[];
},): ReadonlySet<string> {
  /**
   The folders found so far.
   */
  const folders = new Set<string>();
  for (const check of otherChecks) {
    if (check.task === undefined) continue;
    for (const key of targetsRunBy({
      task: check.task,
      targetsOf,
    },)) {
      /**
       The folder and target name of one target the task runs.
       */
      const {
        folder,
        name,
      } = addressOf({
        from: '',
        address: `//${key}`,
      },);
      if (name !== CRATE_TEST_TARGET_NAME) continue;
      if (isStartedByFolder({
        check,
        folder,
      },)) folders.add(folder,);
    }
  }
  return folders;
}

//endregion What another check runs
