/**
 Resolving one Google Cloud `run-commit` create: its project, zones, route,
 host key, price list, priced options and the kept template disk whose zone is
 tried first.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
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
  lookUpGcloudStoredImages,
} from './dev-tools-image-choice.ts';
import {
  chooseGcloudCreatePlan,
  type GcloudCreateOption,
  type GcloudCreatePlan,
} from './create-size.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  findGcloudRunCommitTemplateDisk,
  NO_RUN_COMMIT_TEMPLATE_DISK,
  templateDiskNameOf,
} from './run-commit-templates.ts';
import { runCommitHostMark, } from './run-commit-disk-owner.ts';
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
  readonly keptDisk: GcloudDisk | typeof NO_RUN_COMMIT_TEMPLATE_DISK;
  readonly ordered: readonly GcloudCreateOption[];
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
   Whether a dev-tools image bake starts once this create has made its machine.
   */
  readonly startImageBake: boolean;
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
   Disk name the worktree template keeps.
   */
  const templateDiskName = templateDiskNameOf(request.templateName,);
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
   costs no time; awaited only when no kept template disk stands.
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
       Masked reason the listing rejected, which still leaves a reader when a
       kept template disk stands and this promise is never awaited.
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
   Ordered priced options this create tries.
   */
  const plan = await chooseGcloudCreatePlan({
    ...(request.provisioningModel === undefined ? {} : { model: request.provisioningModel, }),
    named,
    ...(request.needs === undefined ? {} : { needs: request.needs, }),
    overrideOptions,
    prices,
    project,
    request: requestSize,
    zones,
  },);
  /**
   The kept template disk, when the worktree already has one.
   */
  const keptDisk = (request.templatePresent)
    ? await findGcloudRunCommitTemplateDisk({
      project,
      templateName: request.templateName,
      zones,
    },)
    : NO_RUN_COMMIT_TEMPLATE_DISK;
  /**
   The stored-image listing read beside the machine choice, so it costs no
   time; absent only when a kept template disk already stands.
   */
  const storedListing = (keptDisk === NO_RUN_COMMIT_TEMPLATE_DISK)
    ? await storedListingPromise
    : undefined;
  /**
   Which image a fresh candidate disk boots and whether a bake starts beside
   this create.
   */
  const imageChoice: GcloudBootImageChoice = (keptDisk === NO_RUN_COMMIT_TEMPLATE_DISK)
    ? gcloudBootImageOf({
      architecture: plan.options[0]
        ?.attempt
        .architecture
        ?? 'X86_64',
      bootDiskGb: GCLOUD_BOOT_DISK_SIZE_GB,
      ...((storedListing === undefined) ? {} : { listing: storedListing, }),
      nowMs,
      project,
    },)
    : {
      notes: [],
      startBake: false,
    };
  for (const note of imageChoice.notes) {
    rl.info(note,);
  }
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
   Size in gibibytes of a candidate disk this run makes.
   */
  const candidateDiskSizeGb = (storedImage === undefined)
    ? GCLOUD_RUN_COMMIT_DISK_SIZE_GB
    : GCLOUD_BOOT_DISK_SIZE_GB;
  if ((request.templatePresent) && (keptDisk === NO_RUN_COMMIT_TEMPLATE_DISK)) {
    rl.info(`the worktree template ${request.templateName} was listed but its disk is gone; making a new template disk`);
  }
  if (keptDisk !== NO_RUN_COMMIT_TEMPLATE_DISK) {
    rl.info(`trying the kept template disk ${keptDisk.name} in ${keptDisk.zone} first`,);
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
   Mark of this data folder, planted for the sweep and the labels below.
   */
  const hostMark = await runCommitHostMark();
  await startGcloudGoneRunMachineSweep({
    hostMark,
    zones,
  },);
  return {
    candidateDiskSizeGb,
    fullName,
    hostMark,
    keptDisk,
    ordered,
    plan,
    project,
    publicKey,
    route,
    ...((storedImage === undefined) ? {} : { storedImage, }),
    startImageBake: imageChoice.startBake,
    templateDiskName,
    zones,
  };
}

//endregion Setup
