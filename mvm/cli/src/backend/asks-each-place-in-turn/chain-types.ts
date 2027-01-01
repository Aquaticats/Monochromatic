/**
 Types and naming rules shared by the local, Beam, Google Cloud virtual provider.

 @module
 */

import { validateName, } from '../../config.ts';
import type { VmInfo, } from '../../list.ts';
import { validateAwsName, } from '../aws/machine-name.ts';
import { validateBeamName, } from '../beam/config.ts';
import { validateGcloudName, } from '../gcloud/config.ts';
import type { AwsChainOffers, } from '../aws/chain-offers.ts';
import type { GcloudPricedOffer, } from '../gcloud/create-offers.ts';
import type { CloudRunPricedOffer, } from '../gcloud-run/offers.ts';
import type {
  LocalResourceProbe,
  LocalToolchainCheck,
} from '../local-resources.ts';
import type { LocalContainerToolchainCheck, } from '../local-container-toolchain.ts';
import type { BeamPriceListRead, } from '../price-lists/beam-price-list.ts';
import type { CloudRunPriceListRead, } from '../price-lists/cloudrun-price-list.ts';
import type { GcloudPriceListRead, } from '../price-lists/gcloud-price-list.ts';
import {
  HOST_PROVIDER_NAMES,
  PROVIDER_NAMES,
  type ChainPlaceName,
  type HostProviderName,
  type ProviderName,
  type ProviderRecord,
  type ProviderRecordStore,
} from '../provider-records.ts';
import type { RunCommitPort, } from '../run-commit/port.ts';
import type { SpotProviderVerdict, } from '../run-report/spot-machine-log.ts';
import type { Backend, } from '../types.ts';
import type { VirtualCreateRequest, } from './create-offers.ts';
import type { OwnerNotificationOutcome } from './notify-owner.ts';
import type { HostPlaces } from './host-places-types.ts';

//region Types

/**
 The concrete backends the chain tries, in order.
 */
export type ChainProviders = Readonly<Record<ProviderName, Backend>> & {
  readonly 'hyper-v'?: Backend;
  readonly utm?: Backend;
};

/**
 Every place of the chain present in these providers, in chain order.

 @param providers - the chain's backends

 @returns place names

 @example
 ```ts
 chainPlaces({ providers: defaultProviders() });
 ```
 */
export function chainPlaces({
  includeHosts = true,
  providers,
}: {
  readonly providers: ChainProviders;
  readonly includeHosts?: boolean;
},): readonly ChainPlaceName[] {
  if (!includeHosts)
    return PROVIDER_NAMES;
  /**
   Host places present.
   */
  const hosts = HOST_PROVIDER_NAMES.filter(function present(name,) {
    return providers[name] !== undefined;
  },);
  return [
    ...PROVIDER_NAMES,
    ...hosts,
  ];
}

/**
 One place's backend.

 @param providers - the chain's backends

 @param place - place name

 @returns the backend

 @throws Error when the chain holds no backend for a host place

 @example
 ```ts
 backendAt({ place: 'beam', providers: defaultProviders() });
 ```
 */
export function backendAt({
  place,
  providers,
}: {
  readonly providers: ChainProviders;
  readonly place: ChainPlaceName;
},): Backend {
  /**
   Backend of the named place, when the chain holds it.
   */
  const backend = ((place === 'hyper-v') || (place === 'utm')) ? providers[place] : providers[place];
  if (backend === undefined)
    throw new Error(`the auto provider does not hold the ${place} backend`,);
  return backend;
}

/**
 One desktop notification the owner receives when all three providers are full.
 */
export type OwnerNotice = {
  readonly name: string;
  readonly refusals: readonly string[];
};

/**
 The dependencies the virtual provider's factory can replace in tests.
 */
export type AsksEachPlaceInTurnDeps = {
  readonly providers?: ChainProviders;
  readonly records?: ProviderRecordStore;
  readonly platform?: NodeJS.Platform;
  readonly toolchain?: () => Promise<LocalToolchainCheck>;
  readonly containerToolchain?: () => Promise<LocalContainerToolchainCheck>;
  readonly probeResources?: () => Promise<LocalResourceProbe>;
  readonly logReadings?: (probe: LocalResourceProbe,) => void;
  readonly notifyOwner?: (notice: OwnerNotice,) => Promise<OwnerNotificationOutcome>;
  readonly now?: () => Date;
  readonly newAttemptId?: () => string;
  /**
   Reads every spot provider's verdict once for one call.
   */
  readonly spotProviderVerdicts?: () => Promise<ReadonlyMap<string, SpotProviderVerdict>>;
  readonly isLocalCustomTemplate?: (image?: string,) => Promise<boolean>;
  readonly readBeamPriceList?: () => Promise<BeamPriceListRead>;
  readonly readGcloudPriceList?: () => Promise<GcloudPriceListRead>;
  readonly readCloudRunPriceList?: () => Promise<CloudRunPriceListRead>;
  readonly listGcloudOffers?: (input: {
    readonly args: VirtualCreateRequest;
    readonly prices: GcloudPriceListRead;
  },) => Promise<readonly GcloudPricedOffer[]>;
  readonly listAwsOffers?: (input: {
    readonly args: VirtualCreateRequest;
  },) => Promise<AwsChainOffers>;
  readonly listCloudRunOffers?: (input: {
    readonly args: VirtualCreateRequest;
    readonly prices: CloudRunPriceListRead;
  },) => Promise<readonly CloudRunPricedOffer[]>;
  readonly runCommitPorts?: ReadonlyMap<ProviderName, RunCommitPort>;
  readonly hostPlaces?: HostPlaces;
};

