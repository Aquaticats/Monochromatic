/**
 The Google Cloud Run jobs container route.

 It deploys, lists, executes and deletes a Cloud Run job through the `gcloud`
 command, using the account's own `gcloud` login and recording the job's region
 in `container-routes/gcloud-run/<name>.json`.

 @module
 */

import { refusingClone, } from '../container-routes/unsupported-clone.ts';
import type {
  Backend,
  Leftover,
} from '../types.ts';
import { gcloudRunCreate, } from './create.ts';
import {
  gcloudRunExec,
  gcloudRunPull,
  gcloudRunPush,
  gcloudRunShell,
} from './exec.ts';
import { gcloudRunImageRefusal, } from './image-refusal.ts';
import {
  gcloudRunDestroy,
  gcloudRunDestroyAll,
  gcloudRunList,
  gcloudRunRun,
  gcloudRunSizes,
} from './lifecycle.ts';

/**
 Cloud Run jobs route implementing the container part of the {@link Backend}
 contract.

 @example
 ```ts
 await gcloudRunBackend.create({ name: 'dev-01' });
 await gcloudRunBackend.exec({ name: 'dev-01', words: ['true'] });
 ```
 */
export const gcloudRunBackend: Backend = {
  clone: refusingClone({
    kind: 'gcloud-run',
    what: 'job',
  }),
  create: gcloudRunCreate,
  destroy: gcloudRunDestroy,
  destroyAll: gcloudRunDestroyAll,
  exec: gcloudRunExec,
  imageRefusal: gcloudRunImageRefusal,
  leftovers: function noFolders(): Promise<readonly Leftover[]> {
    return Promise.resolve([],);
  },
  list: gcloudRunList,
  pullFile: gcloudRunPull,
  pushFile: gcloudRunPush,
  run: gcloudRunRun,
  shell: gcloudRunShell,
  sizes: function sizes(args,) {
    return gcloudRunSizes(args,);
  },
  update: function noUpdate(): Promise<void> {
    return Promise.resolve();
  },
};

export {
  CLOUDRUN_MIN_MEMORY_GIB,
  CLOUDRUN_NAME_MAX_LENGTH,
  cloudRunJobAllocation,
  cloudRunMemoryWord,
  GCLOUDRUN_DEFAULT_IMAGE,
  GCLOUDRUN_DEFAULT_REGION,
  gcloudRunJobName,
  validateGcloudRunName,
  type CloudRunJobAllocation,
} from './config.ts';
export {
  classifyCloudRunFailure,
  EXEC_TIMEOUT_MS,
  gcloudRunCreate,
  jobNameOfRow,
  jobRegionOfRow,
} from './create.ts';
export {
  gcloudRunExec,
  gcloudRunPull,
  gcloudRunPush,
  gcloudRunRegionOf,
  gcloudRunShell,
} from './exec.ts';
export {
  gcloudRunDestroy,
  gcloudRunDestroyAll,
  gcloudRunList,
  gcloudRunRun,
  gcloudRunSizes,
} from './lifecycle.ts';
export {
  priceOfJobFromList,
  priceWordsOfJob,
} from './size-line.ts';

export { CLOUDRUN_LOG_WAIT_ENV, } from './what-an-execution-printed.ts';
