#!/usr/bin/env node
/**
 Runs the task CLI that belongs to the checkout whose folder this command is called in.

 `package/monorepo-task/cli/src/install-task-run.ts` strips the types from this file and writes the result as
 `.cache/toolchain-bin/task-run` of each checkout. That copy never loads code from its own folder: it walks up from
 the caller's folder to the checkout and imports that checkout's `src/run.ts`. Node runs that TypeScript source
 directly, so a checkout whose packages were never built needs no build and cannot run an old built file.

 @example
 ```bash
 task-run //package/const/core:build
 ```
 */

import { access, } from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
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
 Whether an error the operating system gave names a path that is not there.

 @param error - Value caught from a file-system call

 @returns Whether its code is `ENOENT`
 */
function isMissingPathError(error: unknown,): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && (error.code === MISSING_PATH_CODE);
}

/**
 Whether `path` exists, telling a missing path from a failure to read it.

 @param path - Path whose presence is asked for

 @returns Whether the path exists
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (isMissingPathError(error,))
      return false;
    throw error;
  }
}

/**
 One folder's answer whether it holds the workspace marker.
 */
type MarkerCandidate = {
  readonly candidate: string;
  readonly holds: boolean;
};

/**
 Reads whether one folder holds the workspace marker.

 @param candidate - Absolute folder candidate

 @returns The folder and whether the marker is there
 */
async function holdsMarker(candidate: string,): Promise<MarkerCandidate> {
  return {
    candidate,
    holds: await pathExists(join(
      candidate,
      WORKSPACE_MARKER,
    ),),
  };
}

/**
 Finds the checkout whose folder holds `from`, or the folder above it, and so on.

 @param from - Folder the command was called in

 @returns Absolute checkout root

 @throws Error when no folder up to the filesystem root holds {@link WORKSPACE_MARKER}
 */
async function findCheckoutRoot(from: string,): Promise<string> {
  /**
   The folders from `from` up to the filesystem root, nearest first.
   */
  const candidates: string[] = [];
  for (let current = from; ;) {
    candidates.push(current,);
    /**
     The folder one step nearer the filesystem root.
     */
    const parent = dirname(current,);
    if (parent === current)
      break;
    current = parent;
  }
  /**
   Each candidate with the answer whether it holds the workspace marker.
   */
  const answers = await Promise.all(candidates.map(holdsMarker,),);
  /**
   The nearest folder that holds the marker.
   */
  const found = answers.find(function answerHoldsMarker(answer) {
    return answer.holds;
  },);
  if (found === undefined)
    throw new Error(`task-run: no ${WORKSPACE_MARKER} above ${from}`,);
  return found.candidate;
}

/**
 The checkout whose folder holds the caller's working folder.
 */
const checkoutRoot = await findCheckoutRoot(process.cwd(),);
/**
 The checkout this launcher was installed in, from the path `.cache/toolchain-bin/task-run`.
 */
const installedRoot = dirname(dirname(import.meta.dirname,),);
/**
 Whether the caller's checkout carries the current launcher-compatible task CLI.
 */
const checkoutHasCurrentCli = await pathExists(join(
  checkoutRoot,
  'package',
  'monorepo-task',
  'cli',
  'src',
  'mise-handover.ts',
),);
/**
 The checkout whose task CLI code runs; a checkout from before this launcher's code keeps the installed checkout's.
 */
const codeRoot = checkoutHasCurrentCli ? checkoutRoot : installedRoot;
/**
 The source entry of the checkout's task CLI, imported so its own dependencies and repository root are that checkout's.
 */
const entry = join(
  codeRoot,
  'package',
  'monorepo-task',
  'cli',
  'src',
  'run.ts',
);
try {
  await access(entry,);
}
catch (error) {
  if (!isMissingPathError(error,))
    throw error;
  console.error(`task-run: ${codeRoot} holds no package/monorepo-task/cli/src/run.ts`,);
  process.exit(1,);
}
/**
 The file location Node imports.
 */
const entryLocation = pathToFileURL(entry,);
/**
 The file URL Node imports.
 */
const entryUrl = entryLocation.href;
await import(entryUrl,);
