/**
 The shared choice of program that runs the TypeScript stand-ins.
 */

import {
  access,
  appendFile,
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
 Variable naming the file every started test file appends its chosen runtime to.
 */
export const STAND_IN_RUNTIME_RECORD_ENV = 'MVM_STAND_IN_RUNTIME_RECORD';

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

 @returns bun's path when it is there, otherwise `undefined`
 */
async function findBun(): Promise<string | undefined> {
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
  return undefined;
}

/**
 Picks the runtime from the environment's wish, or bun when it is there else Node.

 @returns the runtime's path

 @throws {@link Error} When the wish names neither node nor bun, or bun is absent
 */
async function findStandInRuntime(): Promise<string> {
  /**
   The runtime the environment asks for, absent when it names none.
   */
  const wish = process.env[STAND_IN_RUNTIME_ENV];
  /**
   The chosen runtime's path.
   */
  let runtime: string;
  if (wish === 'node') {
    runtime = process.execPath;
  }
  else {
    /**
     Bun on PATH, or undefined when it is not there.
     */
    const bun = await findBun();
    if (wish === 'bun') {
      if (bun === undefined)
        throw new Error(`${STAND_IN_RUNTIME_ENV} names bun, but bun is not on PATH`,);
      runtime = bun;
    }
    else if ((wish !== undefined) && (wish !== '')) {
      throw new Error(`${STAND_IN_RUNTIME_ENV} names neither node nor bun: ${JSON.stringify(wish,)}`,);
    }
    else {
      runtime = bun ?? process.execPath;
    }
  }
  /**
   File the started test files record their runtime in, absent when unset.
   */
  const record = process.env[STAND_IN_RUNTIME_RECORD_ENV];
  if ((record !== undefined) && (record !== ''))
    await appendFile(record, `${runtime}\n`,);
  return runtime;
}

/**
 Interpreter that runs the stand-ins: bun starts one in about 11 ms against
 node's 54 ms, and node runs it when bun is absent.
 */
export const STAND_IN_RUNTIME: string = await findStandInRuntime();
