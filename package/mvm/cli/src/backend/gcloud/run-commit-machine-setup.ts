/**
 Resolving one Google Cloud `run-commit` create: its project, zones, route,
 host key, price list, priced options and the kept template disk whose zone is
 tried first.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  diskGiBArgument,
  memoryGiBArgument,
  overrideWords,
  refuseSizeAndOverride,
  sizeRequest,
  vcpusArgument,
} from '../size-request.ts';
import { readGcloudPriceList, } from '../price-lists/gcloud-price-list.ts';
import {
  GCLOUD_BOOT_DISK_SIZE_GB,
  GCLOUD_MACHINE_TYPE_ENV,
  GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
  gcloudMachineTypeOverride,
  gcloudNetworkRoute,
  type GcloudNetworkRoute,
} from './config.ts';
import {
  type GcloudBootImageChoice,
  type GcloudStoredImageListing,
  gcloudBootImageOf,
  gcloudUbuntuDevToolsDigestOf,
  lookUpGcloudStoredImages,
} from './dev-tools-image-choice.ts';
import {
  chooseGcloudCreatePlan,
  type GcloudCreateOption,
  type GcloudCreatePlan,
} from './create-size.ts';
import { optionsWithLostPlaceLast, } from './options-of-a-lost-place-last.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  deleteGcloudRunCommitDisk,
  findRunCommitTemplateDiskAmong,
  NO_RUN_COMMIT_TEMPLATE_DISK,
  templateDiskNameOf,
} from './run-commit-templates.ts';
import { waitUntilGcloudDiskGone, } from './run-commit-machine-state.ts';
import { takeOverLeftoverDisks, } from './run-commit-leftover-disks.ts';
import { runCommitHostMark, } from './run-commit-disk-owner.ts';
import { gcloudModelOfRental, } from '../rental-kind.ts';
import { startGcloudGoneRunMachineSweep, } from './gone-run-machine-sweep-worker.ts';
import { readGcloudPublicKey, } from './ssh-key.ts';
import {
  resolveGcloudProject,
  type GcloudProject,
} from './runner.ts';
import type { GcloudDisk, } from './types.ts';
import { resolveGcloudZones, } from './zones.ts';
import type { RunCommitCreateRequest, } from '../run-commit/port.ts';

//region Shapes

/**
 Everything one Google Cloud `run-commit` create resolves before its attempts.
 */
export type GcloudRunCommitSetup = {
  readonly fullName: string;
  readonly templateDiskName: string;
  readonly project: GcloudProject;
  readonly zones: readonly string[];
  readonly route: GcloudNetworkRoute;
  readonly publicKey: string;
  readonly plan: GcloudCreatePlan;
  /**
   Kept template disk this run boots, or its sentinel when none stands after
   the leftover takeover.
   */
  keptDisk: GcloudDisk | typeof NO_RUN_COMMIT_TEMPLATE_DISK;
  /**
   Options this create tries, with the kept disk's zone first when one stands.
   */
  ordered: readonly GcloudCreateOption[];
  /**
   Options this create tries once no kept disk stands, in standing NAT and price order.
   */
  orderedWithoutKeptDisk: readonly GcloudCreateOption[];
  /**
   Zones in which another disk already has the name this run would create.
   */
  readonly takenZones: ReadonlySet<string>;
  /**
   Every disk the zones held when the leftover takeover ended.
   */
  readonly listedDisks: readonly GcloudDisk[];
  readonly hostMark: string;
  /**
   Stored image the fresh candidate disk boots, when one is chosen.
   */
  readonly storedImage?: {
    readonly name: string;
    readonly project: string;
  };
  /**
   Size in gibibytes of a candidate disk made from {@link storedImage}, or the
   plain run-commit size when absent.
   */
  readonly candidateDiskSizeGb: number;
  /**
   Size in gibibytes of a plain candidate disk when the stored image is not used.
   */
  readonly plainDiskSizeGb: number;
  /**
   Size in gibibytes of the disk this run boots, kept or new.
   */
  readonly diskSizeGb: number;
  /**
   Lines the stored-image choice prints when a fresh candidate disk stands.
   */
  readonly imageNotes: readonly string[];
  /**
   Whether a dev-tools image bake starts when no kept template disk stands.
   */
  readonly startImageBakeWithoutKeptDisk: boolean;
  /**
   Whether a dev-tools image bake starts once this create has made its machine.
   */
  startImageBake: boolean;
};

