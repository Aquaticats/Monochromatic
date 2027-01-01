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
import { bakeUtmBaseFromEnvironment, } from './utm-base-bake.ts';

/**
 Runs one `run-commit` on a Mac through the backend module.

 @param args - run-commit arguments

 @returns the command's exit status and whether its machine is gone
 */
async function runCommitBackendCommand(args: Parameters<NonNullable<Backend['runCommit']>>[0],): Promise<Awaited<ReturnType<NonNullable<Backend['runCommit']>>>> {
  /**
   Module running one command on an ephemeral machine, loaded only when a run-commit runs.
   */
  const { utmRunCommit, } = await import('./run-commit.ts');
  return await utmRunCommit(args,);
}

/**
 The UTM backend: Linux machines on a Mac.
 */
export const utmBackend: Backend = {
  bakeDevToolsTemplate: bakeUtmBaseFromEnvironment,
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
    return Promise.reject(new Error('the utm backend runs no throwaway machine yet: use run-commit for one command in a fresh Linux machine',),);
  },
  runCommit: runCommitBackendCommand,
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
    return Promise.reject(new Error('the utm backend updates nothing: its base is one Ubuntu 26.04 arm64 cloud image on the Mac\'s external drive',),);
  },
};
