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
import { gcloudRun, } from './run.ts';
import { gcloudRunCommit, } from './run-commit.ts';
import {
  gcloudPull,
  gcloudPush,
} from './scp.ts';
import { gcloudSizes, } from './sizes.ts';
import {
  gcloudExec,
  gcloudShell,
} from './ssh.ts';
import { gcloudUpdate, } from './update.ts';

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
  destroy: gcloudDestroy,
  destroyAll: gcloudDestroyAll,
  exec: gcloudExec,
  leftovers: gcloudLeftovers,
  list: gcloudList,
  pullFile: gcloudPull,
  pushFile: gcloudPush,
  removeNetwork: gcloudRemoveNetwork,
  removeTemplate: gcloudRemoveCommitTemplate,
  run: gcloudRun,
  runCommit: gcloudRunCommit,
  shell: gcloudShell,
  sizes: gcloudSizes,
  update: gcloudUpdate,
};
