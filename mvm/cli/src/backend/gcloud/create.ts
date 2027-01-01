/**
 Creating a Google Cloud machine: validating the name, floors and named type,
 resolving the project, zones and network route, reading the host public key,
 choosing the ordered zone attempts, and running them through
 `runGcloudCreateAttempts`.

 Every create line names Google Cloud, the machine type, the provisioning model,
 the zone and region, the pinned rate table's read date and the hourly figure
 when the table pins one. The project id is masked in every refusal.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  type NetworkMode,
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import { readGcloudPriceList, } from '../price-lists/gcloud-price-list.ts';
import { NO_RECIPE_DIGEST, } from '../stored-cloud-images/index.ts';
import {
  diskGiBArgument,
  memoryGiBArgument,
  overrideWords,
  refuseSizeAndOverride,
  sizeRequest,
  vcpusArgument,
  type SizeRequest,
} from '../size-request.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';
import {
  gcloudModelOfRental,
  rentalOfGcloudModel,
  type RentalKind,
} from '../rental-kind.ts';
import type { CreatedMachine, } from '../types.ts';
import { imageArchitectureOf, } from '../image-architecture.ts';
import {
  GCLOUD_MACHINE_TYPE_ENV,
  gcloudMachineTypeOverride,
  gcloudNetworkRoute,
  validateGcloudName,
} from './config.ts';
import { PLAIN_CACHYOS_IMAGE_NAME, } from '../../plain-cachyos-image-name.ts';
import { GCLOUD_CACHYOS_ACCOUNT_LABEL, } from './cachyos-guest.ts';
import { gcloudCachyosImageForCreate, } from './cachyos-image-for-create.ts';
import {
  gcloudBootImageOf,
  gcloudUbuntuDevToolsDigestOf,
  lookUpGcloudStoredImages,
} from './dev-tools-image-choice.ts';
import { CACHYOS_IMAGE_NAME, } from '../../cachyos-image-name.ts';
import { gcloudCachyosDevToolsImageForCreate, } from './cachyos-dev-tools-image-for-create.ts';
import { startGcloudDevToolsImageBake, } from './stored-image-bake-start.ts';
import { gcloudLabelsOf, } from './create-arguments.ts';
import { gcloudOneCommandDeleteAfter, } from './one-command-end.ts';
import { sweepGcloudFoldersOfGoneMachines, } from './leftover-folders.ts';
import { readyLine, } from '../../ready-line.ts';
import { gcloudCreatedAnswer, } from './created-answer.ts';
import { runGcloudCreateAttempts, } from './create-attempts.ts';
import { createGcloudIapNatGate, } from './iap-nat-gate.ts';
import {
  chooseGcloudCreatePlan,
  orderGcloudOptionsByStandingNatPairs,
  type GcloudProvisioningModel,
} from './create-size.ts';
import { readGcloudPublicKey, } from './ssh-key.ts';
import type { GcloudMachineType, } from './types.ts';
import { resolveGcloudProjectAndZones, } from './zones.ts';
import { gcloudMachineTypes, } from './kept-machine-types.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Create

/**
 Creates and starts a Google Cloud machine: spot first, standard in the same
 zone on a capacity refusal, the next zone on a standard capacity refusal, the
 next priced option on one family-and-region quota refusal while leaving out
 that family's other options in that region asking at least as many processors
 for the rest of the pass, the quota wait when a pass refused at least one
 option for a quota or the whole-project quota is full, immediate refusal when
 no option refused for a quota, and cleanup of anything a failed, interrupted
 or unreadable create left.

 @param deleteAfter - how long Google Cloud lets the machine run before deleting it, or omitted

 @param forOneCommand - whether the machine is made for one command, which then gets
 an end also when `deleteAfter` names none

 @param gcloudZoneTypes - machine types the named zone offers, already read by the virtual provider's offers, or
 omitted to ask Google Cloud

 @param image - image the fresh machine boots, or omitted for the default Ubuntu family

 @param location - zone or region entries to search, or omitted for every zone gcloud lists

 @param memoryGiB - least memory requested, in gibibytes, or omitted

 @param name - VM name without the mvm- prefix

 @param needs - needs the job declared; `kvm` picks a machine type whose guest has `/dev/kvm` and opens it to the
 login account

 @param network - whether the guest gets a network device; a Google Cloud machine
 always has the provider's network interface, so `none` is refused here

 @param overrideFlag - option the calling command parses to name a machine type

 @param provisioningModel - provisioning model to pin when the virtual provider
 chose one, or omitted to try every priced option

 @param quotaWaitSeconds - longest the create waits for Google Cloud's quota, or
 omitted to wait until accepted or a signal; zero refuses at once

 @param serverType - machine type named outright, or omitted to choose by floors

 @param vcpus - fewest virtual CPUs requested, or omitted

 @returns the line naming the machine type, provisioning model, zone and price

 @throws Error on an invalid name, a named type beside floors, a refused create,
 an unreadable answer, or a quota wait that ended on its deadline

 @example
 ```ts
 await gcloudCreate({ name: 'dev-01' });
 await gcloudCreate({ memoryGiB: 8, name: 'build', vcpus: 4 });
 ```
 */
