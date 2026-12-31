/**
 The shared choice of program that runs the TypeScript stand-ins.
 */

import {
  access,
  constants,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

/**
 Variable naming the runtime the stand-ins must use, `node` or `bun`.
 */
export const STAND_IN_RUNTIME_ENV = 'MVM_STAND_IN_RUNTIME';

/**
 Absence marker for one PATH folder without bun.
 */
const NO_BUN: unique symbol = Symbol('no bun in this PATH folder',);

/**
 Finds bun in one PATH folder.

 @param folder - one folder of PATH

 @returns bun's path in that folder, or {@link NO_BUN} when it is not there
 */
async function bunInFolder(folder: string,): Promise<string | typeof NO_BUN> {
  if (folder === '')
    return NO_BUN;
  /**
   Candidate bun path inside one PATH folder.
   */
  const candidate = join(
    folder,
    'bun',
  );
  try {
    await access(
      candidate,
      constants.X_OK,
    );
    return candidate;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return NO_BUN;
  }
}

/**
 Finds bun on PATH so a child with a sandbox PATH still starts the stand-ins.

 @returns bun's path when it is there, otherwise this Node executable
 */
async function findStandInRuntime(): Promise<string> {
  /**
   The PATH value this process carries.
   */
  const { PATH: path = '', } = process.env;
  /**
   Folders searched for bun, in PATH order.
   */
  const folders = path.split(delimiter,);
  /**
   Bun paths found in those folders.
   */
  const found = await Promise.all(
    folders.map(function bunPath(folder,) {
      return bunInFolder(folder,);
    },),
  );
  for (const candidate of found) {
    if (candidate !== NO_BUN)
      return candidate;
  }
  return process.execPath;
}

/**
 Interpreter that runs the stand-ins: bun starts one in about 11 ms against
 node's 54 ms, and node runs it when bun is absent.
 */
export const STAND_IN_RUNTIME: string = await findStandInRuntime();
