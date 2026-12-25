/**
 A working boot disk copied from a kept Google Cloud run-commit template disk,
 so the template stays untouched while a run's setup and command write, and a
 failed or connection-lost run never becomes the template.

 @module
 */

import { randomBytes, } from 'node:crypto';

import { VM_PREFIX, } from '../../config.ts';
import { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
import { deleteSnapshotQuietly, snapshotLabels, } from './clone-parts.ts';
import { maskGcloudText, } from './masking.ts';
import { runCommitDiskLabels, } from './run-commit-disk-owner.ts';
import { NO_RUN_COMMIT_TEMPLATE_DISK, } from './run-commit-templates.ts';
import { runGcloud, type GcloudProject, } from './runner.ts';
import type { GcloudLog, } from './machine-presence.ts';
import type { GcloudDisk, } from './types.ts';

//region Constants

/**
 Bytes of randomness in a working snapshot name suffix.
 */
const SNAPSHOT_SUFFIX_BYTES = 4;

/**
 Longest template-name prefix a working snapshot name carries.
 */
const SNAPSHOT_TEMPLATE_CHARS = 40;

/**
 Longest machine-name prefix a working disk name carries before its suffix.
 */
const WORKING_DISK_NAME_CHARS = 58;

//endregion Constants

/**
 Builds a temporary snapshot name for copying one kept template disk.

 @param templateName - worktree template name

 @returns a valid Compute Engine snapshot name

 @example
 ```ts
 workingSnapshotNameOf('wt-0123456789ab');
 ```
 */
export function workingSnapshotNameOf(templateName: string,): string {
  /**
   Random suffix keeping two copies from colliding.
   */
  /**
   Random suffix keeping two names from colliding.
   */
  const suffix = randomBytes(SNAPSHOT_SUFFIX_BYTES,)
    .toString('hex',);
  return `${VM_PREFIX}wd-${templateName.slice(
    0,
    SNAPSHOT_TEMPLATE_CHARS,
  )}-${suffix}`;
}

/**
 Copies the kept template disk into a working disk the run's machine boots from,
 leaving the kept disk untouched, and answers the working disk name.

 @param candidate - register this run's created disk so cleanup removes it

 @param hostMark - mark of this data folder

 @param keptDisk - kept template disk to copy

 @param project - project the commands run in

 @param rl - logger

 @param templateName - worktree template name

 @param workingDiskName - name of the working disk to create

 @returns the working disk name

 @throws Error when snapshotting, creating the working disk or deleting the snapshot fails

 @example
 ```ts
 await copyKeptGcloudDisk({ candidate, hostMark, keptDisk, project, rl, templateName, workingDiskName });
 ```
 */
export async function copyKeptGcloudDisk({
  candidate,
  hostMark,
  keptDisk,
  project,
  rl,
  templateName,
  workingDiskName,
}: {
  readonly candidate: {
    asked: boolean;
    created: boolean;
    zone: string;
  };
  readonly hostMark: string;
  readonly keptDisk: GcloudDisk;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly templateName: string;
  readonly workingDiskName: string;
},): Promise<string> {
  /**
   Temporary snapshot the working disk is created from.
   */
  /**
   Temporary snapshot the working disk is created from.
   */
  const snapshotName = workingSnapshotNameOf(templateName,);
  /**
   What `gcloud compute snapshots create` answered.
   */
  const snapshotAnswer = await runGcloud({
    args: [
      'compute',
      'snapshots',
      'create',
      snapshotName,
      `--source-disk=${keptDisk.name}`,
      `--source-disk-zone=${keptDisk.zone}`,
      `--labels=${snapshotLabels()}`,
      ...project.projectArgs,
    ],
    deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
  },);
  if (snapshotAnswer.timedOut || ((snapshotAnswer.status !== undefined) && (snapshotAnswer.status !== 0))) {
    /**
     Masked command words.
     */
    /**
     Masked command words.
     */
    /**
     Masked command words.
     */
    const said = maskGcloudText({
      project: project.id,
      text: `${snapshotAnswer.stderr}${snapshotAnswer.stdout}`.trim(),
    },);
    throw new Error(
      `snapshotting the kept template disk ${keptDisk.name} in ${keptDisk.zone} into a working disk failed: ${
        snapshotAnswer.timedOut ? 'the gcloud command did not finish before its deadline' : `exited ${String(snapshotAnswer.status,)}`
      }${(said === '') ? '' : `: ${said}`}`,
    );
  }
  /**
   Guard that removes the temporary snapshot however this copy ends.
   */
  await using _snapshotCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await deleteSnapshotQuietly({
        name: snapshotName,
        project,
        rl,
      },);
    },
  };
  candidate.asked = true;
  /**
   What `gcloud compute disks create` answered.
   */
  const diskAnswer = await runGcloud({
    args: [
      'compute',
      'disks',
      'create',
      workingDiskName,
      `--zone=${keptDisk.zone}`,
      `--source-snapshot=${snapshotName}`,
      `--type=${keptDisk.type || 'hyperdisk-balanced'}`,
      `--labels=${runCommitDiskLabels({
        hostMark,
        runName: templateName,
      },)}`,
      ...project.projectArgs,
    ],
    deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
  },);
  if (diskAnswer.timedOut || ((diskAnswer.status !== undefined) && (diskAnswer.status !== 0))) {
    /**
     Masked command words.
     */
    const said = maskGcloudText({
      project: project.id,
      text: `${diskAnswer.stderr}${diskAnswer.stdout}`.trim(),
    },);
    throw new Error(
      `creating the working run-commit disk ${workingDiskName} in ${keptDisk.zone} from the kept template failed: ${
        diskAnswer.timedOut ? 'the gcloud command did not finish before its deadline' : `exited ${String(diskAnswer.status,)}`
      }${(said === '') ? '' : `: ${said}`}`,
    );
  }
  candidate.created = true;
  candidate.zone = keptDisk.zone;
  return workingDiskName;
}


