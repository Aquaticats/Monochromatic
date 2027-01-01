/**
 Create arguments each cloud offer of the virtual provider passes to its
 provider.

 @module
 */

import type { AwsOffer, } from '../aws/sizes-candidates.ts';
import type { BeamTier, } from '../beam/config.ts';
import type { GcloudPricedOffer, } from '../gcloud/create-offers.ts';
import type { CloudRunPricedOffer, } from '../gcloud-run/offers.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';

//region Beam virtual machine

/**
 Builds Beam's create arguments for one virtual-machine tier offer.

 @param args - base virtual create request

 @param tier - Beam capacity tier this offer asks for

 @returns Beam create arguments pinned to that tier and a zero quota wait

 @example
 ```ts
 const args = beamOfferArgs({ args: { name: 'dev-01' }, tier: 'spot' });
 ```
 */
export function beamOfferArgs({
  args,
  tier,
}: {
  readonly args: VirtualCreateRequest;
  readonly tier: 'performance' | 'shared' | 'spot';
},): VirtualCreateRequest {
  return {
    cpuTier: tier,
    ...((args.endWithProcess === undefined) ? {} : { endWithProcess: args.endWithProcess, }),
    name: args.name,
    quotaWaitSeconds: 0,
    ...((args.image === undefined) ? {} : { image: args.image, }),
    ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
    ...((args.network === undefined) ? {} : { network: args.network, }),
    ...((args.overrideFlag === undefined) ? {} : { overrideFlag: args.overrideFlag, }),
    ...((args.rental === undefined) ? {} : { rental: args.rental, }),
    ...((args.screen === undefined) ? {} : { screen: args.screen, }),
    ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
  };
}

//endregion Beam virtual machine

//region AWS virtual machine

/**
 Builds Amazon's create arguments for one priced virtual-machine offer, pinning
 its region, type and market so the create asks for the offer that was priced.

 @param args - base virtual create request

 @param offer - AWS offer chosen from the provider listing

 @returns AWS create arguments pinned to the offer's region, type and market

 @example
 ```ts
 const args = awsOfferArgs({ args: { name: 'dev-01' }, offer });
 ```
 */
export function awsOfferArgs({
  args,
  offer,
}: {
  readonly args: VirtualCreateRequest;
  readonly offer: AwsOffer;
},): VirtualCreateRequest {
  return {
    awsMarket: offer.market,
    ...((args.endWithProcess === undefined) ? {} : { endWithProcess: args.endWithProcess, }),
    ...((args.forOneCommand === undefined) ? {} : { forOneCommand: args.forOneCommand, }),
    ...((args.diskGiB === undefined) ? {} : { diskGiB: args.diskGiB, }),
    ...((args.image === undefined) ? {} : { image: args.image, }),
    location: offer.region,
    name: args.name,
    ...((args.needs === undefined) ? {} : { needs: args.needs, }),
    ...((args.network === undefined) ? {} : { network: args.network, }),
    ...((args.overrideFlag === undefined) ? {} : { overrideFlag: args.overrideFlag, }),
    ...((args.rental === undefined) ? {} : { rental: args.rental, }),
    ...((args.screen === undefined) ? {} : { screen: args.screen, }),
    serverType: offer.name,
  };
}

//endregion AWS virtual machine

//region Beam container sandbox

/**
 Builds Beam's create arguments for one container sandbox offer.

 @param args - base virtual create request

 @param vcpus - vCPUs the sandbox is created with

 @param memoryGiB - memory the sandbox is created with, in gibibytes

 @param tier - Beam capacity tier this offer asks for

 @returns Beam container create arguments pinned to that tier

 @example
 ```ts
 const args = beamContainerOfferArgs({ args: { name: 'dev-01' }, memoryGiB: 8, tier: 'spot', vcpus: 4 });
 ```
 */
