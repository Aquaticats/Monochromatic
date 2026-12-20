/**
 Beam backend.

 Assembles the lifecycle, exec, file transfer and update operations into a
 {@link Backend}. The registry loads this module lazily, so Beam's command
 requirement never engages unless the backend is selected.

 Every machine this backend makes is asked for on Beam's spot tier first, then
 shared, then performance; Beam's refusal of the size on shared is what moves a
 create to performance, while the account's processor quota refusal waits for
 room and retries the same request on the same tier until Beam accepts it or the
 caller's deadline passes, asking for no other tier.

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
import { beamRemoveCommitTemplate, } from './remove-template.ts';
import { beamRunCommit, } from './run-commit.ts';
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
  removeTemplate: beamRemoveCommitTemplate,
  runCommit: beamRunCommit,
  pushFile: beamPush,
  run: beamRun,
  shell: beamShell,
  sizes: beamSizes,
  update: beamUpdate,
};
