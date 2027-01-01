/**
 Finds the checkout a Pants sandbox was made from. A sandbox is a folder of copies outside the checkout with no
 `node_modules`, and Pants passes it no path back. The process that runs a sandboxed step is Pants itself, whose
 working folder lies in the checkout: the build root under `pantsd`, the folder the command was typed in without it.

 This file runs inside the Pants sandbox (with Node's type stripping), so it imports only `node:` modules.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */

import {
  existsSync,
  readFileSync,
  readlinkSync,
} from 'node:fs';
import {
  dirname,
  join,
} from 'node:path';

/**
 Process number of the first process, above which there is nothing to ask.
 */
const FIRST_PROCESS = 1;

/**
 Stands for "no folder above holds `pants.toml`".
 */
const NO_BUILD_ROOT: unique symbol = Symbol('pants.toml is absent',);

/**
 Folder holding `pants.toml` at or above a folder, which is how Pants itself finds what it builds.

 @param start - absolute folder to start at

 @returns that folder, or {@link NO_BUILD_ROOT}

 @example
 ```ts
 buildRootAtOrAbove('/home/me/checkout/package/a/core'); // '/home/me/checkout'
 ```
 */
function buildRootAtOrAbove(start: string,): string | typeof NO_BUILD_ROOT {
  /**
   Folder looked at.
   */
  let current = start;
  while (!existsSync(join(
    current,
    'pants.toml',
  ),)) {
    /**
     Folder above it.
     */
    const parent = dirname(current,);
    if (parent === current)
      return NO_BUILD_ROOT;
    current = parent;
  }
  return current;
}

/**
 How every message about a checkout that cannot be found begins.

 @param sandboxRoot - sandbox the question is asked for

 @returns the beginning, which the reason follows

 @example
 ```ts
 cannotTell('/tmp/pants-sandbox-abc');
 ```
 */
function cannotTell(sandboxRoot: string,): string {
  return `sandbox setup: could not tell which checkout the files in ${sandboxRoot} were copied from, so no package can be linked:`;
}

/**
 Reads the status line of a process.

 @param folder - the process's folder under `/proc`

 @returns the line

 @example
 ```ts
 statusLineIn('/proc/self');
 ```
 */
function statusLineIn(folder: string,): string {
  return readFileSync(
    `${folder}/stat`,
    'utf8',
  );
}

/**
 Reads the folder a process works in.

 @param folder - the process's folder under `/proc`

 @returns the working folder

 @example
 ```ts
 workingFolderIn('/proc/self'); // process.cwd()
 ```
 */
function workingFolderIn(folder: string,): string {
  return readlinkSync(`${folder}/cwd`,);
}

/**
 Reads one thing `/proc` says about a process.

 @param processNumber - process asked about

 @param sandboxRoot - sandbox the question is asked for, named when `/proc` does not answer

 @param read - reads it from the process's folder under `/proc`

 @returns what was read

 @throws Error when `/proc` does not answer

 @example
 ```ts
 askProc({ processNumber, sandboxRoot, read: folder => readlinkSync(`${folder}/cwd`), });
 ```
 */
function askProc({
  processNumber,
  sandboxRoot,
  read,
}: {
  readonly processNumber: number;
  readonly sandboxRoot: string;
  readonly read: (folder: string,) => string;
},): string {
  try {
    return read(`/proc/${String(processNumber,)}`,);
  }
  catch (error) {
    throw new Error(
      `${cannotTell(sandboxRoot,)} /proc did not answer about process ${String(processNumber,)}. Way out: run the step on Linux; a system without /proc, such as macOS or Windows, cannot run a sandboxed step.`,
      { cause: error, },
    );
  }
}

/**
 Parent of one process, from its status line under `/proc`. The program name there can hold spaces and parentheses,
 so the fields are counted after its last closing parenthesis.

 @param processNumber - process asked about

 @param sandboxRoot - sandbox the question is asked for

 @returns process number of its parent

 @example
 ```ts
 parentOf({ processNumber: process.pid, sandboxRoot, }); // process.ppid
 ```
 */
function parentOf({
  processNumber,
  sandboxRoot,
}: {
  readonly processNumber: number;
  readonly sandboxRoot: string;
},): number {
  /**
   The process's status line.
   */
  const status = askProc({
    processNumber,
    sandboxRoot,
    read: statusLineIn,
  },);
  /**
   State, then parent, after the name.
   */
  const [, parent,] = status.slice(status.lastIndexOf(')',) + ') '.length,)
    .split(' ',);
  return Number(parent,);
}

/**
 Asks each process that led to this one, nearest first, for the build root it works in.

 @param sandboxRoot - root of the sandbox, which holds a `pants.toml` of its own and is passed over

 @param startProcess - nearest process to ask, the parent of this one

 @returns build root of the nearest process that works in one

 @throws Error when no process up to the first one works in a build root, or `/proc` does not answer

 @example
 ```ts
 checkoutOfSandbox({ sandboxRoot, startProcess: process.ppid, });
 ```
 */
export function checkoutOfSandbox({
  sandboxRoot,
  startProcess,
}: {
  readonly sandboxRoot: string;
  readonly startProcess: number;
},): string {
  for (let asked = startProcess; asked > FIRST_PROCESS; asked = parentOf({
    processNumber: asked,
    sandboxRoot,
  },)) {
    /**
     Folder the asked process works in.
     */
    const workingFolder = askProc({
      processNumber: asked,
      sandboxRoot,
      read: workingFolderIn,
    },);
    /**
     Build root that folder lies in.
     */
    const root = buildRootAtOrAbove(workingFolder,);
    if ((root !== NO_BUILD_ROOT) && (root !== sandboxRoot))
      return root;
  }
  throw new Error(`${cannotTell(sandboxRoot,)} none of the programs that started it works in a checkout (a folder with pants.toml). Way out: start the step with pants from inside the checkout, on Linux.`,);
}
