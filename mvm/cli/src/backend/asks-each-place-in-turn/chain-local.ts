/**
 The local step's rules, failure classification and the default dependency
 composition of the virtual provider.

 @module
 */

import { randomUUID, } from 'node:crypto';
import { join, } from 'node:path';

import {
  DATA_IMAGES_DIR,
} from '../../config.ts';
import type { NetworkMode, } from '../../network-mode.ts';
import { pathExists, } from '../../path-exists.ts';
import {
  IMAGES,
  WINDOWS_PLAIN_IMAGES,
} from '../../registry.ts';
import type { ScreenMode, } from '../../screen-mode.ts';
import { beamBackend, } from '../beam/index.ts';
import { beamContainerBackend, } from '../beam-container/index.ts';
import { awsBackend, } from '../aws/index.ts';
import {
  listAwsChainOffers,
  type AwsChainOffers,
} from '../aws/chain-offers.ts';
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
  defaultLocalResourceSources,
  jobPassingTheLine,
  logLocalResourceReadings,
  LXO_THRESHOLD_PERCENT,
  probeLocalResources,
  type LocalResourceProbe,
  type JobAsk,
  type LocalToolchainCheck,
  type ResourceReading,
} from '../local-resources.ts';
import {
  checkLocalContainerToolchain,
  type LocalContainerToolchainCheck,
} from '../local-container-toolchain.ts';
import { libvirtBackend, } from '../libvirt/index.ts';
import { podmanBackend, } from '../podman/index.ts';
import { hyperVBackend, } from '../hyper-v/operations.ts';
import { utmBackend, } from '../utm/utm-operations.ts';
import { createProviderRecordStore, } from '../provider-records.ts';
import {
  notifyOwnerAllFull,
  type OwnerNotificationOutcome,
} from './notify-owner.ts';
import { defaultRunCommitPorts, } from './run-commit-ports.ts';
import { hostPlacesOfChain, } from './host-places-default.ts';
import { readSpotProviderVerdictsAt, } from './naughty-spot-offers.ts';
import type {
  ChainProviders,
  AsksEachPlaceInTurnDeps,
  OwnerNotice,
  VirtualContext,
} from './chain-types.ts';
import type { VirtualCreateRequest, } from './create-offers.ts';

//region Local-only requests

/**
 Whether an image name is one of this machine's Windows images, which install
 from a Windows evaluation ISO kept here.

 @param image - image the caller named

 @returns whether the image's family is Windows

 @example
 ```ts
 isWindowsImage('windows'); // true
 isWindowsImage('ubuntu'); // false
 ```
 */
export function isWindowsImage(image: string,): boolean {
  /**
   The image's own specification, from either Windows table.
   */
  const spec = IMAGES[image] ?? WINDOWS_PLAIN_IMAGES[image];
  return spec?.osFamily === 'windows';
}

/**
 Whether one create request can run only on this machine: ReactOS, a video card,
 no network device, a Windows image, or a local custom template.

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
  if ((image !== undefined) && isWindowsImage(image,))
    return `the ${image} image is installed only on this machine`;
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

export { isLocalCapacityFailure, } from '../local-capacity-failure.ts';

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
  return `${reading.resource} is at ${String(reading.used,)} of ${String(reading.total,)} (${String(reading.fraction ?? 0,)}), at or above the ${String(LXO_THRESHOLD_PERCENT,)}% LXO threshold, read from ${reading.source}`;
}

/**
 Why this machine is passed over for one job: a resource in use at or above its
 line, or a job that would pass the line for what it asks.

 @param ask - processors and memory the job asks for

 @param probe - this machine's readings

 @returns one sentence, or empty text when this machine takes the job

 @example
 ```ts
 localRefusalReason({ ask: { memoryMiB: 8_192, processors: 4 }, probe });
 ```
 */
export function localRefusalReason({
  ask,
  probe,
}: {
  readonly ask: JobAsk;
  readonly probe: LocalResourceProbe;
},): string {
  if (probe.atOrAboveThreshold) {
    return (probe.thresholdResource === undefined)
      ? `a local resource is at or above the ${String(LXO_THRESHOLD_PERCENT,)}% LXO threshold`
      : thresholdRefusalReason(probe.thresholdResource,);
  }
  return jobPassingTheLine({
    ask,
    readings: probe.readings,
  },);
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
    aws: awsBackend,
    beam: beamBackend,
    'beam-container': beamContainerBackend,
    gcloud: gcloudBackend,
    'gcloud-run': gcloudRunBackend,
    'hyper-v': hyperVBackend,
    libvirt: libvirtBackend,
    podman: podmanBackend,
    utm: utmBackend,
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
  return probeLocalResources(defaultLocalResourceSources());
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
 Lists Amazon's offers for one virtual create request.

 @param args - create request the offers answer

 @returns Amazon's offers and their price read dates

 @example
 ```ts
 await defaultListAwsOffers({ args: { name: 'dev-01' } });
 ```
 */
function defaultListAwsOffers({
  args,
}: {
  readonly args: VirtualCreateRequest;
},): Promise<AwsChainOffers> {
  return listAwsChainOffers({ args, },);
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
export function createContext(deps: AsksEachPlaceInTurnDeps = {},): VirtualContext {
  /**
   Provider backends this context reaches.
   */
  const providers = deps.providers ?? defaultProviders();
  /**
   Clock this context reads now with.
   */
  const nowValue = deps.now ?? now;
  /**
   Reads every spot provider's verdict once for this call.

   @returns each provider's verdict
   */
  function defaultSpotProviderVerdicts(): ReturnType<typeof readSpotProviderVerdictsAt> {
    return readSpotProviderVerdictsAt({ at: nowValue(), },);
  }
  return {
    containerToolchain: deps.containerToolchain ?? defaultContainerToolchain,
    hostPlaces: hostPlacesOfChain(deps,),
    isLocalCustomTemplate: deps.isLocalCustomTemplate ?? defaultIsLocalCustomTemplate,
    listCloudRunOffers: deps.listCloudRunOffers ?? defaultListCloudRunOffers,
    ...((deps.listAwsOffers !== undefined)
      ? { listAwsOffers: deps.listAwsOffers, }
      : (providers.aws === awsBackend ? { listAwsOffers: defaultListAwsOffers, } : {})),
    listGcloudOffers: deps.listGcloudOffers ?? defaultListGcloudOffers,
    logReadings: deps.logReadings ?? logLocalResourceReadings,
    newAttemptId: deps.newAttemptId ?? attemptId,
    notifyOwner: deps.notifyOwner ?? notifyOwner,
    now: nowValue,
    platform: deps.platform ?? process.platform,
    probeResources: deps.probeResources ?? defaultProbe,
    providers,
    readBeamPriceList: deps.readBeamPriceList ?? defaultReadBeamPriceList,
    readCloudRunPriceList: deps.readCloudRunPriceList ?? defaultReadCloudRunPriceList,
    readGcloudPriceList: deps.readGcloudPriceList ?? defaultReadGcloudPriceList,
    records: deps.records ?? createProviderRecordStore(),
    runCommitPorts: deps.runCommitPorts ?? defaultRunCommitPorts(providers,),
    spotProviderVerdicts: deps.spotProviderVerdicts ?? defaultSpotProviderVerdicts,
    toolchain: deps.toolchain ?? defaultToolchain,
  };
}

//endregion Defaults
