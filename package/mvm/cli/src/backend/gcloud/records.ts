/**
 Reading the `gcloud` command's JSON answers without carrying a project id,
 address or provider link anywhere else.

 Only the fields mvm needs are read out of a record: an instance's name, zone,
 status, machine type and labels, and, only to connect to it, its
 instance number and external address; a machine type's name, vCPUs, memory,
 zone and built-in accelerator types; a zone's name, region and status; a disk's
 name, zone, status, type and labels. Every other field `gcloud` prints, such as a self link or a service
 account, is ignored; the instance number and the address go to the SSH client
 alone, behind a function no printing of the record follows.

 @module
 */

import { MEBIBYTES_PER_GIBIBYTE, } from '../../config.ts';
import { parseGcloudJson, } from './gcloud-answer-json.ts';
import {
  attachedDiskNamesOf,
  basenameOf,
  isRecord,
  labelsOf,
  NO_NUMBER,
  numberOf,
  regionOfZone,
  zoneNameOf,
} from './record-fields.ts';
import type { GcloudAnswer, } from './runner.ts';
import type {
  GcloudConnectionFacts,
  GcloudDisk,
  GcloudMachine,
  GcloudMachineType,
  GcloudZone,
} from './types.ts';

//region JSON parsing

/**
 The accelerator types a machine type record says are built into it, in the
 order listed.

 @param accelerators - `accelerators` of the record

 @returns accelerator type names, empty when none are built in
 */
function builtInAcceleratorTypesOf(accelerators: unknown,): readonly string[] {
  if (!Array.isArray(accelerators,))
    return [];
  /**
   Types collected from the built-in accelerator records.
   */
  const types: string[] = [];
  for (const accelerator of accelerators) {
    if (!isRecord(accelerator,))
      continue;
    /**
     Accelerator type the machine carries built in.
     */
    const type = accelerator.guestAcceleratorType;
    if (((typeof type) === 'string') && (!types.includes(type,)))
      types.push(type,);
  }
  return types;
}

/**
 The accelerator types an instance record names, in the order listed.

 @param accelerators - `guestAccelerators` of the record

 @returns accelerator type names, empty when none are attached
 */
function acceleratorTypesOf(accelerators: unknown,): readonly string[] {
  if (!Array.isArray(accelerators,))
    return [];
  /**
   Types collected from the attached accelerator records.
   */
  const types: string[] = [];
  for (const accelerator of accelerators) {
    if (!isRecord(accelerator,))
      continue;
    /**
     Accelerator type as printed on the record, possibly a resource URL.
     */
    const type = accelerator.acceleratorType;
    if ((typeof type) !== 'string')
      continue;
    /**
     Type name without the resource URL around it.
     */
    const name = basenameOf(type,);
    if ((name !== '') && (!types.includes(name,)))
      types.push(name,);
  }
  return types;
}

/**
 The external address an instance record names, or empty text.

 @param interfaces - `networkInterfaces` of the record

 @returns `natIP` of the first access configuration of the first interface
 */
function externalAddressOf(interfaces: unknown,): string {
  /**
   First interface of the record.
   */
  const first: unknown = Array.isArray(interfaces,) ? interfaces[0] : undefined;
  if ((!isRecord(first,)) || (!Array.isArray(first.accessConfigs,)))
    return '';
  /**
   First access configuration of that interface.
   */
  const access: unknown = first.accessConfigs[0];
  return (isRecord(access,) && ((typeof access.natIP) === 'string')) ? access.natIP : '';
}

/**
 Reads one Compute Engine instance record into the machine facts mvm uses.

 @param value - one record parsed from the command's JSON

 @param what - operation named in the error

 @returns the machine description

 @throws Error when the value is not a record with a name and a zone

 @example
 ```ts
 const machine = machineOfRecord({ value: record, what: 'instances list' });
 ```
 */
