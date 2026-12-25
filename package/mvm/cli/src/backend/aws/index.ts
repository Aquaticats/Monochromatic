/**
 AWS backend, of which `sizes` is built: it asks Amazon which machines a request
 may get and what each costs. Every other command is refused, naming itself.

 @module
 */

import type { Backend, } from '../types.ts';
import { awsSizes, } from './sizes.ts';

/**
 An operation of this backend that is not built.

 @param command - the command as a person types it

 @returns a function that refuses it
 */
function notBuilt(command: string,): () => Promise<never> {
  return function refuse(): Promise<never> {
    return Promise.reject(new Error(
      `mvm ${command} is not built yet for the aws backend: so far only \`mvm --backend aws sizes\` works there`,
    ),);
  };
}

/**
 AWS backend.

 @example
 ```ts
 const answer = await awsBackend.sizes({ vcpus: 4 });
 ```
 */
export const awsBackend: Backend = {
  bakeDevToolsImage: notBuilt('update',),
  bakeDevToolsTemplate: notBuilt('update',),
  bakeStoredImage: notBuilt('update',),
  clone: notBuilt('create --from',),
  create: notBuilt('create',),
  destroy: notBuilt('destroy',),
  destroyAll: notBuilt('destroy --all',),
  exec: notBuilt('exec',),
  leftovers: notBuilt('leftovers',),
  list: notBuilt('list',),
  pullFile: notBuilt('pull',),
  pushFile: notBuilt('push',),
  removeImage: notBuilt('remove-image',),
  removeNetwork: notBuilt('remove-network',),
  removeTemplate: notBuilt('remove-template',),
  run: notBuilt('run',),
  runCommit: notBuilt('run-commit',),
  screenshot: notBuilt('screenshot',),
  shell: notBuilt('shell',),
  sizes: awsSizes,
  update: notBuilt('update',),
};
