/**
 AWS backend: a machine is made, reached, given files, listed and destroyed
 through the `aws` command, with SSH inside a Session Manager connection,
 `sizes` asks which machines a request may get, and `run-commit` runs one
 command line on a fresh machine, booted from the region's dev-tools image of
 the day when one stands there, without keeping a template. `remove-image`
 removes such an image. `run`, clones and templates are not built, and each is
 refused naming itself.

 @module
 */

import type { Backend, } from '../types.ts';
import { awsCreate, } from './create.ts';
import {
  awsDestroy,
  awsDestroyAll,
} from './destroy.ts';
import { awsLeftovers, } from './leftovers.ts';
import { awsList, } from './list.ts';
import { awsRemoveStoredImage, } from './remove-image.ts';
import { awsRunCommit, } from './run-commit.ts';
import { awsSizes, } from './sizes.ts';
import {
  awsExec,
  awsPull,
  awsPush,
} from './ssh-through-session.ts';

/**
 An operation of this backend that is not built.

 @param command - the command as a person types it

 @returns a function that refuses it
 */
function notBuilt(command: string,): () => Promise<never> {
  return function refuse(): Promise<never> {
    return Promise.reject(new Error(
      `mvm ${command} is not built yet for the aws backend: create, exec, push, pull, list, destroy, leftovers, remove-image, run-commit and sizes work there`,
    ),);
  };
}

/**
 Says why the AWS backend cannot boot a named image: it boots Ubuntu 24.04 only
 so far.

 @param image - image the caller named

 @returns the reason, or empty text when AWS boots it

 @example
 ```ts
 awsImageRefusal({ image: 'ubuntu' }); // ''
 ```
 */
function awsImageRefusal({ image, }: { readonly image: string; },): string {
  return (image === '')
    || (image === 'ubuntu')
    || (image === 'default')
    ? ''
    : `the aws backend boots Ubuntu 24.04 only so far: leave out --image, which named "${image}"`;
}

/**
 AWS backend.

 @example
 ```ts
 await awsBackend.create({ location: 'us-east-1', name: 'dev-01', vcpus: 4 });
 ```
 */
export const awsBackend: Backend = {
  bakeDevToolsImage: notBuilt('update',),
  bakeDevToolsTemplate: notBuilt('update',),
  bakeStoredImage: notBuilt('update',),
  clone: notBuilt('create --from',),
  create: awsCreate,
  destroy: awsDestroy,
  destroyAll: awsDestroyAll,
  exec: awsExec,
  imageRefusal: awsImageRefusal,
  leftovers: awsLeftovers,
  list: awsList,
  pullFile: awsPull,
  pushFile: awsPush,
  removeImage: awsRemoveStoredImage,
  removeNetwork: notBuilt('remove-network',),
  removeTemplate: notBuilt('remove-template',),
  run: notBuilt('run',),
  runCommit: awsRunCommit,
  screenshot: notBuilt('screenshot',),
  shell: notBuilt('shell',),
  sizes: awsSizes,
  update: notBuilt('update',),
};
