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
 Absence marker for a program PATH does not hold.
 */
const NOT_ON_PATH: unique symbol = Symbol('program not in this PATH folder',);

/**
 Finds one program in one PATH folder.

 @param folder - one folder of PATH

 @param program - file name looked for

 @returns program's path in that folder, or {@link NOT_ON_PATH} when it is not there
 */
async function programInFolder({
  folder,
  program,
}: {
  readonly folder: string;
  readonly program: string;
},): Promise<string | typeof NOT_ON_PATH> {
  if (folder === '')
    return NOT_ON_PATH;
  /**
   Candidate path inside one PATH folder.
   */
  const candidate = join(
    folder,
    program,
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
    return NOT_ON_PATH;
  }
}

/**
 Finds one program on PATH.

 @param program - file name looked for

 @returns first path PATH holds for it, or {@link NOT_ON_PATH}
 */
async function programOnPath(program: string,): Promise<string | typeof NOT_ON_PATH> {
  /**
   The PATH value this process carries.
   */
  const { PATH: path = '', } = process.env;
  /**
   Folders searched, in PATH order.
   */
  const folders = path.split(delimiter,);
  /**
   Paths found in those folders.
   */
  const found = await Promise.all(
    folders.map(function pathIn(folder,) {
      return programInFolder({
        folder,
        program,
      },);
    },),
  );
  for (const candidate of found) {
    if (candidate !== NOT_ON_PATH)
      return candidate;
  }
  return NOT_ON_PATH;
}

/**
 Finds bun on PATH so a child with a sandbox PATH still starts the stand-ins.

 @returns bun's path when it is there, otherwise this Node executable
 */
async function findStandInRuntime(): Promise<string> {
  /**
   Bun's path, when PATH holds it.
   */
  const bun = await programOnPath('bun',);
  return (bun === NOT_ON_PATH) ? process.execPath : bun;
}

/**
 Finds Node for the programs a stand-in writes for `env node`. A stand-in under
 bun cannot take it from `process.execPath`, which names bun there.

 @returns Node's path

 @throws Error when a stand-in under bun finds no node on PATH

 @example
 ```ts
 const node = await nodeProgram();
 ```
 */
export async function nodeProgram(): Promise<string> {
  /**
   Bun's version, which only bun names.
   */
  const { bun, } = process.versions;
  if (bun === undefined)
    return process.execPath;
  /**
   Node's path, when PATH holds it.
   */
  const node = await programOnPath('node',);
  if (node === NOT_ON_PATH)
    throw new Error('node is not on PATH, and the programs this stand-in writes run with it',);
  return node;
}

/**
 Interpreter that runs the stand-ins: bun starts one in about 11 ms against
 node's 54 ms, and node runs it when bun is absent.
 */
export const STAND_IN_RUNTIME: string = await findStandInRuntime();
