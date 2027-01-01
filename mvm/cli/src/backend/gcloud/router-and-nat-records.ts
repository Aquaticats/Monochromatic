/**
 Reading Google Cloud's routers, the NATs on them and the project's router quota,
 and naming the router and NAT pair mvm keeps for one region's IAP route.

 Only the fields mvm needs are read out of a router record: its name, region,
 network and each NAT's settings. Every provider link, identifier and project id
 is ignored or masked, so none reaches a listing, an error or a log.

 @module
 */

import {
  LIST_TIMEOUT_MS,
} from './config.ts';
import {
  basenameOf,
  isRecord,
  NO_NUMBER,
  numberOf,
} from './record-fields.ts';
import { parseGcloudJson, } from './gcloud-answer-json.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';

//region Constants

/**
 Cloud Quotas service name for Compute Engine quotas.
 */
const QUOTA_SERVICE = 'compute.googleapis.com';

/**
 Cloud Quotas quota id for the project's Cloud Router limit, as
 `gcloud quotas info list --service=compute.googleapis.com` reports it.
 */
export const GCLOUD_ROUTER_QUOTA_ID = 'ROUTERS-per-project';

/**
 Network every mvm Google Cloud machine attaches to.
 */
export const GCLOUD_NETWORK_NAME = 'default';

/**
 Sentinel returned when no standing public NAT pair exists to copy settings
 from.
 */
export const NO_NETWORK_REFERENCE: unique symbol = Symbol('NO_NETWORK_REFERENCE: no standing public NAT pair exists',);

/**
 Prefix of every router and NAT mvm creates and keeps, matching the bounds the
 owner set for billed resources.
 */
const MVM_DEVICE_PREFIX = 'mvm-';

//endregion Constants

//region Names

/**
 Router name mvm keeps for one region's IAP route.

 @param region - region the router stands in

 @returns name under mvm's prefix that names the region

 @example
 ```ts
 gcloudRouterNameForRegion('us-east1'); // 'mvm-iap-router-us-east1'
 ```
 */
export function gcloudRouterNameForRegion(region: string,): string {
  return `${MVM_DEVICE_PREFIX}iap-router-${region}`;
}

/**
 NAT name mvm keeps on that router.

 @param region - region the router stands in

 @returns name under mvm's prefix that names the region

 @example
 ```ts
 gcloudNatNameForRegion('us-east1'); // 'mvm-iap-nat-us-east1'
 ```
 */
export function gcloudNatNameForRegion(region: string,): string {
  return `${MVM_DEVICE_PREFIX}iap-nat-${region}`;
}

/**
 Whether a router or NAT name is one mvm owns and may list as kept or remove.

 @param name - resource name

 @returns whether the name starts with mvm's prefix

 @example
 ```ts
 isMvmNetworkDeviceName('mvm-iap-router-us-east1'); // true
 isMvmNetworkDeviceName('foreign-router'); // false
 ```
 */
export function isMvmNetworkDeviceName(name: string,): boolean {
  return name.startsWith(MVM_DEVICE_PREFIX,);
}

//endregion Names

//region Record shapes

/**
 Settings of one NAT gateway as mvm reads them from a router record.
 */
export type GcloudNatSettings = {
  /**
   NAT type, such as `PUBLIC`.
   */
  readonly type: string;
  /**
   How external addresses are allocated, such as `AUTO_ONLY`.
   */
  readonly natIpAllocateOption: string;
  /**
   Which subnet ranges use the NAT, such as `ALL_SUBNETWORKS_ALL_IP_RANGES`.
   */
  readonly sourceSubnetworkIpRangesToNat: string;
  /**
   Network tier, such as `PREMIUM`.
   */
  readonly autoNetworkTier: string;
  /**
   Whether endpoint-independent mapping is enabled.
   */
  readonly enableEndpointIndependentMapping: boolean;
  /**
   Endpoint types, such as `ENDPOINT_TYPE_VM`.
   */
  readonly endpointTypes: readonly string[];
};

/**
 One NAT gateway on a router.
 */
export type GcloudNatRecord = {
  /**
   NAT name.
   */
  readonly name: string;
  /**
   Settings the NAT carries.
   */
  readonly settings: GcloudNatSettings;
};

/**
 One Cloud Router and the NATs it holds.
 */
export type GcloudRouterRecord = {
  /**
   Router name.
   */
  readonly name: string;
  /**
   Region the router stands in.
   */
  readonly region: string;
  /**
   Network the router stands on.
   */
  readonly network: string;
  /**
   NATs on the router, in record order.
   */
  readonly nats: readonly GcloudNatRecord[];
};

