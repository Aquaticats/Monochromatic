/**
 The pacman keyring of one new CachyOS container. A container boots no service
 that would make one, so `mvm create` makes it in the container, once, before it
 answers that the container stands.

 @module
 */

import { CONTAINER_PACMAN_KEYRING_SCRIPT, } from '../../pacman-keyring.ts';
import { ContainerRouteFailureError, } from '../route-failure.ts';
import { PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME, } from './dev-tools-image.ts';
import { runPodman, } from './runner.ts';

/**
 Makes a started container's own pacman keyring when its image is a CachyOS
 image mvm baked, and does nothing for any other image. A container it cannot
 make one in is removed: it would hold the image's key, or none.

 @param fullName - full name of the started container

 @param image - image reference the container was made from

 @param deadlineMs - longest each Podman command may run

 @throws {@link ContainerRouteFailureError} when the keyring cannot be made

 @example
 ```ts
 await makeContainerKeyring({ deadlineMs: 300_000, fullName: 'mvm-dev', image });
 ```
 */
export async function makeContainerKeyring({
  deadlineMs,
  fullName,
  image,
}: {
  readonly deadlineMs: number;
  readonly fullName: string;
  readonly image: string;
},): Promise<void> {
  if (!image.startsWith(`${PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME}:`,))
    return;
  /**
   What `podman exec` answered.
   */
  const made = await runPodman({
    args: [
      'exec',
      fullName,
      'sh',
      '-c',
      CONTAINER_PACMAN_KEYRING_SCRIPT,
    ],
    deadlineMs,
  },);
  if (made.status === 0)
    return;
  await runPodman({
    args: [
      'rm',
      '--force',
      fullName,
    ],
    deadlineMs,
  },);
  throw new ContainerRouteFailureError({
    kind: 'request',
    message: `making ${fullName}'s own pacman keyring with pacman-key exited ${
      String(made.status ?? 'without a status',)
    }, so the container was removed: ${`${made.stderr}${made.stdout}`.trim()}
A "Permission denied" for a program here may be this computer's AppArmor profile for pacman-key, which also confines it inside a container; /var/log/audit/audit.log names what it refused.`,
  },);
}
