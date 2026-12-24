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
 Starts a server for the folder on the loopback, mounts it, and slows the loopback.

 @returns the mounted folder

 @example
 ```ts
 await mountNetwork({ storage: { family: 'network', protocol: 'nfs', roundTripMs: 12, }, library: '/var/tmp/library', },);
 ```
 */
export async function mountNetwork(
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
    await pause(SERVER_START_MS,);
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
    await pause(SERVER_START_MS,);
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
