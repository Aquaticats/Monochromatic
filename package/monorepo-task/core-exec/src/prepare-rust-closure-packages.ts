#!/usr/bin/env node

/**
 Prepares the Rust package folders whose closure check needs more than the Ubuntu packages in
 `rust-closure-ubuntu-packages.ts`, and says so for every other folder it is given.

 Runs from source with only `node:` modules and sibling modules that do, so the GitHub closure job can call it right
 after checkout without installing workspace dependencies. Each folder's preparation seconds are printed with its
 result, and a failed command ends the program with that command's status.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/prepare-rust-closure-packages.ts package/ide/app package/terminal/app
 ```
 */

import { runPreparationProgram, } from './rust-closure-preparation.ts';

/**
 Usage line printed when the command gets no package folder.
 */
const USAGE = 'usage: node package/monorepo-task/core-exec/src/prepare-rust-closure-packages.ts <package-folder>...';

if (import.meta.main) {
  /**
   Package folders passed on the command line.
   */
  const folders = process.argv
    .slice(2,);
  if (folders.length === 0) {
    process.stderr
      .write(`${USAGE}\n`,);
    process.exitCode = 2;
  }
  else {
    process.exitCode = await runPreparationProgram({ folders, },);
  }
}
