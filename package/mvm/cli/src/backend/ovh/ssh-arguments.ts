/**
 The argv builders the OVHcloud backend hands `ssh` and `scp`: the managed key and
 quiet host-key options both tools share, the `user@host` target the image's own
 account makes, and the exec and transfer argument vectors.

 `ssh.ts` runs these, and `index.ts` exposes them through it.

 @module
 */

import { privateKeyPath, } from './ssh-key.ts';

//region Constants

/**
 Per-connection timeout in seconds passed to ssh and scp.
 */
const CONNECT_TIMEOUT_S = 10;

//endregion Constants

//region Arg builders

/**
 Shared ssh and scp options: managed key, no host-key persistence, quiet
 logging, and a bounded connect timeout.
 
 @returns option tokens common to ssh and scp
 
 @example
 ```ts
 ovhSshBaseOpts(); // ['-i', '<data dir>/id_ed25519', '-o', 'UserKnownHostsFile=/dev/null', ...]
 ```
 */
export function ovhSshBaseOpts(): readonly string[] {
  return [
    '-i',
    privateKeyPath(),
    '-o',
    'UserKnownHostsFile=/dev/null',
    '-o',
    'StrictHostKeyChecking=no',
    '-o',
    'LogLevel=ERROR',
    '-o',
    `ConnectTimeout=${String(CONNECT_TIMEOUT_S,)}`,
  ];
}

/**
 Builds the `user@host` connection target from the account the image names.
 
 @param ip - instance public IPv4
 
 @param user - login account the image names
 
 @returns `<user>@<ip>` connection target
 
 @example
 ```ts
 ovhConnectionTarget({ ip: '192.0.2.10', user: 'ubuntu' }); // 'ubuntu@192.0.2.10'
 ```
 */
export function ovhConnectionTarget({
  ip,
  user,
}: {
  readonly ip: string;
  readonly user: string;
},): string {
  return `${user}@${ip}`;
}

/**
 Builds the ssh argv for running one command remotely. The command is one argv
 element, so ssh forwards it verbatim to the remote login shell.
 
 @param command - command to run in the remote login shell
 
 @param ip - instance public IPv4
 
 @param user - login account the image names
 
 @returns ssh argument vector, without the executable
 
 @example
 ```ts
 ovhSshExecArgs({ ip: '192.0.2.10', user: 'ubuntu', command: 'echo "a;b"' });
 ```
 */
export function ovhSshExecArgs({
  command,
  ip,
  user,
}: {
  readonly command: string;
  readonly ip: string;
  readonly user: string;
},): readonly string[] {
  return [
    ...ovhSshBaseOpts(),
    ovhConnectionTarget({
      ip,
      user,
    },),
    command,
  ];
}

/**
 Builds the scp argv for pushing a local file to a remote path. The remote
 target is one argv element; scp's SFTP mode treats the path literally.
 
 @param guestPath - destination path on the instance
 
 @param hostPath - local source path
 
 @param ip - instance public IPv4
 
 @param user - login account the image names
 
 @returns scp argument vector, without the executable
 
 @example
 ```ts
 ovhScpPushArgs({ ip: '192.0.2.10', user: 'ubuntu', hostPath: '/tmp/a', guestPath: '/home/ubuntu/a' });
 ```
 */
export function ovhScpPushArgs({
  guestPath,
  hostPath,
  ip,
  user,
}: {
  readonly guestPath: string;
  readonly hostPath: string;
  readonly ip: string;
  readonly user: string;
},): readonly string[] {
  return [
    ...ovhSshBaseOpts(),
    hostPath,
    `${ovhConnectionTarget({
      ip,
      user,
    },)}:${guestPath}`,
  ];
}

/**
 Builds the scp argv for pulling a remote file to a local path.
 
 @param guestPath - source path on the instance
 
 @param ip - instance public IPv4
 
 @param localPath - local destination path
 
 @param user - login account the image names
 
 @returns scp argument vector, without the executable
 
 @example
 ```ts
 ovhScpPullArgs({ ip: '192.0.2.10', user: 'ubuntu', guestPath: '/home/ubuntu/a', localPath: '/tmp/a' });
 ```
 */
export function ovhScpPullArgs({
  guestPath,
  ip,
  localPath,
  user,
}: {
  readonly guestPath: string;
  readonly ip: string;
  readonly localPath: string;
  readonly user: string;
},): readonly string[] {
  return [
    ...ovhSshBaseOpts(),
    `${ovhConnectionTarget({
      ip,
      user,
    },)}:${guestPath}`,
    localPath,
  ];
}

//endregion Arg builders
