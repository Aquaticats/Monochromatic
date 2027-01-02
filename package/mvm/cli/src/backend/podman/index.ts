/**
 The Podman container route on this workstation.

 It makes, lists, reaches and destroys a container under this account's Podman,
 using `mvm-<name>` as the container's own name and the `mvm=true` label to mark
 what mvm may sweep.

 @module
 */

import { refusingClone, } from '../container-routes/unsupported-clone.ts';
import type {
  Backend,
  Leftover,
} from '../types.ts';
import { podmanCreate, } from './create.ts';
import {
  podmanExec,
  podmanPull,
  podmanPush,
  podmanShell,
} from './exec.ts';
import {
  podmanDestroy,
  podmanDestroyAll,
  podmanList,
  podmanRun,
  podmanSizes,
} from './lifecycle.ts';
import { bakePodmanDevToolsImage, } from './default-image.ts';
import { renewTheImagesOfAPodmanUpdate, } from './renew-the-images-of-a-podman-update.ts';

/**
 Podman container route implementing the container part of the {@link Backend}
 contract.

 @example
 ```ts
 await podmanBackend.create({ name: 'dev-01' });
 await podmanBackend.exec({ name: 'dev-01', words: ['true'] });
 ```
 */
export const podmanBackend: Backend = {
  bakeDevToolsImage: bakePodmanDevToolsImage,
  clone: refusingClone({
    kind: 'podman',
    what: 'container',
  }),
  create: podmanCreate,
  destroy: podmanDestroy,
  destroyAll: podmanDestroyAll,
  exec: podmanExec,
  leftovers: function noFolders(): Promise<readonly Leftover[]> {
    return Promise.resolve([],);
  },
  list: podmanList,
  pullFile: podmanPull,
  pushFile: podmanPush,
  run: podmanRun,
  shell: podmanShell,
  sizes: function sizes(args,) {
    return Promise.resolve(podmanSizes(args,),);
  },
  update: renewTheImagesOfAPodmanUpdate,
};

export {
  PODMAN_BASE_IMAGE,
  PODMAN_COMMAND_ENV,
  PODMAN_DEFAULT_IMAGE,
  PODMAN_IDLE_COMMAND,
  PODMAN_REMEDY,
  podmanCommand,
  podmanContainerName,
  validatePodmanName,
} from './config.ts';
export {
  bakePodmanDevToolsImage,
  ensureDefaultPodmanImage,
  NO_LOCK_PODMAN_CACHYOS_IMAGE_NOTE,
  NO_LOCK_PODMAN_IMAGE_NOTE,
  PODMAN_DEV_TOOLS_BAKE_LOCK_IMAGE,
  updatePodmanDevToolsImage,
} from './default-image.ts';
export {
  listPodmanDevToolsImages,
  type PodmanDevToolsImageEntry,
  podmanDevToolsImagesOf,
} from './dev-tools-image-listing.ts';
export {
  containerfileOf,
  ensurePodmanDevToolsImage,
  PODMAN_DEV_TOOLS_CACHYOS_IMAGE_NAME,
  PODMAN_DEV_TOOLS_IMAGE_NAME,
  PODMAN_DEV_TOOLS_LABEL,
  type PodmanCachyosImageOptions,
  podmanBaseImageOf,
  podmanDevToolsImageNameOf,
  podmanDevToolsReleasesPathOf,
  type PodmanDevToolsImage,
} from './dev-tools-image.ts';
export {
  listedContainerNames,
  podmanAllocation,
  podmanCreate,
} from './create.ts';
export {
  podmanExec,
  podmanPull,
  podmanPush,
  podmanShell,
} from './exec.ts';
export {
  podmanDestroy,
  podmanDestroyAll,
  podmanList,
  podmanListTimeoutMs,
  podmanRun,
  podmanSizes,
} from './lifecycle.ts';
export {
  podmanOutputExcerpt,
  runPodman,
  type PodmanAnswer,
} from './runner.ts';
