/**
 Command lines for a recording container that runs a service manager.

 The container starts `/bin/sh` only long enough to write an invented machine
 id and replace itself with `/sbin/init`. The recorder process and each
 pre-recording command then reach the container through `podman exec`, as the
 invented user or as root.
 */

import type {
  ContainerPreparationStep,
} from './container-service-manager-requirements.ts';
import { INVENTED_IDENTITY, } from './invented-recording-identity.ts';

/**
 Podman arguments that run a systemd container with the rights its units need.

 `SYS_ADMIN` lets systemd inside the rootless user namespace create the mount
 namespaces its units declare. The container stays on `--network=none` and its
 default limits.
 */
export const SYSTEMD_CONTAINER_PODMAN_ARGUMENTS: readonly string[] = [
  '--systemd=always',
  '--cgroupns=private',
  '--cap-add=SYS_ADMIN',
  '--tmpfs',
  '/run:rw',
];

/**
 Shell command that writes an invented machine id before systemd starts.

 Without a machine id systemd creates the text `uninitialized`, and
 `systemd-creds` then refuses to lock a master key with the error `Package
 not installed` (systemd issue 31895). The id comes from the container's
 random device, never from the host, and no recording prints it.
 */
export const SYSTEMD_CONTAINER_START_COMMAND: string =
  String.raw`head -c 16 /dev/urandom | od -An -tx1 | tr -d ' \n' > /etc/machine-id; chmod 444 /etc/machine-id; exec /sbin/init`;

/**
 Arguments for one `podman exec` of a pre-recording command.

 @param containerName - name of the running recording container

 @param step - checked preparation command

 @param recordedUser - `uid:gid` text of the invented user

 @returns arguments after the `podman` program name

 @example
 ```ts
 const args = buildPreparationExecArguments({
   containerName: 'terminal-recording-staging',
   step: { program: '/usr/bin/true', arguments: [] },
   recordedUser: '1000:1000',
 });
 ```
 */
export function buildPreparationExecArguments({
  containerName,
  step,
  recordedUser,
}: {
  readonly containerName: string;
  readonly step: ContainerPreparationStep;
  readonly recordedUser: string;
},): readonly string[] {
  /**
   Container user id and group id text for this step.
   */
  const user = step.asRoot === true ? '0:0' : recordedUser;
  return [
    'exec',
    '--user',
    user,
    containerName,
    step.program,
    ...step.arguments,
  ];
}

/**
 Arguments for the `podman exec` that runs the recorder inside a systemd
 container.

 @param containerName - name of the running recording container

 @param castFileName - cast file name inside the container's output folder

 @param recordedUser - `uid:gid` text of the invented user

 @returns arguments after the `podman` program name

 @example
 ```ts
 const args = buildRecorderExecArguments({
   containerName: 'terminal-recording-staging',
   castFileName: 'demo.cast',
   recordedUser: '1000:1000',
 });
 ```
 */
export function buildRecorderExecArguments({
  containerName,
  castFileName,
  recordedUser,
}: {
  readonly containerName: string;
  readonly castFileName: string;
  readonly recordedUser: string;
},): readonly string[] {
  return [
    'exec',
    '--user',
    recordedUser,
    '--workdir',
    INVENTED_IDENTITY.home,
    containerName,
    '/usr/local/bin/node',
    '/recording/input/recorder.mjs',
    'run-in-container',
    '--scenario',
    '/recording/input/scenario.ts',
    '--cast',
    `/recording/output/${castFileName}`,
  ];
}
