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
 Finds the runtime the environment asks for, or bun when it is there else Node.

 @returns the runtime's path

 @throws {@link Error} When the wish names neither node nor bun, or bun is absent
 */
async function findStandInRuntime(): Promise<string> {
  /**
   The runtime the environment asks for, absent when it names none.
   */
  const wish = process.env[STAND_IN_RUNTIME_ENV];
  if (wish === 'node') return process.execPath;
  if ((wish !== undefined)
    && (wish !== '')
    && (wish !== 'bun'))
    throw new Error(`${STAND_IN_RUNTIME_ENV} names neither node nor bun: ${JSON.stringify(wish,)}`,);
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
  if (wish === 'bun')
    throw new Error(`${STAND_IN_RUNTIME_ENV} names bun, but bun is not on PATH`,);
  return process.execPath;
}

/**
 Interpreter that runs the stand-ins: bun starts one in about 11 ms against
 node's 54 ms, and node runs it when bun is absent.
 */
export const STAND_IN_RUNTIME: string = await findStandInRuntime();

/**
 File the started test files append their chosen runtime to, absent when unset.
 */
const { MVM_STAND_IN_RUNTIME_RECORD: STAND_IN_RUNTIME_RECORD = '', } = process.env;
if (STAND_IN_RUNTIME_RECORD !== '')
  await appendFile(
    STAND_IN_RUNTIME_RECORD,
    `${STAND_IN_RUNTIME}\n`,
  );
