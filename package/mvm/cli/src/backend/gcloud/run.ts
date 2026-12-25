/**
 The one-shot `mvm run` on the Google Cloud backend, through the shared
 ephemeral-run helper so the machine is destroyed on success, failure or a
 signal and the may-still-stand sentence names this backend.

 @module
 */

import type { NetworkMode, } from '../../network-mode.ts';
import type { ScreenMode, } from '../../screen-mode.ts';
import { ephemeralRun, } from '../ephemeral-run.ts';
import type { RunOutcome, } from '../types.ts';
import { gcloudClone, } from './clone.ts';
import { gcloudCreate, } from './create.ts';
import { gcloudDestroy, } from './destroy-and-list.ts';
import { gcloudExec, } from './ssh.ts';

/**
 Creates an ephemeral Google Cloud machine, runs a command in it, then destroys
 it, so a billed machine never outlives the call.

 @param from - source machine to clone from

 @param image - image the fresh machine is made from

 @param memoryGiB - least memory the fresh machine may have, in gibibytes

 @param network - whether the guest gets a network device; a Google Cloud
 machine is an instance the provider starts with a network interface, so `none`
 is refused here

 @param quotaWaitSeconds - longest the create waits for Google Cloud's quota

 @param screen - whether the guest gets a video card; a rented machine's screen
 is not reachable from here, so `on` is refused

 @param vcpus - fewest virtual CPUs the fresh machine may have

 @param words - words the caller gave, which become the line the guest's shell
 reads

 @returns captured stdout, stderr, and exit code, and whether the machine is
 confirmed gone

 @throws Error when a floor is asked beside a clone, a guest with no network
 device is asked for, or the machine cannot be made

 @example
 ```ts
 const result = await gcloudRun({ words: ['uname -a'] });
 ```
 */
export function gcloudRun({
  from,
  image,
  measure,
  memoryGiB,
  network,
  quotaWaitSeconds,
  screen,
  vcpus,
  words,
}: {
  readonly from?: string;
  readonly image?: string;
  readonly measure?: boolean;
  readonly memoryGiB?: number;
  readonly network?: NetworkMode;
  readonly quotaWaitSeconds?: number;
  readonly screen?: ScreenMode;
  readonly vcpus?: number;
  readonly words: readonly string[];
},): Promise<RunOutcome> {
  return ephemeralRun({
    ...(from !== undefined ? { from, } : {}),
    ...((image === undefined) ? {} : { image, }),
    ...((measure === undefined) ? {} : { measure, }),
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...(network === undefined ? {} : { network, }),
    ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
    ...(screen === undefined ? {} : { screen, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
    words,
    ops: {
      clone: gcloudClone,
      create: gcloudCreate,
      destroy: gcloudDestroy,
      exec: gcloudExec,
      kind: 'gcloud',
    },
  },);
}
