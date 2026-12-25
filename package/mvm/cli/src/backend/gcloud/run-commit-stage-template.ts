/**
 Staging and publishing the kept worktree template disk of a Google Cloud
 `run-commit` run: a snapshot before the caller's command starts holds setup's
 state, and the template disk is recreated from that snapshot only when the run
 ends with no interruption and no lost connection.

 @module
 */

import { randomBytes, } from 'node:crypto';

import { VM_PREFIX, } from '../../config.ts';
import { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
import {
  deleteSnapshotQuietly,
  snapshotLabels,
} from './clone-parts.ts';
import { maskGcloudText, } from './masking.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  deleteGcloudRunCommitDisk,
  markGcloudRunCommitTemplateDisk,
  removeOtherGcloudRunCommitTemplateDisks,
} from './run-commit-templates.ts';
import { runGcloud, } from './runner.ts';
import type { GcloudProject, } from './runner.ts';

//region Constants

/**
 Disk type the template disk is created with when the run's machine used none
 recorded.
 */
const DEFAULT_TEMPLATE_DISK_TYPE = 'hyperdisk-balanced';

/**
 Bytes of randomness in a snapshot name suffix.
 */
const SNAPSHOT_SUFFIX_BYTES = 4;

/**
 Longest template-name prefix a snapshot name carries.
 */
const SNAPSHOT_TEMPLATE_CHARS = 40;

//endregion Constants

//region Snapshot and publish

/**
 Builds a snapshot name for one run's pre-command state.

 @param templateName - worktree template name

 @returns a valid Compute Engine snapshot name

 @example
 ```ts
 runCommitSnapshotNameOf('wt-0123456789ab');
 ```
 */
export function runCommitSnapshotNameOf(templateName: string,): string {
  /**
   Random suffix keeping two runs from colliding.
   */
  /**
   Random suffix keeping two names from colliding.
   */
  const suffix = randomBytes(SNAPSHOT_SUFFIX_BYTES,)
    .toString('hex',);
  return `${VM_PREFIX}rc-${templateName.slice(
    0,
    SNAPSHOT_TEMPLATE_CHARS,
  )}-${suffix}`;
}

/**
 Snapshots one machine's boot disk before the caller's command starts, so the
 snapshot holds setup's state and nothing the command writes.

 @param diskName - boot disk name

 @param project - project the command runs in

 @param templateName - worktree template name

 @param zone - zone the disk stands in

 @returns the snapshot name

 @throws Error when the snapshot command fails

 @example
 ```ts
 const snapshot = await snapshotGcloudRunCommitDisk({ diskName: 'mvm-wt-a', project, templateName: 'wt-a', zone });
 ```
 */
export async function snapshotGcloudRunCommitDisk({
  diskName,
  project,
  templateName,
  zone,
}: {
  readonly diskName: string;
  readonly project: GcloudProject;
  readonly templateName: string;
  readonly zone: string;
},): Promise<string> {
  /**
   Snapshot this save creates.
   */
  /**
   Snapshot this save creates.
   */
  /**
   Snapshot this save creates.
   */
  const snapshotName = runCommitSnapshotNameOf(templateName,);
  /**
   What the snapshot create command answered.
   */
  const answer = await runGcloud({
    args: [
      'compute',
      'snapshots',
      'create',
      snapshotName,
      `--source-disk=${diskName}`,
      `--source-disk-zone=${zone}`,
      `--labels=${snapshotLabels()}`,
      ...project.projectArgs,
    ],
    deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
  },);
  if (answer.timedOut || ((answer.status !== undefined) && (answer.status !== 0))) {
    /**
     Masked command words.
     */
    /**
     Masked command words.
     */
    const said = maskGcloudText({
      project: project.id,
      text: `${answer.stderr}${answer.stdout}`.trim(),
    },);
    throw new Error(
      `snapshotting the run-commit disk ${diskName} in ${zone} before the command failed: ${
        answer.timedOut ? 'the gcloud command did not finish before its deadline' : `exited ${String(answer.status,)}`
      }${(said === '') ? '' : `: ${said}`}`,
    );
  }
  return snapshotName;
}

/**
 Replaces the worktree template disk with a new disk created from the staged
 snapshot, labels it, and removes older template disks of other zones and the
 snapshot.

 @param diskType - boot disk type to give the new disk

 @param oldDiskName - disk the machine booted from, replaced now

 @param project - project the commands run in

 @param rl - logger

 @param snapshotName - staged snapshot holding setup's state

 @param templateName - worktree template name

 @param templateDiskName - full name of the template disk

 @param zones - zones searched for older template disks

 @param zone - zone the template disk stands in

 @throws Error when deleting the old disk, creating the new one or labeling it fails

 @example
 ```ts
 await publishGcloudRunCommitTemplate({ oldDiskName, project, rl, snapshotName, templateDiskName, templateName, zone, zones });
 ```
 */
export async function publishGcloudRunCommitTemplate({
  diskType,
  oldDiskName,
  project,
  rl,
  snapshotName,
  templateDiskName,
  templateName,
  zone,
  zones,
}: {
  readonly diskType?: string;
  readonly oldDiskName: string;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly snapshotName: string;
  readonly templateDiskName: string;
  readonly templateName: string;
  readonly zone: string;
  readonly zones: readonly string[];
},): Promise<void> {
  rl.info(`publishing the run-commit template disk ${templateDiskName} in ${zone} from the snapshot taken before the command`,);
  for (const name of new Set([
    oldDiskName,
    templateDiskName,
  ],)) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one disk removed before the new template disk is created
      await deleteGcloudRunCommitDisk({
        diskName: name,
        project,
        zone,
      },);
    }
    catch (error: unknown) {
      rl.info(`the old run-commit disk ${name} in ${zone} could not be removed before publishing the template: ${String(error)}`,);
    }
  }
  /**
   What `gcloud compute disks create` answered.
   */
  const answer = await runGcloud({
    args: [
      'compute',
      'disks',
      'create',
      templateDiskName,
      `--zone=${zone}`,
      `--source-snapshot=${snapshotName}`,
      `--type=${diskType ?? DEFAULT_TEMPLATE_DISK_TYPE}`,
      '--labels=mvm=true',
      ...project.projectArgs,
    ],
    deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
  },);
  if (answer.timedOut || ((answer.status !== undefined) && (answer.status !== 0))) {
    /**
     Masked command words.
     */
    /**
     Masked command words.
     */
    const said = maskGcloudText({
      project: project.id,
      text: `${answer.stderr}${answer.stdout}`.trim(),
    },);
    throw new Error(
      `creating the run-commit template disk ${templateDiskName} in ${zone} from snapshot ${snapshotName} failed: ${
        answer.timedOut ? 'the gcloud command did not finish before its deadline' : `exited ${String(answer.status,)}`
      }${(said === '') ? '' : `: ${said}`}`,
    );
  }
  await markGcloudRunCommitTemplateDisk({
    disk: {
      name: templateDiskName,
      zone,
    },
    project,
    templateName,
  },);
  await removeOtherGcloudRunCommitTemplateDisks({
    keepZone: zone,
    project,
    rl,
    templateName,
    zones,
  },);
  await deleteSnapshotQuietly({
    name: snapshotName,
    project,
    rl,
  },);
  rl.info(`the run-commit template disk ${templateDiskName} in ${zone} is the state after setup, before the command`,);
}

//endregion Snapshot and publish
