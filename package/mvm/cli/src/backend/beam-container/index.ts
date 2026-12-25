/**
 The Beam container sandbox route.

 It makes, lists, reaches and stops a plain Beam container sandbox (never a VM
 backed sandbox), using `beam container` and recording the provider identifier
 in `container-routes/beam-container/<name>.json`.

 @module
 */

import { refusingClone, } from '../container-routes/unsupported-clone.ts';
import type {
  Backend,
  Leftover,
} from '../types.ts';
import { beamContainerCreate, } from './create.ts';
import {
  beamContainerExec,
  beamContainerPull,
  beamContainerPush,
  beamContainerShell,
} from './exec.ts';
import { beamContainerImageRefusal, } from './image-refusal.ts';
import {
  beamContainerDestroy,
  beamContainerDestroyAll,
  beamContainerList,
  beamContainerRun,
  beamContainerSizes,
} from './lifecycle.ts';
import { streamBeamContainerCommand, } from './stream-exec.ts';

/**
 Beam container route implementing the container part of the {@link Backend}
 contract.

 @example
 ```ts
 await beamContainerBackend.create({ name: 'dev-01' });
 await beamContainerBackend.exec({ name: 'dev-01', words: ['true'] });
 ```
 */
export const beamContainerBackend: Backend = {
  clone: refusingClone({
    kind: 'beam-container',
    what: 'sandbox',
  }),
  create: beamContainerCreate,
  destroy: beamContainerDestroy,
  destroyAll: beamContainerDestroyAll,
  exec: beamContainerExec,
  imageRefusal: beamContainerImageRefusal,
  leftovers: function noFolders(): Promise<readonly Leftover[]> {
    return Promise.resolve([],);
  },
  list: beamContainerList,
  pullFile: beamContainerPull,
  pushFile: beamContainerPush,
  run: beamContainerRun,
  shell: beamContainerShell,
  sizes: function sizes(args,) {
    return beamContainerSizes(args,);
  },
  streamExec: streamBeamContainerCommand,
  update: function noUpdate(): Promise<void> {
    return Promise.resolve();
  },
};

export {
  BEAM_CONTAINER_REGION,
  BEAM_CONTAINER_TTL_SECONDS,
  beamContainerName,
  validateBeamContainerName,
} from './config.ts';
export {
  beamContainerAllocation,
  beamContainerCreate,
  containerIdOfCreateAnswer,
} from './create.ts';
export {
  beamContainerExec,
  beamContainerIdOf,
  beamContainerPull,
  beamContainerPush,
  beamContainerShell,
} from './exec.ts';
export {
  beamContainerDestroy,
  beamContainerDestroyAll,
  beamContainerList,
  beamContainerRun,
  beamContainerSizes,
  parseContainerListing,
} from './lifecycle.ts';
export { streamBeamContainerCommand, } from './stream-exec.ts';
export { currentBeamImageAsk, } from './which-cachyos-build-beam-is-asked-for.ts';
