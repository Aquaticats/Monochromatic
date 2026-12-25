/**
 Removing the machine a `run-commit` that is gone left: one whose maker was
 killed before its teardown, which otherwise runs until Google Cloud's end for it
 and holds the worktree's kept disk, so that every later run of the worktree
 is refused as busy.

 Only a run holding the run name's lock may do this: the lock shows that no
 earlier run of that name from this data folder still works, so a machine
 carrying both the run name and this data folder's mark has no maker left.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { deleteGcloudInstance, } from './destroy-and-list.ts';
import {
  listGcloudMachines,
  type GcloudLog,
} from './machine-presence.ts';
import { waitUntilGcloudGone, } from './wait-until-a-gcloud-machine-is-gone.ts';
import {
  RUN_COMMIT_HOST_LABEL,
  RUN_COMMIT_RUN_LABEL,
} from './run-commit-disk-owner.ts';
import type { GcloudProject, } from './runner.ts';

//region Removing

/**
 Deletes every machine an earlier run of this name from this data folder left,
 keeping its disks, and waits until the listing lets each one go.

 A removal that fails is said and does not end the run: its disk is then still in
 use, which the disk takeover that follows says.

 @param hostMark - mark of this data folder

 @param project - project the commands run in

 @param rl - logger

 @param runName - name of this run, whose lock this process holds

 @param zones - zones searched

 @returns whether any machine was removed, so a disk listing read before this is
 out of date

 @throws Error when the machine listing fails

 @example
 ```ts
 const removed = await removeGoneRunMachines({ hostMark, project, rl, runName, zones });
 ```
 */
export async function removeGoneRunMachines({
  hostMark,
  project,
  rl,
  runName,
  zones,
}: {
  readonly hostMark: string;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly runName: string;
  readonly zones: readonly string[];
},): Promise<boolean> {
  /**
   Machines this data folder's runs of this name made.
   */
  const left = (await listGcloudMachines({
    project,
    zones,
  },)).filter(function isOfAGoneRun(machine,) {
    return (machine.labels
      .mvm
      === 'true')
      && (machine.labels[RUN_COMMIT_RUN_LABEL] === runName)
      && (machine.labels[RUN_COMMIT_HOST_LABEL] === hostMark);
  },);
  /**
   Progress: whether any machine went.
   */
  const state = { removed: false, };
  for (const machine of left) {
    /**
     Machine name without mvm's prefix.
     */
    const name = machine.fullName
      .slice(VM_PREFIX.length,);
    rl.info(
      `removing the machine ${machine.fullName} in ${machine.zone}, which an earlier run-commit ${runName} of this computer left: that run is gone, because this one holds its lock`,
    );
    try {
      /**
       What the delete answered.
       */
      // oxlint-disable-next-line no-await-in-loop -- one machine at a time, each confirmed gone
      const answer = await deleteGcloudInstance({
        deletesDisks: true,
        fullName: machine.fullName,
        project,
        zone: machine.zone,
      },);
      if (answer.timedOut || (answer.status !== 0))
        throw new Error(`gcloud compute instances delete ended with status ${String(answer.status ?? 'none',)}`,);
      // oxlint-disable-next-line no-await-in-loop -- the disk is free only once the machine is gone
      await waitUntilGcloudGone({
        name,
        project,
        rl,
        zones: [machine.zone,],
      },);
      state.removed = true;
    }
    catch (error: unknown) {
      rl.info(
        `could not remove ${machine.fullName}: ${caughtValueText(error,)}. \`mvm --backend gcloud destroy ${name}\` ends it`,
      );
    }
  }
  return state.removed;
}

//endregion Removing
