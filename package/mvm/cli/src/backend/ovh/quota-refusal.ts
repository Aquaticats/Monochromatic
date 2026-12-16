/**
 Whether a create the provider refused was refused for its quota.

 A create asks a region's quota before it sends anything (`./room.ts`), but
 another run of this project, or anything else holding the project, can take the
 room in between. The provider's refusal then names its quota rather than a fault
 of this build, and the create may carry on in the next region with nothing left
 behind in the region that said no.

 Nothing here claims what OVHcloud really words that refusal as. The failure
 envelope is the one its own client reads (`github.com/ovh/python-ovh`,
 `ovh/client.py` lines 513-543 of the clone read on 2026-11-29: a decoded body
 with `message` and `errorCode`, mapped to typed errors by status and code), and
 that client maps no quota code among the five 403 codes it knows, so this reads
 the provider's own words. `cloud.quota.InstanceUsageQuotas`, the model behind
 `GET /cloud/project/{serviceName}/quota`, is where the three numbers a refusal
 can exceed are named. A refusal worded in terms this build does not recognise is
 reported as the failure it is, never retried silently.

 @module
 */

import { OvhApiError, } from './api.ts';

//region Constants

/**
 The word a provider's refusal carries when the quota is what it refuses, in the
 lower case this compares in: `QUOTA_EXCEEDED`, `quota exceeded` and
 `Quota exceeded for instances` all carry it.
 */
const QUOTA_WORD = 'quota';

/**
 Lowest status a client error carries, in OVHcloud's own client, which maps 400 to
 its parameters error and 403 to its forbidden ones.
 */
const CLIENT_ERROR_MIN = 400;

/**
 Highest status a client error carries.
 */
const CLIENT_ERROR_MAX = 499;

//endregion Constants

//region Reading

/**
 Whether an answer is the provider stating its quota rather than a fault.

 @param error - what the create threw
 
 @returns whether the provider refused for quota, so another region may be tried
 
 @example
 ```ts
 quotaRefusal({ error }); // true for an OvhApiError naming QUOTA_EXCEEDED
 ```
 */
export function quotaRefusal({
  error,
}: {
  readonly error: unknown;
},): boolean {
  if (!(error instanceof OvhApiError)) {
    return false;
  }
  if ((error.status < CLIENT_ERROR_MIN) || (error.status > CLIENT_ERROR_MAX)) {
    return false;
  }
  return error.message
    .toLowerCase()
    .includes(QUOTA_WORD,)
    || error.errorCode
      .toLowerCase()
      .includes(QUOTA_WORD,);
}

//endregion Reading
