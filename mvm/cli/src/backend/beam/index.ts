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

import type {
  Backend,
  CreatedMachine,
} from '../types.ts';
import { refuseANeedTheProviderLacks, } from '../which-providers-meet-a-need.ts';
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
import { beamRemoveStoredImage, } from './remove-image.ts';
import { beamRunCommit, } from './run-commit.ts';
import { beamSizes, } from './sizes.ts';
import { bakeBeamDevToolsImage, } from './stored-image-bake.ts';
import { beamImageRefusal, } from './image-refusal.ts';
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
  async create(args,): Promise<CreatedMachine> {
    refuseANeedTheProviderLacks({
      ...((args.needs === undefined) ? {} : { needs: args.needs, }),
      provider: 'beam',
    },);
    return await beamCreate(args,);
  },
  async bakeStoredImage(): Promise<void> {
    /**
     Abort signal the bake watches so a signal removes what it made before exit.
     */
    const abort = new AbortController();
    /**
     Handles one termination signal by aborting the bake.

     @param _signal - signal that arrived
     */
    function onSignal(_signal: NodeJS.Signals,): void {
      abort.abort();
    }
    process.on(
      'SIGINT',
      onSignal,
    );
    process.on(
      'SIGTERM',
      onSignal,
    );
    /**
     Guard that removes both signal listeners when this scope ends.
     */
    using _listeners = {
      [Symbol.dispose](): void {
        process.removeListener(
          'SIGINT',
          onSignal,
        );
        process.removeListener(
          'SIGTERM',
          onSignal,
        );
      },
    };
    await bakeBeamDevToolsImage({ signal: abort.signal, },);
  },
  destroy: beamDestroy,
  destroyAll: beamDestroyAll,
  imageRefusal: beamImageRefusal,
  exec: beamExec,
  leftovers: beamLeftovers,
  list: beamList,
  pullFile: beamPull,
  removeImage: beamRemoveStoredImage,
  removeTemplate: beamRemoveCommitTemplate,
  runCommit: beamRunCommit,
  pushFile: beamPush,
  run: beamRun,
  shell: beamShell,
  sizes: beamSizes,
  update: beamUpdate,
};
