/**
 The imitated storages: how each is built inside the guest, and what about it is imitated.

 @packageDocumentation
 */

import { spawn, } from 'node:child_process';
import {
  cp,
  mkdir,
  writeFile,
} from 'node:fs/promises';

import {
  run,
  runHoldingEventLoop,
} from './shell.ts';

/**
 A storage on the block server: which disk, which file system.
 */
type BlockStorage = {
  readonly family: 'block';
  readonly model: string;
  readonly mkfs: readonly [
    string,
    ...string[]
  ];
};

/**
 A network folder on the loopback: the round trip netem adds, and the protocol.
 */
type NetworkStorage = {
  readonly family: 'network';
  readonly protocol: 'nfs' | 'smb' | 'rclone-off' | 'rclone-writes' | 'rclone-full';
  readonly roundTripMs: number;
};

/**
 One imitated storage.
 */
export type Storage = BlockStorage | NetworkStorage;

/**
 Round trip over home Wi-Fi: median 11.97 ms (London Metropolitan University measurement).
 */
const WIFI_ROUND_TRIP_MS = 12;

/**
 Round trip to a distant server: Verizon's transatlantic bound of 90 ms.
 */
const DISTANT_ROUND_TRIP_MS = 90;

/**
 rclone's default pace for Google Drive is one request each 100 ms.
 */
const DRIVE_REQUESTS_PER_SECOND = 10;

/**
 Size of each block device.
 */
const DEVICE_BYTES = 16 * 1_024
  * 1_024
  * 1_024;

/**
 File system of a large drive as the owner names it: exFAT with 4 MB clusters.
 */
const BIG_EXFAT: readonly [
  string,
  ...string[]
] = [
  'mkfs.exfat',
  '-c',
  '4M',
];

/**
 Every storage a run knows, the control first.
 */
export const STORAGES: Readonly<Record<string, Storage>> = {
  control: {
    family: 'block',
    model: 'unslowed',
    mkfs: [
      'mkfs.ext4',
      '-q',
      '-F',
    ],
  },
  'hard-disk': {
    family: 'block',
    model: 'hard-disk',
    mkfs: BIG_EXFAT,
  },
  'cloud-off': {
    family: 'network',
    protocol: 'rclone-off',
    roundTripMs: DISTANT_ROUND_TRIP_MS,
  },
  'cloud-writes': {
    family: 'network',
    protocol: 'rclone-writes',
    roundTripMs: DISTANT_ROUND_TRIP_MS,
  },
  'cloud-full': {
    family: 'network',
    protocol: 'rclone-full',
    roundTripMs: DISTANT_ROUND_TRIP_MS,
  },
  'nfs-wifi': {
    family: 'network',
    protocol: 'nfs',
    roundTripMs: WIFI_ROUND_TRIP_MS,
  },
  'smb-distant': {
    family: 'network',
    protocol: 'smb',
    roundTripMs: DISTANT_ROUND_TRIP_MS,
  },
  'usb-card': {
    family: 'block',
    model: 'card',
    mkfs: ['mkfs.exfat',],
  },
  'sleeping-disk': {
    family: 'block',
    model: 'sleeping-disk',
    mkfs: BIG_EXFAT,
  },
  'consumer-ssd': {
    family: 'block',
    model: 'consumer-ssd',
    mkfs: [
      'mkfs.ext4',
      '-q',
      '-F',
    ],
  },
};

/**
 A mounted storage: where the music lies, where the app keeps its own files, and how to change what is in it from
 "elsewhere" and how to take it away again.
 */
export type Mounted = {
  readonly music: string;
  readonly home: string;
  readonly dropCaches: () => Promise<void>;
  readonly hang: (ms: number,) => void;
  readonly unmount: () => Promise<void>;
};

/**
 Starts a program that keeps running beside the run.
 */
function background(
  {
    command,
    args,
  }: {
    readonly command: string;
    readonly args: readonly string[]
  },
): () => void {
  /**
   The running program.
   */
  const child = spawn(
    command,
    [...args,],
    { stdio: [
      'ignore',
      'ignore',
      'inherit',
    ], },
  );
  return function stop(): void {
    child.kill('SIGTERM',);
  };
}

/**
 Waits without doing anything else.
 */
export async function pause(ms: number,): Promise<void> {
  await new Promise(function later(resolve,): void {
    setTimeout(
      resolve,
      ms,
    );
  },);
}

/**
 Empties the kernel's page cache, so the next start reads from the storage.
 */
async function dropPageCache(): Promise<void> {
  await run({
    command: 'sync',
    args: [],
  },);
  await writeFile(
    '/proc/sys/vm/drop_caches',
    '3',
  );
}

/**
 Builds a block storage, copies the library in unslowed, then turns the imitation on.
 */
