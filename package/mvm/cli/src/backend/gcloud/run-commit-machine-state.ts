/**
 Per-run state of one Google Cloud `run-commit` machine and the bounded checks
 that confirm a failed create or a destroy left no instance or candidate disk
 behind.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  DESTROY_TIMEOUT_MS,
  gcloudDestroyPollMs,
  SETTLED_GONE_READS,
} from './config.ts';
import { deleteGcloudInstance, } from './destroy-and-list.ts';
import { deleteGcloudRunCommitDisk, } from './run-commit-templates.ts';
import {
  listGcloudDisks,
  listGcloudMachines,
  waitUntilGcloudGone,
  type GcloudLog,
} from './machine-presence.ts';
import type { GcloudProject, } from './runner.ts';
import type { GcloudMachine, } from './types.ts';

//region State

/**
 What one successful Google Cloud `run-commit` create recorded about its
 machine and disk, so destroy and template save reach the same resources.
 */
export type GcloudRunCommitMachineState = {
  readonly name: string;
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly zones: readonly string[];
  readonly zone: string;
  readonly diskName: string;
  readonly diskWasCreatedThisRun: boolean;
  readonly templateName: string;
  templateSaved: boolean;
};

//endregion State

//region Confirming absence

/**
 Waits until two reads an interval apart find one disk absent from the selected
 zones.

 @param diskName - disk name to look for

 @param project - project the commands run in

 @param zone - zone the disk stands in, or empty to search every selected zone

 @param zones - zones searched when no single zone is given

 @param timeoutMs - longest the wait may last

 @param pollMs - delay between reads

 @throws Error when the bound passes before two reads find the disk gone

 @example
 ```ts
 await waitUntilGcloudDiskGone({ diskName: 'mvm-wt-0123456789ab', project, zone, zones });
 ```
 */
export async function waitUntilGcloudDiskGone({
  diskName,
  pollMs = gcloudDestroyPollMs(),
  project,
  timeoutMs = DESTROY_TIMEOUT_MS,
  zone,
  zones,
}: {
  readonly diskName: string;
  readonly pollMs?: number;
  readonly project: GcloudProject;
  readonly timeoutMs?: number;
  readonly zone?: string;
  readonly zones: readonly string[];
},): Promise<void> {
  /**
   Zones this wait searches.
   */
  const searched = ((zone === undefined) || (zone === '')) ? zones : [zone,];
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + timeoutMs;
  /**
   Progress of the wait: consecutive reads that found the disk absent.
   */
  const state = { goneReads: 0, };
  while (Date.now() < deadline) {
    /**
     Disks the zones list now.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bounded listing read per poll interval
    const disks = await listGcloudDisks({
      project,
      zones: searched,
    },);
    if (disks.some(function same(disk,) {
      return disk.name === diskName;
    },)) {
      state.goneReads = 0;
    }
    else {
      state.goneReads += 1;
      if (state.goneReads >= SETTLED_GONE_READS)
        return;
    }
    // oxlint-disable-next-line no-await-in-loop -- deliberate poll interval between reads
    await wait(pollMs,);
  }
  throw new Error(
    `the disk ${diskName} in ${searched.join(', ',)} was still listed after ${String(timeoutMs,)}ms`,
  );
}

//endregion Confirming absence

//region Cleanup

/**
 Deletes one candidate disk when it was created by this run and has not become
 the kept template.

 @param state - machine state recorded by the successful create, or omitted

 @param project - project the commands run in

 @param zones - zones searched

 @param templateSaved - whether the run saved the disk as its template

 @param rl - logger

 @throws Error when deleting or confirming the disk gone fails

 @example
 ```ts
 await removeRunCommitCandidateDisk({ project, rl, state, templateSaved: false, zones });
 ```
 */
export async function removeRunCommitCandidateDisk({
  project,
  rl,
  state,
  templateSaved,
  zones,
}: {
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly state?: GcloudRunCommitMachineState;
  readonly templateSaved: boolean;
  readonly zones: readonly string[];
},): Promise<void> {
  if ((state === undefined) || (!state.diskWasCreatedThisRun)
    || templateSaved)
    return;
  rl.info(`removing the unclaimed run-commit disk ${state.diskName} in ${state.zone}`,);
  await deleteGcloudRunCommitDisk({
    diskName: state.diskName,
    project,
    zone: state.zone,
  },);
  await waitUntilGcloudDiskGone({
    diskName: state.diskName,
    project,
    zone: state.zone,
    zones,
  },);
}

/**
 Deletes one instance of the full name in every selected zone that lists it and
 confirms it gone.

 @param fullName - full machine name

 @param name - machine name without mvm's prefix

 @param project - project the commands run in

 @param rl - logger

 @param zones - zones searched

 @throws Error when deleting or confirming the instance gone fails

 @example
 ```ts
 await removeRunCommitInstance({ fullName: 'mvm-wt-e1a2b3c4', name: 'wt-e1a2b3c4', project, rl, zones });
 ```
 */
export async function removeRunCommitInstance({
  fullName,
  name,
  project,
  rl,
  zones,
}: {
  readonly fullName: string;
  readonly name: string;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
},): Promise<void> {
  /**
   Machines the selected zones list now.
   */
  const machines = await listGcloudMachines({
    project,
    zones,
  },);
  /**
   Matches of this run's full name.
   */
  const found: readonly GcloudMachine[] = machines.filter(function same(machine,) {
    return machine.fullName === fullName;
  },);
  for (const machine of found) {
    rl.info(`removing ${fullName} in ${machine.zone} because its create did not finish`,);
    /**
     What the delete command answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one instance at a time, each named in the failure
    const answer = await deleteGcloudInstance({
      fullName,
      project,
      zone: machine.zone,
    },);
    if (answer.timedOut || (answer.status !== 0)) {
      throw new Error(
        `removing ${fullName} in ${machine.zone} failed with status ${String(answer.status ?? 'none',)}`,
      );
    }
  }
  if (found.length > 0) {
    await waitUntilGcloudGone({
      name,
      project,
      rl,
      zones,
    },);
  }
}

//endregion Cleanup
