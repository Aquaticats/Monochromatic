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
import { beamImageRefusal, } from './image-refusal.ts';

/**
 Beam backend implementing the full {@link Backend} contract.

 @example
 ```ts
 await beamBackend.create({ name: 'dev-01' });
 await beamBackend.exec({ name: 'dev-01', words: ['uname -a'] });
 ```
 */
export const beamBackend: Backend = {
  clone: async function clone(args,) { return (await import('./clone.ts')).beamClone(args,); },
  async create(args,): Promise<CreatedMachine> {
    refuseANeedTheProviderLacks({
      ...((args.needs === undefined) ? {} : { needs: args.needs, }),
      provider: 'beam',
    },);
    return await (await import('./create.ts')).beamCreate(args,);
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
    await (await import('./stored-image-bake.ts')).bakeBeamDevToolsImage({ signal: abort.signal, },);
  },
  destroy: async function destroy(args,) { return (await import('./destroy-and-list.ts')).beamDestroy(args,); },
  destroyAll: async function destroyAll() { return (await import('./destroy-and-list.ts')).beamDestroyAll(); },
  imageRefusal: beamImageRefusal,
  exec: async function exec(args,) { return (await import('./exec.ts')).beamExec(args,); },
  leftovers: async function leftovers() { return (await import('./destroy-and-list.ts')).beamLeftovers(); },
  list: async function list() { return (await import('./destroy-and-list.ts')).beamList(); },
  pullFile: async function pullFile(args,) { return (await import('./beam-pull.ts')).beamPull(args,); },
  removeImage: async function removeImage(args,) {
    return (await import('./remove-image.ts')).beamRemoveStoredImage(args,);
  },
  removeTemplate: async function removeTemplate(args,) {
    return (await import('./remove-template.ts')).beamRemoveCommitTemplate(args,);
  },
  runCommit: async function runCommit(args,) { return (await import('./run-commit.ts')).beamRunCommit(args,); },
  pushFile: async function pushFile(args,) { return (await import('./beam-push.ts')).beamPush(args,); },
  run: async function run(args,) { return (await import('./exec.ts')).beamRun(args,); },
  shell: async function shell(args,) { return (await import('./exec.ts')).beamShell(args,); },
  sizes: async function sizes(args,) { return (await import('./sizes.ts')).beamSizes(args,); },
  update: async function update() { return (await import('./update.ts')).beamUpdate(); },
};
