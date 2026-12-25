/**
 The create bound each provider's own create path uses, read from those paths so
 a record left in `creating` waits as long as the provider may still be making
 its machine.

 @module
 */

import { CREATE_TIMEOUT_MS as BEAM_CREATE_TIMEOUT_MS, } from './beam/create.ts';
import { ASK_TIMEOUT_MS as BEAM_CONTAINER_CREATE_TIMEOUT_MS, } from './beam-container/sandbox-on-a-tier.ts';
import { GCLOUD_CREATE_TIMEOUT_MS, } from './gcloud/create-limits.ts';
import { ACTION_TIMEOUT_MS as HETZNER_CREATE_TIMEOUT_MS, } from './hetzner/api.ts';
import { RUNNING_TIMEOUT_MS as OVH_CREATE_TIMEOUT_MS, } from './ovh/instance-waits.ts';
import { CREATE_TIMEOUT_MS as PODMAN_CREATE_TIMEOUT_MS, } from './podman/create.ts';
import type { RecordProviderName, } from './provider-records.ts';

/**
 Longest the provider's own create path lets a create run, in milliseconds.

 @param provider - provider that made the machine

 @returns milliseconds a record in `creating` may wait for its machine to appear

 @example
 ```ts
 const limit = createTimeLimitMsOf('beam');
 ```
 */
export function createTimeLimitMsOf(provider: RecordProviderName,): number {
  switch (provider) {
    case 'beam':
      return BEAM_CREATE_TIMEOUT_MS;
    case 'beam-container':
      return BEAM_CONTAINER_CREATE_TIMEOUT_MS;
    case 'gcloud':
    case 'gcloud-run':
      return GCLOUD_CREATE_TIMEOUT_MS;
    case 'hetzner':
      return HETZNER_CREATE_TIMEOUT_MS;
    case 'ovh':
      return OVH_CREATE_TIMEOUT_MS;
    case 'podman':
      return PODMAN_CREATE_TIMEOUT_MS;
    case 'libvirt':
      // libvirt's create has no bound of its own; keep its record for the same
      // five-minute grace the cloud creates use.
      return GCLOUD_CREATE_TIMEOUT_MS;
  }
}
