/**
 Where `podman build` keeps its temporary files.

 Rationale: Buildah mounts an overlay over the build context with its writable folders below the temporary folder, and the
 kernel refuses that when they stand on an overlay file system themselves, as on a machine whose root is one. Memory takes
 them there. Everywhere else the temporary folder stays where it was, because the same folder also takes each finished
 layer of the image, and a large one does not fit into memory. See
 `doc/troubleshooting/podman-build-context-overlay-mount-fails-on-an-overlay-root.md`.
 */

import { statfs, } from 'node:fs/promises';

/**
 What `statfs` calls an overlay file system: `OVERLAYFS_SUPER_MAGIC` of the kernel's `linux/magic.h`.
 */
const OVERLAY_FILE_SYSTEM = 0x79_4C_76_30;

/**
 Folder `podman build` takes when `TMPDIR` names none.
 */
const TEMPORARY_FOLDER_OF_PODMAN = '/var/tmp';

/**
 Folder that stands in memory.
 */
const FOLDER_IN_MEMORY = '/dev/shm';

/**
 Whether a folder stands on an overlay file system.

 @param folder - existing folder

 @returns true for an overlay

 @example
 ```ts
 const overlay = await standsOnAnOverlay('/var/tmp');
 ```
 */
async function standsOnAnOverlay(folder: string,): Promise<boolean> {
  /**
   What the kernel says of the file system.
   */
  const { type, } = await statfs(folder,);
  return type === OVERLAY_FILE_SYSTEM;
}

/**
 Environment `podman build` runs with: the caller's, with the temporary folder in memory only where it would stand on an
 overlay file system.

 @param environment - caller's environment

 @param isOverlay - asks for the file system of a folder; a test gives its own answer

 @returns environment for the build

 @example
 ```ts
 const environment = await environmentOfAnImageBuild({ environment: process.env });
 ```
 */
export async function environmentOfAnImageBuild({
  environment,
  isOverlay = standsOnAnOverlay,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly isOverlay?: (folder: string,) => Promise<boolean>;
},): Promise<NodeJS.ProcessEnv> {
  if (await isOverlay(environment.TMPDIR ?? TEMPORARY_FOLDER_OF_PODMAN,)) {
    return {
      ...environment,
      TMPDIR: FOLDER_IN_MEMORY,
    };
  }
  return environment;
}
