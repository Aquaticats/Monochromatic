/**
 The Cargo target folders a closure rule job builds into: one for each family of Rust packages where families run beside
 each other, and one for the whole job where they run one after another.

 `cargo dylint` builds the rule's library under the target folder of the package it checks, and compiles that package's
 dependencies there too. Each Rust package here is a workspace of its own, so without a shared folder the library was
 compiled again for every package. Cargo locks a target folder, so families that run beside each other need folders of
 their own, and each of those builds the library again, about 33 seconds on a GitHub machine. Such a machine checks one
 family at a time, so there every family shares the job's folder.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { rm, } from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The folder under the runner's temporary folder that holds one target folder for each family of a job.
 */
const CLOSURE_BUILD_FOLDER = 'closure-rule-target';

/**
 The family whose target folder a family's packages build into: its own where several families run at once, and none,
 which is the job's base folder, where they run one after another.

 @param family - the folder below `package/` that holds the packages

 @param atOnce - how many families the machine checks at once

 @returns the family to name a folder after, or an empty string for the job's base folder

 @example
 ```ts
 closureBuildFamilyOf({ family: 'package/git-policy', atOnce: 1 }); // ''
 ```
 */
export function closureBuildFamilyOf({
  family,
  atOnce,
}: {
  readonly family: string;
  readonly atOnce: number;
},): string {
  return atOnce === 1 ? '' : family;
}

/**
 The target folder one family of packages builds into.

 @param runnerTemp - the runner's temporary folder

 @param family - the folder below `package/` that holds the family, or empty for the job's base folder

 @returns the family's target folder

 @example
 ```ts
 closureFamilyTargetFolderOf({ runnerTemp: '/home/runner/work/_temp', family: 'package/git-policy' });
 // '/home/runner/work/_temp/closure-rule-target/package/git-policy'
 ```
 */
export function closureFamilyTargetFolderOf({
  runnerTemp,
  family,
}: {
  readonly runnerTemp: string;
  readonly family: string;
},): string {
  if (family === '') {
    return join(
      runnerTemp,
      CLOSURE_BUILD_FOLDER,
    );
  }
  return join(
    runnerTemp,
    CLOSURE_BUILD_FOLDER,
    ...family.split('/',),
  );
}

/**
 The variables that make every package of one family build into the family's target folder.

 @param runnerTemp - the runner's temporary folder, or an empty string where there is none, as when a person runs the
 check by hand, whose Cargo keeps the folders their other builds use

 @param family - the folder below `package/` that holds the packages, or empty for the job's base folder

 @returns the variables every program of the check gets, none where there is no temporary folder of a runner

 @example
 ```ts
 closureBuildEnvironmentOf({ runnerTemp: '/home/runner/work/_temp', family: 'package/git-policy' });
 // { CARGO_TARGET_DIR: '/home/runner/work/_temp/closure-rule-target/package/git-policy' }
 ```
 */
export function closureBuildEnvironmentOf({
  runnerTemp,
  family = '',
}: {
  readonly runnerTemp: string;
  readonly family?: string;
},): Readonly<Record<string, string>> {
  if (runnerTemp === '') return {};
  return {
    CARGO_TARGET_DIR: closureFamilyTargetFolderOf({
      runnerTemp,
      family,
    },),
  };
}

/**
 Removes one family's target folder once its packages are done, so the folders of families that already finished hold no
 disk while later families build.

 @param runnerTemp - the runner's temporary folder, or an empty string where there is none

 @param family - the folder below `package/` that holds the packages

 @example
 ```ts
 await removeClosureBuildFolderOf({ runnerTemp: '/home/runner/work/_temp', family: 'package/git-policy' });
 ```
 */
export async function removeClosureBuildFolderOf({
  runnerTemp,
  family,
}: {
  readonly runnerTemp: string;
  readonly family: string;
},): Promise<void> {
  if ((runnerTemp === '') || (family === '')) return;
  await rm(
    closureFamilyTargetFolderOf({
      runnerTemp,
      family,
    },),
    {
      recursive: true,
      force: true,
    },
  );
}
