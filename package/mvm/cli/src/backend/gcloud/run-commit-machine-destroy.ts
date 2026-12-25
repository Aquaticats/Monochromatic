/**
 Destroying the ephemeral Google Cloud machine of one `run-commit` run: the
 instance goes and is confirmed gone, the kept template disk stays, and a
 candidate disk this run made before saving its template is removed and
 confirmed gone.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { deleteGcloudInstance, } from './destroy-and-list.ts';
import {
  destroyNotConfirmedMessage,
  gcloudMachinesHolding,
  waitUntilGcloudGone,
  type GcloudLog,
} from './machine-presence.ts';
import { maskGcloudText, } from './masking.ts';
import type { GcloudRunCommitMachineState, } from './run-commit-machine-state.ts';
import { removeThisRunsCandidateDisks, } from './run-commit-leftover-disks.ts';
import { listRunCommitTemplateDisks, } from './run-commit-templates.ts';
import {
  resolveGcloudProject,
  runGcloudOutOfSignalReach,
} from './runner.ts';
import { resolveGcloudZones, } from './zones.ts';

//region Destroy

/**
 Destroys the ephemeral run-commit instance of one name across its zones, keeps
 the template disk, removes an unclaimed candidate disk, and confirms everything
 it deleted is gone.

 @param name - machine name without mvm's prefix

 @param machines - per-port map holding this run's machine state

 @param rl - logger

 @param templateSaved - whether the run saved the template before this destroy

 @throws Error when the delete or the confirmation of absence fails

 @example
 ```ts
 await destroyGcloudRunCommitMachine({ machines, name: 'wt-e1a2b3c4', rl, templateSaved: true });
 ```
 */
export async function destroyGcloudRunCommitMachine({
  machines,
  name,
  rl,
  templateSaved,
}: {
  readonly machines: Map<string, GcloudRunCommitMachineState>;
  readonly name: string;
  readonly rl: GcloudLog;
  readonly templateSaved: boolean;
},): Promise<void> {
  await runGcloudOutOfSignalReach(async function destroyOutOfReach(): Promise<void> {
    await destroyMachineAndDisk({
      machines,
      name,
      rl,
      templateSaved,
    },);
  },);
}

/**
 The destroy itself, run with its commands out of a terminal signal's reach.

 @param name - machine name without mvm's prefix

 @param machines - per-port map holding this run's machine state

 @param rl - logger

 @param templateSaved - whether the run saved the template before this destroy

 @throws Error when the delete or the confirmation of absence fails
 */
async function destroyMachineAndDisk({
  machines,
  name,
  rl,
  templateSaved,
}: {
  readonly machines: Map<string, GcloudRunCommitMachineState>;
  readonly name: string;
  readonly rl: GcloudLog;
  readonly templateSaved: boolean;
},): Promise<void> {
  /**
   Recorded state of this run's machine, when its create succeeded.
   */
  const state = machines.get(name,);
  /**
   Project the commands run in.
   */
  const project = state?.project ?? await resolveGcloudProject();
  /**
   Zones searched for the machine.
   */
  const zones = state?.zones ?? await resolveGcloudZones({ project, },);
  /**
   Full machine name.
   */
  const fullName = `${VM_PREFIX}${name}`;
  // A save still under way decides whether the disk is the kept template; its failure is reported by its caller.
  await Promise.allSettled([state?.saving,],);
  /**
   Whether this run's own disk is still to be removed: it made one, and the disk
   is not the kept template.
   */
  const unclaimed = (state !== undefined)
    && state.diskWasCreatedThisRun
    && ((state.templateDropped === true) || (!templateSaved))
    && (!(await listRunCommitTemplateDisks({
      project,
      zones,
    },)).some(function isThisDisk(disk,) {
      return (disk.name === state.diskName) && (disk.zone === state.zone);
    },));
  /**
   Machines the listing holds under this name, also when an unrelated zone did not
   answer.
   */
  const {
    found,
    settleZones,
  } = await gcloudMachinesHolding({
    fullName,
    project,
    zones,
  },);
  for (const machine of found) {
    rl.info(`destroying ${fullName} in ${machine.zone}`,);
    /**
     What `gcloud compute instances delete` answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one zone's delete at a time, so a failure names its zone
    const answer = await deleteGcloudInstance({
      deletesDisks: unclaimed && (machine.zone === state.zone),
      fullName,
      project,
      zone: machine.zone,
    },);
    if (answer.timedOut || (answer.status !== 0)) {
      /**
       Masked command words.
       */
      const said = maskGcloudText({
        project: project.id,
        text: `${answer.stderr}${answer.stdout}`.trim(),
      },);
      throw new Error(destroyNotConfirmedMessage({
        name,
        reason: `gcloud compute instances delete ${
          answer.timedOut ? 'did not finish before its deadline' : `exited ${String(answer.status,)}`
        }${(said === '') ? '' : `: ${said}`}`,
      },),);
    }
  }
  if (found.length > 0) {
    await waitUntilGcloudGone({
      name,
      project,
      rl,
      zones: settleZones,
    },);
  }
  if ((state !== undefined) && state.diskWasCreatedThisRun
    && ((state.templateDropped === true) || (!templateSaved))) {
    await removeThisRunsCandidateDisks({
      hostMark: state.hostMark,
      project,
      rl,
      runName: state.templateName,
      zones,
    },);
  }
  if (state !== undefined)
    machines.delete(name,);
}

//endregion Destroy
