/**
 The local step's rules, failure classification and the default dependency
 composition of the virtual provider.

 @module
 */

import { randomUUID, } from 'node:crypto';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  DATA_IMAGES_DIR,
} from '../../config.ts';
import type { NetworkMode, } from '../../network-mode.ts';
import { pathExists, } from '../../path-exists.ts';
import { IMAGES, } from '../../registry.ts';
import type { ScreenMode, } from '../../screen-mode.ts';
import { ExecutableNotFoundError, } from '../../spawn-errors.ts';
import { beamBackend, } from '../beam/index.ts';
import { beamContainerBackend, } from '../beam-container/index.ts';
import {
  listGcloudPricedOffers,
  type GcloudPricedOffer,
} from '../gcloud/create-offers.ts';
import { gcloudBackend, } from '../gcloud/index.ts';
import {
  gcloudRunPricedOffers,
  type CloudRunPricedOffer,
} from '../gcloud-run/offers.ts';
import { gcloudRunBackend, } from '../gcloud-run/index.ts';
import {
  readBeamPriceList,
  type BeamPriceListRead,
} from '../price-lists/beam-price-list.ts';
import {
  readCloudRunPriceList,
  type CloudRunPriceListRead,
} from '../price-lists/cloudrun-price-list.ts';
import {
  readGcloudPriceList,
  type GcloudPriceListRead,
} from '../price-lists/gcloud-price-list.ts';
import {
  checkLocalToolchain,
  logLocalResourceReadings,
  probeLocalResources,
  type LocalResourceProbe,
  type LocalToolchainCheck,
  type ResourceReading,
} from '../local-resources.ts';
import {
  checkLocalContainerToolchain,
  type LocalContainerToolchainCheck,
} from '../local-container-toolchain.ts';
import { libvirtBackend, } from '../libvirt/index.ts';
import { podmanBackend, } from '../podman/index.ts';
import { createProviderRecordStore, } from '../provider-records.ts';
import {
  notifyOwnerAllFull,
  type OwnerNotificationOutcome,
} from './notify-owner.ts';
import { defaultRunCommitPorts, } from './run-commit-ports.ts';
import type {
  ChainProviders,
  LocalBeamGcloudDeps,
  OwnerNotice,
  VirtualContext,
} from './chain-types.ts';
import type { VirtualCreateRequest, } from './create-offers.ts';

//region Local-only requests

/**
 Whether one create request can run only on this machine: ReactOS, a video card,
 no network device, or a local custom template.

 @param image - image the caller named

 @param network - network mode asked for

 @param screen - screen mode asked for

 @param isLocalCustomTemplate - check whether the image names a local template

 @returns a sentence naming why it is local only, or empty text when it is not

 @example
 ```ts
 await localOnlyReason({ image: 'reactos' });
 ```
 */
export async function localOnlyReason({
  image,
  isLocalCustomTemplate,
  network,
  screen,
}: {
  readonly image?: string;
  readonly isLocalCustomTemplate: (image?: string,) => Promise<boolean>;
  readonly network?: NetworkMode;
  readonly screen?: ScreenMode;
},): Promise<string> {
  if (image === 'reactos')
    return 'the ReactOS image is installed only on this machine';
  if (screen === 'on')
    return '--screen on gives a local guest a video card no cloud machine has';
  if (network === 'none')
    return '--network none asks for a guest with no network device, which only a local guest definition can leave out';
  if (await isLocalCustomTemplate(image,))
    return `the image ${image} is a local custom template`;
  return '';
}

//endregion Local-only requests

//region Local failures

/**
 Whether one local create failure is a lack of local capacity, which moves the
 create to the next provider, rather than a request reason, which does not.

 @param error - what libvirt create threw

 @returns whether the failure names a local allocation problem

 @example
 ```ts
 isLocalCapacityFailure(new Error('/dev/kvm is not usable')); // true
 ```
 */
