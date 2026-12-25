/**
 A network folder on the loopback: a server for it, a mount of it, and a round trip added by `netem`.

 @packageDocumentation
 */

import {
  cp,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { setTimeout as pause, } from 'node:timers/promises';

import {
  background,
  dropPageCache,
  type Mounted,
} from './mounted.ts';
import {
  run,
  runHoldingEventLoop,
} from './shell.ts';
import type { NetworkStorage, } from './storage-list.ts';

/**
 rclone's default pace for Google Drive is one request each 100 ms.
 */
const DRIVE_REQUESTS_PER_SECOND = 10;

/**
 Time given to a server to listen.
 */
const SERVER_START_MS = 1_500;

/**
 Time given to the rclone mount to appear.
 */
const MOUNT_START_MS = 3_000;

/**
 Milliseconds in a second.
 */
const MS_PER_SECOND = 1_000;

/**
 Folder the server on the loopback serves.
 */
const SERVED = '/var/tmp/imitated-storage-server';

/**
 The library as the server holds it, which is where it is changed from elsewhere.
 */
const SERVED_LIBRARY = `${SERVED}/library`;

/**
 Where the program under test keeps its own files: on the computer's drive, beside the network folder.
 */
const HOME_BESIDE_THE_MOUNT = '/var/tmp/imitated-storage-home';

/**
 Folder of rclone's cache.
 */
const RCLONE_CACHE = '/var/tmp/imitated-storage-vfs';

/**
 Configuration of the Samba server of this run.
 */
const SAMBA_CONFIGURATION = '/run/imitated-storage/smb.conf';

/**
 Starts a server for the folder on the loopback, mounts it, and slows the loopback.

 @returns the mounted folder

 @example
 ```ts
 await mountNetwork({
   storage: { family: 'network', protocol: 'nfs', roundTripMs: 12, },
   library: '/var/tmp/library',
   rclone: '/usr/bin/rclone',
 },);
 ```
 */
export async function mountNetwork(
  {
    storage,
    library,
    rclone,
  }: {
    readonly storage: NetworkStorage;
    readonly library: string;
    readonly rclone: string;
  },
): Promise<Mounted> {
  await run({
    command: 'rm',
    args: [
      '-rf',
      SERVED,
      HOME_BESIDE_THE_MOUNT,
      RCLONE_CACHE,
    ],
  },);
  await mkdir(
    SERVED,
    { recursive: true, },
  );
  await mkdir(
    HOME_BESIDE_THE_MOUNT,
    { recursive: true, },
  );
  await mkdir(
    '/mnt/n',
    { recursive: true, },
  );
  await mkdir(
    '/run/imitated-storage',
    { recursive: true, },
  );
  await cp(
    library,
    SERVED_LIBRARY,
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
        `localhost:${SERVED}`,
      ],
    },);
    await run({
      command: 'mount',
      args: [
        '-t',
        'nfs4',
        `localhost:${SERVED}`,
        '/mnt/n',
      ],
    },);
    stops.push(async function unexport(): Promise<void> {
      await run({
        command: 'exportfs',
        args: [
          '-u',
          `localhost:${SERVED}`,
        ],
      },);
    },);
  }
  else if (storage.protocol === 'smb') {
    await writeFile(
      SAMBA_CONFIGURATION,
      `[global]\nmap to guest = Bad User\n[imitated]\npath = ${SERVED}\n`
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
        `--configfile=${SAMBA_CONFIGURATION}`,
      ],
    },),);
    await pause(SERVER_START_MS,);
    await run({
      command: 'mount',
      args: [
        '-t',
        'cifs',
        '//127.0.0.1/imitated',
        '/mnt/n',
        '-o',
        `guest,vers=3.1.1${process.env.MP_CIFS_OPTIONS ? `,${process.env.MP_CIFS_OPTIONS}` : ''}`,
      ],
    },);
  }
  else {
    stops.push(background({
      command: rclone,
      args: [
        'serve',
        'webdav',
        SERVED,
        '--addr',
        '127.0.0.1:8123',
      ],
    },),);
    await pause(SERVER_START_MS,);
    stops.push(background({
      command: rclone,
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
        RCLONE_CACHE,
        '--vfs-cache-mode',
        storage.protocol
          .slice('rclone-'.length,),
      ],
    },),);
    await pause(MOUNT_START_MS,);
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
    library: '/mnt/n/library',
    elsewhere: SERVED_LIBRARY,
    home: HOME_BESIDE_THE_MOUNT,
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
          `sleep ${String(ms / MS_PER_SECOND,)}; tc qdisc change dev lo root netem delay ${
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
