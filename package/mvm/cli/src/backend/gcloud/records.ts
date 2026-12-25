/**
 Reading the `gcloud` command's JSON answers without carrying a project id,
 address or provider link anywhere else.

 Only the fields mvm needs are read out of a record: an instance's name, zone,
 status, machine type and labels, and, only to connect to it, its
 instance number and external address; a machine type's name, vCPUs, memory and
 zone; a zone's name, region and status; a disk's name, zone, status, type and
 labels. Every other field `gcloud` prints, such as a self link or a service
 account, is ignored; the instance number and the address go to the SSH client
 alone, behind a function no printing of the record follows.

 @module
 */

import { MEBIBYTES_PER_GIBIBYTE, } from '../../config.ts';
import { maskGcloudText, } from './masking.ts';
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
 An answer that did not arrive whole: the command was ended before it finished,
 or its JSON stops in the middle. Asking again may bring the whole of it, which
 asking again about a refusal would not.
 */
export class GcloudAnswerNotWholeError extends Error {
  /**
   Name a log prints beside the words.
   */
  override readonly name = 'GcloudAnswerNotWholeError';
}

/**
 Whether text that did not parse begins as a JSON list or object does, so that it
 was cut or damaged rather than never JSON.

 @param stdout - what the command printed on standard output

 @returns whether it begins with a bracket or a brace
 */
function beginsAsJson(stdout: string,): boolean {
  /**
   The output without leading space.
   */
  const text = stdout.trimStart();
  return text.startsWith('[',) || text.startsWith('{',);
}

/**
 Parses the JSON the command printed, or throws the command's own error with
 the project id masked.

 @param answer - what one run of the command answered

 @param project - project id to mask in the error words, or empty text

 @param what - operation named in the error, such as `instances list`

 @returns the parsed JSON value

 @throws {@link GcloudAnswerNotWholeError} when the deadline or a signal ended the
 command, or its JSON stops in the middle

 @throws Error when the answer's status is nonzero or its standard output is not
 JSON, naming the operation and the command's masked words, a long output cut to
 its ends

 @example
 ```ts
 const records = parseGcloudJson({ answer, project, what: 'instances list' });
 ```
 */
export function parseGcloudJson({
  answer,
  project,
  what,
}: {
  readonly answer: GcloudAnswer;
  readonly project?: string;
  readonly what: string;
},): unknown {
  /**
   The command's words from both streams as the end of a message, masked, or
   nothing when it wrote none. Only a refusal reads them: masking a listing of
   megabytes that then parses would be work for nothing.

   @param lead - what stands between the message and the words
   */
  function quoted(lead: string,): string {
    /**
     The words as a message quotes them.
     */
    const said = maskGcloudText({
      ...(project === undefined ? {} : { project, }),
      text: `${answer.stderr}${answer.stdout}`.trim(),
    },);
    return (said === '') ? '' : `${lead}${said}`;
  }
  if (answer.timedOut) {
    throw new GcloudAnswerNotWholeError(
      `the gcloud command for ${what} did not finish before its deadline and was ended${quoted('; it said: ',)}`,
    );
  }
  if (answer.signalName !== undefined) {
    throw new GcloudAnswerNotWholeError(
      `the gcloud command for ${what} was ended by ${answer.signalName} before it finished${quoted('; it said: ',)}`,
    );
  }
  if ((answer.status !== undefined) && (answer.status !== 0)) {
    throw new Error(
      `the gcloud command for ${what} exited ${String(answer.status,)}${quoted(': ',)}`,
    );
  }
  try {
    return JSON.parse(answer.stdout,);
  }
  catch (error) {
    if (beginsAsJson(answer.stdout,)) {
      throw new GcloudAnswerNotWholeError(
        `the gcloud command for ${what} printed JSON that is cut off or damaged${quoted('; it said: ',)}`,
        { cause: error, },
      );
    }
    throw new Error(
      `the gcloud command for ${what} printed no JSON${quoted('; it said: ',)}`,
      { cause: error, },
    );
  }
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
  return {
    labels: labelsOf(value.labels,),
    name,
    region: regionOfZone(zoneName,),
    status: ((typeof status) === 'string') ? status : '',
    type: ((typeof type) === 'string') ? type : '',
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