export function isLocalCapacityFailure(error: unknown,): boolean {
  if (error instanceof ExecutableNotFoundError)
    return true;
  /**
   Lower-cased message and cause.
   */
  const message = `${
    Error.isError(error,) ? caughtValueText(error,) : caughtValueText(error,)
  } ${
    (Error.isError(error,) && ('cause' in error)
      && (error.cause !== undefined))
      ? caughtValueText(error.cause,)
      : ''
  }`.toLowerCase();
  /**
   Allocation failures that mean this machine cannot take the work now.
   */
  const capacityWords = [
    '/dev/kvm',
    'kvm',
    'session daemon',
    'failed to connect to the hypervisor',
    'could not connect to libvirt',
    'no space left',
    'enospc',
    'disk full',
    'full disk',
    'cannot allocate memory',
    'enomem',
    'out of memory',
    'memory allocation',
  ];
  for (const word of capacityWords) {
    if (message.includes(word,))
      return true;
  }
  return false;
}

/**
 Describes the resource reading that sent work away from this machine.

 @param reading - the reading at or above the threshold

 @returns one sentence naming the resource, fraction and threshold

 @example
 ```ts
 thresholdRefusalReason(probe.thresholdResource);
 ```
 */
export function thresholdRefusalReason(reading: ResourceReading,): string {
  return `${reading.resource} is at ${String(reading.used,)} of ${String(reading.total,)} (${String(reading.fraction ?? 0,)}), at or above the 60% LXO threshold, read from ${reading.source}`;
}

//endregion Local failures

//region Defaults

/**
 The default local custom template check: an image not in the built-in registry
 whose qcow2 file stands under the local images folder.

 @param image - image the caller named

 @returns whether it names a local custom template

 @example
 ```ts
 await defaultIsLocalCustomTemplate('my-custom');
 ```
 */
async function defaultIsLocalCustomTemplate(image?: string,): Promise<boolean> {
  if ((image === undefined) || (image === ''))
    return false;
  if (Object.hasOwn(
    IMAGES,
    image,
  ))
    return false;
  return await pathExists(join(
    DATA_IMAGES_DIR,
    `${image}.qcow2`,
  ),);
}

/**
 Loads the real three backends for the default composition.

 @returns the default provider set

 @example
 ```ts
 const providers = defaultProviders();
 ```
 */
export function defaultProviders(): ChainProviders {
  return {
    beam: beamBackend,
    'beam-container': beamContainerBackend,
    gcloud: gcloudBackend,
    'gcloud-run': gcloudRunBackend,
    libvirt: libvirtBackend,
    podman: podmanBackend,
  };
}

/**
 Generates one create attempt identifier.

 @returns a random UUID

 @example
 ```ts
 attemptId();
 ```
 */
function attemptId(): string {
  return randomUUID();
}

/**
 Sends the default owner notification.

 @param notice - machine name and refusals

 @returns whether the notification went out

 @example
 ```ts
 await notifyOwner({ name: 'dev-01', refusals: [] });
 ```
 */
function notifyOwner(notice: OwnerNotice,): Promise<OwnerNotificationOutcome> {
  return notifyOwnerAllFull(notice,);
}

/**
 Reads the current time.

 @returns the current date

 @example
 ```ts
 now();
 ```
 */
function now(): Date {
  return new Date();
}

/**
 Reads this machine's local resources.

 @returns the resource probe answer

 @example
 ```ts
 await defaultProbe();
 ```
 */
function defaultProbe(): Promise<LocalResourceProbe> {
  return probeLocalResources();
}

/**
 Checks this machine's local toolchain.

 @returns the toolchain check

 @example
 ```ts
 await defaultToolchain();
 ```
 */
function defaultToolchain(): Promise<LocalToolchainCheck> {
  return checkLocalToolchain();
}

/**
 Checks this machine's local container toolchain.

 @returns the container toolchain check

 @example
 ```ts
 await defaultContainerToolchain();
 ```
 */
function defaultContainerToolchain(): Promise<LocalContainerToolchainCheck> {
  return checkLocalContainerToolchain();
}

