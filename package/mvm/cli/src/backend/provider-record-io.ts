/**
 The operating-system file and process operations the provider-record store uses,
 injectable so a test can plant a crash between a temporary write and its rename.

 @module
 */

import {
  mkdir,
  open,
  readFile,
  readdir,
  rename,
  unlink,
} from 'node:fs/promises';

import {
  processNumberIsAlive,
  readProcessNamespace,
  readProcessStart,
} from './process-owner.ts';
import type { ProviderRecordIo, } from './provider-record-types.ts';

//region File writes with flush

/**
 Writes one file with an exclusive create, flushes it best effort, and closes it.

 @param path - file to create

 @param data - text to write

 @throws Error when the file already exists

 @example
 ```ts
 await writeExclusive('/data/provider-records/dev-01.json', '{}\n');
 ```
 */
async function writeExclusive({
  data,
  path,
}: {
  readonly data: string;
  readonly path: string;
},): Promise<void> {
  /**
   Handle of the newly created file, closed at scope exit.
   */
  await using handle = await open(
    path,
    'wx',
  );
  await handle.writeFile(
    data,
    'utf8',
  );
  try {
    await handle.sync();
  }
  catch (error: unknown) {
    // Node refuses fsync when its permission model is on (`ERR_ACCESS_DENIED`), as `one-image-crossing-into-the-cache-folder.ts` records; the write still stands without the power-loss flush.
    if (!(Error.isError(error,)))
      throw error;
  }
}

/**
 Flushes a directory so a rename into it is durable, best effort.

 @param path - directory to flush

 @example
 ```ts
 await flushDirectory('/data/provider-records');
 ```
 */
async function flushDirectory(path: string,): Promise<void> {
  try {
    /**
     Handle of the directory opened for reading, closed at scope exit.
     */
    await using handle = await open(
      path,
      'r',
    );
    try {
      await handle.sync();
    }
    catch (error: unknown) {
      // Node refuses fsync when its permission model is on, and some filesystems refuse a directory sync; the rename still stands.
      if (!(Error.isError(error,)))
        throw error;
    }
  }
  catch (error: unknown) {
    // A directory this platform refuses to open for reading still holds the renamed file.
    if (!(Error.isError(error,)))
      throw error;
  }
}

//endregion File writes with flush

//region Default operations

/**
 The default operating-system operations, used unless a test hands its own.
 */
export const DEFAULT_RECORD_IO: ProviderRecordIo = {
  async flushDir(path: string,): Promise<void> {
    await flushDirectory(path,);
  },
  isAlive: processNumberIsAlive,
  async mkdir(path: string,): Promise<void> {
    await mkdir(
      path,
      { recursive: true, },
    );
  },
  async openExclusive(
    path: string,
    data: string,
  ): Promise<void> {
    await writeExclusive({
      data,
      path,
    },);
  },
  processNamespaceOf: readProcessNamespace,
  processStartOf: readProcessStart,
  async readFile(path: string,): Promise<string> {
    return await readFile(
      path,
      'utf8',
    );
  },
  async readdir(path: string,): Promise<string[]> {
    return await readdir(path,);
  },
  async rename(
    from: string,
    to: string,
  ): Promise<void> {
    await rename(
      from,
      to,
    );
  },
  async unlink(path: string,): Promise<void> {
    await unlink(path,);
  },
  async writeTemp(
    path: string,
    data: string,
  ): Promise<void> {
    await writeExclusive({
      data,
      path,
    },);
  },
};

//endregion Default operations