//endregion Record shapes

//region Reading records

/**
 Reads one string field, or a fallback when it is absent or not text.

 @param value - field value

 @param fallback - value returned when the field is not text

 @returns the text or the fallback
 */
function textOr({
  fallback,
  value,
}: {
  readonly fallback: string;
  readonly value: unknown;
},): string {
  return ((typeof value) === 'string') && (value !== '') ? value : fallback;
}

/**
 Reads one NAT settings record.

 @param value - parsed NAT record

 @param what - operation named in the error

 @returns the NAT settings
 */
function natSettingsOf({
  value,
  what,
}: {
  readonly value: unknown;
  readonly what: string;
},): GcloudNatSettings {
  if (!isRecord(value,))
    throw new Error(`the gcloud command for ${what} answered a NAT record that is not an object`,);
  /**
   Endpoint types as printed, keeping only text.
   */
  const endpointTypes = Array.isArray(value.endpointTypes,)
    ? value.endpointTypes
      .filter(function isText(entry: unknown,): entry is string {
        return (typeof entry) === 'string';
      },)
    : ['ENDPOINT_TYPE_VM',];
  return {
    autoNetworkTier: textOr({
      fallback: 'PREMIUM',
      value: value.autoNetworkTier,
    },),
    enableEndpointIndependentMapping: value.enableEndpointIndependentMapping === true,
    endpointTypes: (endpointTypes.length === 0) ? ['ENDPOINT_TYPE_VM',] : endpointTypes,
    natIpAllocateOption: textOr({
      fallback: 'AUTO_ONLY',
      value: value.natIpAllocateOption,
    },),
    sourceSubnetworkIpRangesToNat: textOr({
      fallback: 'ALL_SUBNETWORKS_ALL_IP_RANGES',
      value: value.sourceSubnetworkIpRangesToNat,
    },),
    type: textOr({
      fallback: 'PUBLIC',
      value: value.type,
    },),
  };
}

/**
 Reads one router record.

 @param value - parsed router record

 @param what - operation named in the error

 @returns the router record
 */
function routerOfRecord({
  value,
  what,
}: {
  readonly value: unknown;
  readonly what: string;
},): GcloudRouterRecord {
  if (!isRecord(value,))
    throw new Error(`the gcloud command for ${what} answered a router record that is not an object`,);
  if ((typeof value.name) !== 'string')
    throw new Error(`the gcloud command for ${what} answered a router record with no name`,);
  if ((typeof value.region) !== 'string')
    throw new Error(`the gcloud command for ${what} answered a router record with no region`,);
  if ((typeof value.network) !== 'string')
    throw new Error(`the gcloud command for ${what} answered a router record with no network`,);
  /**
   Region and network basenames, stripping any resource URL.
   */
  const region = basenameOf(value.region,);
  /**
   Network name the router stands on.
   */
  const network = basenameOf(value.network,);
  if (region === '')
    throw new Error(`the gcloud command for ${what} answered a router record with an empty region`,);
  if (network === '')
    throw new Error(`the gcloud command for ${what} answered a router record with an empty network`,);
  /**
   NATs the record carries.
   */
  const nats: GcloudNatRecord[] = [];
  for (const entry of Array.isArray(value.nats,) ? value.nats : []) {
    if (!isRecord(entry,))
      throw new Error(`the gcloud command for ${what} answered a NAT record that is not an object`,);
    if ((typeof entry.name) !== 'string')
      throw new Error(`the gcloud command for ${what} answered a router record whose NAT has no name`,);
    nats.push({
      name: entry.name,
      settings: natSettingsOf({
        value: entry,
        what,
      },),
    },);
  }
  return {
    name: value.name,
    nats,
    network,
    region,
  };
}

/**
 Reads every router in a routers list answer.

 @param value - parsed JSON answer

 @param what - operation named in the error

 @returns routers in listing order

 @throws Error when the answer is not an array or holds a record mvm cannot read

 @example
 ```ts
 const routers = routersFromListAnswer({ value: [], what: 'routers list' }); // []
 ```
 */
export function routersFromListAnswer({
  value,
  what,
}: {
  readonly value: unknown;
  readonly what: string;
},): readonly GcloudRouterRecord[] {
  if (!Array.isArray(value,))
    throw new Error(`the gcloud command for ${what} answered a record that is not a list`,);
  return value.map(function oneRouter(entry,) {
    return routerOfRecord({
      value: entry,
      what,
    },);
  },);
}