export function beamContainerOfferArgs({
  args,
  memoryGiB,
  tier,
  vcpus,
}: {
  readonly args: VirtualCreateRequest;
  readonly memoryGiB: number;
  readonly tier: BeamTier;
  readonly vcpus: number;
},): VirtualCreateRequest {
  return {
    cpuTier: tier,
    ...((args.endWithProcess === undefined) ? {} : { endWithProcess: args.endWithProcess, }),
    ...((args.forOneCommand === undefined) ? {} : { forOneCommand: args.forOneCommand, }),
    memoryGiB,
    name: args.name,
    vcpus,
    ...((args.image === undefined) ? {} : { image: args.image, }),
    ...((args.overrideFlag === undefined) ? {} : { overrideFlag: args.overrideFlag, }),
    ...((args.rental === undefined) ? {} : { rental: args.rental, }),
  };
}

//endregion Beam container sandbox

//region Google Cloud virtual machine

/**
 Builds Google Cloud's create arguments for one priced virtual-machine offer.

 @param args - base virtual create request

 @param offer - Google Cloud offer chosen from the provider listing

 @returns Google Cloud create arguments pinned to the offer's zone, type and model

 @example
 ```ts
 const args = gcloudOfferArgs({ args: { name: 'dev-01' }, offer });
 ```
 */
export function gcloudOfferArgs({
  args,
  offer,
}: {
  readonly args: VirtualCreateRequest;
  readonly offer: GcloudPricedOffer;
},): VirtualCreateRequest {
  return {
    ...((args.endWithProcess === undefined) ? {} : { endWithProcess: args.endWithProcess, }),
    ...((args.forOneCommand === undefined) ? {} : { forOneCommand: args.forOneCommand, }),
    location: offer.zone,
    name: args.name,
    ...((args.needs === undefined) ? {} : { needs: args.needs, }),
    provisioningModel: offer.model,
    ...((offer.zoneTypes === undefined) ? {} : { gcloudZoneTypes: offer.zoneTypes, }),
    ...((offer.custom) ? {
      ...((args.memoryGiB === undefined) ? {} : { memoryGiB: args.memoryGiB, }),
      ...((args.vcpus === undefined) ? {} : { vcpus: args.vcpus, }),
    } : { serverType: offer.machineType, }),
    ...((args.diskGiB === undefined) ? {} : { diskGiB: args.diskGiB, }),
    ...((args.image === undefined) ? {} : { image: args.image, }),
    ...((args.network === undefined) ? {} : { network: args.network, }),
    ...((args.overrideFlag === undefined) ? {} : { overrideFlag: args.overrideFlag, }),
    // Without a number, Google Cloud's own create waits for room with no end, and the next offer is never tried.
    quotaWaitSeconds: args.quotaWaitSeconds ?? 0,
    ...((args.rental === undefined) ? {} : { rental: args.rental, }),
    ...((args.screen === undefined) ? {} : { screen: args.screen, }),
  };
}

//endregion Google Cloud virtual machine

//region Google Cloud Run job

/**
 Builds Google Cloud Run's create arguments for one priced container offer.

 @param args - base virtual create request

 @param offer - Cloud Run offer chosen from the provider listing

 @returns Cloud Run job create arguments pinned to the region and job size

 @example
 ```ts
 const args = gcloudRunOfferArgs({ args: { name: 'dev-01' }, offer });
 ```
 */
export function gcloudRunOfferArgs({
  args,
  offer,
}: {
  readonly args: VirtualCreateRequest;
  readonly offer: CloudRunPricedOffer;
},): VirtualCreateRequest {
  return {
    ...((args.endWithProcess === undefined) ? {} : { endWithProcess: args.endWithProcess, }),
    location: offer.region,
    memoryGiB: offer.memoryGiB,
    name: args.name,
    vcpus: offer.vcpus,
    ...((args.image === undefined) ? {} : { image: args.image, }),
    ...((args.overrideFlag === undefined) ? {} : { overrideFlag: args.overrideFlag, }),
    ...((args.rental === undefined) ? {} : { rental: args.rental, }),
  };
}

//endregion Google Cloud Run job
