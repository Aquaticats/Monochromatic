/**
 The UTM backend's operations assembled into the one `Backend` value the
 registry selects: the Linux machine operations on the Mac and the refusals for
 what the backend does not build yet.

 @module
 */

import type {
  Backend,
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import { create, } from './utm-create-operation.ts';
import {
  destroy,
  destroyAll,
} from './utm-destroy-operations.ts';
import {
  exec,
  pullFile,
  pushFile,
} from './utm-guest-operations.ts';
import {
  leftovers,
  list,
} from './utm-host-listing-operations.ts';
import { screenshot, } from './utm-screenshot.ts';

/**
 The UTM backend: Linux machines on a Mac.
 */
export const utmBackend: Backend = {
  clone: function clone(): Promise<void> {
    return Promise.reject(new Error('the utm backend clones nothing yet: a copy of a running machine through cp -c -R is not built',),);
  },
  create,
  destroy,
  destroyAll,
  exec,
  leftovers,
  list,
  pullFile,
  pushFile,
  run: function run(): Promise<never> {
    return Promise.reject(new Error('the utm backend runs no throwaway machine yet: run-commit comes last',),);
  },
  screenshot,
  shell: function shell(): Promise<never> {
    return Promise.reject(new Error('the utm backend opens no interactive shell yet: use exec',),);
  },
  sizes: function sizes(_args: SizesRequest,): Promise<SizesAnswer> {
    return Promise.resolve({
      lines: ['the utm backend makes one size: 2 processors and 2 GiB, a copy of the Ubuntu base on the Mac\'s external drive',],
    },);
  },
  update: function update(): Promise<void> {
    return Promise.reject(new Error('the utm backend updates nothing: its base is one Ubuntu 24.04 arm64 cloud image on the Mac\'s external drive',),);
  },
};
