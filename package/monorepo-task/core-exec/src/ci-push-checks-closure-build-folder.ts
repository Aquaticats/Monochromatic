/**
 The one Cargo target folder every package of a closure rule job builds into.

 `cargo dylint` builds the rule's library under the target folder of the package it checks, and compiles that package's
 dependencies there too. Each Rust package here is a workspace of its own with a target folder of its own, so without
 one folder for the job the library was compiled again for every package, and so was every dependency two packages hold
 alike.

 Imports only `node:` modules, because the job runs it with the runner's own Node.

 @module
 */

import { join, } from 'node:path';

/**
 The folder under the runner's temporary folder that every package of one job builds into.
 */
const CLOSURE_BUILD_FOLDER = 'closure-rule-target';

/**
 The variables that make every package of one job build into one folder.

 @param runnerTemp - the runner's temporary folder, or an empty string where there is none, as when a person runs the
 check by hand, whose Cargo keeps the folders their other builds use

 @returns the variables every program of the check gets, none where there is no temporary folder of a runner

 @example
 ```ts
 closureBuildEnvironmentOf({ runnerTemp: '/home/runner/work/_temp' });
 // { CARGO_TARGET_DIR: '/home/runner/work/_temp/closure-rule-target' }
 ```
 */
export function closureBuildEnvironmentOf(
  { runnerTemp, }: { readonly runnerTemp: string; },
): Readonly<Record<string, string>> {
  if (runnerTemp === '') return {};
  return {
    CARGO_TARGET_DIR: join(
      runnerTemp,
      CLOSURE_BUILD_FOLDER,
    ),
  };
}