export function machineOfRecord({
  value,
  what,
}: {
  readonly value: unknown;
  readonly what: string;
},): GcloudMachine {
  if (!isRecord(value,)) {
    throw new Error(`the gcloud command for ${what} answered a record that is not an object`,);
  }
  /**
   Machine name, state, zone and machine type as Compute Engine printed them.
   */
  const {
    name,
    status,
    zone,
    machineType,
  } = value;
  if ((typeof name) !== 'string') {
    throw new Error(`the gcloud command for ${what} answered a record with no name`,);
  }
  if ((typeof zone) !== 'string') {
    throw new Error(`the gcloud command for ${what} answered a record with no zone`,);
  }
  /**
   Zone name without any URL around it.
   */
  const zoneName = zoneNameOf(zone,);
  if (zoneName === '') {
    throw new Error(`the gcloud command for ${what} answered a record with an empty zone`,);
  }
  /**
   Resource status Compute Engine prints, when the record carries one.
   */
  const resourceStatus = isRecord(value.resourceStatus,) ? value.resourceStatus : undefined;
  /**
   Scheduling inside the resource status record, when one stands there.
   */
  const resourceScheduling = isRecord(resourceStatus?.scheduling,) ? resourceStatus.scheduling : undefined;
  /**
   Time Compute Engine says it will delete the machine, printed under
   `resourceStatus.scheduling.terminationTimestamp`.
   */
  const terminationTimestamp = resourceScheduling?.terminationTimestamp;
  /**
   Instance number, which `gcloud` prints as a text of digits.
   */
  const { id, } = value;
  /**
   External address of the first network interface, when it has one.
   */
  const externalAddress = externalAddressOf(value.networkInterfaces,);
  /**
   What a connection needs.
   */
  const facts = {
    externalAddress,
    instanceId: ((typeof id) === 'string') ? id : '',
  };
  return {
    connectionFacts: function connectionFacts(): GcloudConnectionFacts {
      return facts;
    },
    acceleratorTypes: acceleratorTypesOf(value.guestAccelerators,),
    attachedDiskNames: attachedDiskNamesOf(value.disks,),
    fullName: name,
    labels: labelsOf(value.labels,),
    machineType: ((typeof machineType) === 'string') ? basenameOf(machineType,) : '',
    region: regionOfZone(zoneName,),
    status: ((typeof status) === 'string') ? status.toLowerCase() : '',
    ...(((typeof terminationTimestamp) === 'string') && (terminationTimestamp !== '')
      ? { terminatesAt: terminationTimestamp, }
      : {}),
    zone: zoneName,
  };
}

/**
 Reads one Compute Engine machine-type record into the size facts mvm uses.

 @param value - one record parsed from the command's JSON

 @param what - operation named in the error

 @returns the machine type description

 @throws Error when the value is not a record with a name, zone, vCPU count and
 memory size

 @example
 ```ts
 const type = machineTypeOfRecord({ value: record, what: 'machine-types list' });
 ```
 */
export function machineTypeOfRecord({
  value,
  what,
}: {
  readonly value: unknown;
  readonly what: string;
},): GcloudMachineType {
  if (!isRecord(value,)) {
    throw new Error(`the gcloud command for ${what} answered a record that is not an object`,);
  }
  /**
   Machine type name, zone and architecture as printed; size fields may be numbers or strings.
   */
  const {
    name,
    zone,
    architecture,
  } = value;
  /**
   Virtual CPUs and memory in mebibytes, as Compute Engine states them.
   */
  const vcpus = numberOf(value.guestCpus,);
  /**
   Memory the type has, in mebibytes.
   */
  const memoryMb = numberOf(value.memoryMb,);
  if ((typeof name) !== 'string') {
    throw new Error(`the gcloud command for ${what} answered a record with no name`,);
  }
  if ((typeof zone) !== 'string') {
    throw new Error(`the gcloud command for ${what} answered a record with no zone`,);
  }
  if (vcpus === NO_NUMBER) {
    throw new Error(`the gcloud command for ${what} answered a record for ${name} with no guestCpus`,);
  }
  if (memoryMb === NO_NUMBER) {
    throw new Error(`the gcloud command for ${what} answered a record for ${name} with no memoryMb`,);
  }
  /**
   Zone name without any URL around it.
   */
  const zoneName = zoneNameOf(zone,);
  if (zoneName === '') {
    throw new Error(`the gcloud command for ${what} answered a record with an empty zone`,);
  }
  return {
    accelerators: builtInAcceleratorTypesOf(value.accelerators,),
    ...((typeof architecture) === 'string' ? { architecture, } : {}),
    memoryGiB: memoryMb / MEBIBYTES_PER_GIBIBYTE,
    name,
    region: regionOfZone(zoneName,),
    vcpus,
    zone: zoneName,
  };
}

