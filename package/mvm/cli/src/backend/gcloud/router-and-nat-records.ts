/**
 Reading Google Cloud's routers and the names of the NATs on them, for
 removing the Cloud Router and Cloud NAT pairs earlier versions left.

 Only the fields removing a pair needs are read out of a router record: its
 name, region and each NAT's name. Every provider link, identifier and project
 id is ignored or masked, so none reaches an error or a log.

 @module
 */

import { LIST_TIMEOUT_MS, } from './config.ts';
import {
  basenameOf,
  isRecord,
} from './record-fields.ts';
import { parseGcloudJson, } from './gcloud-answer-json.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';

//region Constants

/**
 Prefix of every router and NAT mvm creates and keeps.
 */
const MVM_DEVICE_PREFIX = 'mvm-';

//endregion Constants

//region Names

/**
 Whether a router or NAT name is one mvm owns and may remove.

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
 One NAT gateway on a router.
 */
export type GcloudNatRecord = {
  /**
   NAT name.
   */
  readonly name: string;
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
   NATs on the router, in record order.
   */
  readonly nats: readonly GcloudNatRecord[];
};

//endregion Record shapes

//region Reading records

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
  /**
   Region basename, stripping any resource URL.
   */
  const region = basenameOf(value.region,);
  if (region === '')
    throw new Error(`the gcloud command for ${what} answered a router record with an empty region`,);
  /**
   NATs the record carries.
   */
  const nats: GcloudNatRecord[] = [];
  for (const entry of Array.isArray(value.nats,) ? value.nats : []) {
    if (!isRecord(entry,))
      throw new Error(`the gcloud command for ${what} answered a NAT record that is not an object`,);
    if ((typeof entry.name) !== 'string')
      throw new Error(`the gcloud command for ${what} answered a router record whose NAT has no name`,);
    nats.push({ name: entry.name, },);
  }
  return {
    name: value.name,
    nats,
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

//endregion Reading records
