/**
 Hetzner Cloud backend.
 
 Assembles the lifecycle, exec, and update operations into a {@link Backend}.
 The registry loads this module lazily so the Hetzner code (and a token
 requirement) never engages unless the backend is selected.
 
 @module
 */

import type {
  Backend,
  CreatedMachine,
  RunOutcome,
} from '../types.ts';
import { refuseANeedTheProviderLacks, } from '../which-providers-meet-a-need.ts';
import {
  hetznerExec,
  hetznerPull,
  hetznerPush,
  hetznerRun,
  hetznerShell,
} from './exec.ts';
import {
  hetznerDestroy,
  hetznerDestroyAll,
  hetznerList,
} from './destroy-and-list.ts';
import {
  hetznerClone,
  hetznerCreate,
} from './lifecycle.ts';
import { hetznerLeftovers, } from './leftover-folders.ts';
import { hetznerSizes, } from './sizes.ts';
import { hetznerUpdate, } from './update.ts';
import { refuseSpotOnOnDemandBackend, } from '../rental-kind.ts';

/**
 Hetzner Cloud backend implementing the full {@link Backend} contract.
 
 @example
 ```ts
 await hetznerBackend.create({ name: 'dev-01' });
 await hetznerBackend.exec({ command: 'uname -a', name: 'dev-01' });
 ```
 */
export const hetznerBackend: Backend = {
  clone: hetznerClone,
  async create(args,): Promise<CreatedMachine> {
    refuseANeedTheProviderLacks({
      ...((args.needs === undefined) ? {} : { needs: args.needs, }),
      provider: 'hetzner',
    },);
    if (args.rental !== undefined)
      refuseSpotOnOnDemandBackend({
        backend: 'hetzner',
        rental: args.rental,
      },);
    return await hetznerCreate(args,);
  },
  destroy: hetznerDestroy,
  destroyAll: hetznerDestroyAll,
  exec: hetznerExec,
  leftovers: hetznerLeftovers,
  list: hetznerList,
  pullFile: hetznerPull,
  pushFile: hetznerPush,
  async run(args,): Promise<RunOutcome> {
    refuseANeedTheProviderLacks({
      ...((args.needs === undefined) ? {} : { needs: args.needs, }),
      provider: 'hetzner',
    },);
    return await hetznerRun(args,);
  },
  shell: hetznerShell,
  sizes: hetznerSizes,
  update: hetznerUpdate,
};