/**
 What one run's machine boots from: the kept template disk copied into a working
 disk when one stood, or the sentinel when this run has no template.
 */
export type GcloudRunCommitBootDisk = {
  readonly bootDisk: GcloudDisk | typeof NO_RUN_COMMIT_TEMPLATE_DISK;
  readonly keptDisk: GcloudDisk | typeof NO_RUN_COMMIT_TEMPLATE_DISK;
};

/**
 Copies the kept template disk when one stands and answers the disk this run's
 machine boots from.

 @param candidate - register this run's created disk so cleanup removes it
 @param fullName - full machine name of this run
 @param hostMark - mark of this data folder
 @param keptDisk - kept template disk, or its sentinel
 @param project - project the commands run in
 @param rl - logger
 @param templateName - worktree template name
 @returns the kept disk and the disk this run's machine boots from
 @example
 ```ts
 const { bootDisk } = await prepareRunCommitBootDisk({ candidate, fullName, hostMark, keptDisk, project, rl, templateName });
 ```
 */
export async function prepareRunCommitBootDisk({
  candidate,
  fullName,
  hostMark,
  keptDisk,
  project,
  rl,
  templateName,
}: {
  readonly candidate: {
    asked: boolean;
    created: boolean;
    zone: string;
  };
  readonly fullName: string;
  readonly hostMark: string;
  readonly keptDisk: GcloudDisk | typeof NO_RUN_COMMIT_TEMPLATE_DISK;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly templateName: string;
},): Promise<GcloudRunCommitBootDisk> {
  if (keptDisk === NO_RUN_COMMIT_TEMPLATE_DISK)
    return {
      bootDisk: keptDisk,
      keptDisk,
    };
  /**
   Working copy name this run's machine boots from.
   */
  const workingName = workingDiskNameOf(fullName,);
  /**
   When copying the kept template disk into the working disk began.
   */
  const copyStartedAt = Date.now();
  await copyKeptGcloudDisk({
    candidate,
    hostMark,
    keptDisk,
    project,
    rl,
    templateName,
    workingDiskName: workingName,
  },);
  rl.info(`copied the kept template disk ${keptDisk.name} into the working disk ${workingName} in ${String(Date.now() - copyStartedAt,)} ms`,);
  return {
    bootDisk: {
      ...keptDisk,
      name: workingName,
    },
    keptDisk,
  };
}

/**
 The working disk name of one Google Cloud run-commit run.

 @param fullName - full machine name

 @returns a valid Compute Engine disk name

 @example
 ```ts
 workingDiskNameOf('mvm-wt-e1a2b3c4');
 ```
 */
export function workingDiskNameOf(fullName: string,): string {
  return `${fullName.slice(
    0,
    WORKING_DISK_NAME_CHARS,
  )}-working`;
}
