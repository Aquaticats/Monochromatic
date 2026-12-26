/**
 One Cargo target folder for each family of Rust packages a closure rule job checks.

 `cargo dylint` builds the rule's library under the target folder of the package it checks, and compiles that package's
 dependencies there too. Each Rust package here is a workspace of its own, so without a shared folder the library was
 compiled again for every package. Cargo locks a target folder, so packages of one family share a folder of their own and
 run one after another there, while families run beside each other in folders of their own.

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

 @returns nothing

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
