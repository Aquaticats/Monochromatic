/**
 Making the plain CachyOS image at Google Cloud, which has none of its own: one
 small spot machine from the plain Ubuntu family with a second disk, the
 published raw image downloaded, checked and written onto that disk
 (`cachyos-disk-write-script.ts`), an image made from the disk while the machine
 runs, and the machine and both disks deleted.

 One such bake runs per computer at a time, under a lock of its own, so a
 dev-tools bake never holds a CachyOS create up. A bake that fails or is
 interrupted removes what it made, the image included.

 The image is the baseline `x86-64` one, whatever machine type the create
 takes: mvm rents any x86-64 family Google Cloud offers, N1 among them, which
 runs on Sandy Bridge and Ivy Bridge
 (`https://docs.cloud.google.com/compute/docs/machine-resource`, read
 2026-12-23), and `x86-64-v3` needs AVX2, which Google names as "Intel Xeon E5
 v3 (Haswell) and newer processors" and "All AMD processors"
 (`https://docs.cloud.google.com/compute/docs/cpu-platforms`, read
 2026-12-23).

 @module
 */

import { createHash, } from 'node:crypto';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { MS_PER_SECOND, } from '@monochromatic-dev/const-core/ts';

import { CACHYOS_PLAIN_IMAGES, } from '../../cachyos-server-edition.ts';
import { VM_PREFIX, } from '../../config.ts';
import { claimStoredImageBake, } from '../stored-cloud-images/index.ts';
import { CACHYOS_DISK_WRITE_SCRIPT, } from './cachyos-disk-write-script.ts';
import {
  gcloudNetworkRoute,
  LIST_TIMEOUT_MS,
} from './config.ts';
import { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
import { createGcloudIapNatGate, } from './iap-nat-gate.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';
import {
  GCLOUD_SSH_READY_TIMEOUT_MS,
  READY_PROBE_TIMEOUT_MS,
} from './run-commit-ssh-ready.ts';
import { streamGcloudCommand, } from './run-commit-stream.ts';
import { GCLOUD_EXEC_TIMEOUT_MS, } from './ssh.ts';
import {
  gcloudDataDir,
  readGcloudPublicKey,
} from './ssh-key.ts';
import { bakeInstanceCreateArgs, } from './stored-image-bake-arguments.ts';
import {
  bakeCommandFailure,
  throwIfAborted,
} from './stored-image-bake-failure.ts';
import {
  deleteBakeDisk,
  removeBakeResources,
} from './stored-image-bake-removal.ts';
import {
  chooseBakeZone,
  waitForBakeMachine,
} from './stored-image-bake-steps.ts';
import {
  cachyosImageLabels,
  cachyosImageNameOf,
} from './cachyos-image-labels.ts';

//region Constants

/**
 Backend name of the lock one CachyOS bake holds, apart from the dev-tools one.
 */
export const CACHYOS_BAKE_LOCK_NAME: string = 'gcloud-cachyos-plain';

/**
 Device name of the second disk; the guest finds it as
 `/dev/disk/by-id/google-<device name>`.
 */
const TARGET_DEVICE_NAME = 'mvm-cachyos';

/**
 Size of the disk CachyOS is written onto, and so the smallest boot disk the
 image fits: 10 GB, the smallest balanced Persistent Disk. The published raw
 image of 2026-11-30 is smaller, and `cloud-init` grows the root partition to
 the boot disk a create asks for
 (`growpart` in CachyOS/Server-Edition's `99-cachyos.cfg`).
 */
export const CACHYOS_DISK_SIZE_GB: number = 10;

/**
 Features Compute Engine is told the image supports: UEFI boot, and gVNIC,
 which the third and later machine series require
 (`https://docs.cloud.google.com/compute/docs/networking/using-gvnic`, read
 2026-12-23). The image's GRUB boots UEFI and BIOS, and its kernel builds the
 `gve` driver.
 */
const GUEST_OS_FEATURES = 'UEFI_COMPATIBLE,GVNIC';

/**
 How long Google Cloud lets the small machine run before deleting it and its
 disks, in seconds, so a create that is killed leaves nothing running. It is
 the sum of the bounds of the steps the machine has to outlive, so a bake that
 is within every one of them never loses its machine: the create, the two
 listings that find the machine, the wait for SSH and its last probe, the
 script that writes the disk, and making the image. The machine is never
 stopped before it is deleted: Compute Engine clears the run limit of a stopped
 machine
 (`https://docs.cloud.google.com/compute/docs/instances/limit-vm-runtime`, read
 2026-12-23), which would leave its disks standing.
 */
export const CACHYOS_HELPER_MAX_RUN_SECONDS: number = (GCLOUD_CREATE_TIMEOUT_MS
  + LIST_TIMEOUT_MS
  + LIST_TIMEOUT_MS
  + GCLOUD_SSH_READY_TIMEOUT_MS
  + READY_PROBE_TIMEOUT_MS
  + GCLOUD_EXEC_TIMEOUT_MS
  + GCLOUD_CREATE_TIMEOUT_MS) / MS_PER_SECOND;

//endregion Constants

//region Shapes

/**
 What one CachyOS bake call answered.

 @example
 ```ts
 const outcome: GcloudCachyosBakeOutcome = { state: 'already-running' };
 ```
 */
export type GcloudCachyosBakeOutcome =
  | {
    /**
     The bake made its image and removed its temporary machine.
     */
    readonly state: 'baked';
    /**
     Name of the image made.
     */
    readonly imageName: string;
  }
    | {
      /**
       Another command on this computer holds the CachyOS bake lock.
       */
      readonly state: 'already-running';
    };

//endregion Shapes

//region Bake

/**
 Makes one plain CachyOS image in the project.

 @param nowMs - current time in milliseconds since the Unix epoch

 @param project - project the commands run in

 @param rl - logger the bake reports through

 @param signal - abort signal that interrupts the bake and removes what it made

 @param zones - zones the small machine may stand in, the preferred one first

 @returns the image made, or that another bake already runs

 @throws Error when any step fails or the bake is interrupted; what it made is removed first

 @example
 ```ts
 const outcome = await bakeGcloudCachyosImage({ nowMs: Date.now(), project, rl, signal, zones });
 ```
 */
export async function bakeGcloudCachyosImage({
  nowMs,
  project,
  rl,
  signal,
  zones,
}: {
  readonly nowMs: number;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly signal: AbortSignal;
  readonly zones: readonly string[];
},): Promise<GcloudCachyosBakeOutcome> {
  /**
   Claim on this computer's CachyOS bake lock.
   */
  const claim = await claimStoredImageBake({
    backend: CACHYOS_BAKE_LOCK_NAME,
    directory: gcloudDataDir(),
    nowMs,
  },);
  if (!claim.claimed)
    return { state: 'already-running', };
  /**
   Digest of the script that writes the image, kept in the image's labels.
   */
  const digest = createHash('sha256',)
    .update(CACHYOS_DISK_WRITE_SCRIPT,)
    .digest('hex',);
  /**
   Image this bake makes.
   */
  const imageName = cachyosImageNameOf({
    digest,
    nowMs,
  },);
  /**
   Full name of the small machine, which is also its boot disk's name.
   */
  const fullName = `${VM_PREFIX}cachyos-bake-${String(nowMs,)}`;
  /**
   Name of the disk CachyOS is written onto.
   */
  const diskName = `${fullName}-image`;
  /**
   What this bake made so far, read by the guard that removes it.
   */
  const progress = {
    completed: false,
    imageCreated: false,
    machineCreated: false,
    zone: '',
  };

  /**
   Deletes the machine and both disks, and the image of a bake that did not finish.

   @param tolerateFailures - whether a failed removal is logged and the next one tried
   */
  async function removeWhatWasMade({ tolerateFailures, }: { readonly tolerateFailures: boolean; },): Promise<void> {
    await removeBakeResources({
      completed: progress.completed,
      fullName,
      imageCreated: progress.imageCreated,
      imageName,
      machineCreated: progress.machineCreated,
      project,
      rl,
      tolerateFailures,
      zone: progress.zone,
    },);
    // Deleting the machine takes this disk with it; the call answers for a machine that never attached it.
    if (progress.machineCreated) {
      try {
        await deleteBakeDisk({
          diskName,
          project,
          rl,
          zone: progress.zone,
        },);
      }
      catch (error: unknown) {
        if (!tolerateFailures)
          throw error;
        rl.info(`could not remove the disk ${diskName}: ${caughtValueText(error,)}`,);
      }
    }
  }

  /**
   Guard that removes what a failed or interrupted bake left and releases the
   lock when this scope ends.
   */
  await using _guard = {
    async [Symbol.asyncDispose](): Promise<void> {
      if ((!progress.completed) && progress.machineCreated) {
        rl.info('making the CachyOS image did not finish; removing what it made',);
        try {
          await removeWhatWasMade({ tolerateFailures: true, },);
        }
        catch (error: unknown) {
          rl.info(`cleaning up after the failed CachyOS image failed too: ${caughtValueText(error,)}`,);
        }
      }
      try {
        await claim.release();
      }
      catch (error: unknown) {
        rl.debug(`releasing the CachyOS bake lock failed: ${caughtValueText(error,)}`,);
      }
    },
  };
  /**
   Throws when the bake was interrupted, naming the step.

   @param step - step the bake was at
   */
  function checkpoint(step: string,): void {
    throwIfAborted({
      signal,
      step,
    },);
  }
  /**
   Network route the backend uses.
   */
  const route = gcloudNetworkRoute();
  /**
   Host public key the small machine accepts.
   */
  const publicKey = await readGcloudPublicKey();
  progress.zone = await chooseBakeZone({
    gate: await createGcloudIapNatGate({
      project,
      route,
      rl,
    },),
    project,
    zones,
  },);
  checkpoint('choosing a zone',);
  rl.info(`CachyOS image: starting the small spot machine ${fullName} in ${progress.zone}`,);
  progress.machineCreated = true;
  /**
   What creating the small machine with its second disk answered.
   */
  const created = await runGcloud({
    args: [
      ...bakeInstanceCreateArgs({
        fullName,
        project,
        publicKey,
        route,
        zone: progress.zone,
      },),
      `--create-disk=name=${diskName},device-name=${TARGET_DEVICE_NAME},size=${String(CACHYOS_DISK_SIZE_GB,)}GB,type=pd-balanced,auto-delete=yes`,
      // The spot arguments already name the delete action, which this limit needs.
      `--max-run-duration=${String(CACHYOS_HELPER_MAX_RUN_SECONDS,)}s`,
    ],
    deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
    signal,
  },);
  checkpoint('starting the small machine',);
  if (created.timedOut || (created.status !== 0)) {
    throw new Error(bakeCommandFailure({
      answer: created,
      project,
      what: 'starting the small machine that writes CachyOS',
    },),);
  }
  /**
   Connection facts of the small machine once it answers SSH.
   */
  const target = await waitForBakeMachine({
    fullName,
    rl,
    signal,
  },);
  /**
   Release address and name of the raw image beside the baseline qcow2.
   */
  const imageUrl = new URL(CACHYOS_PLAIN_IMAGES.plain
    .url,);
  /**
   Name of the raw image in the release.
   */
  const rawFileName = CACHYOS_PLAIN_IMAGES.plain
    .fileName
    .replace(
    '.qcow2',
    '.raw.zst',
    );
  rl.info(`CachyOS image: downloading ${rawFileName}, checking its SHA-256 and writing it onto the second disk`,);
  /**
   Exit status of the script that writes the disk.
   */
  const exitCode = await streamGcloudCommand({
    name: fullName.slice(VM_PREFIX.length,),
    signal,
    target,
    words: [
      'bash',
      '-c',
      CACHYOS_DISK_WRITE_SCRIPT,
      'bash',
      new URL(
        '.',
        imageUrl,
      ).href
        .slice(
        0,
        -1,
        ),
      rawFileName,
      `/dev/disk/by-id/google-${TARGET_DEVICE_NAME}`,
    ],
  },);
  checkpoint('writing CachyOS onto the disk',);
  if (exitCode !== 0) {
    throw new Error(`writing CachyOS onto the disk failed on ${fullName} with exit status ${String(exitCode,)}`,);
  }
  checkpoint('making the image',);
  rl.info(`CachyOS image: making ${imageName} from the written disk`,);
  progress.imageCreated = true;
  /**
   What making the image answered.
   */
  const imaged = await runGcloud({
    args: [
      'compute',
      'images',
      'create',
      imageName,
      `--source-disk=${diskName}`,
      `--source-disk-zone=${progress.zone}`,
      // The disk is attached to a running machine but was never mounted, and the script synced it.
      '--force',
      `--labels=${cachyosImageLabels({
        digest,
        madeAtMs: nowMs,
      },)}`,
      `--guest-os-features=${GUEST_OS_FEATURES}`,
      '--architecture=X86_64',
      '--description=plain CachyOS Server Edition, written by mvm',
      ...project.projectArgs,
    ],
    deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
    signal,
  },);
  checkpoint('making the image',);
  if (imaged.timedOut || (imaged.status !== 0)) {
    throw new Error(bakeCommandFailure({
      answer: imaged,
      project,
      what: 'making the CachyOS image',
    },),);
  }
  progress.completed = true;
  await removeWhatWasMade({ tolerateFailures: true, },);
  return {
    imageName,
    state: 'baked',
  };
}

//endregion Bake
