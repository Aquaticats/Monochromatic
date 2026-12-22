/**
 Reading raw OVHcloud listing rows without letting one unreadable row discard its
 neighbours.

 The listing endpoint answers a JSON array of unknown rows. Every row this
 backend acts on is checked here first: a row must carry the name, status,
 identifier, region and flavor identifier the listing commands read. An
 unreadable row is counted so display callers can carry verified rows through
 {@link IncompleteListingError}, while lookup, cleanup and destructive callers
 refuse the partial inventory.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { IncompleteListingError, } from '../../incomplete-listing.ts';
import type { VmInfo, } from '../../list.ts';
import type {
  OvhInstance,
  OvhInstanceState,
} from './types.ts';

//region Row shapes

/**
 Every status OVHcloud's schema gives an instance, copied from
 {@link OvhInstanceState}.
 */
const INSTANCE_STATUSES: readonly OvhInstanceState[] = [
  'ACTIVE',
  'BUILD',
  'BUILDING',
  'DELETED',
  'DELETING',
  'ERROR',
  'HARD_REBOOT',
  'MIGRATING',
  'PASSWORD',
  'PAUSED',
  'REBOOT',
  'REBUILD',
  'RESCUE',
  'RESCUED',
  'RESCUING',
  'RESIZE',
  'RESIZED',
  'RESUMING',
  'REVERT_RESIZE',
  'SHELVED',
  'SHELVED_OFFLOADED',
  'SHELVING',
  'SHUTOFF',
  'SNAPSHOTTING',
  'SOFT_DELETED',
  'STOPPED',
  'SUSPENDED',
  'UNKNOWN',
  'UNRESCUING',
  'UNSHELVING',
  'VERIFY_RESIZE',
];

/**
 Known status values as a lookup set.
 */
const KNOWN_INSTANCE_STATUSES: ReadonlySet<string> = new Set(INSTANCE_STATUSES,);

//endregion Row shapes

//region Reading one row

/**
 Whether a decoded value is an object this backend may read fields from.
 
 @param value - decoded JSON value
 
 @returns whether it is a non-null, non-array object
 
 @example
 ```ts
 isRowObject({ name: 'mvm-dev' }); // true
 isRowObject(null); // false
 ```
 */
function isRowObject(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Whether a row carries a name and a status an ownership decision can trust.
 
 @param value - decoded row
 
 @returns whether the row has a non-empty name and a schema status
 
 @example
 ```ts
 isReadableInstanceNameAndStatus({ name: 'mvm-dev', status: 'ACTIVE' }); // true
 ```
 */
export function isReadableInstanceNameAndStatus(value: unknown,): value is {
  readonly name: string;
  readonly status: OvhInstanceState;
} {
  if (!isRowObject(value,)) {
    return false;
  }
  if ((typeof value.name) !== 'string') {
    return false;
  }
  if (value.name === '') {
    return false;
  }
  return ((typeof value.status) === 'string')
    && KNOWN_INSTANCE_STATUSES.has(value.status,);
}

/**
 Whether a decoded row carries every field the listing commands read.
 
 @param value - decoded row
 
 @returns whether the row can be listed, matched and deleted safely
 
 @example
 ```ts
 isReadableInstanceRow({ id: 'i-1', name: 'mvm-dev', region: 'bhs5', status: 'ACTIVE', flavorId: 'd2-2' }); // true
 ```
 */
export function isReadableInstanceRow(value: unknown,): value is OvhInstance {
  if (!isRowObject(value,)) {
    return false;
  }
  if ((typeof value.id) !== 'string') {
    return false;
  }
  if (value.id === '') {
    return false;
  }
  if ((typeof value.region) !== 'string') {
    return false;
  }
  if (value.region === '') {
    return false;
  }
  if ((typeof value.flavorId) !== 'string') {
    return false;
  }
  return isReadableInstanceNameAndStatus(value,);
}

/**
 Splits raw listing rows into readable instances and a count of unreadable rows.
 
 @param instances - raw rows as the API answered them
 
 @returns readable rows in their original order and how many rows were dropped
 
 @example
 ```ts
 partitionInstanceRows({ instances: [null, { id: 'i-1', name: 'mvm-dev', region: 'bhs5', status: 'ACTIVE', flavorId: 'd2-2' }] });
 ```
 */
export function partitionInstanceRows({
  instances,
}: {
  readonly instances: readonly unknown[];
},): {
  readonly readable: readonly OvhInstance[];
  readonly unreadableCount: number;
} {
  /**
   Rows verified in listing order.
   */
  const readable = instances.filter(isReadableInstanceRow,);
  return {
    readable,
    unreadableCount: instances.length - readable.length,
  };
}

//endregion Reading one row

//region Incomplete listing shapes

/**
 Describes what could not be read without naming a machine, identifier, region,
 provider message or credential.
 
 @param unreadableRowCount - raw rows that were not readable instances
 
 @param failedFlavorRegionCount - regions whose flavor list read failed
 
 @returns a safe noun phrase for IncompleteListingError
 
 @example
 ```ts
 unavailableDescription({ failedFlavorRegionCount: 1, unreadableRowCount: 0 });
 ```
 */
export function unavailableDescription({
  failedFlavorRegionCount,
  unreadableRowCount,
}: {
  readonly failedFlavorRegionCount: number;
  readonly unreadableRowCount: number;
},): string {
  /**
   Missing pieces of this listing, in fixed order.
   */
  const parts: string[] = [];
  if (unreadableRowCount > 0) {
    parts.push('the unreadable machine rows',);
  }
  if (failedFlavorRegionCount > 0) {
    parts.push('the flavor sizes for one or more regions',);
  }
  if (parts.length === 0) {
    throw new Error('an incomplete listing must name what could not be read',);
  }
  return parts.join(' and ',);
}

/**
 Builds the incomplete listing error with verified display rows and a safe
 summary.
 
 @param machines - verified rows for display only
 
 @param unreadableRowCount - raw rows that were not readable instances
 
 @param failedFlavorRegionCount - regions whose flavor list read failed
 
 @returns the error to throw from a listing read
 
 @example
 ```ts
 incompleteInstanceListingError({ failedFlavorRegionCount: 0, machines: [], unreadableRowCount: 1 });
 ```
 */
export function incompleteInstanceListingError({
  failedFlavorRegionCount,
  machines,
  unreadableRowCount,
}: {
  readonly failedFlavorRegionCount: number;
  readonly machines: readonly VmInfo[];
  readonly unreadableRowCount: number;
},): IncompleteListingError {
  return new IncompleteListingError({
    machines,
    unavailable: unavailableDescription({
      failedFlavorRegionCount,
      unreadableRowCount,
    },),
  },);
}

/**
 Builds the display row for one verified mvm-owned instance, without its size.
 
 @param instance - verified owned instance
 
 @returns display row carrying identity, region and lower-cased state
 
 @example
 ```ts
 baseVmInfo({ instance });
 ```
 */
export function baseVmInfo({
  instance,
}: {
  readonly instance: OvhInstance;
},): VmInfo {
  /**
   Machine name with mvm's prefix removed when the caller passed an owned row.
   */
  const name = instance.name
    .startsWith(VM_PREFIX,)
    ? instance.name
      .slice(VM_PREFIX.length,)
    : instance.name;
  return {
    identifier: instance.id,
    name,
    region: instance.region,
    state: instance.status
      .toLowerCase(),
  };
}

//endregion Incomplete listing shapes
