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
  update: function noUpdate(): Promise<void> {
    return Promise.resolve();
  },
};

export {
  PODMAN_COMMAND_ENV,
  PODMAN_DEFAULT_IMAGE,
  PODMAN_IDLE_COMMAND,
  PODMAN_REMEDY,
  podmanCommand,
  podmanContainerName,
  validatePodmanName,
} from './config.ts';
export {
  listedContainerNames,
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
  podmanRun,
  podmanSizes,
} from './lifecycle.ts';
export {
  runPodman,
  type PodmanAnswer,
} from './runner.ts';