async function mountBlock(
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
  await pause(500,);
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
    hang: function noHang(): void {
      // A drive in the computer has no network to lose.
    },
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

/**
 Starts a server for the folder on the loopback, mounts it, and slows the loopback.
 */
async function mountNetwork(
  {
    storage,
    library,
  }: {
    readonly storage: NetworkStorage;
    readonly library: string
  },
): Promise<Mounted> {
  await run({
    command: 'rm',
    args: [
      '-rf',
      '/var/tmp/mp-server',
      '/var/tmp/mp-home',
      '/var/tmp/mp-vfs',
    ],
  },);
  await mkdir(
    '/var/tmp/mp-server',
    { recursive: true, },
  );
  await mkdir(
    '/var/tmp/mp-home',
    { recursive: true, },
  );
  await mkdir(
    '/mnt/n',
    { recursive: true, },
  );
  await cp(
    library,
    '/var/tmp/mp-server/music',
    {
      recursive: true,
      preserveTimestamps: true,
    },
  );
  /**
   What has to be stopped at the end.
   */
  const stops: (() => unknown)[] = [];
  if (storage.protocol === 'nfs') {
    await run({
      command: 'systemctl',
      args: [
        'start',
        'nfs-server',
      ],
    },);
    await run({
      command: 'exportfs',
      args: [
        '-o',
        'rw,no_root_squash,fsid=7',
        'localhost:/var/tmp/mp-server',
      ],
    },);
    await run({
      command: 'mount',
      args: [
        '-t',
        'nfs4',
        'localhost:/var/tmp/mp-server',
        '/mnt/n',
      ],
    },);
    stops.push(async function unexport(): Promise<void> {
      await run({
        command: 'exportfs',
        args: [
          '-u',
          'localhost:/var/tmp/mp-server',
        ],
      },);
    },);
  }
  else if (storage.protocol === 'smb') {
    await writeFile(
      '/run/mp/smb.conf',
      '[global]\nmap to guest = Bad User\n[mp]\npath = /var/tmp/mp-server\n'
        + 'guest ok = yes\nread only = no\nforce user = root\n',
    );
    // The package's own service already listens with a configuration of its own.
    await run({
      command: 'systemctl',
      args: [
        'stop',
        'smbd',
      ],
    },);
    stops.push(background({
      command: 'smbd',
      args: [
        '--foreground',
        '--no-process-group',
        '--configfile=/run/mp/smb.conf',
      ],
    },),);
    await pause(1_500,);
    await run({
      command: 'mount',
      args: [
        '-t',
        'cifs',
        '//127.0.0.1/mp',
        '/mnt/n',
        '-o',
        'guest,vers=3.1.1',
      ],
    },);
  }
  else {
    stops.push(background({
      command: '/opt/mp/rclone',
      args: [
        'serve',
        'webdav',
        '/var/tmp/mp-server',
        '--addr',
        '127.0.0.1:8123',
      ],
    },),);
    await pause(1_500,);
    stops.push(background({
      command: '/opt/mp/rclone',
      args: [
        'mount',
        ':webdav:',
        '/mnt/n',
        '--webdav-url',
        'http://127.0.0.1:8123',
        '--webdav-vendor',
        'rclone',
        '--tpslimit',
        String(DRIVE_REQUESTS_PER_SECOND,),
        '--cache-dir',
        '/var/tmp/mp-vfs',
        '--vfs-cache-mode',
        storage.protocol
          .slice('rclone-'.length,),
      ],
    },),);
    await pause(3_000,);
    await run({
      command: 'mountpoint',
      args: [
        '-q',
        '/mnt/n',
      ],
    },);
  }
  await run({
    command: 'tc',
    args: [
      'qdisc',
      'add',
      'dev',
      'lo',
      'root',
      'netem',
      'delay',
      `${String(storage.roundTripMs / 2,)}ms`,
      'limit',
      '100000',
    ],
  },);
  return {
    music: '/mnt/n/music',
    home: '/var/tmp/mp-home',
    dropCaches: dropPageCache,
    hang: function hang(ms,): void {
      runHoldingEventLoop({
        command: 'tc',
        args: [
          'qdisc',
          'change',
          'dev',
          'lo',
          'root',
          'netem',
          'loss',
          '100%',
        ],
      },);
      // A program of its own brings the network back: this one may be waiting on the silent storage by then.
      background({
        command: 'sh',
        args: [
          '-c',
          `sleep ${String(ms / 1_000,)}; tc qdisc change dev lo root netem delay ${
          String(storage.roundTripMs / 2,)
        }ms loss 0%`,
        ],
      },);
    },
    unmount: async function unmount(): Promise<void> {
      await run({
        command: 'tc',
        args: [
          'qdisc',
          'del',
          'dev',
          'lo',
          'root',
        ],
      },);
      await run({
        command: 'umount',
        args: [
          '-l',
          '/mnt/n',
        ],
      },);
      for (const stop of stops) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- stopped one after another, in the order started
        await stop();
      }
    },
  };
}

/**
 Builds a storage and puts the library on it.

 @param storage - which storage
 
 @param library - folder holding the library to copy
 
 @param serverScript - the block server's script
 
 @returns the mounted storage

 @example
 ```ts
 await mountStorage({
   storage: { family: 'block', model: 'unslowed', mkfs: ['mkfs.ext4',], },
   library: '/root/library',
   serverScript: './block-server.ts',
 },);
 ```
 */
export async function mountStorage(
  {
    storage,
    library,
    serverScript,
  }: {
    readonly storage: Storage;
    readonly library: string;
    readonly serverScript: string;
  },
): Promise<Mounted> {
  return storage.family === 'block'
    ? await mountBlock({
      storage,
      library,
      serverScript,
    },)
    : await mountNetwork({
      storage,
      library,
    },);
}