/**
 Every Cloud Router in the project, with its NATs.

 @param project - project the command runs in

 @param deadlineMs - milliseconds the listing may take

 @returns routers in listing order

 @throws Error when the command fails, does not answer in time, or prints
 something mvm cannot read

 @example
 ```ts
 const routers = await listGcloudRouters({ project });
 ```
 */
export async function listGcloudRouters({
  project,
  deadlineMs = LIST_TIMEOUT_MS,
}: {
  readonly project: GcloudProject;
  readonly deadlineMs?: number;
},): Promise<readonly GcloudRouterRecord[]> {
  /**
   What the routers listing answered.
   */
  const answer = await runGcloud({
    args: [
      'compute',
      'routers',
      'list',
      ...project.projectArgs,
    ],
    deadlineMs,
  },);
  return routersFromListAnswer({
    value: parseGcloudJson({
      answer,
      project: project.id,
      what: 'routers list',
    },),
    what: 'routers list',
  },);
}

/**
 Whether one router carries a public NAT on the named network.

 @param router - router to inspect

 @param network - network name the machine uses

 @returns whether a public NAT stands on that router and network

 @example
 ```ts
 routerHasPublicNatOnNetwork(router, 'default');
 ```
 */
export function routerHasPublicNatOnNetwork({
  network,
  router,
}: {
  readonly network: string;
  readonly router: GcloudRouterRecord;
},): boolean {
  if (router.network !== network)
    return false;
  return router.nats
    .some(function isPublic(nat,) {
      return nat.settings
        .type
        === 'PUBLIC';
    },);
}

/**
 Finds the first router with a public NAT on the named network, whose NAT
 settings a new pair copies.

 @param routers - routers in the project

 @param network - network name the machine uses

 @returns the reference router and NAT, or {@link NO_NETWORK_REFERENCE} when none stands

 @example
 ```ts
 const reference = networkReferenceOf({ network: 'default', routers });
 ```
 */
export function networkReferenceOf({
  network,
  routers,
}: {
  readonly network: string;
  readonly routers: readonly GcloudRouterRecord[];
},): {
  readonly nat: GcloudNatRecord;
  readonly router: GcloudRouterRecord;
} | typeof NO_NETWORK_REFERENCE {
  for (const router of routers) {
    if (router.network !== network)
      continue;
    for (const nat of router.nats) {
      if (nat.settings
        .type
        === 'PUBLIC')
        return {
          nat,
          router,
        };
    }
  }
  return NO_NETWORK_REFERENCE;
}

/**
 Reads the project's router quota limit from `gcloud quotas info describe`.

 @param project - project the command runs in

 @param deadlineMs - milliseconds the describe may take

 @returns the reported router limit

 @throws Error when the command fails, answers no JSON, or prints no readable limit

 @example
 ```ts
 const limit = await readGcloudRouterQuotaLimit({ project });
 ```
 */
export async function readGcloudRouterQuotaLimit({
  project,
  deadlineMs = LIST_TIMEOUT_MS,
}: {
  readonly project: GcloudProject;
  readonly deadlineMs?: number;
},): Promise<number> {
  /**
   What `gcloud quotas info describe` answered.
   */
  const answer = await runGcloud({
    args: [
      'quotas',
      'info',
      'describe',
      GCLOUD_ROUTER_QUOTA_ID,
      `--service=${QUOTA_SERVICE}`,
      `--project=${project.id}`,
    ],
    deadlineMs,
  },);
  /**
   Parsed quota record.
   */
  const value = parseGcloudJson({
    answer,
    project: project.id,
    what: `quotas info describe ${GCLOUD_ROUTER_QUOTA_ID}`,
  },);
  if (!isRecord(value,))
    throw new Error(`the gcloud command for quotas info describe ${GCLOUD_ROUTER_QUOTA_ID} answered a record that is not an object`,);
  /**
   Limits the quota record states, one per dimension info.
   */
  const limits: number[] = [];
  for (const info of Array.isArray(value.dimensionsInfos,) ? value.dimensionsInfos : []) {
    if (!isRecord(info,))
      continue;
    /**
     Details record that carries the limit value.
     */
    const details = isRecord(info.details,) ? info.details : undefined;
    /**
     Limit value as printed.
     */
    const limit = (details === undefined) ? undefined : numberOf(details.value,);
    if ((limit === undefined) || (limit === NO_NUMBER))
      continue;
    limits.push(limit,);
  }
  /**
   First readable router limit.
   */
  const [limit] = limits;
  if (limit === undefined) {
    throw new Error(
      `the gcloud command for quotas info describe ${GCLOUD_ROUTER_QUOTA_ID} printed no readable router quota limit`,
    );
  }
  return limit;
}

//endregion Reading records
