/**
 Google Cloud backend.

 Assembles the operations this build carries into a {@link Backend}: listing,
 destroying, folder leftovers and size listing, each driven through the
 `gcloud` command. The operations that create or reach a machine are stubs that
 refuse with a sentence naming the operation, because this round builds the
 backend's base, records and listing only; a later round adds create, clone,
 exec, push, pull, shell, run and update. The registry loads this module lazily,
 so the `gcloud` command requirement never engages unless the backend is
 selected.

 @module
 */

import type { Backend, } from '../types.ts';
import {
  gcloudDestroy,
  gcloudDestroyAll,
  gcloudLeftovers,
  gcloudList,
} from './destroy-and-list.ts';
import { gcloudSizes, } from './sizes.ts';

/**
 Builds the refusal an operation this build does not carry yet throws, naming
 the operation and what this build does carry.

 @param operation - operation name, such as `create`

 @throws Error naming the operation and the operations this build carries

 @example
 ```ts
 unbuilt('create');
 ```
 */
function unbuilt(operation: string,): never {
  throw new Error(
    `the gcloud backend does not build ${operation} yet: this build carries its records, listing, folder leftovers, destroy and sizes, and a later round adds create, clone, exec, push, pull, shell, run and update`,
  );
}

/**
 Google Cloud backend implementing the {@link Backend} contract with the
 operations this build carries and refusing the ones a later round adds.

 @example
 ```ts
 await gcloudBackend.list();
 await gcloudBackend.destroy({ word: 'dev-01' });
 ```
 */
export const gcloudBackend: Backend = {
  clone: function clone() {
    return unbuilt('clone',);
  },
  create: function create() {
    return unbuilt('create',);
  },
  destroy: gcloudDestroy,
  destroyAll: gcloudDestroyAll,
  exec: function exec() {
    return unbuilt('exec',);
  },
  leftovers: gcloudLeftovers,
  list: gcloudList,
  pullFile: function pullFile() {
    return unbuilt('pullFile',);
  },
  pushFile: function pushFile() {
    return unbuilt('pushFile',);
  },
  run: function run() {
    return unbuilt('run',);
  },
  shell: function shell() {
    return unbuilt('shell',);
  },
  sizes: gcloudSizes,
  update: function update() {
    return unbuilt('update',);
  },
};