/**
 Reads one Compute Engine zone record into the zone facts mvm uses.

 @param value - one record parsed from the command's JSON

 @param what - operation named in the error

 @returns the zone description

 @throws Error when the value is not a record with a name and a region

 @example
 ```ts
 const zone = zoneOfRecord({ value: record, what: 'zones list' });
 ```
 */
export function zoneOfRecord({
  value,
  what,
}: {
  readonly value: unknown;
  readonly what: string;
},): GcloudZone {
  if (!isRecord(value,)) {
    throw new Error(`the gcloud command for ${what} answered a record that is not an object`,);
  }
  /**
   Zone name, region and status as printed.
   */
  const {
    name,
    region,
    status,
  } = value;
  if ((typeof name) !== 'string') {
    throw new Error(`the gcloud command for ${what} answered a record with no name`,);
  }
  if ((typeof region) !== 'string') {
    throw new Error(`the gcloud command for ${what} answered a record with no region`,);
  }
  return {
    name,
    region: basenameOf(region,),
    status: ((typeof status) === 'string') ? status : '',
  };
}

/**
 Reads one RFC 3339 timestamp field from a record as milliseconds since the Unix
 epoch, or undefined when the field is absent or not a readable timestamp.

 @param value - field value as parsed from the command's JSON

 @returns milliseconds since the Unix epoch, or undefined

 @example
 ```ts
 timestampMsOf('2026-12-25T00:04:41.000-08:00'); // 1798176281000
 ```
 */
function timestampMsOf(value: unknown,): { readonly ms?: number } {
  if ((typeof value) !== 'string')
    return {};
  /**
   Parsed milliseconds for the text, or NaN when unreadable.
   */
  const parsed = Date.parse(value,);
  return Number.isFinite(parsed,) ? { ms: parsed, } : {};
}

/**
 Reads one Compute Engine disk record into the disk facts mvm uses.

 @param value - one record parsed from the command's JSON

 @param what - operation named in the error

 @returns the disk description

 @throws Error when the value is not a record with a name and a zone

 @example
 ```ts
 const disk = diskOfRecord({ value: record, what: 'disks list' });
 ```
 */
export function diskOfRecord({
  value,
  what,
}: {
  readonly value: unknown;
  readonly what: string;
},): GcloudDisk {
  if (!isRecord(value,)) {
    throw new Error(`the gcloud command for ${what} answered a record that is not an object`,);
  }
  /**
   Disk name, zone, status and type as printed.
   */
  const {
    name,
    status,
    zone,
    type,
    users,
  } = value;
  if ((typeof name) !== 'string') {
    throw new Error(`the gcloud command for ${what} answered a record with no name`,);
  }
  if ((typeof zone) !== 'string') {
    throw new Error(`the gcloud command for ${what} answered a record with no zone`,);
  }
  /**
   Zone name without any URL around it.
   */
  const zoneName = zoneNameOf(zone,);
  if (zoneName === '') {
    throw new Error(`the gcloud command for ${what} answered a record with an empty zone`,);
  }
  /**
   Time the disk was created, when its record carried a readable timestamp.
   */
  const { ms: createdAtMs, } = timestampMsOf(value.creationTimestamp,);
  /**
   Time the disk was last detached, when its record carried a readable timestamp.
   */
  const { ms: lastDetachedAtMs, } = timestampMsOf(value.lastDetachTimestamp,);
  /**
   Disk size the record states, or no number sentinel.
   */
  const sizeGb = numberOf(value.sizeGb,);
  return {
    ...((createdAtMs === undefined) ? {} : { createdAtMs, }),
    labels: labelsOf(value.labels,),
    ...((lastDetachedAtMs === undefined) ? {} : { lastDetachedAtMs, }),
    ...((sizeGb === NO_NUMBER) ? {} : { sizeGb, }),
    name,
    region: regionOfZone(zoneName,),
    status: ((typeof status) === 'string') ? status : '',
    type: ((typeof type) === 'string') ? basenameOf(type,) : '',
    usedBy: Array.isArray(users,)
      ? users.flatMap(function machineNameOf(user: unknown,) {
        return ((typeof user) === 'string') ? [basenameOf(user,),] : [];
      },)
      : [],
    zone: zoneName,
  };
}

