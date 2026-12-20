/**
 Types and naming rules shared by the local, Beam, Google Cloud virtual provider.

 @module
 */

import { validateName, } from '../../config.ts';
import type { VmInfo, } from '../../list.ts';
import { validateBeamName, } from '../beam/config.ts';
import { validateGcloudName, } from '../gcloud/config.ts';
import type { GcloudPricedOffer, } from '../gcloud/create-offers.ts';
import type {
  LocalResourceProbe,
  LocalToolchainCheck,
} from '../local-resources.ts';
import type { BeamPriceListRead, } from '../price-lists/beam-price-list.ts';
import type { GcloudPriceListRead, } from '../price-lists/gcloud-price-list.ts';
import type {
  ProviderName,
  ProviderRecord,
  ProviderRecordStore,
} from '../provider-records.ts';
import type { Backend, } from '../types.ts';
import type { VirtualCreateRequest, } from './create-offers.ts';
import type { OwnerNotificationOutcome } from './notify-owner.ts';

//region Types

/**
 The three concrete backends the chain tries, in order.
 */
export type ChainProviders = Readonly<Record<ProviderName, Backend>>;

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
export type LocalBeamGcloudDeps = {
  readonly providers?: ChainProviders;
  readonly records?: ProviderRecordStore;
  readonly platform?: NodeJS.Platform;
  readonly toolchain?: () => Promise<LocalToolchainCheck>;
  readonly probeResources?: () => Promise<LocalResourceProbe>;
  readonly logReadings?: (probe: LocalResourceProbe,) => void;
  readonly notifyOwner?: (notice: OwnerNotice,) => Promise<OwnerNotificationOutcome>;
  readonly now?: () => Date;
  readonly newAttemptId?: () => string;
  readonly isLocalCustomTemplate?: (image?: string,) => Promise<boolean>;
  readonly readBeamPriceList?: () => Promise<BeamPriceListRead>;
  readonly readGcloudPriceList?: () => Promise<GcloudPriceListRead>;
  readonly listGcloudOffers?: (input: {
    readonly args: VirtualCreateRequest;
    readonly prices: GcloudPriceListRead;
  },) => Promise<readonly GcloudPricedOffer[]>;
};

/**
 The resolved dependencies every virtual operation reads.
 */
export type VirtualContext = {
  readonly providers: ChainProviders;
  readonly records: ProviderRecordStore;
  readonly platform: NodeJS.Platform;
  readonly toolchain: () => Promise<LocalToolchainCheck>;
  readonly probeResources: () => Promise<LocalResourceProbe>;
  readonly logReadings: (probe: LocalResourceProbe,) => void;
  readonly notifyOwner: (notice: OwnerNotice,) => Promise<OwnerNotificationOutcome>;
  readonly now: () => Date;
  readonly newAttemptId: () => string;
  readonly isLocalCustomTemplate: (image?: string,) => Promise<boolean>;
  readonly readBeamPriceList: () => Promise<BeamPriceListRead>;
  readonly readGcloudPriceList: () => Promise<GcloudPriceListRead>;
  readonly listGcloudOffers: (input: {
    readonly args: VirtualCreateRequest;
    readonly prices: GcloudPriceListRead;
  },) => Promise<readonly GcloudPricedOffer[]>;
};

/**
 One provider's listing answer during a sweep.
 */
export type ProviderListing = {
  readonly provider: ProviderName;
  readonly machines: readonly VmInfo[];
  readonly failure: string;
};

/**
 One match of a machine name on one provider.
 */
export type MachineMatch = {
  readonly provider: ProviderName;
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
export function providerLabel(provider: ProviderName,): string {
  if (provider === 'libvirt')
    return 'local (libvirt)';
  if (provider === 'beam')
    return 'Beam (beam)';
  return 'Google Cloud (gcloud)';
}

//endregion Names and labels
