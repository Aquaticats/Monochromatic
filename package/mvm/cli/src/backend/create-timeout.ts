/**
 The create bound each provider's own create path uses, read from those paths so
 a record left in `creating` waits as long as the provider may still be making
 its machine.

 Each bound is imported only when its provider's record is swept, so a command
 that names one backend loads no other backend's create module.

 @module
 */

import type { RecordProviderName, } from './provider-records.ts';

/**
 Create bound of each provider that keeps run-owned records, each loader importing
 only that provider's module.
 */
const CREATE_TIME_LIMIT_MS: Readonly<Record<RecordProviderName, () => Promise<number>>> = {
  aws: async function awsCreateLimit(): Promise<number> {
    return (await import('./aws/config.ts')).AWS_CALL_DEADLINE_MS;
  },
  beam: async function beamCreateLimit(): Promise<number> {
    return (await import('./beam/create.ts')).CREATE_TIMEOUT_MS;
  },
  'beam-container': async function beamContainerCreateLimit(): Promise<number> {
    return (await import('./beam-container/sandbox-on-a-tier.ts')).ASK_TIMEOUT_MS;
  },
  gcloud: async function gcloudCreateLimit(): Promise<number> {
    return (await import('./gcloud/create-limits.ts')).GCLOUD_CREATE_TIMEOUT_MS;
  },
  'gcloud-run': async function gcloudRunCreateLimit(): Promise<number> {
    return (await import('./gcloud/create-limits.ts')).GCLOUD_CREATE_TIMEOUT_MS;
  },
  hetzner: async function hetznerCreateLimit(): Promise<number> {
    return (await import('./hetzner/api.ts')).ACTION_TIMEOUT_MS;
  },
  'hyper-v': async function hyperVCreateLimit(): Promise<number> {
    return (await import('./gcloud/create-limits.ts')).GCLOUD_CREATE_TIMEOUT_MS;
  },
  // libvirt's create has no bound of its own; keep its record for the same
  // five-minute grace the cloud creates use.
  libvirt: async function libvirtCreateLimit(): Promise<number> {
    return (await import('./gcloud/create-limits.ts')).GCLOUD_CREATE_TIMEOUT_MS;
  },
  ovh: async function ovhCreateLimit(): Promise<number> {
    return (await import('./ovh/instance-waits.ts')).RUNNING_TIMEOUT_MS;
  },
  podman: async function podmanCreateLimit(): Promise<number> {
    return (await import('./podman/create.ts')).CREATE_TIMEOUT_MS;
  },
  utm: async function utmCreateLimit(): Promise<number> {
    return (await import('./gcloud/create-limits.ts')).GCLOUD_CREATE_TIMEOUT_MS;
  },
};

/**
 Longest the provider's own create path lets a create run, in milliseconds.

 @param provider - provider that made the machine

 @returns milliseconds a record in `creating` may wait for its machine to appear

 @example
 ```ts
 const limit = await createTimeLimitMsOf('beam');
 ```
 */
export async function createTimeLimitMsOf(provider: RecordProviderName,): Promise<number> {
  return await CREATE_TIME_LIMIT_MS[provider]();
}
