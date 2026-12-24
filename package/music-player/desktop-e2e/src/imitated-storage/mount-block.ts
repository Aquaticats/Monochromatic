/**
 A storage on the block server: a file system on a network block device whose requests take as long as the imitated
 disk's.

 @packageDocumentation
 */

import { spawn, } from 'node:child_process';
import {
  cp,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { setTimeout as pause, } from 'node:timers/promises';

import {
  dropPageCache,
  type Mounted,
} from './mounted.ts';
import { run, } from './shell.ts';
import {
  type BlockStorage,
  DEVICE_BYTES,
} from './storage-list.ts';

/**
 Time given to the block server to listen.
 */
const BLOCK_SERVER_START_MS = 500;

/**
 A drive in the computer has no network to lose.
 */
function noHang(): void {
  // Nothing to do.
}

/**
 Builds a block storage, copies the library in unslowed, then turns the imitation on.

 @returns the mounted storage

 @example
 ```ts
 await mountBlock({ storage, library: '/var/tmp/library', serverScript: '/opt/mp/src/block-server.ts', },);
 ```
 */
export async function mountBlock(
  {
    storage,
    library,
    serverScript,
  }: {
    readonly storage: BlockStorage;
    readonly library: string;
    readonly serverScript: string;
  },
): Promise<Mounted> {
  await run({
    command: 'rm',
    args: [
      '-rf',
      '/run/mp/disk',
    ],
  },);
  await mkdir(
    '/run/mp/disk',
    { recursive: true, },
  );
  await run({
    command: 'truncate',
    args: [
      '-s',
      String(DEVICE_BYTES,),
      '/var/tmp/mp-disk.img',
    ],
  },);
  await writeFile(
    '/run/mp/disk/model',
    'unslowed',
  );
  /**
   The block server; the model file switches it.
   */
  const server = spawn(
    '/opt/mp/node',
    [
      serverScript,
      '/run/mp/disk/nbd.sock',
      '/var/tmp/mp-disk.img',
      String(DEVICE_BYTES,),
      '/run/mp/disk/model',
      '/run/mp/disk/stats.json',
    ],
    { stdio: [
      'ignore',
      'ignore',
      'inherit',
    ], },
  );
  await pause(BLOCK_SERVER_START_MS,);
  await run({
    command: 'nbd-client',
    args: [
      '-unix',
      '/run/mp/disk/nbd.sock',
      '/dev/nbd0',
      '-b',
      '4096',
    ],
  },);
  await run({
    command: storage.mkfs[0],
    args: [
      ...storage.mkfs
        .slice(1,),
      '/dev/nbd0',
    ],
  },);
  await mkdir(
    '/mnt/d',
    { recursive: true, },
  );
  await run({
    command: 'mount',
    args: [
      '/dev/nbd0',
      '/mnt/d',
    ],
  },);
  await cp(
    library,
    '/mnt/d/music',
    {
      recursive: true,
      preserveTimestamps: true,
    },
  );
  await mkdir(
    '/mnt/d/home',
    { recursive: true, },
  );
  await run({
    command: 'sync',
    args: [],
  },);
  await writeFile(
    '/run/mp/disk/model',
    storage.model,
  );
  server.kill('SIGHUP',);
  return {
    music: '/mnt/d/music',
    home: '/mnt/d/home',
    dropCaches: dropPageCache,
    hang: noHang,
    unmount: async function unmount(): Promise<void> {
      await writeFile(
        '/run/mp/disk/model',
        'unslowed',
      );
      server.kill('SIGHUP',);
      await run({
        command: 'umount',
        args: ['/mnt/d',],
      },);
      await run({
        command: 'nbd-client',
        args: [
          '-d',
          '/dev/nbd0',
        ],
      },);
      server.kill('SIGTERM',);
      await run({
        command: 'rm',
        args: [
          '-f',
          '/var/tmp/mp-disk.img',
        ],
      },);
    },
  };
}
