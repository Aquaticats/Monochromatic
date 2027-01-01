/**
 Removing the machine a `run-commit` that is gone left: one whose maker was
 killed before its teardown, which otherwise runs until Google Cloud's end for it
 and holds the worktree's kept disk, so that every later run of the worktree
 is refused as busy.

 Only a run holding the run name's lock may do this: the lock shows that no
 earlier run of that name from this data folder still works, so a machine
 carrying both the run name and this data folder's mark has no maker left.

 A machine Google Cloud is already deleting (a stopping or pending-stop status)
 is waited for by the next run, which keeps the disk it boots from, and left
 alone by the sweep; another delete of it would remove that disk.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { isRunCommitLockHeld, } from '../run-commit/run-commit-lock.ts';
import { deleteGcloudInstance, } from './destroy-and-list.ts';
import { machineIsBeingDeleted, } from './find-machine.ts';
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
 removing its disks with it, and waits until the listing lets each one go.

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
    /**
     Whether Google Cloud is already deleting this machine.
     */
    const deleting = machineIsBeingDeleted(machine,);
    if (deleting) {
      rl.info(
        `waiting for ${machine.fullName} in ${machine.zone} to go before using the disk it still holds, which the run-commit ${runName} of this computer is deleting`,
      );
    }
    else {
      rl.info(
        `removing the machine ${machine.fullName} in ${machine.zone}, which an earlier run-commit ${runName} of this computer left: that run is gone, because this one holds its lock`,
      );
    }
    try {
      if (!deleting) {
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
      }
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

/**
 Removes every machine an earlier run-commit of this data folder left on any
 worktree, whose run name no living process on this computer holds: the
 machine's label names the run, and the local lock of that name, or the
 absence of a live holder, decides whether that run still works. A machine of
 another computer or data folder, one without a run label, and one whose run
 name a live process still holds are never touched.

 A removal that fails is said and does not end the sweep: the next command
 tries again.

 @param hostMark - mark of this data folder

 @param onLine - sink for one line naming each machine ended, or why it could not be ended, when a detached worker runs

 @param project - project the commands run in

 @param rl - logger

 @param skipRunNames - run names this command handles itself

 @param zones - zones searched

 @returns whether any machine was removed

 @throws Error when the machine listing fails

 @example
 ```ts
 const removed = await removeAbandonedRunMachines({ hostMark, project, rl, zones });
 ```
 */
export async function removeAbandonedRunMachines({
  hostMark,
  onLine,
  project,
  rl,
  skipRunNames = [],
  zones,
}: {
  readonly hostMark: string;
  readonly onLine?: (line: string,) => Promise<void>;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly skipRunNames?: readonly string[];
  readonly zones: readonly string[];
},): Promise<boolean> {
  /**
   Machines this data folder's run-commits made and left.
   */
  const left = (await listGcloudMachines({
    project,
    zones,
  },)).filter(function hasARunMark(machine,) {
    if ((machine.labels
      .mvm
      !== 'true')
      || (machine.labels[RUN_COMMIT_HOST_LABEL] !== hostMark))
      return false;
    /**
     Run name the machine carries.
     */
    const runName = machine.labels[RUN_COMMIT_RUN_LABEL] ?? '';
    return (runName !== '') && (!skipRunNames.includes(runName,));
  },);
  /**
   Progress: whether any machine went.
   */
  const state = { removed: false, };
  for (const machine of left) {
    /**
     Run name the machine carries.
     */
    const machineRun = machine.labels[RUN_COMMIT_RUN_LABEL] ?? '';
    // oxlint-disable-next-line no-await-in-loop -- one machine's lock checked before it is left alone
    if (await isRunCommitLockHeld({ name: machineRun, },))
      continue;
    // A machine Google Cloud is already deleting ends itself, and a delete of it would remove the disk it boots from.
    if (machineIsBeingDeleted(machine,))
      continue;
    /**
     Machine name without mvm's prefix.
     */
    const name = machine.fullName
      .slice(VM_PREFIX.length,);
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
      /**
       Line naming the machine ended and why its run is gone.
       */
      const line = `ended the machine ${machine.fullName} in ${machine.zone}, which a run-commit ${machineRun} of this computer left: no living process on this computer holds the name ${machineRun}`;
      rl.info(line,);
      // oxlint-disable-next-line no-await-in-loop -- leave the line before the next machine
      await onLine?.(line,);
    }
    catch (error: unknown) {
      /**
       Line naming the machine that could not be ended and why.
       */
      const line = `could not end the machine ${machine.fullName} in ${machine.zone}, which a run-commit ${machineRun} of this computer left: ${caughtValueText(error,)}`;
      rl.info(line,);
      // oxlint-disable-next-line no-await-in-loop -- leave the failure line before the next machine
      await onLine?.(line,);
    }
  }
  return state.removed;
}

//endregion Removing