/**
 Reads the machine-type records a `machine-types list` answer carries.

 @param answer - what the `gcloud compute machine-types list --format=json` run answered

 @param project - project id to mask in an error, or omitted

 @returns every machine type, in the order gcloud listed them

 @throws Error when the answer is not a JSON array or a record in it lacks the
 fields mvm reads

 @example
 ```ts
 const types = machineTypesFromListAnswer({ answer, project });
 ```
 */
export function machineTypesFromListAnswer({
  answer,
  project,
}: {
  readonly answer: GcloudAnswer;
  readonly project?: string;
},): readonly GcloudMachineType[] {
  /**
   Parsed JSON value of the listing.
   */
  const parsed = parseGcloudJson({
    answer,
    ...(project === undefined ? {} : { project, }),
    what: 'machine-types list',
  },);
  if (!Array.isArray(parsed,)) {
    throw new Error('the gcloud command for machine-types list answered JSON that is not a list',);
  }
  return parsed.map(function oneType(value,) {
    return machineTypeOfRecord({
      value,
      what: 'machine-types list',
    },);
  },);
}

/**
 Reads the zone records a `zones list` answer carries.

 @param answer - what the `gcloud compute zones list --format=json` run answered

 @param project - project id to mask in an error, or omitted

 @returns every zone, in the order gcloud listed them

 @throws Error when the answer is not a JSON array or a record in it lacks the
 fields mvm reads

 @example
 ```ts
 const zones = zonesFromListAnswer({ answer, project });
 ```
 */
export function zonesFromListAnswer({
  answer,
  project,
}: {
  readonly answer: GcloudAnswer;
  readonly project?: string;
},): readonly GcloudZone[] {
  /**
   Parsed JSON value of the listing.
   */
  const parsed = parseGcloudJson({
    answer,
    ...(project === undefined ? {} : { project, }),
    what: 'zones list',
  },);
  if (!Array.isArray(parsed,)) {
    throw new Error('the gcloud command for zones list answered JSON that is not a list',);
  }
  return parsed.map(function oneZone(value,) {
    return zoneOfRecord({
      value,
      what: 'zones list',
    },);
  },);
}

/**
 Reads the disk records a `disks list` answer carries.

 @param answer - what the `gcloud compute disks list --format=json` run answered

 @param project - project id to mask in an error, or omitted

 @returns every disk, in the order gcloud listed them

 @throws Error when the answer is not a JSON array or a record in it lacks the
 fields mvm reads

 @example
 ```ts
 const disks = disksFromListAnswer({ answer, project });
 ```
 */
export function disksFromListAnswer({
  answer,
  project,
}: {
  readonly answer: GcloudAnswer;
  readonly project?: string;
},): readonly GcloudDisk[] {
  /**
   Parsed JSON value of the listing.
   */
  const parsed = parseGcloudJson({
    answer,
    ...(project === undefined ? {} : { project, }),
    what: 'disks list',
  },);
  if (!Array.isArray(parsed,)) {
    throw new Error('the gcloud command for disks list answered JSON that is not a list',);
  }
  return parsed.map(function oneDisk(value,) {
    return diskOfRecord({
      value,
      what: 'disks list',
    },);
  },);
}

//endregion JSON parsing
