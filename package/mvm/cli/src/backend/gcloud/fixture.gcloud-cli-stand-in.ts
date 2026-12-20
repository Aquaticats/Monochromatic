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
else {
  fail(`the stand-in does not answer: ${argv.join(' ',)}`,);
}

//endregion Main
