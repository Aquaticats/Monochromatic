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
 Where the app keeps its own files when they do not lie on the imitated disk.
 */
const HOME_ON_THE_COMPUTER = '/var/tmp/mp-home';

/**
 Tells whether a person can have their home folder on a file system.

 exFAT keeps no owners and is what external drives and cards carry: there the app's own files stay on the computer's
 drive. With 4 MB clusters each new folder also costs 4 MB of zeros, which only a home folder there would make felt.

 @param storage - the imitated disk

 @returns whether home and music share the disk
 */
function holdsHome(storage: BlockStorage,): boolean {
  return storage.mkfs[0] !== 'mkfs.exfat';
}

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
  /**
   Folder with the app's own files, empty at the first start.
   */
  const home = holdsHome(storage,) ? '/mnt/d/home' : HOME_ON_THE_COMPUTER;
  await run({
    command: 'rm',
    args: [
      '-rf',
      home,
    ],
  },);
  await mkdir(
    home,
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
    home,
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
