#!/usr/bin/env node
/**
 Runs the task CLI that belongs to the checkout whose folder this command is called in.

 The repository installs this file as `.cache/toolchain-bin/task-run` of each checkout. A worktree's copy of that
 folder is copied from another checkout, so this launcher never loads code from its own folder: it walks up from the
 caller's folder to the checkout and imports that checkout's `src/run.ts`. Node runs that TypeScript source directly,
 so a checkout whose packages were never built needs no build and cannot run an old built file.

 The code below uses JavaScript syntax so the extensionless copy `.cache/toolchain-bin/task-run` runs without the `.ts`
 suffix Node's type stripping keys on.

 @example
 ```bash
 task-run //package/const/core:build
 ```
 */

import {
  access,
  stat,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

/**
 The file that marks the top of a checkout of this repository, which `task-run`'s own root search reads.
 */
const WORKSPACE_MARKER = 'pnpm-workspace.yaml';

/**
 The code the operating system answers for a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Whether `path` exists, telling a missing path from a failure to read it.

 @param {string} path Path whose presence is asked for
 @returns {Promise<boolean>} Whether the path exists
 */
async function pathExists(path,) {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if ((error !== null) && (typeof error === 'object') && ('code' in error) && (error.code === MISSING_PATH_CODE))
      return false;
    throw error;
  }
}

/**
 Finds the checkout whose folder holds `from`, or the folder above it, and so on.

 @param {string} from Folder the command was called in
 @returns {Promise<string>} Absolute checkout root
 */
async function findCheckoutRoot(from,) {
  for (let current = from; ;) {
    if (await pathExists(join(
      current,
      WORKSPACE_MARKER,
    ),))
      return current;
    /**
     The folder one step nearer the filesystem root.
     */
    const parent = dirname(current,);
    if (parent === current)
      throw new Error(`task-run: no ${WORKSPACE_MARKER} above ${from}`,);
    current = parent;
  }
}

/**
 The source entry of the checkout's task CLI, imported so its own dependencies and repository root are that checkout's.
 */
const checkoutRoot = await findCheckoutRoot(process.cwd(),);
const entry = join(
  checkoutRoot,
  'package',
  'monorepo-task',
  'cli',
  'src',
  'run.ts',
);
try {
  if (!(await stat(entry,)).isFile())
    throw new Error('not a regular file',);
}
catch {
  console.error(`task-run: ${checkoutRoot} holds no package/monorepo-task/cli/src/run.ts`,);
  process.exit(1,);
}
await import(pathToFileURL(entry,).href);
