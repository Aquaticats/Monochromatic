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
import { fileURLToPath, } from 'node:url';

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
 Where the program under test keeps its own files when they do not lie on the imitated disk.
 */
const HOME_ON_THE_COMPUTER = '/var/tmp/imitated-storage-home';

/**
 Folder of the block server's socket, model file and counts.
 */
const SERVER_STATE = '/run/imitated-storage/disk';

/**
 File the block server writes its request counts to, as JSON. It is there while a block storage is mounted.
 */
export const BLOCK_COUNTS_FILE: string = `${SERVER_STATE}/stats.json`;

/**
 File behind the block device.
 */
const DISK_IMAGE = '/var/tmp/imitated-storage-disk.img';

/**
 The block server's script, which lies beside this file.
 */
const SERVER_SCRIPT = fileURLToPath(new URL(
  './block-server.ts',
  import.meta.url,
),);

/**
 Tells whether a person can have their home folder on a file system.

 exFAT keeps no owners and is what external drives and cards carry: there the program's own files stay on the computer's
 drive. With 4 MB clusters each new folder also costs 4 MB of zeros, which only a home folder there would make felt.

 @param storage - the imitated disk

 @returns whether home and library share the disk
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
 await mountBlock({ storage, library: '/var/tmp/library', node: '/usr/bin/node', },);
 ```
 */
export async function mountBlock(
  {
    storage,
    library,
    node,
  }: {
    readonly storage: BlockStorage;
    readonly library: string;
    readonly node: string;
  },
): Promise<Mounted> {
  await run({
    command: 'rm',
    args: [
      '-rf',
      SERVER_STATE,
    ],
  },);
  await mkdir(
    SERVER_STATE,
    { recursive: true, },
  );
  await run({
    command: 'truncate',
    args: [
      '-s',
      String(DEVICE_BYTES,),
      DISK_IMAGE,
    ],
  },);
  await writeFile(
    `${SERVER_STATE}/model`,
    'unslowed',
  );
  /**
   The block server; the model file switches it.
   */
  const server = spawn(
    node,
    [
      SERVER_SCRIPT,
      `${SERVER_STATE}/nbd.sock`,
      DISK_IMAGE,
      String(DEVICE_BYTES,),
      `${SERVER_STATE}/model`,
      BLOCK_COUNTS_FILE,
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
      `${SERVER_STATE}/nbd.sock`,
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
    '/mnt/d/library',
    {
      recursive: true,
      preserveTimestamps: true,
    },
  );
  /**
   Folder with the program's own files, empty at the first start.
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
    `${SERVER_STATE}/model`,
    storage.model,
  );
  server.kill('SIGHUP',);
  return {
    library: '/mnt/d/library',
    elsewhere: '/mnt/d/library',
    home,
    dropCaches: dropPageCache,
    hang: noHang,
    unmount: async function unmount(): Promise<void> {
      await writeFile(
        `${SERVER_STATE}/model`,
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
          DISK_IMAGE,
        ],
      },);
    },
  };
}
