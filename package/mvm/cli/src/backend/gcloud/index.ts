/**
 Google Cloud backend.

 Assembles the lifecycle, exec, file transfer, shell, update and size operations
 into a {@link Backend}, each driven through the `gcloud` command. The registry
 loads this module lazily, so the `gcloud` command requirement never engages
 unless the backend is selected.

 Every operation names Google Cloud in its answer and masks the project id and
 every provider address, link and identifier, and every call names `--backend
 gcloud` because there is no default backend.

 @module
 */

import type { Backend, } from '../types.ts';

/**
 Google Cloud backend implementing the full {@link Backend} contract.

 @example
 ```ts
 await gcloudBackend.create({ name: 'dev-01' });
 await gcloudBackend.exec({ name: 'dev-01', words: ['uname -a'] });
 ```
 */
export const gcloudBackend: Backend = {
  clone: async function clone(args,) { return (await import('./clone.ts')).gcloudClone(args,); },
  create: async function create(args,) { return (await import('./create.ts')).gcloudCreate(args,); },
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
    /**
     Module baking the stored image, loaded only when a bake runs.
     */
    const { bakeGcloudDevToolsImage, } = await import('./stored-image-bake.ts');
    /**
     Module naming the system in the environment, loaded only when a bake runs.
     */
    const { devToolsSystemFromEnvironment, } = await import('../../dev-tools-image.ts');
    // The create that started this unit names the system in the environment.
    await bakeGcloudDevToolsImage({
      signal: abort.signal,
      system: devToolsSystemFromEnvironment(),
    },);
  },
  destroy: async function destroy(args,) { return (await import('./destroy-and-list.ts')).gcloudDestroy(args,); },
  destroyAll: async function destroyAll() { return (await import('./destroy-and-list.ts')).gcloudDestroyAll(); },
  exec: async function exec(args,) { return (await import('./ssh.ts')).gcloudExec(args,); },
  leftovers: async function leftovers() { return (await import('./leftovers.ts')).gcloudLeftovers(); },
  list: async function list() { return (await import('./list-gcloud-machines.ts')).gcloudList(); },
  pullFile: async function pullFile(args,) {
    return (await import('./gcloud-guest-file-transfer.ts')).pullFileFromGcloudMachine({
      ...args,
      project: '',
    },);
  },
  pushFile: async function pushFile(args,) {
    return (await import('./gcloud-guest-file-transfer.ts')).pushFileToGcloudMachine({
      ...args,
      project: '',
    },);
  },
  removeImage: async function removeImage(args,) {
    return (await import('./remove-image.ts')).gcloudRemoveStoredImage(args,);
  },
  removeNetwork: async function removeNetwork(args,) {
    return (await import('./remove-network.ts')).gcloudRemoveNetwork(args,);
  },
  removeTemplate: async function removeTemplate(args,) {
    return (await import('./remove-template.ts')).gcloudRemoveCommitTemplate(args,);
  },
  run: async function run(args,) { return (await import('./run.ts')).gcloudRun(args,); },
  runCommit: async function runCommit(args,) { return (await import('./run-commit.ts')).gcloudRunCommit(args,); },
  shell: async function shell(args,) { return (await import('./ssh.ts')).gcloudShell(args,); },
  sizes: async function sizes(args,) { return (await import('./sizes.ts')).gcloudSizes(args,); },
  update: async function update() { return (await import('./update.ts')).gcloudUpdate(); },
};