//endregion Shapes

//region Setup

/**
 Resolves one Google Cloud `run-commit` create's project, zones, options and
 kept disk, ordering the kept disk's zone first and each zone's options in price
 order.

 @param request - machine name, template state and offer arguments

 @param rl - logger

 @returns the resolved setup

 @throws Error on an invalid or contradictory size request, or a template disk
 listed but no longer found

 @example
 ```ts
 const setup = await resolveGcloudRunCommitSetup({ request, rl });
 ```
 */
export async function resolveGcloudRunCommitSetup({
  request,
  rl,
}: {
  readonly request: RunCommitCreateRequest;
  readonly rl: GcloudLog;
},): Promise<GcloudRunCommitSetup> {
  /**
   Full machine name Compute Engine knows the machine by.
   */
  const fullName = `${VM_PREFIX}${request.name}`;
  /**
   Disk name the worktree template keeps, or the machine's own name when this run keeps no disk.
   */
  const templateDiskName = (request.keepNoDisk === true) ? fullName : templateDiskNameOf(request.templateName,);
  /**
   The project the commands run in.
   */
  const project: GcloudProject = await resolveGcloudProject();
  /**
   Ordered zones this create searches.
   */
  const zones = await resolveGcloudZones({
    ...(request.location === undefined ? {} : { location: request.location, }),
    project,
  },);
  /**
   Network route chosen by the owner's answer.
   */
  const route = gcloudNetworkRoute();
  /**
   Time this create chooses the stored image and ages it at.
   */
  const nowMs = Date.now();
  /**
   The stored-image listing, started beside the machine-type choice so it
   costs no time.
   */
  const storedListingPromise = (async function readStoredListing(): Promise<GcloudStoredImageListing> {
    try {
      return await lookUpGcloudStoredImages({
        nowMs,
        project,
        rl,
      },);
    }
    catch (error: unknown) {
      /**
       Masked reason the listing rejected.
       */
      const reason = caughtValueText(error,);
      rl.debug(`the Google Cloud stored dev-tools image listing failed: ${reason}`,);
      return {
        ok: false,
        reason,
      };
    }
  })();
  /**
   Digest of this checkout's Ubuntu recipe, absent when no lock was found.
   */
  const storedDigest = gcloudUbuntuDevToolsDigestOf({ rl, },);
  /**
   The host's public key, read before any machine is made.
   */
  const publicKey = await readGcloudPublicKey();
  /**
   Google Cloud's price list read at this choice.
   */
  const prices = await readGcloudPriceList();
  /**
   Floors this create wrote.
   */
  const requestSize = sizeRequest({
    diskGiB: diskGiBArgument(request.diskGiB,),
    memoryGiB: memoryGiBArgument(request.memoryGiB,),
    vcpus: vcpusArgument(request.vcpus,),
  },);
  /**
   Machine type named outright by an offer or environment, or empty.
   */
  const named = gcloudMachineTypeOverride(request.serverType,);
  /**
   How a caller names a type outright, for refusals.
   */
  const overrideOptions = overrideWords({ environmentVariable: GCLOUD_MACHINE_TYPE_ENV, },);
  refuseSizeAndOverride({
    override: named,
    overrideOptions,
    request: requestSize,
  },);
  /**
   Provisioning model asked for: a pinned one, else the one the rental kind asks for.
   */
  const model = request.provisioningModel ?? (request.rental === undefined ? undefined : gcloudModelOfRental(request.rental,));
  /**
   Ordered priced options this create tries.
   */
  const plan = await chooseGcloudCreatePlan({
    ...(model === undefined ? {} : { model, }),
    named,
    ...(request.needs === undefined ? {} : { needs: request.needs, }),
    overrideOptions,
    prices,
    project,
    request: requestSize,
    zones,
  },);
  /**
   Digest of this checkout's Ubuntu recipe, absent when no lock was found.
   */
  const digest = await storedDigest;
  /**
   Which image a fresh candidate disk boots and whether a bake starts beside
   this create. It is chosen beside a kept template disk too: a kept disk serves
   its own zone alone, and a machine in another zone starts from a fresh disk.
   */
  const imageChoice: GcloudBootImageChoice = gcloudBootImageOf({
    architecture: plan.options[0]
      ?.attempt
      .architecture
      ?? 'X86_64',
    bootDiskGb: plan.bootDiskGb,
    ...((digest === undefined) ? {} : { digest, }),
    listing: await storedListingPromise,
    nowMs,
    project,
  },);
  /**
   Stored image the candidate disk boots, when one was chosen.
   */
  const storedImage = (imageChoice.bootImage === undefined)
    ? undefined
    : {
      name: imageChoice.bootImage,
      project: imageChoice.imageProject ?? project.id,
    };
  /**
   Size in gibibytes of a plain candidate disk this run makes.
   */
  const plainDiskSizeGb = Math.max(
    requestSize.diskGiB ?? GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
    GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
  );
  /**
   Size in gibibytes of a candidate disk this run makes.
   */
  const candidateDiskSizeGb = (storedImage === undefined)
    ? plainDiskSizeGb
    : plan.bootDiskGb;
  /**
   Mark of this data folder, planted for the sweep and the labels below.
   */
  const hostMark = await runCommitHostMark();
  await startGcloudGoneRunMachineSweep({
    hostMark,
    zones,
  },);
  /**
   Leftover disks the zones held after any machine of a gone run was removed
   with them, so the kept disk is chosen from what still stands.
   */
  const takeover = await takeOverLeftoverDisks({
    diskName: templateDiskName,
    hostMark,
    project,
    rl,
    runName: request.templateName,
    zones,
  },);
  /**
   The kept template disk when one stands, and whether one was dropped for size.
   */
  const {
    keptDisk,
    keptDiskTooSmall,
  } = await (async function chooseKeptTemplateDisk(): Promise<{
    readonly keptDisk: GcloudRunCommitSetup['keptDisk'];
    readonly keptDiskTooSmall: boolean;
  }> {
    /**
     The kept template disk when the worktree already has one that still stands.
     */
    let foundDisk = (request.templatePresent)
      ? findRunCommitTemplateDiskAmong({
        disks: takeover.disks,
        templateName: request.templateName,
        zones,
      },)
      : NO_RUN_COMMIT_TEMPLATE_DISK;
    /**
     Whether a kept template disk was removed because it was smaller than asked.
     */
    let foundTooSmall = false;
    if ((foundDisk !== NO_RUN_COMMIT_TEMPLATE_DISK)
      && (requestSize.diskGiB !== undefined)
      && (foundDisk.sizeGb !== undefined)
      && (foundDisk.sizeGb < requestSize.diskGiB)) {
      rl.info(
        `the kept template disk ${foundDisk.name} in ${foundDisk.zone} is ${String(foundDisk.sizeGb,)} GiB, smaller than the ${String(requestSize.diskGiB,)} GiB asked for, so it is not used and a larger template disk is made`,
      );
      await deleteGcloudRunCommitDisk({
        diskName: foundDisk.name,
        project,
        zone: foundDisk.zone,
      },);
      await waitUntilGcloudDiskGone({
        diskName: foundDisk.name,
        project,
        zone: foundDisk.zone,
        zones,
      },);
      foundTooSmall = true;
      foundDisk = NO_RUN_COMMIT_TEMPLATE_DISK;
    }
    return {
      keptDisk: foundDisk,
      keptDiskTooSmall: foundTooSmall,
    };
  })();
  if (keptDisk === NO_RUN_COMMIT_TEMPLATE_DISK) {
    for (const note of imageChoice.notes) {
      rl.info(note,);
    }
  }
  if ((request.templatePresent)
    && (keptDisk === NO_RUN_COMMIT_TEMPLATE_DISK)
    && (!keptDiskTooSmall)) {
    rl.info(`the worktree template ${request.templateName} was listed but its disk is gone; making a new template disk`);
  }
  if (keptDisk !== NO_RUN_COMMIT_TEMPLATE_DISK) {
    rl.info(`trying the kept template disk ${keptDisk.name} in ${keptDisk.zone} first${
      (storedImage === undefined)
        ? ''
        : `; a machine in another zone starts from the stored dev-tools image ${storedImage.name}`
    }`,);
  }
  /**
   Priced options with the kept disk's zone first when one exists, so its spot
   and standard options are tried before another zone while every later option
   keeps its price order.
   */
  const ordered = (keptDisk === NO_RUN_COMMIT_TEMPLATE_DISK)
    ? plan.options
    : [
      ...plan.options
        .filter(function inKeptZone(option,) {
          return option.attempt
            .zone
            === keptDisk.zone;
        },),
      ...plan.options
        .filter(function outsideKeptZone(option,) {
          return option.attempt
            .zone
            !== keptDisk.zone;
        },),
    ];
  /**
   Lost machine's place, when this start follows a loss.
   */
  const { lostPlace, } = request;
  return {
    candidateDiskSizeGb,
    diskSizeGb: (keptDisk === NO_RUN_COMMIT_TEMPLATE_DISK)
      ? candidateDiskSizeGb
      : (keptDisk.sizeGb
        ?? requestSize.diskGiB
        ?? GCLOUD_RUN_COMMIT_DISK_SIZE_GB),
    fullName,
    hostMark,
    imageNotes: imageChoice.notes,
    keptDisk,
    listedDisks: takeover.disks,
    ordered: optionsWithLostPlaceLast({
      ...(lostPlace === undefined ? {} : { lostPlace, }),
      options: ordered,
    },),
    orderedWithoutKeptDisk: optionsWithLostPlaceLast({
      ...(lostPlace === undefined ? {} : { lostPlace, }),
      options: plan.options,
    },),
    plainDiskSizeGb,
    plan,
    project,
    publicKey,
    route,
    ...((storedImage === undefined) ? {} : { storedImage, }),
    startImageBake: (keptDisk === NO_RUN_COMMIT_TEMPLATE_DISK) && imageChoice.startBake,
    startImageBakeWithoutKeptDisk: imageChoice.startBake,
    takenZones: takeover.takenZones,
    templateDiskName,
    zones,
  };
}

