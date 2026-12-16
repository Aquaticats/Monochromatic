/**
 Beam backend.

 Assembles the lifecycle, exec, file transfer and update operations into a
 {@link Backend}. The registry loads this module lazily, so Beam's command
 requirement never engages unless the backend is selected.

 Every machine this backend makes is asked for on Beam's spot tier first; when
 spot is unavailable it takes a tier that cannot be interrupted, shared when the
 size fits shared's ceiling and performance otherwise.

 @module
 */

import type { Backend, } from '../types.ts';
import {
  beamDestroy,
  beamDestroyAll,
  beamLeftovers,
  beamList,
} from './destroy-and-list.ts';
import {
  beamExec,
  beamPull,
  beamPush,
  beamRun,
  beamShell,
} from './exec.ts';
import { beamClone, } from './clone.ts';
import { beamCreate, } from './create.ts';
import { beamSizes, } from './sizes.ts';
import { beamUpdate, } from './update.ts';

/**
 Beam backend implementing the full {@link Backend} contract.

 @example
 ```ts
 await beamBackend.create({ name: 'dev-01' });
 await beamBackend.exec({ name: 'dev-01', words: ['uname -a'] });
 ```
 */
export const beamBackend: Backend = {
  clone: beamClone,
  create: beamCreate,
  destroy: beamDestroy,
  destroyAll: beamDestroyAll,
  exec: beamExec,
  leftovers: beamLeftovers,
  list: beamList,
  pullFile: beamPull,
  pushFile: beamPush,
  run: beamRun,
  shell: beamShell,
  sizes: beamSizes,
  update: beamUpdate,
};
