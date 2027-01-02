/**
 The Google Cloud calls one dev-tools image bake makes on its small spot
 machine: choosing its zone, creating it from the plain Ubuntu family, waiting
 for SSH, and making the image from its boot disk.

 @module
 */

import { MS_PER_SECOND, } from '@monochromatic-dev/const-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  DELETE_TIMEOUT_MS,
  LIST_TIMEOUT_MS,
} from './config.ts';
import {
  GCLOUD_CREATE_TIMEOUT_MS,
} from './create-limits.ts';
import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';
import {
  GCLOUD_SSH_READY_TIMEOUT_MS,
  READY_PROBE_TIMEOUT_MS,
  waitForGcloudRunCommitSsh,
} from './run-commit-ssh-ready.ts';
import { GCLOUD_EXEC_TIMEOUT_MS, } from './ssh.ts';
import {
  bakeImageCreateArgs,
  bakeInstanceCreateArgs,
} from './stored-image-bake-arguments.ts';
import {
  bakeCommandFailure,
  throwIfAborted,
} from './stored-image-bake-failure.ts';
import {
  resolveGcloudTarget,
  type GcloudTarget,
} from './target.ts';

//region Constants

/**
 How long Google Cloud lets the dev-tools bake machine run before deleting it
 and its boot disk, in seconds, so a bake that is killed leaves nothing running
 and no disk. It is the sum of the bounds of the steps the machine has to
 outlive, so a bake that is within every one of them never loses its machine:
 the create, the two listings that find the machine, the wait for SSH and its
 last probe, the recipe, the clearing script, the wait for the guest to halt and
 its last console read, and making the image. The machine is never stopped:
 Compute Engine clears the run limit of a stopped machine
 (`stored-image-bake-halt.ts`). Compute Engine charges a halted machine as a
 running one, which this limit ends too.
 */
export const BAKE_HELPER_MAX_RUN_SECONDS: number = (GCLOUD_CREATE_TIMEOUT_MS
  + LIST_TIMEOUT_MS
  + LIST_TIMEOUT_MS
  + GCLOUD_SSH_READY_TIMEOUT_MS
  + READY_PROBE_TIMEOUT_MS
  + GCLOUD_EXEC_TIMEOUT_MS
  + GCLOUD_EXEC_TIMEOUT_MS
  + DELETE_TIMEOUT_MS
  + LIST_TIMEOUT_MS
  + GCLOUD_CREATE_TIMEOUT_MS) / MS_PER_SECOND;

//endregion Constants

//region Zone

/**
 Chooses the zone one bake starts in.

 @param zones - ordered zones the bake may use

 @returns the first zone

 @throws Error when the selected zone list is empty

 @example
 ```ts
 const zone = chooseBakeZone({ zones });
 ```
 */
export function chooseBakeZone({ zones, }: { readonly zones: readonly string[]; },): string {
  /**
   First zone the bake may use.
   */
  const [zone,] = zones;
  if (zone === undefined)
    throw new Error('no Google Cloud zone could hold the dev-tools image bake: the zone list is empty',);
  return zone;
}

//endregion Zone

//region Machine calls

/**
 Starts the small spot bake machine, from the plain Ubuntu family or from the
 stored plain CachyOS image, and checks the create's answer.

 @param fullName - full bake machine name under mvm's prefix

 @param project - project the commands run in

 @param publicKey - trimmed host public key line the guest accepts

 @param signal - abort signal that stops the command

 @param zone - zone the bake machine stands in

 @param cachyosImage - plain CachyOS image the machine starts from, absent for the plain Ubuntu family

 @throws Error when the create fails or the bake is interrupted

 @example
 ```ts
 await createBakeMachine({ fullName, project, publicKey, signal, zone });
 ```
 */
export async function createBakeMachine({
  cachyosImage,
  fullName,
  project,
  publicKey,
  signal,
  zone,
}: {
  readonly cachyosImage?: string;
  readonly fullName: string;
  readonly project: GcloudProject;
  readonly publicKey: string;
  readonly signal?: AbortSignal;
  readonly zone: string;
},): Promise<void> {
  /**
   What `gcloud compute instances create` answered.
   */
  const answer = await runGcloud({
    args: [
      ...bakeInstanceCreateArgs({
        ...((cachyosImage === undefined) ? {} : { cachyosImage, }),
        fullName,
        project,
        publicKey,
        zone,
      },),
      // The spot arguments already name the delete action, which this limit needs.
      `--max-run-duration=${String(BAKE_HELPER_MAX_RUN_SECONDS,)}s`,
    ],
    deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
    ...((signal === undefined) ? {} : { signal, }),
  },);
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'starting the bake machine',
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(bakeCommandFailure({
      answer,
      project,
      what: 'starting the bake machine',
    },),);
  }
}

/**
 Waits until the bake machine answers SSH and answers the resolved machine.

 @param fullName - full bake machine name

 @param rl - logger the wait reports through

 @param signal - abort signal that stops the wait

 @returns the target the guest commands use

 @throws Error when SSH is not ready or the bake is interrupted

 @example
 ```ts
 const target = await waitForBakeMachine({ fullName, rl, signal });
 ```
 */
export async function waitForBakeMachine({
  fullName,
  rl,
  signal,
}: {
  readonly fullName: string;
  readonly rl: GcloudLog;
  readonly signal?: AbortSignal;
},): Promise<GcloudTarget> {
  /**
   Machine name without mvm's prefix.
   */
  const name = fullName.slice(VM_PREFIX.length,);
  await waitForGcloudRunCommitSsh({
    name,
    rl,
    ...((signal === undefined) ? {} : { signal, }),
  },);
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'waiting for SSH',
  },);
  return await resolveGcloudTarget({ name, },);
}

/**
 Makes the dev-tools image from the boot disk of the bake machine, whose guest has halted.

 @param fullName - full bake machine name, which is also its boot disk name

 @param imageName - image name to create

 @param labels - comma-separated image labels carrying mvm's label, time and digest

 @param project - project the commands run in

 @param rl - logger

 @param signal - abort signal that stops the command

 @param zone - zone the source disk stands in

 @param system - system on the disk, Ubuntu when omitted

 @throws Error when the image create fails or the bake is interrupted

 @example
 ```ts
 await createBakeImage({ fullName, imageName, labels, project, rl, signal, zone });
 ```
 */
export async function createBakeImage({
  fullName,
  imageName,
  labels,
  project,
  rl,
  signal,
  system = 'ubuntu',
  zone,
}: {
  readonly system?: DevToolsSystem;
  readonly fullName: string;
  readonly imageName: string;
  readonly labels: string;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly signal?: AbortSignal;
  readonly zone: string;
},): Promise<void> {
  rl.info(`making the dev-tools image ${imageName} from ${fullName}'s boot disk`,);
  /**
   What `gcloud compute images create` answered.
   */
  const answer = await runGcloud({
    args: bakeImageCreateArgs({
      imageName,
      labels,
      project,
      sourceDiskName: fullName,
      system,
      zone,
    },),
    deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
    ...((signal === undefined) ? {} : { signal, }),
  },);
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'making the image',
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(bakeCommandFailure({
      answer,
      project,
      what: 'making the dev-tools image',
    },),);
  }
}

//endregion Machine calls
