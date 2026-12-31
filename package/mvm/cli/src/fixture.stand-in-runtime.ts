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
   Bun's path, when PATH holds it.
   */
  const bun = await programOnPath('bun',);
  if (bun !== NOT_ON_PATH)
    return bun;
  if (wish === 'bun')
    throw new Error(`${STAND_IN_RUNTIME_ENV} names bun, but bun is not on PATH`,);
  return process.execPath;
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

/**
 File the started test files append their chosen runtime to, absent when unset.
 */
const { MVM_STAND_IN_RUNTIME_RECORD: STAND_IN_RUNTIME_RECORD = '', } = process.env;
if (STAND_IN_RUNTIME_RECORD !== '')
  await appendFile(
    STAND_IN_RUNTIME_RECORD,
    `${STAND_IN_RUNTIME}\n`,
  );