/**
 The resolved dependencies every virtual operation reads.
 */
export type VirtualContext = {
  readonly providers: ChainProviders;
  readonly records: ProviderRecordStore;
  readonly platform: NodeJS.Platform;
  readonly toolchain: () => Promise<LocalToolchainCheck>;
  readonly containerToolchain: () => Promise<LocalContainerToolchainCheck>;
  readonly probeResources: () => Promise<LocalResourceProbe>;
  readonly logReadings: (probe: LocalResourceProbe,) => void;
  readonly notifyOwner: (notice: OwnerNotice,) => Promise<OwnerNotificationOutcome>;
  readonly now: () => Date;
  readonly newAttemptId: () => string;
  /**
   Reads every spot provider's verdict once for one call.
   */
  readonly spotProviderVerdicts: () => Promise<ReadonlyMap<string, SpotProviderVerdict>>;
  readonly isLocalCustomTemplate: (image?: string,) => Promise<boolean>;
  readonly readBeamPriceList: () => Promise<BeamPriceListRead>;
  readonly readGcloudPriceList: () => Promise<GcloudPriceListRead>;
  readonly readCloudRunPriceList: () => Promise<CloudRunPriceListRead>;
  readonly listGcloudOffers: (input: {
    readonly args: VirtualCreateRequest;
    readonly prices: GcloudPriceListRead;
  },) => Promise<readonly GcloudPricedOffer[]>;
  readonly listAwsOffers?: (input: {
    readonly args: VirtualCreateRequest;
  },) => Promise<AwsChainOffers>;
  readonly listCloudRunOffers: (input: {
    readonly args: VirtualCreateRequest;
    readonly prices: CloudRunPriceListRead;
  },) => Promise<readonly CloudRunPricedOffer[]>;
  readonly runCommitPorts: ReadonlyMap<ProviderName, RunCommitPort>;
  readonly hostPlaces: HostPlaces;
};

/**
 One provider's listing answer during a sweep.
 */
export type ProviderListing = {
  /**
   Displayable subset when the provider could not prove the complete inventory.
   Keep it separate from the rows used for routing and destruction.
   */
  readonly partialMachines?: readonly VmInfo[];
  /**
   Present when the only gap of the listing is places that did not answer, with
   those places when they can be told.
   */
  readonly unread?: { readonly places?: readonly string[]; };
  readonly provider: ChainPlaceName;
  readonly machines: readonly VmInfo[];
  readonly failure: string;
};

/**
 One match of a machine name on one provider.
 */
export type MachineMatch = {
  readonly provider: ChainPlaceName;
  readonly vm: VmInfo;
};

/**
 What resolving a follow-up call came to.
 */
export type RoutedMachine = {
  readonly record: ProviderRecord;
  readonly provider: Backend;
};

/**
 What discarding a failed provider attempt came to.
 */
export type AttemptCleanup = {
  readonly gone: boolean;
  readonly removed: boolean;
  readonly failure: string;
};

//endregion Types

//region Names and labels

/**
 Validates a machine name against every provider in the chain.

 @param name - machine name without mvm's prefix

 @throws Error when any provider refuses the name

 @example
 ```ts
 validateNameAcrossChain('dev-01');
 ```
 */
export function validateNameAcrossChain(name: string,): void {
  validateName(name,);
  validateAwsName(name,);
  validateBeamName(name,);
  validateGcloudName(name,);
}

/**
 Names one provider in the words a person reads.

 @param provider - concrete provider

 @returns its human label, carrying its backend word

 @example
 ```ts
 providerLabel('libvirt'); // 'local (libvirt)'
 ```
 */
export function providerLabel(provider: ChainPlaceName,): string {
  if (provider === 'hyper-v')
    return 'Hyper-V (hyper-v)';
  if (provider === 'utm')
    return 'UTM (utm)';
  if (provider === 'libvirt')
    return 'local (libvirt)';
  if (provider === 'beam')
    return 'Beam (beam)';
  if (provider === 'gcloud')
    return 'Google Cloud (gcloud)';
  if (provider === 'aws')
    return 'AWS (aws)';
  if (provider === 'podman')
    return 'this workstation (podman)';
  if (provider === 'beam-container')
    return 'Beam (beam-container)';
  return 'Google Cloud (gcloud-run)';
}

/**
 Names every place `auto` asks for a machine, in the words a person reads.

 A refusal says with it where a machine was looked for, so a place added later is
 named there without anyone writing it in.

 @returns the labels of every provider in chain order, as a list in one line

 @example
 ```ts
 everyPlaceAutoAsks(); // 'local (libvirt), Beam (beam), ...'
 ```
 */
export function everyPlaceAutoAsks(): string {
  return [
    ...PROVIDER_NAMES,
    ...HOST_PROVIDER_NAMES,
  ]
    .map(function labelOf(provider,) {
      return providerLabel(provider,);
    },)
    .join(', ',);
}

//endregion Names and labels
