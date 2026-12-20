/**
 Creating the candidate Ubuntu boot disk of one Google Cloud `run-commit`
 create.

 @module
 */

import { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
import type { GcloudCreateOption, } from './create-size.ts';
import { gcloudFailureText, } from './failure.ts';
import { runCommitDiskCreateArgs, } from './run-commit-machine-args.ts';
import type { GcloudRunCommitSetup, } from './run-commit-machine-setup.ts';
import { GcloudRunCommitFailureError, } from './run-commit-failure.ts';
import { runGcloud, } from './runner.ts';

//region Candidate disk

/**
 Creates the candidate Ubuntu boot disk in one zone when no disk exists there.

 @param attempt - zone and machine type the disk will boot

 @param project - project the commands run in

 @param signal - abort signal that stops the create on interruption

 @param templateDiskName - disk name the template keeps

 @throws {@link GcloudRunCommitFailureError} when the disk create fails

 @example
 ```ts
 await createCandidateDisk({ attempt, project, signal: abort.signal, templateDiskName });
 ```
 */
export async function createCandidateDisk({
  attempt,
  project,
  signal,
  templateDiskName,
}: {
  readonly attempt: GcloudCreateOption['attempt'];
  readonly project: GcloudRunCommitSetup['project'];
  readonly signal: AbortSignal;
  readonly templateDiskName: string;
},): Promise<void> {
  /**
   What `gcloud compute disks create` answered.
   */
  const answer = await runGcloud({
    args: runCommitDiskCreateArgs({
      attempt,
      diskName: templateDiskName,
      labels: 'mvm=true',
      projectArgs: project.projectArgs,
    },),
    deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
    signal,
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new GcloudRunCommitFailureError({
      kind: 'outage',
      message: `creating the candidate boot disk ${templateDiskName} in ${attempt.zone} failed: ${
        gcloudFailureText({
          answer,
          project: project.id,
        },)
      }`,
    },);
  }
}

//endregion Candidate disk