/**
 Drops a kept template disk whose create said it cannot be found, says in one
 line that it is gone, and switches this setup to a fresh candidate disk from
 the stored image.

 @param rl - logger

 @param setup - resolved setup to switch

 @example
 ```ts
 forgetGcloudRunCommitKeptDisk({ rl, setup });
 ```
 */
export function forgetGcloudRunCommitKeptDisk({
  rl,
  setup,
}: {
  readonly rl: GcloudLog;
  readonly setup: GcloudRunCommitSetup;
},): void {
  if (setup.keptDisk === NO_RUN_COMMIT_TEMPLATE_DISK)
    return;
  /**
   The kept template disk that is gone.
   */
  const gone = setup.keptDisk;
  setup.keptDisk = NO_RUN_COMMIT_TEMPLATE_DISK;
  setup.ordered = setup.orderedWithoutKeptDisk;
  setup.startImageBake = setup.startImageBakeWithoutKeptDisk;
  rl.info(`the kept template disk ${gone.name} in ${gone.zone} is gone; ${
    (setup.storedImage === undefined)
      ? 'making a new template disk'
      : `making a new template disk from the stored dev-tools image ${setup.storedImage
        .name}`
  }`,);
  for (const note of setup.imageNotes)
    rl.info(note,);
}

//endregion Setup
