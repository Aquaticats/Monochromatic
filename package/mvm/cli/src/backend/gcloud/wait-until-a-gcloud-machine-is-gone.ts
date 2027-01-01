/**
 Waiting until a Google Cloud machine and its boot disk have left the listings,
 and the sentence a destroy throws when they have not.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  DESTROY_TIMEOUT_MS,
  gcloudDestroyPollMs,
  SETTLED_GONE_READS,
} from './config.ts';
import {
  listGcloudDisks,
  listGcloudMachines,
  type GcloudLog,
} from './machine-presence.ts';
import { RUN_COMMIT_TEMPLATE_LABEL, } from './run-commit-disk-owner.ts';
import type { GcloudProject, } from './runner.ts';

/**
 The sentence a destroy throws when it could not confirm its machine gone.

 @param name - VM name without the mvm- prefix

 @param reason - what the last read or command said, masked

 @returns the sentence naming the machine and both commands a person acts with

 @example
 ```ts
 destroyNotConfirmedMessage({ name: 'dev-01', reason: 'the listing still showed it as running' });
 ```
 */
export function destroyNotConfirmedMessage({
  name,
  reason,
}: {
  readonly name: string;
  readonly reason: string;
},): string {
  return `the destroy of ${VM_PREFIX}${name} did not confirm it gone: ${reason}. It may still stand and bill; check with \`mvm --backend gcloud list\` and end it with \`mvm --backend gcloud destroy ${name}\`.`;
}

/**
 What one read of the listings answered: the machine and its boot disk absent
 together, one of them still present, or why a listing could not be read.
 */
type GoneRead =
  | { readonly kind: 'gone' }
    | {
      readonly kind: 'present';
      readonly status: string
    }
    | {
      readonly kind: 'failed';
      readonly detail: string
    };

/**
 Reads the instance and disk listings once, turning a failure into an answer
 rather than a throw.

 @param fullName - full machine name to look for

 @param project - the project the commands run in

 @param zones - zones to search

 @returns whether the machine and its boot disk are gone, still present, or
 what kept the listings from being read
 */
async function readGone({
  fullName,
  project,
  zones,
}: {
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly zones: readonly string[];
},): Promise<GoneRead> {
  try {
    /**
     Instance and disk listings read together so one poll costs one interval.
     */
    const [machines, disks] = await Promise.all([
      listGcloudMachines({
        project,
        zones,
      },),
      listGcloudDisks({
        project,
        zones,
      },),
    ],);
    /**
     The instance this wait looks for, when the listing still holds it with mvm's ownership label.
     */
    const found = machines.find(function sameName(machine,) {
      return (machine.fullName === fullName)
        && (machine.labels
          .mvm
          === 'true');
    },);
    if (found !== undefined) {
      return {
        kind: 'present',
        status: (found.status === '') ? 'listed' : found.status,
      };
    }
    /**
     The boot disk this wait looks for, when the disks listing still holds it.
     */
    const bootDisk = disks.find(function sameName(disk,) {
      return (disk.name === fullName)
        && (disk.labels[RUN_COMMIT_TEMPLATE_LABEL] === undefined);
    },);
    if (bootDisk !== undefined) {
      return {
        kind: 'present',
        status: (bootDisk.status === '') ? 'its boot disk is still listed' : `its boot disk is listed as ${bootDisk.status}`,
      };
    }
    return { kind: 'gone', };
  }
  catch (error: unknown) {
    return {
      detail: caughtValueText(error,),
      kind: 'failed',
    };
  }
}

/**
 Waits until two reads an interval apart find the machine absent from Google
 Cloud's instance listing and its boot disk absent from the disk listing.

 @param name - VM name without the mvm- prefix

 @param project - the project the commands run in

 @param zones - zones to search

 @param rl - logger the wait reports through

 @param timeoutMs - how long to keep reading

 @param pollMs - delay between reads

 @throws Error from {@link destroyNotConfirmedMessage} when the bound passes
 before two reads in a row find it gone

 @example
 ```ts
 await waitUntilGcloudGone({ name: 'dev-01', project, rl, zones });
 ```
 */
export async function waitUntilGcloudGone({
  name,
  project,
  rl,
  zones,
  timeoutMs = DESTROY_TIMEOUT_MS,
  pollMs = gcloudDestroyPollMs(),
}: {
  readonly name: string;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
  readonly timeoutMs?: number;
  readonly pollMs?: number;
},): Promise<void> {
  /**
   Full name Google Cloud lists the machine under.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + timeoutMs;
  /**
   State of the wait: reads in a row that found it absent, the last status that
   found it, and the last failure that could not read a listing.
   */
  const state: {
    goneReads: number;
    lastStatus: string;
    lastFailure: string;
  } = {
    goneReads: 0,
    lastFailure: '',
    lastStatus: '',
  };
  while (Date.now() < deadline) {
    /**
     What this read found, or why a listing could not be read.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bounded listing read per poll interval
    const read = await readGone({
      fullName,
      project,
      zones,
    },);
    if (read.kind === 'failed') {
      state.lastFailure = read.detail;
      state.lastStatus = '';
      state.goneReads = 0;
    }
    else if (read.kind === 'present') {
      state.lastStatus = read.status;
      state.lastFailure = '';
      state.goneReads = 0;
      rl.debug(`Google Cloud still lists ${fullName}: ${read.status}`,);
    }
    else {
      state.goneReads += 1;
      state.lastFailure = '';
      if (state.goneReads >= SETTLED_GONE_READS)
        return;
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between reads
    await wait(pollMs,);
  }
  /**
   What the bound ended on, in words.
   */
  const reason = (state.lastFailure !== '')
    ? `the listing could not be read (${state.lastFailure})`
    : (state.lastStatus !== '')
      ? `the listing still showed it as ${state.lastStatus} after ${String(timeoutMs,)}ms`
      : `the listing gave no confirming answer within ${String(timeoutMs,)}ms`;
  throw new Error(destroyNotConfirmedMessage({
    name,
    reason,
  },),);
}