export async function gcloudCreate({
  deleteAfter,
  diskGiB,
  forOneCommand,
  image,
  location,
  memoryGiB,
  name,
  needs,
  network,
  gcloudZoneTypes,
  overrideFlag,
  provisioningModel,
  quotaWaitSeconds,
  rental,
  serverType,
  vcpus,
}: {
  readonly name: string;
  readonly rental?: RentalKind;
  readonly deleteAfter?: string;
  readonly diskGiB?: number;
  readonly forOneCommand?: boolean;
  readonly gcloudZoneTypes?: readonly GcloudMachineType[];
  readonly image?: string;
  readonly location?: string;
  readonly memoryGiB?: number;
  readonly needs?: readonly VirtualMachineNeed[];
  readonly network?: NetworkMode;
  readonly overrideFlag?: string;
  readonly provisioningModel?: GcloudProvisioningModel;
  readonly quotaWaitSeconds?: number;
  readonly serverType?: string;
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  refuseNetworkNoneOnRentedMachine({
    backend: 'gcloud',
    ...(network === undefined ? {} : { network, }),
  },);
  validateGcloudName(name,);
  if ((deleteAfter !== undefined) && (deleteAfter.trim() === '')) {
    throw new Error(
      '--delete-after needs a duration such as 30m or 1d2h3m4s, and the one given was empty',
    );
  }
  /**
   How long Google Cloud lets the machine run before deleting it: what the
   caller named, else the end every machine made for one command gets, else
   omitted.
   */
  const deleteAfterValue = deleteAfter?.trim()
    ?? ((forOneCommand === true) ? gcloudOneCommandDeleteAfter() : undefined);
  /**
   Logger scoped to this create so its steps are namespaced.
   */
  const rl = tagged({
    tag: gcloudCreate.name,
    l,
  },);
  /**
   The floors this create wrote, empty when it wrote neither number.
   */
  const request: SizeRequest = sizeRequest({
    diskGiB: diskGiBArgument(diskGiB,),
    memoryGiB: memoryGiBArgument(memoryGiB,),
    vcpus: vcpusArgument(vcpus,),
  },);
  /**
   Machine type a person named outright, or `''` when mvm picks one.
   */
  const named = gcloudMachineTypeOverride(serverType,);
  /**
   How a caller can name a type outright: the parsed flag, if any, and the
   environment variable every command reads.
   */
  const overrideOptions = overrideWords({
    environmentVariable: GCLOUD_MACHINE_TYPE_ENV,
    ...((overrideFlag === undefined) ? {} : { flag: overrideFlag, }),
  },);
  refuseSizeAndOverride({
    override: named,
    overrideOptions,
    request,
  },);
  /**
   The project the commands run in and the ordered zones the create searches.
   */
  const {
    project,
    zones,
  } = await resolveGcloudProjectAndZones((location === undefined) ? {} : { location, },);
  /**
   Network route chosen by the owner's answer of 2026-12-19.
   */
  const route = gcloudNetworkRoute();
  /**
   Time this create reads stored images and ages them at.
   */
  const nowMs = Date.now();
  /**
   Everything the create has to know before it asks for a machine, asked at once:
   each is a question of its own, and the machine types of every zone are the
   slowest.
   */
  const [, publicKey, plan, iapNatGate, storedListing, storedDigest,] = await Promise.all([
    (async function sweepFolders(): Promise<void> {
      try {
        await sweepGcloudFoldersOfGoneMachines({
          project,
          rl,
          zones,
        },);
      }
      catch (error: unknown) {
        // A failed folder sweep must not stop a create: the next listing or create sweeps it again.
        rl.warn(`could not remove the folders of machines Google Cloud no longer lists: ${String(error)}`,);
      }
    })(),
    // The host's public key, read after ensuring its keypair exists and before any machine is made.
    readGcloudPublicKey(),
    // Ordered priced options and their floors, from Google Cloud's own price list read at this create's choice.
    (async function choosePlan(): ReturnType<typeof chooseGcloudCreatePlan> {
      /**
       Machine types to choose from: the virtual provider's, or the kept answer.
       */
      const types = gcloudZoneTypes ?? await gcloudMachineTypes({
        wanted: (named === '') ? [] : [{ name: named, },],
        project,
        zones,
      },);
      /**
       Provisioning model asked for: a pinned one, else the one the rental kind asks for.
       */
      const model = provisioningModel ?? (rental === undefined ? undefined : gcloudModelOfRental(rental,));
      return await chooseGcloudCreatePlan({
        architecture: imageArchitectureOf(image,),
        named,
        ...((needs === undefined) ? {} : { needs, }),
        ...((model === undefined) ? {} : { model, }),
        overrideOptions,
        prices: await readGcloudPriceList(),
        project,
        request,
        types,
        zones,
      },);
    })(),
    // Gate that checks each region's router and public NAT before a machine is made there.
    createGcloudIapNatGate({
      project,
      route,
      rl,
    },),
    // The stored-image listing, absent when the caller named an image.
    ((image === undefined) || (image === '')) || (image === 'ubuntu')
      ? lookUpGcloudStoredImages({
        nowMs,
        project,
        rl,
      },)
      : Promise.resolve(undefined,),
    // Digest of this checkout's Ubuntu recipe, or the no-recipe sentinel.
    ((image === undefined) || (image === '')) || (image === 'ubuntu')
      ? gcloudUbuntuDevToolsDigestOf({ rl, },)
      : Promise.resolve(NO_RECIPE_DIGEST,),
  ],);
  /**
   Full machine name Compute Engine knows the machine by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   Plan with options in effective hourly cost order, putting a region with a
   standing NAT pair first when its price is close.
   */
  const orderedPlan = {
    ...plan,
    options: orderGcloudOptionsByStandingNatPairs({
      options: plan.options,
      ...((iapNatGate.standingPairRegions === undefined) ? {} : { standingPairRegions: iapNatGate.standingPairRegions, }),
    },),
  };
  /**
   Which image this create boots and whether a bake starts beside it.
   */
  const imageChoice = gcloudBootImageOf({
    architecture: orderedPlan.options[0]
      ?.attempt
      .architecture
      ?? 'X86_64',
    bootDiskGb: orderedPlan.bootDiskGb,
    ...((storedDigest === NO_RECIPE_DIGEST) ? {} : { digest: storedDigest, }),
    ...((image === undefined) ? {} : { image, }),
    ...((storedListing === undefined) ? {} : { listing: storedListing, }),
    nowMs,
    project,
  },);
  for (const note of imageChoice.notes) {
    rl.info(note,);
  }
  /**
   Zones of the priced options, cheapest first, for a plain CachyOS image made now.
   */
  const imageZones: readonly string[] = [
    ...new Set(orderedPlan.options
      .map(function zoneOf(option,) {
        return option.attempt
          .zone;
      },),),
  ];
  /**
   The CachyOS dev-tools choice, absent for every other image.
   */
  const devToolsChoice = (image === CACHYOS_IMAGE_NAME)
    ? await gcloudCachyosDevToolsImageForCreate({
      project,
      rl,
      zones: imageZones,
    },)
    : undefined;
  /**
   The CachyOS image the create boots, the plain one made now when none is
   stored; absent for every other image.
   */
  const cachyosImage = (image === PLAIN_CACHYOS_IMAGE_NAME)
    ? await gcloudCachyosImageForCreate({
      project,
      rl,
      zones: imageZones,
    },)
    : devToolsChoice?.imageName;
  /**
   Labels carried by the instance and its boot disk.
   */
  const labels = (cachyosImage === undefined)
    ? gcloudLabelsOf(name,)
    : `${gcloudLabelsOf(name,)},${GCLOUD_CACHYOS_ACCOUNT_LABEL}`;
  /**
   The machine this create made, with the line naming its size and price.
   */
  const made = await runGcloudCreateAttempts({
    ...((deleteAfterValue === undefined) ? {} : { deleteAfter: deleteAfterValue, }),
    fullName,
    iapNatGate,
    ...((cachyosImage !== undefined)
      ? {
        image: cachyosImage,
        imageProject: project.id,
      }
      : (imageChoice.bootImage === undefined)
        ? ((image === undefined) ? {} : { image, })
        : {
          image: imageChoice.bootImage,
          ...((imageChoice.imageProject === undefined) ? {} : { imageProject: imageChoice.imageProject, }),
        }),
    labels,
    name,
    plan: orderedPlan,
    project,
    publicKey,
    ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
    route,
    rl,
    zones,
  },);
  if (made.made === undefined) {
    return { sizeLine: '', };
  }
  // The bake starts once the machine is made and in that machine's zone, because the gate has then found or made the
  // router and public NAT pair of its region: a zone that is only first in the list may have no way to the internet.
  if (imageChoice.startBake
    || (made.fellBackFromStoredImage === true)
    || (devToolsChoice?.startBake === true)) {
    await startGcloudDevToolsImageBake({
      rl,
      ...((devToolsChoice === undefined) ? {} : { system: 'cachyos' as const, }),
      zone: made.made
        .attempt
        .zone,
    },);
  }
  rl.info(readyLine({
    backend: 'gcloud',
    cloud: 'Google Cloud',
    machineType: made.made
      .attempt
      .machineType,
    name,
    rental: rentalOfGcloudModel(
      made.made
        .model,
    ),
    notes: [
      made.made
        .model,
      made.made
        .machine
        .status,
    ],
    zone: made.made
      .attempt
      .zone,
  },),);
  return gcloudCreatedAnswer({
    attempt: made.made
      .attempt,
    fullName,
    line: made.made
      .line,
    model: made.made
      .model,
    projectId: project.id,
  },);
}

//endregion Create
