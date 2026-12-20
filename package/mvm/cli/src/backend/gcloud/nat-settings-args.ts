/**
 Translating a standing Cloud NAT's settings into the `gcloud compute routers
 nats create` flags that recreate them in another region.
 */

import type { GcloudNatSettings, } from './router-and-nat-records.ts';

//region Arguments

/**
 The flags that recreate one NAT's settings from a standing pair.

 @param settings - settings of the standing NAT

 @returns arguments after the NAT name, router and region

 @throws Error when a setting is one this copy cannot express as gcloud flags

 @example
 ```ts
 natSettingsArgs({
   autoNetworkTier: 'PREMIUM',
   enableEndpointIndependentMapping: false,
   endpointTypes: ['ENDPOINT_TYPE_VM'],
   natIpAllocateOption: 'AUTO_ONLY',
   sourceSubnetworkIpRangesToNat: 'ALL_SUBNETWORKS_ALL_IP_RANGES',
   type: 'PUBLIC',
 });
 ```
 */
export function natSettingsArgs(settings: GcloudNatSettings,): readonly string[] {
  if (settings.natIpAllocateOption !== 'AUTO_ONLY') {
    throw new Error(
      `the standing Cloud NAT allocates addresses with ${settings.natIpAllocateOption}, which mvm does not copy into a new region's NAT; ask the owner for the standing NAT to use AUTO_ONLY`,
    );
  }
  /**
   Subnetwork-range flag matching the standing NAT.
   */
  const rangeFlag = (settings.sourceSubnetworkIpRangesToNat === 'ALL_SUBNETWORKS_ALL_IP_RANGES')
    ? '--nat-all-subnet-ip-ranges'
    : ((settings.sourceSubnetworkIpRangesToNat === 'ALL_SUBNETWORKS_ALL_PRIMARY_IP_RANGES')
      ? '--nat-primary-subnet-ip-ranges'
      : undefined);
  if (rangeFlag === undefined) {
    throw new Error(
      `the standing Cloud NAT serves ${settings.sourceSubnetworkIpRangesToNat}, which mvm does not copy into a new region's NAT; ask the owner for the standing NAT to serve all subnet IP ranges`,
    );
  }
  return [
    `--type=${settings.type}`,
    '--auto-allocate-nat-external-ips',
    rangeFlag,
    `--auto-network-tier=${settings.autoNetworkTier}`,
    ...(settings.enableEndpointIndependentMapping ? ['--enable-endpoint-independent-mapping',] : []),
    `--endpoint-types=${
      settings.endpointTypes
        .join(',',)
    }`,
  ];
}

//endregion Arguments
