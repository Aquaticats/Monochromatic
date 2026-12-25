/**
 The one-shot `mvm run` on the Google Cloud backend, through the shared
 ephemeral-run helper so the machine is destroyed on success, failure or a
 signal and the may-still-stand sentence names this backend.

 @module
 */

import { ephemeralRun, } from '../ephemeral-run.ts';
import type {
  Backend,
  RunOutcome,
} from '../types.ts';
import { gcloudClone, } from './clone.ts';
import { gcloudCreate, } from './create.ts';
import { gcloudDestroy, } from './destroy-and-list.ts';
import { gcloudExec, } from './ssh.ts';

/**
 Creates an ephemeral Google Cloud machine, runs a command in it, then destroys
 it, so a billed machine never outlives the call.

 @param args - what the run is given; a rented machine always has a network
 interface and shows no screen here, so asking otherwise is refused

 @returns captured stdout, stderr, and exit code, and whether the machine is
 confirmed gone

 @throws Error when a floor is asked beside a clone, a guest with no network
 device is asked for, or the machine cannot be made

 @example
 ```ts
 const result = await gcloudRun({ words: ['uname -a'] });
 ```
 */
export function gcloudRun(args: Parameters<Backend['run']>[0],): Promise<RunOutcome> {
  return ephemeralRun({
    // Whole, so that an argument a run learns later reaches the create too.
    ...args,
    ops: {
      clone: gcloudClone,
      create: gcloudCreate,
      destroy: gcloudDestroy,
      exec: gcloudExec,
      kind: 'gcloud',
    },
  },);
}