/**
 Reads Beam's published tier prices from its dated copy or pricing list.

 @returns Beam price list answer

 @example
 ```ts
 await defaultReadBeamPriceList();
 ```
 */
function defaultReadBeamPriceList(): Promise<BeamPriceListRead> {
  return readBeamPriceList();
}

/**
 Reads Google Cloud's Compute Engine prices from its dated copy or the Cloud
 Billing Catalog.

 @returns Google Cloud price list answer

 @example
 ```ts
 await defaultReadGcloudPriceList();
 ```
 */
function defaultReadGcloudPriceList(): Promise<GcloudPriceListRead> {
  return readGcloudPriceList();
}

/**
 Reads Cloud Run Jobs prices from its dated copy or the Cloud Billing Catalog.

 @returns Cloud Run price list answer

 @example
 ```ts
 await defaultReadCloudRunPriceList();
 ```
 */
function defaultReadCloudRunPriceList(): Promise<CloudRunPriceListRead> {
  return readCloudRunPriceList();
}

/**
 Lists Google Cloud's priced offers for one virtual create request.

 @param args - create request the offers answer

 @param prices - price list read at the choice

 @returns ordered Google Cloud offers

 @example
 ```ts
 await defaultListGcloudOffers({ args: { name: 'dev-01' }, prices });
 ```
 */
function defaultListGcloudOffers({
  args,
  prices,
}: {
  readonly args: VirtualCreateRequest;
  readonly prices: GcloudPriceListRead;
},): Promise<readonly GcloudPricedOffer[]> {
  return listGcloudPricedOffers({
    args,
    prices,
  },);
}

/**
 Lists Cloud Run's priced job offers for one container request.

 @param args - create request the offers answer

 @param prices - Cloud Run price list read at the choice

 @returns Cloud Run job offers

 @example
 ```ts
 await defaultListCloudRunOffers({ args: { name: 'dev-01' }, prices });
 ```
 */
function defaultListCloudRunOffers({
  args,
  prices,
}: {
  readonly args: VirtualCreateRequest;
  readonly prices: CloudRunPriceListRead;
},): Promise<readonly CloudRunPricedOffer[]> {
  return Promise.resolve(gcloudRunPricedOffers({
    args: {
      name: args.name,
      ...((args.location === undefined) ? {} : { location: args.location, }),
      ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
      ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
    },
    prices,
  },),);
}

/**
 Resolves the factory's dependencies into one context.

 @param deps - overrides handed by a test or the default composition

 @returns the resolved context

 @example
 ```ts
 const ctx = createContext({});
 ```
 */
export function createContext(deps: LocalBeamGcloudDeps = {},): VirtualContext {
  /**
   Provider backends this context reaches.
   */
  const providers = deps.providers ?? defaultProviders();
  return {
    containerToolchain: deps.containerToolchain ?? defaultContainerToolchain,
    isLocalCustomTemplate: deps.isLocalCustomTemplate ?? defaultIsLocalCustomTemplate,
    listCloudRunOffers: deps.listCloudRunOffers ?? defaultListCloudRunOffers,
    listGcloudOffers: deps.listGcloudOffers ?? defaultListGcloudOffers,
    logReadings: deps.logReadings ?? logLocalResourceReadings,
    newAttemptId: deps.newAttemptId ?? attemptId,
    notifyOwner: deps.notifyOwner ?? notifyOwner,
    now: deps.now ?? now,
    platform: deps.platform ?? process.platform,
    probeResources: deps.probeResources ?? defaultProbe,
    providers,
    readBeamPriceList: deps.readBeamPriceList ?? defaultReadBeamPriceList,
    readCloudRunPriceList: deps.readCloudRunPriceList ?? defaultReadCloudRunPriceList,
    readGcloudPriceList: deps.readGcloudPriceList ?? defaultReadGcloudPriceList,
    records: deps.records ?? createProviderRecordStore(),
    runCommitPorts: deps.runCommitPorts ?? defaultRunCommitPorts(providers,),
    toolchain: deps.toolchain ?? defaultToolchain,
  };
}

//endregion Defaults
