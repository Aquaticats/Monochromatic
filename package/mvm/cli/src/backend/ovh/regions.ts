/**
 Which regions an operation may use, and in what order.

 The default list is the project's own: every region the API reports whose status
 is `UP` and whose `services` hold an `instance` service that is `UP`, whatever
 its country, in the order {@link orderRegions} gives. No region name is written
 into this source: the country and the continent come from the API's own fields.
 The service matters because a project also lists regions that offer storage
 only, under names that differ from an instance region's by a digit, and
 OVHcloud answers 404 to a flavor list for one of those.

 The owner's words of 2026-11-29 open every region to this backend
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "`mvm` on OVHcloud may make its machines in any region"), so the country no
 longer selects anything and a project whose own region fills up falls through to
 another.

 An explicit `--location`, then a comma series in `MVM_OVH_REGIONS`, replaces the
 default list, in that order, as the Hetzner backend's location reading does.

 @module
 */

import {
  getRegion,
  listRegionNames,
} from './api-resources.ts';
import {
  ENDPOINT_CONTINENTS,
  ENDPOINT_ENV,
  envRegions,
  parseRegions,
  REGION_INSTANCE_SERVICE,
  REGION_STATUS_UP,
  resolveEndpointRoot,
  SERVICE_STATUS_UP,
} from './config.ts';
import type { OvhRegion, } from './types.ts';

//region Selection

/**
 Whether a region can create an instance: its `services` hold one named
 `instance` whose status is `UP`. A region that offers storage only lists no
 such service, and OVHcloud answers 404 to a flavor list for it.

 @param region - region record from `GET /cloud/project/{serviceName}/region/{regionName}`

 @returns `true` when a create may be attempted in the region

 @example
 ```ts
 offersInstances(region); // false for a region that offers storage only
 ```
 */
function offersInstances(region: OvhRegion,): boolean {
  return region
    .services
    .some(function isInstanceServiceUp(service,) {
      return (service.name === REGION_INSTANCE_SERVICE)
        && (service.status === SERVICE_STATUS_UP);
    },);
}

/**
 Puts the regions nearest the account's API host first, then the rest, each group
 in name order.

 The API host says where the account is served and not where a machine runs
 (`OVH_ENDPOINT`, read by {@link resolveEndpointRoot}), and a machine on the same
 continent as that host answers this machine's SSH commands and file transfers in
 fewer seconds than one across an ocean: the round measured on 2026-11-29 puts a
 create until SSH answers at a ratio of
 `<report>` in Europe against Canada, and a file's push and pull at
 `<report>`. Within a continent the measured difference is not resolved, so name
 order there keeps the fallback fixed and readable rather than invented.

 A host this build knows no continent for puts every region in one group, so the
 default list is name order and nothing else.

 @param details - region records from `GET /cloud/project/{serviceName}/region/{regionName}`

 @param endpointRoot - the API root the project is read through, as the environment names it

 @returns the default regions, nearest continent first

 @example
 ```ts
 orderRegions({ details, endpointRoot: 'https://ca.api.ovh.com' });
 ```
 */
export function orderRegions({
  details,
  endpointRoot,
}: {
  readonly details: readonly OvhRegion[];
  readonly endpointRoot: string;
},): readonly string[] {
  /**
   Continents the account's own host sits on, empty when this build knows none.
   */
  const preferred = ENDPOINT_CONTINENTS[endpointRoot] ?? [];
  return details
    .toSorted(function nearestThenName(
      left,
      right,
    ) {
      /**
       Whether the left region stands on the account's own continent.
       */
      const leftNear = preferred.includes(left.continentCode,);
      /**
       Whether the right region stands on the account's own continent.
       */
      const rightNear = preferred.includes(right.continentCode,);
      if (leftNear !== rightNear) {
        return leftNear ? (-1) : 1;
      }
      return left.name.localeCompare(right.name,);
    },)
    .map(function regionName(region,) {
      return region.name;
    },);
}

/**
 Keeps the regions a create may use by default: those the API reports as up and
 offering an instance service that is up, nearest the account's host first.

 @param details - region records from `GET /cloud/project/{serviceName}/region/{regionName}`

 @param endpointRoot - the API root the project is read through

 @returns selected region names, nearest continent first and then by name

 @example
 ```ts
 selectDefaultRegions({ details, endpointRoot: 'https://ca.api.ovh.com' });
 // ['bhs5', 'de1', 'gra11']
 ```
 */
export function selectDefaultRegions({
  details,
  endpointRoot,
}: {
  readonly details: readonly OvhRegion[];
  readonly endpointRoot: string;
},): readonly string[] {
  return orderRegions({
    details: details.filter(function isUsable(region,) {
      return (region.status === REGION_STATUS_UP) && offersInstances(region,);
    },),
    endpointRoot,
  },);
}

//endregion Selection

//region Reading

/**
 Reads every region of the project and keeps the default ones.
 
 @returns the project's up regions that offer instances, nearest continent first
 
 @throws Error when the project offers no such region
 
 @example
 ```ts
 const regions = await listDefaultRegions();
 ```
 */
export async function listDefaultRegions(): Promise<readonly string[]> {
  /**
   Region names the project holds.
   */
  const names = await listRegionNames();
  /**
   Detail of every region, read together because they do not depend on each other.
   */
  const details = await Promise.all(names.map(function readOne(name,) {
    return getRegion({ regionName: name, },);
  },),);
  /**
   API root this project is read through, which decides which continent is nearest.
   */
  const endpointRoot = resolveEndpointRoot(process.env[ENDPOINT_ENV],);
  /**
   Default list built from the fields that decide it, never from a name.
   */
  const selected = selectDefaultRegions({
    details,
    endpointRoot,
  },);
  if (selected.length === 0) {
    throw new Error(
      `the project holds no region whose status is ${REGION_STATUS_UP} and which offers an "${REGION_INSTANCE_SERVICE}" service that is ${SERVICE_STATUS_UP}; set --location or MVM_OVH_REGIONS to name regions yourself`,
    );
  }
  return selected;
}

/**
 Resolves the ordered region fallback list from an explicit override, the
 environment, or the project's own regions.
 
 @param override - per-invocation comma-separated regions, or `undefined`
 
 @returns ordered region fallback list (never empty)
 
 @throws Error when the default list is empty
 
 @example
 ```ts
 await resolveRegions('bhs5,gra9'); // ['bhs5', 'gra9']
 await resolveRegions(undefined);   // the project's own regions
 ```
 */
export function resolveRegions(override?: string,): Promise<readonly string[]> {
  /**
   Regions from the explicit per-invocation override, when any.
   */
  const fromOverride = parseRegions(override,);
  if (fromOverride.length > 0) {
    return Promise.resolve(fromOverride,);
  }
  /**
   Regions from the environment, when the override was empty.
   */
  const fromEnv = envRegions();
  if (fromEnv.length > 0) {
    return Promise.resolve(fromEnv,);
  }
  return listDefaultRegions();
}

//endregion Reading
