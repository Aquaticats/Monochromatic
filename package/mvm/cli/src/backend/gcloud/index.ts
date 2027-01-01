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
import { gcloudClone, } from './clone.ts';
import { gcloudCreate, } from './create.ts';
import {
  gcloudDestroy,
  gcloudDestroyAll,
  gcloudLeftovers,
  gcloudList,
} from './destroy-and-list.ts';
import { gcloudRemoveNetwork, } from './remove-network.ts';
import { gcloudRemoveCommitTemplate, } from './remove-template.ts';
import { gcloudRemoveStoredImage, } from './remove-image.ts';
import { bakeGcloudDevToolsImage, } from './stored-image-bake.ts';
import { gcloudRun, } from './run.ts';
import { gcloudRunCommit, } from './run-commit.ts';
import {
  pullFileFromGcloudMachine,
  pushFileToGcloudMachine,
} from './gcloud-guest-file-transfer.ts';
import { gcloudSizes, } from './sizes.ts';
import {
  gcloudExec,
  gcloudShell,
} from './ssh.ts';
import { gcloudUpdate, } from './update.ts';
import { devToolsSystemFromEnvironment, } from '../../dev-tools-image.ts';

/**
 Google Cloud backend implementing the full {@link Backend} contract.

 @example
 ```ts
 await gcloudBackend.create({ name: 'dev-01' });
 await gcloudBackend.exec({ name: 'dev-01', words: ['uname -a'] });
 ```
 */
export const gcloudBackend: Backend = {
  clone: gcloudClone,
  create: gcloudCreate,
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
    // The create that started this unit names the system in the environment.
    await bakeGcloudDevToolsImage({
      signal: abort.signal,
      system: devToolsSystemFromEnvironment(),
    },);
  },
  destroy: gcloudDestroy,
  destroyAll: gcloudDestroyAll,
  exec: async function exec(args,) {
    return await gcloudExec({
      ...args,
      inRunCommitMachine: true,
    },);
  },
  leftovers: gcloudLeftovers,
  list: gcloudList,
  pullFile: async function pullFile(args,) {
    return await pullFileFromGcloudMachine({
      ...args,
      project: '',
    },);
  },
  pushFile: async function pushFile(args,) {
    return await pushFileToGcloudMachine({
      ...args,
      project: '',
    },);
  },
  removeImage: gcloudRemoveStoredImage,
  removeNetwork: gcloudRemoveNetwork,
  removeTemplate: gcloudRemoveCommitTemplate,
  run: gcloudRun,
  runCommit: gcloudRunCommit,
  shell: gcloudShell,
  sizes: gcloudSizes,
  update: gcloudUpdate,
};
