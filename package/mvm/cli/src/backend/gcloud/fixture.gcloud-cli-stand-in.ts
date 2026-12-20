/**
 Stand-in for the `gcloud` command, for the Google Cloud backend's unit tests.

 It is a stand-in written by hand from the record field names the installed
 `gcloud` 596.0.1 client declares in
 `/opt/google-cloud-cli/lib/googlecloudsdk/generated_clients/apis/compute/v1/compute_v1_messages.py`
 (`Instance`, `MachineType`, `Zone` and `Disk`) and from the probe's own
 `--format=json` selector in
 `package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`, not a capture of
 a provider answer: no claim about what Google Cloud really answers rests on
 these shapes. It reaches no provider; every machine, disk, machine type and
 zone lives in the state directory named by `MVM_FAKE_GCLOUD_DIR`.

 @module
 */

import {
  appendFile,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

//region State

/**
 Directory holding this stand-in's state.
 */
const stateDirectory = process.env
  .MVM_FAKE_GCLOUD_DIR
  ?? '';

/**
 File holding the stand-in's world.
 */
const worldPath = join(
  stateDirectory,
  'world.json',
);

/**
 Every argument vector the stand-in was invoked with, one JSON object each.
 */
const callsPath = join(
  stateDirectory,
  'calls.jsonl',
);

/**
 The project id the stand-in answers when a case writes none.
 */
const DEFAULT_PROJECT = 'stand-in-project';

/**
 Base URL the schema's self links stand under.
 */
const API_BASE = 'https://www.googleapis.com/compute/v1/projects';

/**
 One machine record as the stand-in's world holds it.
 */
type StandInInstance = {
  readonly name: string;
  readonly zone: string;
  readonly status?: string;
  readonly machineType?: string;
  readonly labels?: Readonly<Record<string, string>>;
  readonly disks?: readonly string[];
};

/**
 One disk record as the stand-in's world holds it.
 */
type StandInDisk = {
  readonly name: string;
  readonly zone: string;
  readonly status?: string;
  readonly type?: string;
  readonly labels?: Readonly<Record<string, string>>;
};

/**
 One machine type record as the stand-in's world holds it.
 */
type StandInMachineType = {
  readonly name: string;
  readonly zone: string;
  readonly guestCpus: number;
  readonly memoryMb: number;
  readonly architecture?: string;
};

/**
 One zone record as the stand-in's world holds it.
 */
type StandInZone = {
  readonly name: string;
  readonly region: string;
  readonly status?: string;
};

/**
 One scenario the stand-in answers from.
 */
type StandInWorld = {
  readonly project?: string;
  readonly instances?: readonly StandInInstance[];
  readonly disks?: readonly StandInDisk[];
  readonly machineTypes?: readonly StandInMachineType[];
  readonly zones?: readonly StandInZone[];
  readonly configGetProjectFails?: boolean;
  readonly configGetProjectUnset?: boolean;
  readonly zonesFails?: string;
  readonly listFails?: string;
  readonly disksFails?: string;
  readonly machineTypesFails?: string;
  readonly deleteFails?: string;
  readonly deleteLeaves?: boolean;
  readonly deleteLeavesDisk?: boolean;
  readonly disksDeleteFails?: string;
  readonly diskCreateFails?: string;
  readonly diskUpdateFails?: string;
  readonly attachedDiskNames?: readonly string[];
  readonly snapshotDeleteFails?: string;
  readonly snapshotFails?: string;
  readonly snapshots?: readonly { readonly name: string }[];
  readonly spotCapacityZones?: readonly string[];
  readonly standardCapacityZones?: readonly string[];
  readonly createQuotaRefusals?: number;
  readonly createFails?: string;
  readonly createLeavesInstanceOnFailure?: boolean;
  readonly createUnreadable?: boolean;
  readonly createErrorState?: boolean;
  readonly quotaDescribeFails?: string;
  readonly quotaInfo?: Readonly<Record<string, unknown>>;
  readonly imageName?: string;
  readonly imageDescribeFails?: string;
  readonly sshStdout?: string;
  readonly sshStderr?: string;
  readonly sshExitCode?: number;
  readonly sshFails?: string;
  readonly sshDelayMs?: number;
  readonly sshTransientFailures?: number;
  readonly scpFails?: string;
  readonly pullContents?: string;
};

//endregion State

//region Reads and writes

/**
 Whether a parsed value is a plain record.

 @param value - parsed JSON value

 @returns whether the value is an object and not an array
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  return !Array.isArray(value,);
}

/**
 Reads the world the case wrote, or an empty one.

 @returns the world
 */
async function readWorld(): Promise<StandInWorld> {
  try {
    /**
     Parsed value of the world file, before its shape is checked.
     */
    const parsed: unknown = JSON.parse(await readFile(
      worldPath,
      'utf8',
    ),);
    if (!isRecord(parsed,))
      throw new Error('the stand-in world file holds no object',);
    return parsed as StandInWorld;
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return {};
    throw error;
  }
}

/**
 Writes the world back.

 @param world - the world to write
 */
async function writeWorld(world: StandInWorld,): Promise<void> {
  await writeFile(
    worldPath,
    JSON.stringify(world,),
  );
}

/**
 Appends one invocation's argument vector to the call log.

 @param args - argument vector, executable excluded
 */
async function record(args: readonly string[],): Promise<void> {
  await appendFile(
    callsPath,
    `${JSON.stringify({
      args,
    },)}\n`,
  );
}

/**
 Writes a JSON value to standard output.

 @param value - value the command answers
 */
function answerJson(value: unknown,): void {
  process.stdout
    .write(JSON.stringify(value,),);
}

/**
 Reports a failure the way `gcloud` prints an error line.

 @param message - error words after the command name
 */
function fail(message: string,): void {
  process.stderr
    .write(`ERROR: (gcloud.stand-in) ${message}\n`,);
  process.exitCode = 1;
}

//endregion Reads and writes

//region Commands

/**
 Builds the project a command runs in: the `--project` word when given, else
 the stand-in world's own.

 @param argv - this invocation's words

 @param world - the scenario's world

 @returns the project id
 */
function projectOf({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): string {
  /**
   Word after `--project=` when one was given.
   */
  const word = argv.find(function isProject(arg,) {
    return arg.startsWith('--project=',);
  },);
  return ((word === undefined) ? undefined : word.slice('--project='.length,))
    ?? world.project
    ?? DEFAULT_PROJECT;
}

/**
 Reads the zone names a listing command was asked for, when it carries
 `--zones=`.

 @param argv - this invocation's words

 @returns the requested zones, or no zones when the command named none
 */
function requestedZones(argv: readonly string[],): readonly string[] {
  /**
   The `--zones=` word, when present.
   */
  const word = argv.find(function isZones(arg,) {
    return arg.startsWith('--zones=',);
  },);
  if (word === undefined)
    return [];
  return word.slice('--zones='.length,)
    .split(',',)
    .filter(function nonEmpty(zone,) {
      return zone !== '';
    },);
}

/**
 Answers `gcloud config get-value project`.

 @param world - the scenario's world
 */
function configGetProject(world: StandInWorld,): void {
  if (world.configGetProjectFails === true) {
    fail('could not read the project from the configuration',);
    return;
  }
  if (world.configGetProjectUnset === true) {
    process.stdout
      .write('(unset)\n',);
    return;
  }
  process.stdout
    .write(`${world.project ?? DEFAULT_PROJECT}\n`,);
}

/**
 Answers `gcloud compute zones list`.

 @param project - project the command runs in

 @param world - the scenario's world
 */
function listZones({
  project,
  world,
}: {
  readonly project: string;
  readonly world: StandInWorld;
},): void {
  if (world.zonesFails !== undefined) {
    fail(world.zonesFails,);
    return;
  }
  answerJson((world.zones ?? []).map(function oneZone(
    zone,
    index,
  ) {
    return {
      id: String(1_000_000_000_000_000_000n + BigInt(index),),
      kind: 'compute#zone',
      name: zone.name,
      region: `${API_BASE}/${project}/regions/${zone.region}`,
      selfLink: `${API_BASE}/${project}/zones/${zone.name}`,
      status: zone.status ?? 'UP',
    };
  },),);
}

/**
 Answers `gcloud compute instances list`.

 @param project - project the command runs in

 @param world - the scenario's world

 @param zones - zones requested, empty for every zone
 */
function listInstances({
  project,
  world,
  zones,
}: {
  readonly project: string;
  readonly world: StandInWorld;
  readonly zones: readonly string[];
},): void {
  if (world.listFails !== undefined) {
    fail(world.listFails,);
    return;
  }
  answerJson((world.instances ?? [])
    .filter(function inZones(instance,) {
      return (zones.length === 0) || zones.includes(instance.zone,);
    },)
    .map(function oneInstance(instance,) {
      return {
        disks: (instance.disks ?? [])
          .map(function oneAttachedDisk(diskName: string,) {
            return {
              autoDelete: false,
              deviceName: diskName,
              source: `${API_BASE}/${project}/zones/${instance.zone}/disks/${diskName}`,
            };
          },),
        id: '1234567890123456789',
        labels: instance.labels ?? { mvm: 'true', },
        machineType: `${API_BASE}/${project}/zones/${instance.zone}/machineTypes/${instance.machineType ?? 'n4-highcpu-4'}`,
        name: instance.name,
        networkInterfaces: [
          {
            accessConfigs: [
              { natIP: '203.0.113.7', },
            ],
          },
        ],
        selfLink: `${API_BASE}/${project}/zones/${instance.zone}/instances/${instance.name}`,
        status: instance.status ?? 'RUNNING',
        zone: `${API_BASE}/${project}/zones/${instance.zone}`,
      };
    },),);
}

/**
 Answers `gcloud compute disks list`.

 @param project - project the command runs in

 @param world - the scenario's world

 @param zones - zones requested, empty for every zone
 */
function listDisks({
  project,
  world,
  zones,
}: {
  readonly project: string;
  readonly world: StandInWorld;
  readonly zones: readonly string[];
},): void {
  if (world.disksFails !== undefined) {
    fail(world.disksFails,);
    return;
  }
  answerJson((world.disks ?? [])
    .filter(function inZones(disk,) {
      return (zones.length === 0) || zones.includes(disk.zone,);
    },)
    .map(function oneDisk(disk,) {
      return {
        labels: disk.labels ?? { mvm: 'true', },
        name: disk.name,
        selfLink: `${API_BASE}/${project}/zones/${disk.zone}/disks/${disk.name}`,
        status: disk.status ?? 'READY',
        type: disk.type ?? 'hyperdisk-balanced',
        zone: `${API_BASE}/${project}/zones/${disk.zone}`,
      };
    },),);
}

/**
 Answers `gcloud compute machine-types list`.

 @param project - project the command runs in

 @param world - the scenario's world

 @param zones - zones requested, empty for every zone
 */
function listMachineTypes({
  project,
  world,
  zones,
}: {
  readonly project: string;
  readonly world: StandInWorld;
  readonly zones: readonly string[];
},): void {
  if (world.machineTypesFails !== undefined) {
    fail(world.machineTypesFails,);
    return;
  }
  answerJson((world.machineTypes ?? [])
    .filter(function inZones(type,) {
      return (zones.length === 0) || zones.includes(type.zone,);
    },)
    .map(function oneType(type,) {
      return {
        ...((type.architecture === undefined) ? {} : { architecture: type.architecture, }),
        guestCpus: type.guestCpus,
        kind: 'compute#machineType',
        memoryMb: type.memoryMb,
        name: type.name,
        selfLink: `${API_BASE}/${project}/zones/${type.zone}/machineTypes/${type.name}`,
        zone: type.zone,
      };
    },),);
}

/**
 Answers `gcloud compute instances delete <name> --zone=<zone>`.

 @param argv - this invocation's words

 @param world - the scenario's world
 */
async function deleteInstance({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  /**
   Where `delete` stands among the words.
   */
  const at = argv.indexOf('delete',);
  /**
   Machine name after `delete`.
   */
  const name = argv[at + 1] ?? '';
  /**
   Zone named after `--zone=`.
   */
  const zoneWord = argv.find(function isZone(arg,) {
    return arg.startsWith('--zone=',);
  },);
  /**
   Zone the delete names, or empty text when none was named.
   */
  const zone = (zoneWord === undefined) ? '' : zoneWord.slice('--zone='.length,);
  if (world.deleteFails !== undefined) {
    fail(`(gcloud.compute.instances.delete) Could not fetch resource: - ${world.deleteFails}`,);
    return;
  }
  /**
   The instance the world holds under that name and zone.
   */
  const target = (world.instances ?? []).find(function sameInstance(instance,) {
    return (instance.name === name) && ((zone === '') || (instance.zone === zone));
  },);
  if (target === undefined) {
    fail(`The resource was not found: ${name} in ${zone}`,);
    return;
  }
  if (world.deleteLeaves === true) {
    answerJson({
      kind: 'compute#operation',
      status: 'DONE',
    },);
    return;
  }
  await writeWorld({
    ...world,
    ...((world.deleteLeavesDisk === true)
      ? {}
      : {
        disks: (world.disks ?? []).filter(function keepsDisk(disk,) {
          return !((disk.name === name) && (disk.zone === target.zone));
        },),
      }),
    instances: (world.instances ?? []).filter(function keepsOther(instance,) {
      return !((instance.name === name) && (instance.zone === target.zone));
    },),
  },);
  answerJson({
    kind: 'compute#operation',
    status: 'DONE',
  },);
}

//endregion Commands

//region Main

//region Create, clone, quota, image and remote commands

/**
 Reads a `--name=value` word's value.

 @param argv - words of this invocation

 @param name - flag name without the leading dashes

 @returns the value, or empty text when absent
 */
function flagValue({
  argv,
  name,
}: {
  readonly argv: readonly string[];
  readonly name: string;
},): string {
  /**
   Word starting with the flag and an equals sign.
   */
  const marker = `--${name}=`;
  /**
   Matching word, when present.
   */
  const word = argv.find(function isFlag(arg,) {
    return arg.startsWith(marker,);
  },);
  return (word === undefined) ? '' : word.slice(marker.length,);
}

/**
 Parses a `--labels=a=b,c=d` word into a label record.

 @param argv - words of this invocation

 @returns the labels as a record
 */
function labelsFromArgs(argv: readonly string[],): Record<string, string> {
  /**
   Label list text as passed.
   */
  const raw = flagValue({
    argv,
    name: 'labels',
  },);
  /**
   Labels collected so far.
   */
  const labels: Record<string, string> = {};
  for (const pair of raw.split(',',)) {
    if (pair === '')
      continue;
    /**
     Where the equals sign separates key and value.
     */
    const at = pair.indexOf('=',);
    if (at === (-1))
      continue;
    labels[pair.slice(
      0,
      at,
    )] = pair.slice(at + 1,);
  }
  return labels;
}

/**
 Answers `gcloud compute instances create`.

 @param argv - words of this invocation

 @param project - project this invocation runs in

 @param world - the scenario's world
 */
async function createInstance({
  argv,
  project,
  world,
}: {
  readonly argv: readonly string[];
  readonly project: string;
  readonly world: StandInWorld;
},): Promise<void> {
  /**
   Where `create` stands among the words.
   */
  const at = argv.indexOf('create',);
  /**
   Machine name after `create`.
   */
  const name = argv[at + 1] ?? '';
  /**
   Zone named after `--zone=`.
   */
  const zone = flagValue({
    argv,
    name: 'zone',
  },);
  /**
   Provisioning model named after `--provisioning-model=`.
   */
  const model = flagValue({
    argv,
    name: 'provisioning-model',
  },) || 'STANDARD';
  /**
   Machine type named outright or built from custom flags.
   */
  const namedType = flagValue({
    argv,
    name: 'machine-type',
  },);
  /**
   Custom type dimensions from the custom flags.
   */
  const customVmType = flagValue({
    argv,
    name: 'custom-vm-type',
  },);
  /**
   Machine type the world records for this instance.
   */
  const machineType = (namedType !== '')
    ? namedType
    : (customVmType !== '')
      ? `${customVmType}-custom-${flagValue({
        argv,
        name: 'custom-cpu',
      })}-${flagValue({
        argv,
        name: 'custom-memory',
      })}`
      : 'n4-highcpu-4';
  /**
   Labels the instance and disk carry.
   */
  const labels = labelsFromArgs(argv,);
  /**
   Disk type named after `--boot-disk-type=`.
   */
  const diskType = flagValue({
    argv,
    name: 'boot-disk-type',
  },) || 'hyperdisk-balanced';
  /**
   Instance record the world adds on success or when a failure leaves one.
   */
  const newInstance: {
    disks: string[];
    machineType: string;
    name: string;
    status: string;
    zone: string;
    labels?: Record<string, string>;
  } = {
    disks: [],
    machineType,
    name,
    status: (world.createErrorState === true) ? 'ERROR' : 'RUNNING',
    zone,
    ...((Object.keys(labels,)
      .length
      === 0) ? {} : { labels, }),
  };
  /**
   The `--disk=` word, when this create attaches an existing disk.
   */
  const diskWord = argv.find(function isDisk(arg,) {
    return arg.startsWith('--disk=',);
  },);
  /**
   Name of the attached disk, when one was named.
   */
  const attachedDiskName = (diskWord === undefined)
    ? ''
    : (diskWord.slice('--disk='.length,)
      .split(',',)
      .find(function isName(part,) {
        return part.startsWith('name=',);
      },)
      ?.slice('name='.length,)
      ?? '');
  /**
   Disk record the world adds alongside the instance.
   */
  const newDisk = {
    name,
    labels: (Object.keys(labels,)
      .length
      === 0) ? { mvm: 'true', } : labels,
    type: diskType,
    zone,
  };
  /**
   An instance of that name in the same zone already standing.
   */
  const existing = (world.instances ?? []).find(function sameInstance(instance,) {
    return (instance.name === name) && (instance.zone === zone);
  },);
  if (existing !== undefined) {
    fail(`(gcloud.compute.instances.create) Could not fetch resource: - The resource 'projects/${project}/zones/${zone}/instances/${name}' already exists`,);
    return;
  }
  if ((world.createQuotaRefusals ?? 0) > 0) {
    await writeWorld({
      ...world,
      createQuotaRefusals: (world.createQuotaRefusals ?? 0) - 1,
    },);
    fail("(gcloud.compute.instances.create) Could not fetch resource: - Quota 'CPUS_ALL_REGIONS' exceeded. Limit: 32.0",);
    return;
  }
  if (
    ((model === 'SPOT') && (world.spotCapacityZones ?? []).includes(zone,))
      || ((model === 'STANDARD') && (world.standardCapacityZones ?? []).includes(zone,))
  ) {
    fail('(gcloud.compute.instances.create) Could not fetch resource: - code: ZONE_RESOURCE_POOL_EXHAUSTED',);
    return;
  }
  newInstance.disks = [(attachedDiskName === '') ? name : attachedDiskName,];
  if ((attachedDiskName !== '')
    && ((world.attachedDiskNames ?? []).includes(attachedDiskName,))) {
    fail(`(gcloud.compute.instances.create) Could not fetch resource: - The disk resource ${attachedDiskName} is already attached to another instance`,);
    return;
  }
  if (world.createFails !== undefined) {
    if (world.createLeavesInstanceOnFailure === true) {
      await writeWorld({
        ...world,
        disks: [
          ...(world.disks ?? []),
          newDisk,
        ],
        instances: [
          ...(world.instances ?? []),
          newInstance,
        ],
      },);
    }
    fail(`(gcloud.compute.instances.create) Could not fetch resource: - ${world.createFails}`,);
    return;
  }
  if (world.createUnreadable === true) {
    await writeWorld({
      ...world,
      disks: [
        ...(world.disks ?? []),
        newDisk,
      ],
      instances: [
        ...(world.instances ?? []),
        newInstance,
      ],
    },);
    process.stdout
      .write('not json at all\n',);
    return;
  }
  await writeWorld({
    ...world,
    disks: (attachedDiskName === '')
      ? [
        ...(world.disks ?? []),
        newDisk,
      ]
      : (world.disks ?? []),
    instances: [
      ...(world.instances ?? []),
      newInstance,
    ],
  },);
  answerJson({
    id: '1234567890123456789',
    labels: newInstance.labels ?? { mvm: 'true', },
    machineType: `${API_BASE}/${project}/zones/${zone}/machineTypes/${machineType}`,
    name,
    networkInterfaces: [{ accessConfigs: [{ natIP: '203.0.113.7', },], },],
    selfLink: `${API_BASE}/${project}/zones/${zone}/instances/${name}`,
    status: newInstance.status,
    zone: `${API_BASE}/${project}/zones/${zone}`,
  },);
}

/**
 Answers `gcloud compute disks create`.

 @param argv - words of this invocation

 @param world - the scenario's world
 */
async function createDisk({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  /**
   Where `create` stands among the words.
   */
  const at = argv.indexOf('create',);
  /**
   Disk name after `create`.
   */
  const name = argv[at + 1] ?? '';
  /**
   Zone named after `--zone=`.
   */
  const zone = flagValue({
    argv,
    name: 'zone',
  },);
  if (world.diskCreateFails !== undefined) {
    fail(`(gcloud.compute.disks.create) Could not fetch resource: - ${world.diskCreateFails}`,);
    return;
  }
  if ((world.disks ?? []).some(function same(disk,) {
    return (disk.name === name) && (disk.zone === zone);
  },)) {
    fail(`(gcloud.compute.disks.create) Could not fetch resource: - The resource 'projects/stand-in/zones/${zone}/disks/${name}' already exists`,);
    return;
  }
  await writeWorld({
    ...world,
    disks: [
      ...(world.disks ?? []),
      {
        labels: labelsFromArgs(argv,),
        name,
        type: flagValue({
          argv,
          name: 'type',
        },) || 'hyperdisk-balanced',
        zone,
      },
    ],
  },);
  answerJson({
    kind: 'compute#operation',
    status: 'DONE',
  },);
}

/**
 Answers `gcloud compute disks update`.

 @param argv - words of this invocation

 @param world - the scenario's world
 */
async function updateDisk({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  /**
   Where `update` stands among the words.
   */
  const at = argv.indexOf('update',);
  /**
   Disk name after `update`.
   */
  const name = argv[at + 1] ?? '';
  /**
   Zone named after `--zone=`.
   */
  const zone = flagValue({
    argv,
    name: 'zone',
  },);
  if (world.diskUpdateFails !== undefined) {
    fail(`(gcloud.compute.disks.update) Could not fetch resource: - ${world.diskUpdateFails}`,);
    return;
  }
  /**
   The `--update-labels=` word, when this update labels a disk.
   */
  const labelsWord = argv.find(function isLabels(arg,) {
    return arg.startsWith('--update-labels=',);
  },);
  /**
   Parsed labels to add to this disk.
   */
  const extra: Record<string, string> = {};
  for (const pair of (labelsWord ?? '')
    .slice('--update-labels='.length,)
    .split(',',)) {
    if (pair === '')
      continue;
    /**
     Where the equals sign separates this label's key from its value.
     */
    const atEquals = pair.indexOf('=',);
    if (atEquals === (-1))
      continue;
    extra[pair.slice(
      0,
      atEquals,
    )] = pair.slice(atEquals + 1,);
  }
  /**
   The disk this update names, when the world holds it.
   */
  const target = (world.disks ?? []).find(function same(disk,) {
    return (disk.name === name) && ((zone === '') || (disk.zone === zone));
  },);
  if (target === undefined) {
    fail(`The resource was not found: ${name} in ${zone}`,);
    return;
  }
  await writeWorld({
    ...world,
    disks: (world.disks ?? []).map(function withLabels(disk,) {
      return ((disk.name === name) && ((zone === '') || (disk.zone === zone)))
        ? {
          ...disk,
          labels: {
            ...disk.labels,
            ...extra,
          },
        }
        : disk;
    },),
  },);
  answerJson({
    kind: 'compute#operation',
    status: 'DONE',
  },);
}

/**
 Answers `gcloud compute disks delete`.

 @param argv - words of this invocation

 @param world - the scenario's world
 */
async function deleteDisk({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  /**
   Where `delete` stands among the words.
   */
  const at = argv.indexOf('delete',);
  /**
   Disk name after `delete`.
   */
  const name = argv[at + 1] ?? '';
  /**
   Zone named after `--zone=`.
   */
  const zone = flagValue({
    argv,
    name: 'zone',
  },);
  if (world.disksDeleteFails !== undefined) {
    fail(`(gcloud.compute.disks.delete) Could not fetch resource: - ${world.disksDeleteFails}`,);
    return;
  }
  await writeWorld({
    ...world,
    disks: (world.disks ?? []).filter(function keepsOther(disk,) {
      return !((disk.name === name) && ((zone === '') || (disk.zone === zone)));
    },),
  },);
  answerJson({
    kind: 'compute#operation',
    status: 'DONE',
  },);
}

/**
 Answers `gcloud compute snapshots create` and `delete`.

 @param argv - words of this invocation

 @param world - the scenario's world
 */
async function snapshotCommand({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  /**
   `create` or `delete`.
   */
  const action = argv[2] ?? '';
  /**
   Snapshot name after the action.
   */
  const name = argv[3] ?? '';
  if (action === 'create') {
    if (world.snapshotFails !== undefined) {
      fail(`(gcloud.compute.snapshots.create) Could not fetch resource: - ${world.snapshotFails}`,);
      return;
    }
    await writeWorld({
      ...world,
      snapshots: [
        ...(world.snapshots ?? []),
        { name, },
      ],
    },);
    answerJson({
      name,
      status: 'READY',
    },);
    return;
  }
  if (action === 'delete') {
    if (world.snapshotDeleteFails !== undefined) {
      fail(`(gcloud.compute.snapshots.delete) Could not fetch resource: - ${world.snapshotDeleteFails}`,);
      return;
    }
    await writeWorld({
      ...world,
      snapshots: (world.snapshots ?? []).filter(function keepsOther(snapshot,) {
        return snapshot.name !== name;
      },),
    },);
    answerJson({
      kind: 'compute#operation',
      status: 'DONE',
    },);
    return;
  }
  fail(`the stand-in does not answer snapshots ${action}`,);
}

/**
 Answers `gcloud quotas info describe`.

 @param world - the scenario's world
 */
function quotaDescribe(world: StandInWorld,): void {
  if (world.quotaDescribeFails !== undefined) {
    fail(`(gcloud.quotas.info.describe) ${world.quotaDescribeFails}`,);
    return;
  }
  answerJson(world.quotaInfo ?? {
    dimensionsInfos: [
      {
        details: { value: 32, },
        dimensions: { global: '', },
      },
    ],
    metricUnit: '1',
    quotaDisplayName: 'CPUs (all regions)',
    quotaId: 'CPUS-ALL-REGIONS-per-project',
  },);
}

/**
 Answers `gcloud compute images describe-from-family`.

 @param world - the scenario's world
 */
function imageDescribe(world: StandInWorld,): void {
  if (world.imageDescribeFails !== undefined) {
    fail(`(gcloud.compute.images.describe-from-family) ${world.imageDescribeFails}`,);
    return;
  }
  answerJson({
    name: world.imageName ?? 'ubuntu-2404-noble-amd64-v20261217',
    status: 'READY',
  },);
}

/**
 Answers `gcloud compute ssh` by printing the scenario's configured output.

 @param world - the scenario's world
 */
async function computeSsh({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  if ((world.sshDelayMs ?? 0) > 0)
    await delay(world.sshDelayMs,);
  if ((world.sshTransientFailures ?? 0) > 0) {
    await writeWorld({
      ...world,
      sshTransientFailures: (world.sshTransientFailures ?? 0) - 1,
    },);
    process.stderr
      .write("ERROR: [0] Error during local connection to [stdin]: Error while connecting [4047: 'Failed to lookup instance'].\nERROR: (gcloud.compute.ssh) [/usr/bin/ssh] exited with return code [255].\n",);
    process.exitCode = 255;
    return;
  }
  if (world.sshFails !== undefined) {
    process.stderr
      .write(`${world.sshFails}\n`,);
    process.exitCode = 1;
    return;
  }
  /**
   Whether this invocation is the readiness probe rather than the guest command.
   */
  const readinessProbe = argv.some(function isTrueCommand(arg,) {
    return arg === '--command=true';
  },);
  if (readinessProbe)
    return;
  if (world.sshStdout !== undefined)
    process.stdout
      .write(world.sshStdout,);
  if (world.sshStderr !== undefined)
    process.stderr
      .write(world.sshStderr,);
  if (world.sshExitCode !== undefined)
    process.exitCode = world.sshExitCode;
}

/**
 Answers `gcloud compute scp`, writing the configured pulled bytes for a pull.

 @param argv - words of this invocation

 @param world - the scenario's world
 */
async function computeScp({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  if (world.scpFails !== undefined) {
    process.stderr
      .write(`${world.scpFails}\n`,);
    process.exitCode = 1;
    return;
  }
  /**
   Positional paths of this copy: words not starting with `--`.
   */
  const paths = argv.filter(function isPath(arg,) {
    return !arg.startsWith('--',);
  },)
    .slice(2,);
  /**
   Source path of this copy.
   */
  const source = paths.at(-2,) ?? '';
  /**
   Destination path of this copy.
   */
  const destination = paths.at(-1,) ?? '';
  if (source.includes(':',) && (destination !== '')) {
    await writeFile(
      destination,
      world.pullContents ?? 'pulled',
    );
  }
  answerJson({
    kind: 'compute#operation',
    status: 'DONE',
  },);
}

//endregion Create, clone, quota, image and remote commands

/**
 Every word after the script path.
 */
const argv = process.argv
  .slice(2,);
await record(argv,);
/**
 The world the case wrote.
 */
const world = await readWorld();
/**
 Project this invocation runs in.
 */
const project = projectOf({
  argv,
  world,
},);
if ((argv[0] === 'config')
  && ((argv[1] === 'get-value') && (argv[2] === 'project'))) {
  configGetProject(world,);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'zones')
  && (argv[2] === 'list')) {
  listZones({
    project,
    world,
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'instances')
  && (argv[2] === 'list')) {
  listInstances({
    project,
    world,
    zones: requestedZones(argv,),
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'instances')
  && (argv[2] === 'delete')) {
  await deleteInstance({
    argv,
    world,
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'disks')
  && (argv[2] === 'list')) {
  listDisks({
    project,
    world,
    zones: requestedZones(argv,),
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'machine-types')
  && (argv[2] === 'list')) {
  listMachineTypes({
    project,
    world,
    zones: requestedZones(argv,),
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'instances')
  && (argv[2] === 'create')) {
  await createInstance({
    argv,
    project,
    world,
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'disks')
  && (argv[2] === 'create')) {
  await createDisk({
    argv,
    world,
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'disks')
  && (argv[2] === 'update')) {
  await updateDisk({
    argv,
    world,
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'disks')
  && (argv[2] === 'delete')) {
  await deleteDisk({
    argv,
    world,
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'snapshots')) {
  await snapshotCommand({
    argv,
    world,
  },);
}
else if ((argv[0] === 'quotas')
  && (argv[1] === 'info')
  && (argv[2] === 'describe')) {
  quotaDescribe(world,);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'images')
  && (argv[2] === 'describe-from-family')) {
  imageDescribe(world,);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'ssh')) {
  await computeSsh({
    argv,
    world,
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'scp')) {
  await computeScp({
    argv,
    world,
  },);
}
else {
  fail(`the stand-in does not answer: ${argv.join(' ',)}`,);
}

//endregion Main
