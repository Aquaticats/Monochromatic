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
  chmod,
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import { STAND_IN_INSTANCE_ID, } from './fixture.stand-in-values.ts';
import { pauseStandIn, } from '../../fixture.stand-in-pause.ts';
import {
  LAST_RESORT_MS,
} from '../../fixture.test-limits-values.ts';

/**
 Waits in the stand-in until the case releases its holds, loading the hold
 helper only when a hold is reached.

 @param stateDirectory - stand-in's state folder
 */
async function heldUntilReleased(stateDirectory: string,): Promise<void> {
  /**
   Hold helper shared by the stand-ins.
   */
  const { heldUntilReleased: held, } = await import('../../fixture.stand-in-hold.ts');
  await held(stateDirectory,);
}

/**
 Exit status OpenSSH ends with when the connection itself failed, as `man ssh` says.
 */
const SSH_FAILED = 255;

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
 First line the bake's clearing script prints, copied from
 `stored-image-clearing-marker.ts`'s `CLEARING_STARTED_MARKER`: the guest's
 standard output this stand-in answers, not a capture of a real guest.
 */
const CLEARING_STARTED_MARKER = 'mvm dev tools: clearing the bake machine';

/**
 Base URL the schema's self links stand under.
 */
const API_BASE = 'https://www.googleapis.com/compute/v1/projects';

/**
 One machine record as the stand-in's world holds it.
 */
type StandInInstance = {
  readonly name: string;
  readonly id?: string;
  readonly zone: string;
  readonly status?: string;
  readonly machineType?: string;
  readonly labels?: Readonly<Record<string, string>>;
  readonly disks?: readonly string[];
  readonly autoDeleteDisks?: readonly string[];
  readonly image?: string;
  readonly terminationTimestamp?: string;
  readonly halted?: boolean;
  readonly accelerators?: readonly StandInAccelerator[];
};

/**
 One operation record the stand-in answers for `compute operations list`.
 */
type StandInOperation = {
  readonly operationType: string;
  readonly targetLink: string;
  readonly status?: string;
  readonly zone?: string;
};

/**
 One graphics card attached to an instance, as the listing record carries it.
 */
type StandInAccelerator = {
  readonly acceleratorType: string;
  readonly acceleratorCount?: number;
};

/**
 One graphics-card quota as the stand-in holds it: the accelerator type whose
 cards the project holds at most `limit` at a time, in one region.
 */
type StandInGraphicsCardQuota = {
  readonly acceleratorType: string;
  readonly limit: number;
  readonly region: string;
};

/**
 One image record as the stand-in's world holds it.
 */
type StandInImage = {
  readonly name: string;
  readonly labels?: Readonly<Record<string, string>>;
  readonly diskSizeGb?: number | string;
  readonly architecture?: string;
  readonly status?: string;
};

/**
 One disk record as the stand-in's world holds it.
 */
type StandInDisk = {
  readonly name: string;
  readonly zone: string;
  readonly status?: string;
  readonly type?: string;
  readonly sizeGb?: number | string;
  readonly labels?: Readonly<Record<string, string>>;
  readonly creationTimestamp?: string;
  readonly lastDetachTimestamp?: string;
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
  /**
   Graphics cards built into the type, as Google Cloud's record names them.
   */
  readonly accelerators?: readonly {
    readonly guestAcceleratorType: string;
    readonly guestAcceleratorCount: number
  }[];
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
 One NAT record the stand-in's world holds.
 */
type StandInNat = {
  readonly name: string;
  readonly type?: string;
  readonly natIpAllocateOption?: string;
  readonly sourceSubnetworkIpRangesToNat?: string;
  readonly autoNetworkTier?: string;
  readonly enableEndpointIndependentMapping?: boolean;
  readonly endpointTypes?: readonly string[];
};

/**
 One router record the stand-in's world holds.
 */
type StandInRouter = {
  readonly name: string;
  readonly region: string;
  readonly network?: string;
  readonly nats?: readonly StandInNat[];
};

/**
 One family-and-region quota the stand-in refuses, with an optional refusal
 count so a case can clear it after a stated number of tries.
 */
type StandInFamilyQuotaRefusal = {
  readonly metric: string;
  readonly region: string;
  readonly limit?: number;
  readonly times?: number;
};

/**
 How one listing's text arrives: whole in small pieces over a while, or half of
 it and then the end of the command by a signal, by exit status 0, or never.
 */
type StandInListArrival = 'cut' | 'hangs' | 'killed' | 'pieces';

/**
 Sentinel answering that the world planned no list arrival.
 */
const NO_LIST_ARRIVAL: unique symbol = Symbol('NO_LIST_ARRIVAL: no list arrival was planned in the world',);

/**
 Sentinel answering that no family quota entry refuses this call.
 */
const NO_FAMILY_REFUSAL: unique symbol = Symbol('NO_FAMILY_REFUSAL: no family quota entry refuses this call',);

/**
 One scenario the stand-in answers from.
 */
type StandInWorld = {
  readonly project?: string;
  readonly instances?: readonly StandInInstance[];
  /**
   Machines whose create operation Google accepted and whose instance listing does not carry yet; the operations list answers an insert operation for each and moves them into the listing.
   */
  readonly pendingCreates?: readonly StandInInstance[];
  /**
   How many more operation listings answer before a pending create's machine is listed; none when left out.
   */
  readonly operationListsBeforeListed?: number;
  /**
   Whether the operation of a pending create has ended by the time the operation listing that lists its machine answers.
   */
  readonly pendingCreatesEndUnseen?: boolean;
  readonly rawInstances?: readonly unknown[];
  readonly disks?: readonly StandInDisk[];
  readonly images?: readonly StandInImage[];
  readonly imagesFails?: string;
  readonly imageCreateFails?: string;
  readonly imageDeleteFails?: string;
  readonly refuseImages?: readonly string[];
  readonly serialPortFails?: string;
  readonly serialReadsBeforeHalted?: number;
  readonly guestNeverHalts?: boolean;
  readonly haltSshExitCode?: number;
  readonly clearingConnectionFails?: string;
  readonly deleteFailsTimes?: number;
  readonly sshCommandFails?: string;
  readonly sshCommandHeldContains?: string;
  readonly machineTypes?: readonly StandInMachineType[];
  readonly zones?: readonly StandInZone[];
  readonly routers?: readonly StandInRouter[];
  readonly routerQuotaLimit?: number;
  readonly routerCreateAlreadyExists?: boolean;
  readonly natCreateAlreadyExists?: boolean;
  readonly routerCreateFails?: string;
  readonly natCreateFails?: string;
  readonly configGetProjectFails?: boolean;
  readonly configGetProjectUnset?: boolean;
  readonly zonesFails?: string;
  /**
   Machine types whose instance create is refused as not found.
   */
  readonly unknownTypes?: readonly string[];
  /**
   Zones whose per-zone listing request fails, each with the provider's words.
   */
  readonly zoneFailures?: Readonly<Record<string, string>>;
  /**
   Command words, as `compute zones list`, that `config get-value project` waits
   to see recorded before it answers.
   */
  readonly configGetProjectAwaits?: string;
  /**
   Command words that `compute machine-types list` waits to see recorded before it answers.
   */
  readonly machineTypesAwaits?: string;
  readonly listFails?: string;
  /**
   How many of the next `compute instances list` calls hang until their deadline ends them, then answers.
   */
  readonly instanceListHangsTimes?: number;
  /**
   Whether every `compute instances list` call hangs until its deadline ends it.
   */
  readonly instanceListNeverAnswers?: boolean;
  /**
   Whether answering a readiness probe removes the machine from the world, as a machine reclaimed right after it booted.
   */
  readonly machineVanishesAfterReadinessProbe?: boolean;
  readonly disksFails?: string;
  readonly machineTypesFails?: string;
  /**
   How the list of each next `compute machine-types list` arrives, one word used up by each call, then whole.
   */
  readonly machineTypesArrivals?: readonly StandInListArrival[];
  /**
   Characters of a `description` each listed machine type carries, so a list can have the size of a real one.
   */
  readonly machineTypeDescriptionCharacters?: number;
  readonly deleteFails?: string;
  readonly deleteLeaves?: boolean;
  readonly deleteLeavesDisk?: boolean;
  readonly disksDeleteFails?: string;
  readonly acceleratorTypes?: readonly string[];
  readonly diskCreateFails?: string;
  /**
   Zones that have no room for a new disk.
   */
  readonly diskCapacityZones?: readonly string[];
  /**
   Regions whose disk quota is full.
   */
  readonly diskQuotaRegions?: readonly string[];
  readonly diskQuotaRefusalsLeft?: Readonly<Record<string, number>>;
  readonly regionDiskQuotas?: Readonly<Record<string, Readonly<Record<string, {
    readonly usage: number;
    readonly limit: number
  }>>>>;
  readonly diskUpdateFails?: string;
  /**
   Text of a command line, as `compute disks create`, whose answer is held back after its
   effect is recorded, so a case can end its caller while the command still runs.
   */
  readonly holdAfter?: string;
  /**
   As `holdAfter`, before the command does anything.
   */
  readonly holdBefore?: string;
  /**
   Command line whose next answer is held back after its effect is recorded,
   once, modelling a delete whose answer was lost after Google applied it.
   */
  readonly lostAnswerAfterOnce?: string;
  /**
   Text of a command line whose next invocation a signal ends before it does
   anything, as a signal sent while the command starts would.
   */
  readonly signalledOnce?: string;
  readonly attachedDiskNames?: readonly string[];
  readonly graphicsCardQuotas?: readonly StandInGraphicsCardQuota[];
  readonly snapshotDeleteFails?: string;
  /**
   Whether deleting a snapshot the world no longer holds fails as not found,
   as the real command does.
   */
  readonly snapshotDeleteNotFoundWhenAbsent?: boolean;
  readonly snapshotFails?: string;
  readonly snapshots?: readonly { readonly name: string }[];
  readonly spotCapacityZones?: readonly string[];
  readonly standardCapacityZones?: readonly string[];
  readonly createQuotaRefusals?: number;
  readonly createQuotaRefusalText?: string;
  readonly familyQuotaRefusals?: readonly StandInFamilyQuotaRefusal[];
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
  /**
   Replies keyed by text contained in the guest command, each with its own exit
   status and streams; a stand-in for a guest phase that fails or loses its
   connection while another phase succeeds.
   */
  readonly sshContainsReplies?: readonly {
    readonly contains: string;
    readonly exit_code: number;
    readonly stdout: string;
    readonly stderr: string;
  }[];
  /**
   Number of disk listings the stand-in answers with its disks before it drops
   them, modelling a template listed while its disk is gone.
   */
  readonly diskListsBeforeGone?: number;
  readonly sshHeld?: boolean;
  readonly sshTransientFailures?: number;
  /**
   Characters a transient failure writes on standard error before its sentence, and as many after it.
   */
  readonly sshTransientNoiseCharacters?: number;
  readonly scpFails?: string;
  readonly pullContents?: string;
  readonly guestFolder?: string;
  readonly guestVanishesWithTheCommand?: boolean;
  /**
   Whether the command phase removes the machine from the world just after
   the pretend guest answers it, once, as Google taking it back before a pull.
   */
  readonly guestVanishesAfterCommand?: boolean;
  /**
   Operations the stand-in answers for `compute operations list`, in its own shape.
   */
  readonly operations?: readonly StandInOperation[];
  /**
   Failure words the stand-in answers for `compute operations list`, absent when it answers.
   */
  readonly operationsFails?: string;
  /**
   How many of the next `compute operations list` calls hang until their deadline ends them, then answers.
   */
  readonly operationsListHangsTimes?: number;
  /**
   How many operation listings answer empty before the world's operations appear.
   */
  readonly operationListingsBeforeGoneOperation?: number;
  /**
   Which operation a vanished machine leaves: preempted by Google, delete by somebody, or none.
   */
  readonly vanishOperationType?: 'preempted' | 'delete' | 'none';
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
 Reads the current world under its lock, applies one change, and writes it
 back before the lock is released.

 @param change - applies this invocation's change to the current world and answers the world to write and what to return

 @returns what the change answered
 */
async function changeWorld<Result>(
  change: (current: StandInWorld,) => readonly [
    StandInWorld,
    Result
  ],
): Promise<Result> {
  /**
   Locked JSON state file helper, loaded only by invocations that change the world.
   */
  const { changeJsonStateFile, } = await import('../../fixture.json-state-file.ts');
  return await changeJsonStateFile({
    change,
    path: worldPath,
    read: readWorld,
  },);
}

/**
 Applies one change to the current world.

 @param change - the world the change leaves
 */
async function editWorld(change: (current: StandInWorld,) => StandInWorld,): Promise<void> {
  await changeWorld(function applyChange(current,) {
    return [
      change(current,),
      undefined,
    ] as const;
  },);
}

/**
 A world without its instances, without the disks their deletion removes with them, and with the operation Google records for each vanished machine.

 @param current - the world the machines vanish from

 @param operationType - operation a vanished machine leaves, or none

 @param project - project id the operation's targetLink carries

 @returns the world after the vanishing
 */
function withoutAllInstances({
  current,
  operationType,
  project,
}: {
  readonly current: StandInWorld;
  readonly operationType: 'preempted' | 'delete' | 'none';
  readonly project: string;
},): StandInWorld {
  /**
   Machines that vanish with this change.
   */
  const vanishing = current.instances ?? [];
  /**
   Disks attached with auto-delete to the machines that vanish.
   */
  const autoDeleted = new Set(
    vanishing.flatMap(function autoDisksOf(instance,) {
      return instance.autoDeleteDisks ?? [];
    },),
  );
  /**
   Operations Google records for the vanished machines.
   */
  const operations = (operationType === 'none')
    ? []
    : vanishing.map(function operationOf(instance,) {
      return {
        operationType: (operationType === 'delete') ? 'delete' : 'compute.instances.preempted',
        status: 'DONE',
        targetLink: `${API_BASE}/${project}/zones/${instance.zone}/instances/${instance.name}`,
        zone: `${API_BASE}/${project}/zones/${instance.zone}`,
      };
    },);
  /**
   Fields left after the vanishing's disks and operations are added.
   */
  const removedFields = (autoDeleted.size === 0)
    ? {}
    : {
      disks: (current.disks ?? [])
        .filter(function keepsDisk(disk,) {
          return !autoDeleted.has(disk.name,);
        },),
    };
  /**
   Operations fields after vanished machines add theirs.
   */
  const operationFields = (operations.length === 0)
    ? {}
    : {
      operations: [
        ...(current.operations ?? []),
        ...operations,
      ],
    };
  return {
    ...current,
    ...removedFields,
    ...operationFields,
    instances: [],
  };
}

/**
 Recorded words of one invocation, with the script text a detached runner call
 executes kept after its arguments.

 @param args - argument vector, executable excluded

 @returns words written to the call log
 */
async function recordedArgsOf(args: readonly string[],): Promise<readonly string[]> {
  /**
   Command text this invocation carries, empty when none was given.
   */
  const commandWord = args.find(function isCommand(arg,) {
    return arg.startsWith('--command=',);
  },);
  /**
   Guest command line, empty when the call carries none.
   */
  const command = (commandWord === undefined) ? '' : commandWord.slice('--command='.length,);
  /**
   Guest path of a script file this command runs, empty when it names none.
   */
  const guestScriptPath = guestScriptPathIn(command,);
  if ((guestScriptPath === '') || (!command.includes('mvm-detached-runner',)))
    return args;
  /**
   Script text the call runs.
   */
  const script = await guestScriptTextOf({
    guestPath: guestScriptPath,
    world: await readWorld(),
  },);
  if (script === '')
    return args;
  return [
    ...args,
    script,
  ];
}

/**
 Appends one invocation's argument vector to the call log.

 @param args - argument vector, executable excluded
 */
async function record(args: readonly string[],): Promise<void> {
  /**
   Command text this invocation carries, empty when none was given.
   */
  const commandWord = args.find(function isCommand(arg,) {
    return arg.startsWith('--command=',);
  },);
  /**
   Guest command line, empty when the call carries none.
   */
  const command = (commandWord === undefined) ? '' : commandWord.slice('--command='.length,);
  /**
   Guest path of a script file this command names, empty when it names none.
   */
  const guestScriptPath = guestScriptPathIn(command,);
  if ((guestScriptPath !== '')
    && (!command.includes('mvm-detached-runner',))
    && (command.includes('umask 077; cat > "$1"',)
      || (command.includes("'rm'",) && command.includes('--force',)))) {
    return;
  }
  /**
   Recorded words, with the script text a detached runner call executes kept after its arguments.
   */
  const recorded = await recordedArgsOf(args,);
  await appendFile(
    callsPath,
    `${JSON.stringify({
      args: recorded,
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
 Holds this answer until another command has been asked, so a case can show two
 questions stand open at once: a caller that asks them one after another meets
 the deadline and reads a failure.

 @param words - command words to wait for, as `compute zones list`

 @returns whether the command was seen before the deadline
 */
async function seesCommand(words: string,): Promise<boolean> {
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    /**
     Commands recorded so far.
     */
    // oxlint-disable-next-line no-await-in-loop -- one read of the record per poll
    const recorded = await readFile(
      callsPath,
      'utf8',
    );
    // Each recorded line holds its arguments as a JSON list, so the words stand in it as that list's inside.
    /**
     The words as they stand inside a recorded line's JSON list.
     */
    const asList = JSON.stringify(words.split(' ',),);
    if (recorded.includes(asList.slice(
      1,
      -1,
    ),))
      return true;
    // oxlint-disable-next-line no-await-in-loop -- the poll interval
    await delay(20,);
  }
  return false;
}

/**
 Writes what the installed `gcloud` 596.0.1 writes on standard error, with exit
 status 0 and the other zones' records on standard output, when some zones'
 requests of one `--zones=` listing fail: captured on 2026-12-24 from
 `gcloud compute instances list --zones=us-central1-a,nowhere-nowhere1-a`.

 @param world - the scenario's world

 @param zones - zones requested
 */
function warnZoneFailures({
  world,
  zones,
}: {
  readonly world: StandInWorld;
  readonly zones: readonly string[];
},): void {
  /**
   Words of every requested zone that fails.
   */
  const failures = zones.flatMap(function failureOf(zone,) {
    /**
     Words of this zone's failure, when the case names one.
     */
    const words = world.zoneFailures
      ?.[zone];
    return (words === undefined) ? [] : [words,];
  },);
  if (failures.length === 0)
    return;
  process.stderr
    .write(`WARNING: Some requests did not succeed.\n${
      failures.map(function line(words,) {
        return ` - ${words}\n`;
      },)
        .join('',)
    }\n`,);
}

/**
 Whether one zone answers in this scenario and was asked for.

 @param world - the scenario's world

 @param zone - zone of one record

 @param zones - zones requested, empty for every zone

 @returns whether the record is answered
 */
function answersZone({
  world,
  zone,
  zones,
}: {
  readonly world: StandInWorld;
  readonly zone: string;
  readonly zones: readonly string[];
},): boolean {
  return ((zones.length === 0) || zones.includes(zone,))
    && (world.zoneFailures?.[zone] === undefined);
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
async function listInstances({
  project,
  world,
  zones,
}: {
  readonly project: string;
  readonly world: StandInWorld;
  readonly zones: readonly string[];
},): Promise<void> {
  if (world.listFails !== undefined) {
    fail(world.listFails,);
    return;
  }
  if (world.instanceListNeverAnswers === true) {
    await heldUntilReleased(stateDirectory,);
  }
  /**
   Whether this call takes the one planned hang and stands open until the case releases it.
   */
  const hangs = await changeWorld(function takeOneHang(current,) {
    /**
     Hangs left before this call.
     */
    const left = current.instanceListHangsTimes ?? 0;
    if (left <= 0)
      return [
        current,
        false,
      ] as const;
    return [
      {
        ...current,
        instanceListHangsTimes: left - 1,
      },
      true,
    ] as const;
  },);
  if (hangs)
    await heldUntilReleased(stateDirectory,);
  answerJson([
    ...(world.instances ?? [])
      .filter(function inZones(instance,) {
        return answersZone({
          world,
          zone: instance.zone,
          zones,
        },);
      },)
      .map(function oneInstance(instance,) {
        return {
          disks: (instance.disks ?? [])
            .map(function oneAttachedDisk(diskName: string,) {
              return {
                autoDelete: (instance.autoDeleteDisks === undefined)
                  ? (diskName === instance.name)
                  : instance.autoDeleteDisks
                    .includes(diskName),
                deviceName: diskName,
                source: `${API_BASE}/${project}/zones/${instance.zone}/disks/${diskName}`,
              };
            },),
          id: instance.id ?? STAND_IN_INSTANCE_ID,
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
          ...((instance.terminationTimestamp === undefined) ? {} : {
            resourceStatus: { scheduling: { terminationTimestamp: instance.terminationTimestamp, }, },
          }),
          ...((instance.accelerators === undefined) ? {} : {
            guestAccelerators: instance.accelerators
              .map(function oneAccelerator(accelerator,) {
                return {
                  acceleratorCount: accelerator.acceleratorCount ?? 1,
                  acceleratorType: `${API_BASE}/${project}/zones/${instance.zone}/acceleratorTypes/${accelerator.acceleratorType}`,
                };
              },),
          }),
          selfLink: `${API_BASE}/${project}/zones/${instance.zone}/instances/${instance.name}`,
          status: instance.status ?? 'RUNNING',
          zone: `${API_BASE}/${project}/zones/${instance.zone}`,
        };
      },),
    ...(world.rawInstances ?? []),
  ],);
  warnZoneFailures({
    world,
    zones,
  },);
}

/**
 Answers `gcloud compute operations list`, with one pending insert operation for each machine whose create Google accepted and whose instance is not listed yet, and makes those machines listed. Like Google it leaves finished operations out when the filter asks for it.

 @param argv - this invocation's words

 @param project - project the command runs in

 @param world - the scenario's world
 */
async function listOperations({
  argv,
  project,
  world,
}: {
  readonly argv: readonly string[];
  readonly project: string;
  readonly world: StandInWorld;
},): Promise<void> {
  if (world.operationsFails !== undefined) {
    fail(world.operationsFails,);
    return;
  }
  /**
   Filter asking for one machine's operations by target link, when present.
   */
  const targetFilter = argv.find(function isTargetFilter(arg,) {
    return arg.startsWith('--filter=',) && arg.includes('targetLink:instances/',);
  },);
  if (targetFilter !== undefined) {
    /**
     Listings still to answer empty before the operations appear.
     */
    const before = world.operationListingsBeforeGoneOperation ?? 0;
    if (before > 0) {
      await editWorld(function takeOneEmptyListing(current,) {
        return {
          ...current,
          operationListingsBeforeGoneOperation: before - 1,
        };
      },);
      answerJson([],);
      return;
    }
    /**
     Machine name the filter asks operations for.
     */
    const targetName = targetFilter.slice(targetFilter.indexOf('instances/',) + 'instances/'.length,);
    /**
     Operations of this machine the world holds.
     */
    const matching = (world.operations ?? [])
      .filter(function sameMachine(operation,) {
        return operation.targetLink
          .endsWith(`/instances/${targetName}`,);
      },)
      .map(function withKind(operation,) {
        return {
          kind: 'compute#operation',
          name: 'operation-gone',
          ...operation,
        };
      },);
    answerJson(matching,);
    return;
  }
  /**
   Whether this call takes the one planned hang and stands open until the case releases it.
   */
  const hangs = await changeWorld(function takeOneHang(current,) {
    /**
     Hangs left before this call.
     */
    const left = current.operationsListHangsTimes ?? 0;
    if (left <= 0)
      return [
        current,
        false,
      ] as const;
    return [
      {
        ...current,
        operationsListHangsTimes: left - 1,
      },
      true,
    ] as const;
  },);
  if (hangs)
    await heldUntilReleased(stateDirectory,);
  /**
   Machines the listing did not carry yet.
   */
  const pending = world.pendingCreates ?? [];
  await editWorld(function releasePendingCreates(current,) {
    /**
     Operation listings left before the machines are listed.
     */
    const before = current.operationListsBeforeListed ?? 0;
    if (before > 0) {
      return {
        ...current,
        operationListsBeforeListed: before - 1,
      };
    }
    return {
      ...current,
      instances: [
        ...(current.instances ?? []),
        ...(current.pendingCreates ?? []),
      ],
      pendingCreates: [],
    };
  },);
  /**
   Whether the finished operations stay out of the answer.
   */
  const unfinishedOnly = argv.some(function asksForUnfinished(word,) {
    return word.startsWith('--filter=',) && word.includes('status!=DONE',);
  },);
  if (unfinishedOnly && (world.pendingCreatesEndUnseen === true)) {
    answerJson([],);
    return;
  }
  answerJson(pending.map(function operationOf(
    instance,
    index,
  ) {
    return {
      kind: 'compute#operation',
      name: `operation-pending-${String(index,)}`,
      operationType: 'insert',
      status: (world.pendingCreatesEndUnseen === true) ? 'DONE' : 'RUNNING',
      targetLink: `${API_BASE}/${project}/zones/${instance.zone}/instances/${instance.name}`,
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
async function listDisks({
  project,
  world,
  zones,
}: {
  readonly project: string;
  readonly world: StandInWorld;
  readonly zones: readonly string[];
},): Promise<void> {
  if (world.disksFails !== undefined) {
    fail(world.disksFails,);
    return;
  }
  if (world.diskListsBeforeGone !== undefined) {
    await editWorld(function countDiskListing(current,) {
      /**
       Listings left before the disks drop.
       */
      const before = current.diskListsBeforeGone;
      if ((before === undefined) || (before <= 0))
        return current;
      return {
        ...current,
        diskListsBeforeGone: before - 1,
        ...((before === 1) ? { disks: [], } : {}),
      };
    },);
  }
  answerJson((world.disks ?? [])
    .filter(function inZones(disk,) {
      return answersZone({
        world,
        zone: disk.zone,
        zones,
      },);
    },)
    .map(function oneDisk(disk,) {
      /**
       Machines whose records name this disk.
       */
      const users = (world.instances ?? []).filter(function attaches(instance,) {
        return (instance.zone === disk.zone) && (instance.disks ?? []).includes(disk.name,);
      },);
      return {
        ...((disk.creationTimestamp === undefined) ? {} : { creationTimestamp: disk.creationTimestamp, }),
        labels: disk.labels ?? { mvm: 'true', },
        ...((disk.lastDetachTimestamp === undefined) ? {} : { lastDetachTimestamp: disk.lastDetachTimestamp, }),
        ...((users.length === 0) ? {} : {
          users: users.map(function selfLinkOf(instance,) {
            return `${API_BASE}/${project}/zones/${instance.zone}/instances/${instance.name}`;
          },),
        }),
        name: disk.name,
        selfLink: `${API_BASE}/${project}/zones/${disk.zone}/disks/${disk.name}`,
        ...((disk.sizeGb === undefined) ? {} : { sizeGb: String(disk.sizeGb,), }),
        status: disk.status ?? 'READY',
        type: `${API_BASE}/${project}/zones/${disk.zone}/diskTypes/${disk.type ?? 'hyperdisk-balanced'}`,
        zone: `${API_BASE}/${project}/zones/${disk.zone}`,
      };
    },),);
  warnZoneFailures({
    world,
    zones,
  },);
}

/**
 Pieces a listing that arrives over a while is written in.
 */
const LIST_PIECES = 64;

/**
 Pause between two of those pieces, in milliseconds. No case waits on it.
 */
const PIECE_PAUSE_MS = 5;

/**
 Writes on standard output and waits until the stream has handed the text on.

 @param text - text to write
 */
async function written(text: string,): Promise<void> {
  /**
   Settles once the text left this process's buffer.
   */
  const handed = Promise.withResolvers<undefined>();
  /**
   This process's standard output.
   */
  const { stdout, } = process;
  stdout.write(
    text,
    function handedOn(): void {
      handed.resolve(undefined,);
    },
  );
  await handed.promise;
}

/**
 Writes one listing the way the case says the next one arrives.

 @param records - records of the whole list
 */
async function answerList({
  records,
}: {
  readonly records: readonly unknown[];
},): Promise<void> {
  /**
   How this call's list arrives, taken from the world as it stands.
   */
  const arrival = await changeWorld<StandInListArrival | typeof NO_LIST_ARRIVAL>(function takeArrival(current,) {
    /**
     This call's planned arrival, when one stands.
     */
    const first = current.machineTypesArrivals?.[0];
    if (first === undefined)
      return [
        current,
        NO_LIST_ARRIVAL,
      ] as const;
    return [
      {
        ...current,
        machineTypesArrivals: (current.machineTypesArrivals ?? [])
          .slice(1,),
      },
      first,
    ] as const;
  },);
  if (arrival === NO_LIST_ARRIVAL) {
    answerJson(records,);
    return;
  }
  /**
   The whole list as printed.
   */
  const text = JSON.stringify(records,);
  if (arrival === 'pieces') {
    /**
     Characters of one piece.
     */
    const size = Math.ceil(text.length / LIST_PIECES,);
    for (let start = 0; start < text.length; start += size) {
      // oxlint-disable-next-line no-await-in-loop -- one piece after another is the point
      await written(text.slice(
        start,
        start + size,
      ),);
      // oxlint-disable-next-line no-await-in-loop -- a pause between two pieces
      await delay(PIECE_PAUSE_MS,);
    }
    return;
  }
  await written(text.slice(
    0,
    Math.floor(text.length / 2,),
  ),);
  if (arrival === 'killed') {
    process.kill(
      process.pid,
      'SIGKILL',
    );
  }
  if (arrival === 'hangs')
    await heldUntilReleased(stateDirectory,);
}

/**
 The fields a `--format=json(a,b)` word names, of which `gcloud` prints no others.

 @param argv - this invocation's words

 @returns the fields, or none when every field is printed
 */
function requestedFields(argv: readonly string[],): readonly string[] {
  /**
   Start of the word naming fields.
   */
  const start = '--format=json(';
  /**
   The word, when the command carries one.
   */
  const word = argv.find(function isFormat(candidate,) {
    return candidate.startsWith(start,);
  },);
  return (word === undefined)
    ? []
    : word.slice(
      start.length,
      -1,
    )
      .split(',',);
}

/**
 Answers `gcloud compute machine-types list`.

 @param project - project the command runs in

 @param world - the scenario's world

 @param zones - zones requested, empty for every zone
 */
async function listMachineTypes({
  fields,
  names,
  project,
  world,
  zones,
}: {
  readonly fields: readonly string[];
  readonly names: readonly string[];
  readonly project: string;
  readonly world: StandInWorld;
  readonly zones: readonly string[];
},): Promise<void> {
  if (world.machineTypesFails !== undefined) {
    fail(world.machineTypesFails,);
    return;
  }
  /**
   Records of the whole list, with every field.
   */
  const records = (world.machineTypes ?? [])
    .filter(function inZones(type,) {
      return answersZone({
        world,
        zone: type.zone,
        zones,
      },) && ((names.length === 0) || names.includes(type.name,));
    },)
    .map(function oneType(type,) {
      return {
        ...((type.accelerators === undefined) ? {} : { accelerators: type.accelerators, }),
        ...((type.architecture === undefined) ? {} : { architecture: type.architecture, }),
        guestCpus: type.guestCpus,
        kind: 'compute#machineType',
        memoryMb: type.memoryMb,
        name: type.name,
        selfLink: `${API_BASE}/${project}/zones/${type.zone}/machineTypes/${type.name}`,
        zone: type.zone,
        ...((world.machineTypeDescriptionCharacters === undefined)
          ? {}
          : { description: 'd'.repeat(world.machineTypeDescriptionCharacters,), }),
      };
    },);
  await answerList({
    records: (fields.length === 0)
      ? records
      : records.map(function onlyFields(whole: Readonly<Record<string, unknown>>,) {
        return Object.fromEntries(Object.keys(whole,)
          .filter(function asked(key,) {
            return fields.includes(key,);
          },)
          .map(function valued(key,) {
            return [
              key,
              whole[key],
            ] as const;
          },),);
      },),
  },);
  warnZoneFailures({
    world,
    zones,
  },);
}

/**
 Reads the type names of a `--filter=name=(a b)` word, the one filter form mvm
 gives a machine-types listing.

 @param argv - this invocation's words

 @returns the names asked for, or none when the command named no filter
 */
function requestedNames(argv: readonly string[],): readonly string[] {
  /**
   Start of the filter word.
   */
  const start = '--filter=name=(';
  /**
   The filter word, when present.
   */
  const word = argv.find(function isFilter(arg,) {
    return arg.startsWith(start,);
  },);
  return (word === undefined)
    ? []
    : word.slice(
      start.length,
      -1,
    )
      .split(' ',);
}

/**
 The router quota the stand-in answers when a case names none: the project's
 measured quota of 10 routers read on 2026-12-20 and recorded in the owner's
 decision record.
 */
const DEFAULT_ROUTER_QUOTA_LIMIT = 10;

/**
 Routers the stand-in world holds.

 @param world - the scenario's world

 @returns the world's routers, or none when the case named none
 */
function routersOf(world: StandInWorld,): readonly StandInRouter[] {
  return world.routers ?? [];
}

/**
 Router quota limit the stand-in answers.

 @param world - the scenario's world

 @returns the limit, or the measured default
 */
function routerQuotaLimitOf(world: StandInWorld,): number {
  return world.routerQuotaLimit ?? DEFAULT_ROUTER_QUOTA_LIMIT;
}

/**
 Builds the JSON one router record prints as.

 @param router - router record in the world

 @param project - project the command runs in

 @returns the gcloud-shaped router record
 */
function routerRecordJson({
  project,
  router,
}: {
  readonly project: string;
  readonly router: StandInRouter;
},): Record<string, unknown> {
  /**
   NAT records in gcloud's shape.
   */
  const nats = (router.nats ?? [])
    .map(function oneNat(nat,) {
      return {
        autoNetworkTier: nat.autoNetworkTier ?? 'PREMIUM',
        enableEndpointIndependentMapping: nat.enableEndpointIndependentMapping ?? false,
        endpointTypes: nat.endpointTypes ?? ['ENDPOINT_TYPE_VM',],
        name: nat.name,
        natIpAllocateOption: nat.natIpAllocateOption ?? 'AUTO_ONLY',
        sourceSubnetworkIpRangesToNat: nat.sourceSubnetworkIpRangesToNat ?? 'ALL_SUBNETWORKS_ALL_IP_RANGES',
        type: nat.type ?? 'PUBLIC',
      };
    },);
  return {
    name: router.name,
    nats,
    network: `${API_BASE}/${project}/global/networks/${router.network ?? 'default'}`,
    region: `${API_BASE}/${project}/regions/${router.region}`,
    selfLink: `${API_BASE}/${project}/regions/${router.region}/routers/${router.name}`,
  };
}

/**
 Answers `gcloud compute routers list`.

 @param project - project the command runs in

 @param world - the scenario's world
 */
function listRouters({
  project,
  world,
}: {
  readonly project: string;
  readonly world: StandInWorld;
},): void {
  /**
   Router records in gcloud's shape.
   */
  const records = routersOf(world,)
    .map(function oneRouter(router,) {
      return routerRecordJson({
        project,
        router,
      },);
    },);
  answerJson(records,);
}

/**
 Answers `gcloud compute routers create`.

 @param argv - this invocation's words

 @param project - project the command runs in

 @param world - the scenario's world
 */
async function createRouter({
  argv,
  project,
  world,
}: {
  readonly argv: readonly string[];
  readonly project: string;
  readonly world: StandInWorld;
},): Promise<void> {
  /**
   Router name after `create`.
   */
  const name = argv[3] ?? '';
  /**
   Region named after `--region=`.
   */
  const region = flagValue({
    argv,
    name: 'region',
  },);
  /**
   Network named after `--network=`.
   */
  const network = flagValue({
    argv,
    name: 'network',
  },) || 'default';
  /**
   Routers the world holds before this call.
   */
  const routers = routersOf(world,);
  if (world.routerCreateFails !== undefined) {
    fail(`(gcloud.compute.routers.create) Could not fetch resource: - ${world.routerCreateFails}`,);
    return;
  }
  if (world.routerCreateAlreadyExists === true) {
    await editWorld(function addExistingRouter(current,) {
      return {
        ...current,
        routerCreateAlreadyExists: false,
        routers: [
          ...routersOf(current,),
          {
            name,
            network,
            nats: [],
            region,
          },
        ],
      };
    },);
    fail(`(gcloud.compute.routers.create) Could not fetch resource: - The resource 'projects/${project}/regions/${region}/routers/${name}' already exists`,);
    return;
  }
  if (routers.some(function sameRouter(router,) {
    return (router.name === name) && (router.region === region);
  },)) {
    fail(`(gcloud.compute.routers.create) Could not fetch resource: - The resource 'projects/${project}/regions/${region}/routers/${name}' already exists`,);
    return;
  }
  if (routers.length >= routerQuotaLimitOf(world,)) {
    fail(`(gcloud.compute.routers.create) Could not fetch resource: - Quota 'ROUTERS' exceeded. Limit: ${String(routerQuotaLimitOf(world,),)}.0`,);
    return;
  }
  await editWorld(function addRouter(current,) {
    return {
      ...current,
      routers: [
        ...routersOf(current,),
        {
          name,
          network,
          nats: [],
          region,
        },
      ],
    };
  },);
  answerJson({
    kind: 'compute#operation',
    status: 'DONE',
  },);
}

/**
 Answers `gcloud compute routers nats create`.

 @param argv - this invocation's words

 @param world - the scenario's world
 */
async function createNat({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  /**
   NAT name after `create`.
   */
  const name = argv[4] ?? '';
  /**
   Router name after `--router=`.
   */
  const routerName = flagValue({
    argv,
    name: 'router',
  },);
  /**
   Region named after `--region=` or `--router-region=`.
   */
  const region = flagValue({
    argv,
    name: 'region',
  },) || flagValue({
    argv,
    name: 'router-region',
  },);
  /**
   Routers the world holds.
   */
  const routers = routersOf(world,);
  /**
   Index of the router this NAT joins.
   */
  const routerIndex = routers.findIndex(function sameRouter(router,) {
    return (router.name === routerName) && (router.region === region);
  },);
  if (routerIndex === (-1)) {
    fail(`(gcloud.compute.routers.nats.create) Could not fetch resource: - The resource 'projects/stand-in/regions/${region}/routers/${routerName}' was not found`,);
    return;
  }
  /**
   The router record the NAT is added to.
   */
  const router = routers[routerIndex];
  if (router === undefined)
    return;
  /**
   NATs the router already holds.
   */
  const nats = router.nats ?? [];
  /**
   Endpoint types from `--endpoint-types=`.
   */
  const endpointTypesText = flagValue({
    argv,
    name: 'endpoint-types',
  },);
  /**
   Settings parsed from the create flags.
   */
  const newNat: StandInNat = {
    autoNetworkTier: flagValue({
      argv,
      name: 'auto-network-tier',
    },) || 'PREMIUM',
    enableEndpointIndependentMapping: argv.includes('--enable-endpoint-independent-mapping',),
    endpointTypes: (endpointTypesText === '')
      ? ['ENDPOINT_TYPE_VM',]
      : endpointTypesText.split(',',),
    name,
    natIpAllocateOption: argv.includes('--auto-allocate-nat-external-ips',)
      ? 'AUTO_ONLY'
      : 'MANUAL_ONLY',
    sourceSubnetworkIpRangesToNat: argv.includes('--nat-all-subnet-ip-ranges',)
      ? 'ALL_SUBNETWORKS_ALL_IP_RANGES'
      : ((argv.includes('--nat-primary-subnet-ip-ranges',))
        ? 'ALL_SUBNETWORKS_ALL_PRIMARY_IP_RANGES'
        : 'ALL_SUBNETWORKS_ALL_IP_RANGES'),
    type: flagValue({
      argv,
      name: 'type',
    },) || 'PUBLIC',
  };
  if (world.natCreateFails !== undefined) {
    fail(`(gcloud.compute.routers.nats.create) Could not fetch resource: - ${world.natCreateFails}`,);
    return;
  }
  if (nats.some(function sameNat(nat,) {
    return nat.name === name;
  },)) {
    fail(`(gcloud.compute.routers.nats.create) Could not fetch resource: - The resource 'projects/stand-in/regions/${region}/routers/${routerName}/nats/${name}' already exists`,);
    return;
  }
  await editWorld(function addNat(current,) {
    return {
      ...current,
      natCreateAlreadyExists: false,
      routers: routersOf(current,)
        .map(function withNat(candidate,) {
          return ((candidate.name === routerName) && (candidate.region === region))
            ? {
              ...candidate,
              nats: [
                ...(candidate.nats ?? []),
                newNat,
              ],
            }
            : candidate;
        },),
    };
  },);
  if (world.natCreateAlreadyExists === true) {
    fail(`(gcloud.compute.routers.nats.create) Could not fetch resource: - The resource 'projects/stand-in/regions/${region}/routers/${routerName}/nats/${name}' already exists`,);
    return;
  }
  answerJson({
    kind: 'compute#operation',
    status: 'DONE',
  },);
}

/**
 Answers `gcloud compute routers nats delete`.

 @param argv - this invocation's words

 @param world - the scenario's world
 */
async function deleteNat({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  /**
   NAT name after `delete`.
   */
  const name = argv[4] ?? '';
  /**
   Router name after `--router=`.
   */
  const routerName = flagValue({
    argv,
    name: 'router',
  },);
  /**
   Region named after `--region=` or `--router-region=`.
   */
  const region = flagValue({
    argv,
    name: 'region',
  },) || flagValue({
    argv,
    name: 'router-region',
  },);
  /**
   Routers the world holds.
   */
  const routers = routersOf(world,);
  /**
   Index of the router whose NAT is removed.
   */
  const routerIndex = routers.findIndex(function sameRouter(router,) {
    return (router.name === routerName) && (router.region === region);
  },);
  if (routerIndex === (-1)) {
    fail(`(gcloud.compute.routers.nats.delete) Could not fetch resource: - The resource 'routes' was not found`,);
    return;
  }
  /**
   Router record holding the NAT.
   */
  const router = routers[routerIndex];
  if (router === undefined)
    return;
  /**
   NATs before removal.
   */
  const nats = router.nats ?? [];
  if (!nats.some(function sameNat(nat,) {
    return nat.name === name;
  },)) {
    fail(`(gcloud.compute.routers.nats.delete) Could not fetch resource: - The resource was not found: ${name}`,);
    return;
  }
  await editWorld(function removeNat(current,) {
    return {
      ...current,
      routers: routersOf(current,)
        .map(function withoutNat(candidate,) {
          return ((candidate.name === routerName) && (candidate.region === region))
            ? {
              ...candidate,
              nats: (candidate.nats ?? []).filter(function keepsOther(nat,) {
                return nat.name !== name;
              },),
            }
            : candidate;
        },),
    };
  },);
  answerJson({
    kind: 'compute#operation',
    status: 'DONE',
  },);
}

/**
 Answers `gcloud compute routers delete`.

 @param argv - this invocation's words

 @param world - the scenario's world
 */
async function deleteRouter({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  /**
   Router name after `delete`.
   */
  const name = argv[3] ?? '';
  /**
   Region named after `--region=`.
   */
  const region = flagValue({
    argv,
    name: 'region',
  },);
  /**
   Routers the world holds.
   */
  const routers = routersOf(world,);
  /**
   Router the delete names.
   */
  const router = routers.find(function sameRouter(candidate,) {
    return (candidate.name === name) && (candidate.region === region);
  },);
  if (router === undefined) {
    fail(`(gcloud.compute.routers.delete) Could not fetch resource: - The resource was not found: ${name}`,);
    return;
  }
  if ((router.nats ?? []).length > 0) {
    fail(`(gcloud.compute.routers.delete) Could not fetch resource: - Resource in use by another resource`,);
    return;
  }
  await editWorld(function removeRouter(current,) {
    return {
      ...current,
      routers: routersOf(current,)
        .filter(function keepsOther(candidate,) {
          return !((candidate.name === name) && (candidate.region === region));
        },),
    };
  },);
  answerJson({
    kind: 'compute#operation',
    status: 'DONE',
  },);
}

/**
 Dispatches one `gcloud compute routers` command.

 @param argv - this invocation's words

 @param project - project the command runs in

 @param world - the scenario's world
 */
async function routerCommand({
  argv,
  project,
  world,
}: {
  readonly argv: readonly string[];
  readonly project: string;
  readonly world: StandInWorld;
},): Promise<void> {
  if ((argv[2] === 'list') && (argv[3] !== 'nats')) {
    listRouters({
      project,
      world,
    },);
    return;
  }
  if (argv[2] === 'create') {
    await createRouter({
      argv,
      project,
      world,
    },);
    return;
  }
  if (argv[2] === 'delete') {
    await deleteRouter({
      argv,
      world,
    },);
    return;
  }
  if ((argv[2] === 'nats') && (argv[3] === 'create')) {
    await createNat({
      argv,
      world,
    },);
    return;
  }
  if ((argv[2] === 'nats') && (argv[3] === 'delete')) {
    await deleteNat({
      argv,
      world,
    },);
    return;
  }
  fail(`the stand-in does not answer: ${argv.join(' ',)}`,);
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
  if ((world.deleteFails !== undefined) && (world.deleteFailsTimes === undefined)) {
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
  if ((world.deleteFailsTimes ?? 0) > 0) {
    await editWorld(function countDeleteRefusal(current,) {
      return {
        ...current,
        deleteFailsTimes: Math.max(
          0,
          (current.deleteFailsTimes ?? 0) - 1,
        ),
      };
    },);
    fail(`(gcloud.compute.instances.delete) Could not fetch resource: - ${world.deleteFails ?? 'delete refused'}`,);
    return;
  }
  await editWorld(function removeInstance(current,) {
    return {
      ...current,
      ...((current.deleteLeavesDisk === true)
        ? {}
        : {
          disks: (current.disks ?? []).filter(function keepsDisk(disk,) {
            if (disk.zone !== target.zone)
              return true;
            if (argv.includes('--delete-disks=all',) && (target.disks ?? []).includes(disk.name,))
              return false;
            /**
             Whether this disk goes with the machine.
             */
            const autoDeleted = (target.autoDeleteDisks === undefined)
              ? (disk.name === name)
              : target.autoDeleteDisks
                .includes(disk.name);
            return !autoDeleted;
          },),
        }),
      instances: (current.instances ?? []).filter(function keepsOther(instance,) {
        return !((instance.name === name) && (instance.zone === target.zone));
      },),
    };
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
 When Google Cloud would end an instance these words create, as its listing
 carries it: the create's own time plus its `--max-run-duration`. A stand-in,
 after Google's
 `https://docs.cloud.google.com/compute/docs/instances/limit-vm-runtime`,
 which counts from the last time the instance started running; no claim about
 Google Cloud rests on it, and it ends no instance.

 @param argv - words of the create

 @returns the record's field, or none when no duration was asked
 */
function endOf(argv: readonly string[],): { readonly terminationTimestamp?: string; } {
  /**
   Duration as passed, such as `1d2h3m4s`.
   */
  const asked = flagValue({
    argv,
    name: 'max-run-duration',
  },);
  if (asked === '')
    return {};
  /**
   Sum so far and the digits read since the last unit.
   */
  const read = {
    digits: '',
    seconds: 0,
  };
  /**
   Seconds in each unit the flag takes.
   */
  const unitSeconds: Readonly<Record<string, number>> = {
    d: 86_400,
    h: 3_600,
    m: 60,
    s: 1,
  };
  for (const character of asked) {
    if ((character >= '0') && (character <= '9')) {
      read.digits += character;
      continue;
    }
    read.seconds += Number(read.digits,) * (unitSeconds[character] ?? 0);
    read.digits = '';
  }
  return { terminationTimestamp: new Date(Date.now() + (read.seconds * 1_000)).toISOString(), };
}

/**
 Derives a zone's region name by dropping its last hyphen segment.

 @param zone - zone name such as `us-central1-a`

 @returns region name such as `us-central1`
 */
function regionOfZone(zone: string,): string {
  /**
   Where the last hyphen stands, or absent.
   */
  const at = zone.lastIndexOf('-',);
  return (at === (-1)) ? zone : zone.slice(
    0,
    at,
  );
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
   Image the instance boots, from `--image=` or the family's plain name.
   */
  const namedImage = flagValue({
    argv,
    name: 'image',
  },);
  /**
   Image family the instance boots, from `--image-family=`.
   */
  const imageFamily = flagValue({
    argv,
    name: 'image-family',
  },);
  /**
   Image the instance boots, the named image first and the family second.
   */
  const image = (namedImage !== '') ? namedImage : ((imageFamily !== '') ? imageFamily : '');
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
    autoDeleteDisks?: readonly string[];
    image?: string;
    machineType: string;
    name: string;
    status: string;
    zone: string;
    labels?: Record<string, string>;
    terminationTimestamp?: string;
    accelerators?: readonly StandInAccelerator[];
  } = {
    ...endOf(argv,),
    disks: [],
    ...((image === '') ? {} : { image, }),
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
  if ((world.unknownTypes ?? []).includes(machineType,)) {
    // The sentence `gcloud compute machine-types describe` printed for an invented type on 2026-12-24; what
    // `instances create` prints for one was not captured.
    fail(`(gcloud.compute.instances.create) Could not fetch resource: - The resource 'projects/${project}/zones/${zone}/machineTypes/${machineType}' was not found`,);
    return;
  }
  /**
   Whether this create takes one project quota refusal.
   */
  const quotaRefused = await changeWorld(function takeProjectQuotaRefusal(current,) {
    /**
     Refusals left before this call.
     */
    const left = current.createQuotaRefusals ?? 0;
    if (left <= 0)
      return [
        current,
        false,
      ] as const;
    return [
      {
        ...current,
        createQuotaRefusals: left - 1,
      },
      true,
    ] as const;
  },);
  if (quotaRefused) {
    fail(world.createQuotaRefusalText
      ?? "(gcloud.compute.instances.create) Could not fetch resource: - Quota 'CPUS_ALL_REGIONS' exceeded. Limit: 32.0",);
    return;
  }
  /**
   Family quota metric this machine type consumes, such as `C3_CPUS` for
   `c3-highcpu-4`.
   */
  const familyMetric = `${(machineType.split('-',)[0] ?? '').toUpperCase()}_CPUS`;
  /**
   Family-quota entry this attempt matches, when one is still refusing.
   */
  const familyRefusal = await changeWorld<StandInFamilyQuotaRefusal | typeof NO_FAMILY_REFUSAL>(function takeFamilyQuotaRefusal(current,) {
    /**
     Matching entry in the current world, before it counts down.
     */
    const found = (current.familyQuotaRefusals ?? [])
      .find(function sameQuota(entry,) {
        /**
         Metric the entry refuses, before upper-casing.
         */
        const { metric: rawMetric, } = entry;
        /**
         Upper-cased metric the entry refuses.
         */
        const metric = rawMetric.toUpperCase();
        return (metric === familyMetric)
          && (entry.region === regionOfZone(zone,))
          && ((entry.times === undefined) || (entry.times > 0));
      },);
    if (found === undefined)
      return [
        current,
        NO_FAMILY_REFUSAL,
      ] as const;
    if (found.times === undefined)
      return [
        current,
        found,
      ] as const;
    return [
      {
        ...current,
        familyQuotaRefusals: (current.familyQuotaRefusals ?? [])
          .map(function oneFewer(entry,) {
            return (entry === found)
              ? {
                ...entry,
                times: (entry.times ?? 0) - 1,
              }
              : entry;
          },),
      },
      found,
    ] as const;
  },);
  if (familyRefusal !== NO_FAMILY_REFUSAL) {
    // Measured Google Cloud answer of 2026-12-23 quoted in this round's brief:
    // Quota 'C3_CPUS' exceeded. Limit: 24.0 in region asia-south2
    fail(`(gcloud.compute.instances.create) Could not fetch resource: - Quota '${familyRefusal.metric}' exceeded. Limit: ${String(familyRefusal.limit ?? 24,)}.0 in region ${familyRefusal.region}`,);
    return;
  }
  if (
    ((model === 'SPOT') && (world.spotCapacityZones ?? []).includes(zone,))
      || ((model === 'STANDARD') && (world.standardCapacityZones ?? []).includes(zone,))
  ) {
    fail('(gcloud.compute.instances.create) Could not fetch resource: - code: ZONE_RESOURCE_POOL_EXHAUSTED',);
    return;
  }
  /**
   Graphics card the create asks to attach, when any.
   */
  const acceleratorWord = flagValue({
    argv,
    name: 'accelerator',
  },);
  /**
   Card type that option names, or empty text when it names none.
   */
  const askedCardType = acceleratorWord
    .split(',',)
    .find(function isType(part,) {
      return part.startsWith('type=',);
    },)
    ?.slice('type='.length,)
    ?? '';
  if ((acceleratorWord !== '') && (world.acceleratorTypes !== undefined)
    && (!world.acceleratorTypes
      .includes(askedCardType,))) {
    fail(`(gcloud.compute.instances.create) Could not fetch resource: - Accelerator type is not found in the zone`,);
    return;
  }
  /**
   Accelerator records this instance carries, from its `--accelerator=` word.
   */
  const accelerators: StandInAccelerator[] = (function readAccelerator(): StandInAccelerator[] {
    if (acceleratorWord === '')
      return [];
    /**
     Accelerator type name the word asks for.
     */
    const type = acceleratorWord.split(',',)
      .find(function isType(part,) {
        return part.startsWith('type=',);
      },)
      ?.slice('type='.length,)
      ?? '';
    /**
     Number of cards the word asks for.
     */
    const count = Number(acceleratorWord.split(',',)
      .find(function isCount(part,) {
        return part.startsWith('count=',);
      },)
      ?.slice('count='.length,)
      ?? '1',);
    return (type === '') ? [] : [{
      acceleratorCount: count,
      acceleratorType: type,
    },];
  })();
  /**
   Cards of this accelerator type already attached to running instances in the
   same region.
   */
  const cardsInRegion = (world.instances ?? [])
    .filter(function sameRegion(instance,) {
      return (regionOfZone(instance.zone,) === regionOfZone(zone,))
        && (instance.status !== 'TERMINATED');
    },)
    .flatMap(function cardsOf(instance,) {
      return instance.accelerators ?? [];
    },)
    .filter(function sameType(accelerator,) {
      return accelerator.acceleratorType
        === accelerators[0]
          ?.acceleratorType;
    },)
    .reduce(
    function total(
      sum,
      accelerator,
    ) {
      return sum + (accelerator.acceleratorCount ?? 1);
    },
    0,
    );
  /**
   Graphics-card quota for this card type and region, when the world holds one.
   */
  const cardQuota = (world.graphicsCardQuotas ?? [])
    .find(function sameCard(quota,) {
      return (quota.acceleratorType
        === accelerators[0]
          ?.acceleratorType)
        && (quota.region === regionOfZone(zone,));
    },);
  if ((cardQuota !== undefined) && ((cardsInRegion + (accelerators[0]
    ?.acceleratorCount
    ?? 0)) > cardQuota.limit)) {
    // A refusal shaped after the family quota refusal captured on 2026-12-23; this
    // graphics-card quota refusal is a stand-in and no claim about real Google
    // Cloud words rests on it.
    /**
     Upper-case card token the quota metric carries.
     */
    const token = (accelerators[0]
      ?.acceleratorType
      ?? '')
      .replace(
      'nvidia-',
      '',
      )
      .replaceAll(
      '-',
      '_',
      )
      .toUpperCase();
    fail(`(gcloud.compute.instances.create) Could not fetch resource: - Quota '${token}_GPUS' exceeded. Limit: ${String(cardQuota.limit,)}.0 in region ${regionOfZone(zone,)}`,);
    return;
  }
  if (accelerators.length > 0)
    newInstance.accelerators = accelerators;
  newInstance.disks = [(attachedDiskName === '') ? name : attachedDiskName,];
  /**
   Whether this machine deletes its attached boot disk with it.
   */
  const autoDeleteBootDisk = (attachedDiskName === '')
    || ((diskWord !== undefined)
      && diskWord.split(',',)
        .includes('auto-delete=yes',));
  /**
   Name of the disk this instance boots from.
   */
  const bootDiskName = (attachedDiskName === '') ? name : attachedDiskName;
  newInstance.autoDeleteDisks = autoDeleteBootDisk ? [bootDiskName,] : [];
  if ((attachedDiskName !== '')
    && (!(world.disks ?? []).some(function sameDisk(disk,) {
      return (disk.name === attachedDiskName) && (disk.zone === zone);
    },))) {
    // Words of the HTTP 400 Compute Engine answered on 2026-12-26, recorded in the incident where a
    // kept template disk went with the leftover machine removed before the instance create.
    fail(`(gcloud.compute.instances.create) Could not fetch resource: - Invalid value for field 'resource.disks[0].source': 'projects/${project}/zones/${zone}/disks/${attachedDiskName}'. The referenced disk resource cannot be found.`,);
    return;
  }
  if ((attachedDiskName !== '')
    && ((world.attachedDiskNames ?? []).includes(attachedDiskName,))) {
    fail(`(gcloud.compute.instances.create) Could not fetch resource: - The disk resource ${attachedDiskName} is already attached to another instance`,);
    return;
  }
  if ((world.refuseImages ?? []).includes(namedImage,)) {
    fail(`(gcloud.compute.instances.create) Could not fetch resource: - The resource 'projects/${project}/global/images/${namedImage}' was not found`,);
    return;
  }
  if (world.createFails !== undefined) {
    if (world.createLeavesInstanceOnFailure === true) {
      await editWorld(function addFailedInstance(current,) {
        return {
          ...current,
          disks: [
            ...(current.disks ?? []),
            newDisk,
          ],
          instances: [
            ...(current.instances ?? []),
            newInstance,
          ],
        };
      },);
    }
    fail(`(gcloud.compute.instances.create) Could not fetch resource: - ${world.createFails}`,);
    return;
  }
  if (world.createUnreadable === true) {
    await editWorld(function addUnreadableInstance(current,) {
      return {
        ...current,
        disks: [
          ...(current.disks ?? []),
          newDisk,
        ],
        instances: [
          ...(current.instances ?? []),
          newInstance,
        ],
      };
    },);
    process.stdout
      .write('not json at all\n',);
    return;
  }
  await editWorld(function addInstance(current,) {
    return {
      ...current,
      disks: (attachedDiskName === '')
        ? [
          ...(current.disks ?? []),
          newDisk,
        ]
        : (current.disks ?? []),
      instances: [
        ...(current.instances ?? []),
        newInstance,
      ],
    };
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
 Answers `gcloud compute images list`.

 @param project - project the command runs in

 @param world - the scenario's world
 */
function listImages({
  project,
  world,
}: {
  readonly project: string;
  readonly world: StandInWorld;
},): void {
  if (world.imagesFails !== undefined) {
    fail(world.imagesFails,);
    return;
  }
  answerJson((world.images ?? []).map(function oneImage(image,) {
    return {
      architecture: image.architecture ?? 'X86_64',
      diskSizeGb: String(image.diskSizeGb ?? 50,),
      labels: image.labels ?? {},
      name: image.name,
      selfLink: `${API_BASE}/${project}/global/images/${image.name}`,
      status: image.status ?? 'READY',
    };
  },),);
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
  /**
   Image named after `--image=`, empty text when the disk boots a family.
   */
  const namedImage = flagValue({
    argv,
    name: 'image',
  },);
  if (world.diskCreateFails !== undefined) {
    fail(`(gcloud.compute.disks.create) Could not fetch resource: - ${world.diskCreateFails}`,);
    return;
  }
  if ((namedImage !== '')
    && (world.refuseImages ?? []).includes(namedImage,)) {
    // Stand-in wording shaped like the instances create refusal of a missing image in this file;
    // no capture of a real disks create refusal was taken.
    fail(`(gcloud.compute.disks.create) Could not fetch resource: - The resource 'projects/stand-in/global/images/${namedImage}' was not found`,);
    return;
  }
  /**
   Region named after `--zone=`.
   */
  const region = regionOfZone(zone,);
  /**
   Whether this disk create takes one quota refusal of its region.
   */
  const quotaRefused = await changeWorld(function takeDiskQuotaRefusal(current,) {
    /**
     Refusals left in this region before this call.
     */
    const left = current.diskQuotaRefusalsLeft?.[region];
    if ((left === undefined) || (left <= 0))
      return [
        current,
        false,
      ] as const;
    return [
      {
        ...current,
        diskQuotaRefusalsLeft: {
          ...current.diskQuotaRefusalsLeft,
          [region]: left - 1,
        },
      },
      true,
    ] as const;
  },);
  if (quotaRefused) {
    fail(`(gcloud.compute.disks.create) Could not fetch resource:
 - Quota 'HDB_TOTAL_GB' exceeded.  Limit: 500.0 in region ${region}.`,);
    return;
  }
  if ((world.diskQuotaRegions ?? []).some(function holds(forcedRegion,) {
    return zone.startsWith(`${forcedRegion}-`,);
  },)) {
    // The words Google Cloud printed for asia-south2 on 2026-12-25.
    fail(`(gcloud.compute.disks.create) Could not fetch resource:
 - Quota 'HDB_TOTAL_GB' exceeded.  Limit: 500.0 in region ${regionOfZone(zone,)}.`,);
    return;
  }
  if ((world.diskCapacityZones ?? []).includes(zone,)) {
    // The words Google Cloud printed for us-south1-b on 2026-12-25.
    fail(`(gcloud.compute.disks.create) Could not fetch resource:
code: ZONE_RESOURCE_POOL_EXHAUSTED
errorDetails:
- errorInfo:
    domain: compute.googleapis.com
    metadatas:
      diskSize: 20GB
      diskType: hyperdisk-balanced
      zone: ${zone}
    reason: persistent_disk_availability
message: The zone 'projects/stand-in/zones/${zone}' does not have
  enough resources available to fulfill the request.  Try a different zone, or try
  again later.`,);
    return;
  }
  /**
   Size word of this disk create, empty when none was named.
   */
  const sizeWord = flagValue({
    argv,
    name: 'size',
  },);
  /**
   What adding this disk found in the world as it stood under the lock.
   */
  const outcome = await changeWorld(function addDisk(current,) {
    if ((current.disks ?? []).some(function same(disk,) {
      return (disk.name === name) && (disk.zone === zone);
    },))
      return [
        current,
        'exists',
      ] as const;
    return [
      {
        ...current,
        disks: [
          ...(current.disks ?? []),
          {
            creationTimestamp: new Date().toISOString(),
            labels: labelsFromArgs(argv,),
            name,
            ...((sizeWord === '')
              ? {}
              : {
                sizeGb: Number(sizeWord.slice(
                  0,
                  -2,
                ),),
              }),
            type: flagValue({
              argv,
              name: 'type',
            },) || 'hyperdisk-balanced',
            zone,
          },
        ],
      },
      'added',
    ] as const;
  },);
  if (outcome === 'exists') {
    fail(`(gcloud.compute.disks.create) Could not fetch resource: - The resource 'projects/stand-in/zones/${zone}/disks/${name}' already exists`,);
    return;
  }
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
  await editWorld(function labelDisk(current,) {
    return {
      ...current,
      disks: (current.disks ?? []).map(function withLabels(disk,) {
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
    };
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
  await editWorld(function removeDisk(current,) {
    return {
      ...current,
      disks: (current.disks ?? []).filter(function keepsOther(disk,) {
        return !((disk.name === name) && ((zone === '') || (disk.zone === zone)));
      },),
    };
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
  if (action === 'list') {
    answerJson((world.snapshots ?? []).map(function oneSnapshot(snapshot,) {
      return {
        name: snapshot.name,
        status: 'READY',
      };
    },),);
    return;
  }
  if (action === 'create') {
    if (world.snapshotFails !== undefined) {
      fail(`(gcloud.compute.snapshots.create) Could not fetch resource: - ${world.snapshotFails}`,);
      return;
    }
    await editWorld(function addSnapshot(current,) {
      return {
        ...current,
        snapshots: [
          ...(current.snapshots ?? []),
          { name, },
        ],
      };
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
    if ((world.snapshotDeleteNotFoundWhenAbsent === true)
      && ((world.snapshots ?? []).every(function other(snapshot,) {
        return snapshot.name !== name;
      },))) {
      fail(`(gcloud.compute.snapshots.delete) Could not fetch resource: - The resource was not found: ${name}`,);
      return;
    }
    await editWorld(function removeSnapshot(current,) {
      return {
        ...current,
        snapshots: (current.snapshots ?? []).filter(function keepsOther(snapshot,) {
          return snapshot.name !== name;
        },),
      };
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
 Answers `gcloud compute regions describe`.

 @param argv - words of this invocation

 @param world - the scenario's world
 */
function describeRegion({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): void {
  /**
   Region name after `describe`.
   */
  const at = argv.indexOf('describe',);
  /**
   Region record's name.
   */
  const region = argv[at + 1] ?? '';
  /**
   Quota entries this region's world records, when any.
   */
  const quotas = world.regionDiskQuotas?.[region];
  answerJson({
    name: region,
    quotas: Object.entries(quotas ?? {})
      .map(function oneQuota(
        [metric, values,]: readonly [
          string,
          {
            readonly limit: number;
            readonly usage: number;
          },
        ],
      ) {
        return {
          limit: values.limit,
          metric,
          usage: values.usage,
        };
      },),
  },);
}

/**
 Answers `gcloud quotas info describe`.

 @param world - the scenario's world
 */
function quotaDescribe({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): void {
  if (world.quotaDescribeFails !== undefined) {
    fail(`(gcloud.quotas.info.describe) ${world.quotaDescribeFails}`,);
    return;
  }
  if (argv.includes('ROUTERS-per-project',)) {
    answerJson({
      containerType: 'PROJECT',
      dimensionsInfos: [
        {
          applicableLocations: ['global',],
          details: { value: String(routerQuotaLimitOf(world,),), },
        },
      ],
      metricUnit: '1',
      quotaDisplayName: 'Routers',
      quotaId: 'ROUTERS-per-project',
    },);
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
 Records that the guest of one machine halted, as the bake's clearing script
 asks: the machine stays `RUNNING`, as Compute Engine leaves it.

 @param argv - words of the `ssh` invocation, whose third names the machine
 */
async function haltGuest({
  argv,
}: {
  readonly argv: readonly string[];
},): Promise<void> {
  /**
   Machine name after the login account.
   */
  const [, name = '',] = (argv[2] ?? '').split('@',);
  await editWorld(function markGuestHalted(current,) {
    return {
      ...current,
      instances: (current.instances ?? []).map(function halted(instance,) {
        return (instance.name === name)
          ? {
            ...instance,
            halted: true,
          }
          : instance;
      },),
    };
  },);
}

/**
 Answers `gcloud compute instances get-serial-port-output <name>` with a console
 that says the kernel halted only once the guest was asked to and the scenario's
 earlier reads are used up.

 @param argv - this invocation's words

 @param world - the scenario's world
 */
async function serialPortOutput({
  argv,
  world,
}: {
  readonly argv: readonly string[];
  readonly world: StandInWorld;
},): Promise<void> {
  if (world.serialPortFails !== undefined) {
    fail(`(gcloud.compute.instances.get-serial-port-output) Could not fetch serial port output: - ${world.serialPortFails}`,);
    return;
  }
  /**
   The instance the console belongs to.
   */
  const target = (world.instances ?? []).find(function sameInstance(instance,) {
    return instance.name === argv[3];
  },);
  if (target === undefined) {
    fail(`The resource was not found: ${argv[3] ?? ''}`,);
    return;
  }
  /**
   Reads that still find the guest shutting down.
   */
  const pending = world.serialReadsBeforeHalted ?? 0;
  if ((target.halted !== true) || (pending > 0)) {
    await editWorld(function countSerialRead(current,) {
      return {
        ...current,
        serialReadsBeforeHalted: Math.max(
          0,
          (current.serialReadsBeforeHalted ?? 0) - 1,
        ),
      };
    },);
    process.stdout
      .write('[   60.000000] systemd-shutdown[1]: Syncing filesystems and block devices.\n',);
    return;
  }
  process.stdout
    .write('[   61.000000] reboot: System halted\n',);
}

/**
 Answers `gcloud compute images create`.

 @param argv - this invocation's words

 @param world - the scenario's world
 */
async function createImage({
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
   Image name after `create`.
   */
  const name = argv[at + 1] ?? '';
  if (world.imageCreateFails !== undefined) {
    fail(`(gcloud.compute.images.create) Could not fetch resource: - ${world.imageCreateFails}`,);
    return;
  }
  /**
   Disk the image is read from.
   */
  const sourceDisk = flagValue({
    argv,
    name: 'source-disk',
  },);
  /**
   Whether a running machine holds that disk; a halted guest leaves its machine
   running.
   */
  const inUse = (world.instances ?? []).some(function holds(instance,) {
    return ((instance.status ?? 'RUNNING') === 'RUNNING') && (instance.disks ?? []).includes(sourceDisk,);
  },);
  if (inUse && (!argv.includes('--force',))) {
    fail(`(gcloud.compute.images.create) Could not fetch resource: - The disk resource '${sourceDisk}' is already being used by a running instance`,);
    return;
  }
  /**
   Labels the image carries.
   */
  const labels = labelsFromArgs(argv,);
  await editWorld(function addImage(current,) {
    return {
      ...current,
      images: [
        ...(current.images ?? []),
        {
          ...((Object.keys(labels,)
            .length
            === 0) ? {} : { labels, }),
          name,
        },
      ],
    };
  },);
  answerJson({
    kind: 'compute#operation',
    status: 'DONE',
  },);
}

/**
 Answers `gcloud compute images delete <name>`.

 @param argv - this invocation's words

 @param world - the scenario's world
 */
async function deleteImage({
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
   Image name after `delete`.
   */
  const name = argv[at + 1] ?? '';
  if (world.imageDeleteFails !== undefined) {
    fail(`(gcloud.compute.images.delete) Could not fetch resource: - ${world.imageDeleteFails}`,);
    return;
  }
  if ((world.images ?? []).every(function other(image,) {
    return image.name !== name;
  },)) {
    fail(`The resource was not found: ${name}`,);
    return;
  }
  await editWorld(function removeImage(current,) {
    return {
      ...current,
      images: (current.images ?? []).filter(function keepsOther(image,) {
        return image.name !== name;
      },),
    };
  },);
  answerJson({
    kind: 'compute#operation',
    status: 'DONE',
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
    name: world.imageName ?? 'ubuntu-2604-resolute-amd64-v20261217',
    status: 'READY',
  },);
}

/**
 Start of the guest path of a script file a command names.
 */
const GUEST_SCRIPT_PREFIX = '/root/.mvm-run-commit-script.';

/**
 Whether one character can stand in a script file's name after its prefix.

 @param character - one character of the path

 @returns whether it is a lowercase hexadecimal digit or a dash
 */
function isGuestScriptPathCharacter(character: string,): boolean {
  return ((character >= '0') && (character <= '9'))
    || ((character >= 'a') && (character <= 'f'))
    || (character === '-');
}

/**
 Guest script file path a command names, empty when it names none.

 @param command - command text to scan

 @returns the script path, or empty text
 */
function guestScriptPathIn(command: string,): string {
  /**
   Where the script path starts in the command text.
   */
  const start = command.indexOf(GUEST_SCRIPT_PREFIX,);
  if (start === (-1))
    return '';
  /**
   Characters of the path after its prefix.
   */
  const tail = command.slice(start + GUEST_SCRIPT_PREFIX.length,);
  /**
   Index of the first character that is no longer part of the path, or -1.
   */
  const endOffset = Array.from(tail,)
    .findIndex(function notPathCharacter(character,) {
      return !isGuestScriptPathCharacter(character,);
    },);
  /**
   Number of characters the path holds after its prefix.
   */
  const pathLength = (endOffset === (-1)) ? tail.length : endOffset;
  return command.slice(
    start,
    start
      + GUEST_SCRIPT_PREFIX.length
      + pathLength,
  );
}

/**
 Host file holding one stored guest script, keyed by its guest path.

 @param guestPath - path of the script in the guest

 @returns host path of its stored bytes
 */
function storedScriptPathOf(guestPath: string,): string {
  return join(
    stateDirectory,
    'guest-script-files',
    Buffer.from(
      guestPath,
      'utf8',
    )
      .toString('hex',),
  );
}

/**
 Reads the script a command names, from the stored file or the guest folder.

 @param guestPath - path of the script in the guest

 @param world - the scenario's world

 @returns the script text, empty when no file stands
 */
async function guestScriptTextOf({
  guestPath,
  world,
}: {
  readonly guestPath: string;
  readonly world: StandInWorld;
},): Promise<string> {
  if (guestPath === '')
    return '';
  try {
    return await readFile(
      storedScriptPathOf(guestPath,),
      'utf8',
    );
  }
  catch (error: unknown) {
    if (!(Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT')))
      throw error;
  }
  if (world.guestFolder !== undefined) {
    /**
     Guest file stand-in, loaded only when a guest folder stands.
     */
    const { readStandInGuestFile, } = await import('./fixture.gcloud-guest-files.ts');
    try {
      return (await readStandInGuestFile({
        folder: world.guestFolder,
        guestPath,
      },)).toString('utf8',);
    }
    catch (error: unknown) {
      if (Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT'))
        return '';
      throw error;
    }
  }
  return '';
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
  /**
   Command text this invocation carries, empty when none was given.
   */
  const commandWord = argv.find(function isCommand(arg,) {
    return arg.startsWith('--command=',);
  },);
  /**
   Guest command line, empty when the call carries none.
   */
  const command = (commandWord === undefined) ? '' : commandWord.slice('--command='.length,);
  /**
   Guest path of a script file this command names, empty when it names none.
   */
  const guestScriptPath = guestScriptPathIn(command,);
  if ((guestScriptPath !== '')
    && command.includes('umask 077; cat > "$1"',)) {
    /**
     Chunks of script text on standard input.
     */
    const chunks: Buffer[] = [];
    for await (const chunk of process.stdin) {
      chunks.push(Buffer.isBuffer(chunk,) ? chunk : Buffer.from(String(chunk,),),);
    }
    /**
     Script bytes the command carries.
     */
    const scriptBytes = Buffer.concat(chunks,);
    /**
     Host path the script bytes stand in, so a later command reads them.
     */
    const storedPath = storedScriptPathOf(guestScriptPath,);
    await mkdir(
      dirname(storedPath,),
      { recursive: true, },
    );
    await writeFile(
      storedPath,
      scriptBytes,
    );
    if (world.guestFolder !== undefined) {
      /**
       Host path of the script in the guest folder.
       */
      const guestFilePath = join(
        world.guestFolder,
        guestScriptPath,
      );
      /**
       Guest root folder whose paths the script's lines name on this host.
       */
      const guestRoot = join(
        world.guestFolder,
        'root',
      );
      await mkdir(
        dirname(guestFilePath,),
        { recursive: true, },
      );
      await chmod(
        guestRoot,
        0o700,
      );
      /**
       Closes the guest root folder again when this scope ends.
       */
      await using _closedRoot = {
        async [Symbol.asyncDispose](): Promise<void> {
          await chmod(
            guestRoot,
            0o000,
          );
        },
      };
      /**
       Script text the command carried.
       */
      const scriptText = scriptBytes.toString('utf8',);
      /**
       Script text with the guest root's paths written for this host.
       */
      const mapped = scriptText.replaceAll(
        '/root/',
        `${guestRoot}/`,
      );
      await writeFile(
        guestFilePath,
        Buffer.from(
          mapped,
          'utf8',
        ),
        { mode: 0o600, },
      );
    }
    return;
  }
  if ((guestScriptPath !== '')
    && command.includes("'rm'",)
    && command.includes('--force',)) {
    await rm(
      storedScriptPathOf(guestScriptPath,),
      { force: true, },
    );
    if (world.guestFolder !== undefined) {
      /**
       Guest root folder holding the script file.
       */
      const guestRoot = join(
        world.guestFolder,
        'root',
      );
      await chmod(
        guestRoot,
        0o700,
      );
      /**
       Closes the guest root folder again when this scope ends.
       */
      await using _closedRoot = {
        async [Symbol.asyncDispose](): Promise<void> {
          await chmod(
            guestRoot,
            0o000,
          );
        },
      };
      await rm(
        join(
          world.guestFolder,
          guestScriptPath,
        ),
        { force: true, },
      );
    }
    return;
  }
  /**
   Script text the command runs from its file, empty for another command.
   */
  const guestScript = await guestScriptTextOf({
    guestPath: guestScriptPath,
    world,
  },);
  /**
   Command line and the script it runs, for matching configured replies.
   */
  const effectiveCommand = (guestScript === '') ? command : `${command}\n${guestScript}`;
  if ((world.sshCommandHeldContains !== undefined)
    && effectiveCommand.includes(world.sshCommandHeldContains,)) {
    await writeFile(
      join(
        stateDirectory,
        'held-ssh-command',
      ),
      '',
    );
    await heldUntilReleased(stateDirectory,);
  }
  if (world.sshContainsReplies !== undefined) {
    /**
     Reply matching this command, when one is scripted.
     */
    const reply = world.sshContainsReplies
      .find(function matches(entry,) {
        return effectiveCommand.includes(entry.contains,);
      },);
    if (reply !== undefined) {
      process.stderr
        .write(reply.stderr,);
      // The detached runner frames what its command printed and how it ended, unless the connection itself is lost.
      if (effectiveCommand.includes('mvm-detached-runner',) && (reply.exit_code !== SSH_FAILED)) {
        if (reply.stdout !== '')
          process.stdout
            .write(`MVM1 OUT ${
              Buffer.from(
                reply.stdout,
                'utf8',
              )
                .toString('base64',)
            }\n`,);
        process.stdout
          .write(`MVM1 END ${String(reply.exit_code,)}\n`,);
        return;
      }
      process.stdout
        .write(reply.stdout,);
      process.exitCode = reply.exit_code;
      return;
    }
  }
  if ((world.sshCommandFails !== undefined)
    && effectiveCommand.includes(world.sshCommandFails,)) {
    process.stderr
      .write(`${world.sshCommandFails} failed in the stand-in guest\n`,);
    // The detached runner frames the failed command's status too.
    if (effectiveCommand.includes('mvm-detached-runner',))
      process.stdout
        .write('MVM1 END 1\n',);
    process.exitCode = 1;
    return;
  }
  if ((world.clearingConnectionFails !== undefined)
    && command.includes('systemctl halt',)) {
    process.stderr
      .write(`${world.clearingConnectionFails}\nERROR: (gcloud.compute.ssh) [/usr/bin/ssh] exited with return code [${String(SSH_FAILED,)}].\n`,);
    process.exitCode = SSH_FAILED;
    return;
  }
  if (world.sshHeld === true)
    await heldUntilReleased(stateDirectory,);
  if (await changeWorld(function takeTransientFailure(current,) {
    /**
     Transient refusals left before this call.
     */
    const left = current.sshTransientFailures ?? 0;
    if (left <= 0)
      return [
        current,
        false,
      ] as const;
    return [
      {
        ...current,
        sshTransientFailures: left - 1,
      },
      true,
    ] as const;
  },)) {
    /**
     Warning lines of the case's length, none when it names none.
     */
    const noise = (world.sshTransientNoiseCharacters === undefined)
      ? ''
      : `${'w'.repeat(world.sshTransientNoiseCharacters,)}\n`;
    process.stderr
      .write(`${noise}ERROR: [0] Error during local connection to [stdin]: Error while connecting [4047: 'Failed to lookup instance'].\n${noise}ERROR: (gcloud.compute.ssh) [/usr/bin/ssh] exited with return code [255].\n`,);
    process.exitCode = 255;
    return;
  }
  if (world.sshFails !== undefined) {
    process.stderr
      .write(`${world.sshFails}\n`,);
    // gcloud ends with the status `ssh` gave: `CommandError` in its `command_lib/util/ssh/ssh.py` hands the return code on.
    process.exitCode = 255;
    return;
  }
  /**
   Whether this invocation is the readiness probe rather than the guest command.
   */
  const readinessProbe = argv.includes('--command=true',);
  if (readinessProbe) {
    if (world.machineVanishesAfterReadinessProbe === true) {
      await editWorld(function vanishAfterProbe(current,) {
        return withoutAllInstances({
          current,
          operationType: world.vanishOperationType ?? 'preempted',
          project: world.project ?? DEFAULT_PROJECT,
        },);
      },);
    }
    return;
  }
  // The detached runner frames the guest command's output on its standard
  // output; a guest folder runs it for real, any other world answers the
  // frame with its configured streams and status.
  if (effectiveCommand.includes('mvm-detached-runner',)) {
    // The setup phase fetches a commit and installs tools, which no pretend guest can: it went well.
    if (effectiveCommand.includes('mvm-run-commit-setup-phase',)) {
      process.stdout
        .write('MVM1 END 0\n',);
      return;
    }
    if (world.guestFolder !== undefined) {
      /**
       Guest file stand-in, loaded only when a guest folder stands.
       */
      const { answerStandInGuestCommand, } = await import('./fixture.gcloud-guest-files.ts');
      if (world.guestVanishesWithTheCommand === true) {
        await editWorld(function vanishWithCommand(current,) {
          return withoutAllInstances({
            current,
            operationType: world.vanishOperationType ?? 'preempted',
            project: world.project ?? DEFAULT_PROJECT,
          },);
        },);
      }
      await answerStandInGuestCommand({
        command,
        folder: world.guestFolder,
      },);
      if (world.guestVanishesAfterCommand === true) {
        await editWorld(function vanishAfterCommand(current,) {
          return {
            ...withoutAllInstances({
              current,
              operationType: world.vanishOperationType ?? 'preempted',
              project: world.project ?? DEFAULT_PROJECT,
            },),
            guestVanishesAfterCommand: false,
          };
        },);
      }
      return;
    }
    /**
     Base64 of the configured standard output.
     */
    const out = Buffer.from(
      world.sshStdout ?? '',
      'utf8',
    )
      .toString('base64',);
    if (out !== '')
      process.stdout
        .write(`MVM1 OUT ${out}\n`,);
    if (world.sshStderr !== undefined)
      process.stderr
        .write(world.sshStderr,);
    process.stdout
      .write(`MVM1 END ${String(world.sshExitCode ?? 0,)}\n`,);
    return;
  }
  if (world.guestFolder !== undefined) {
    if (!command.includes('systemd-run',)) {
      /**
       Text this invocation's standard input carries.
       */
      const chunks: Buffer[] = [];
      for await (const chunk of process.stdin) {
        if ((typeof chunk) === 'string') {
          chunks.push(Buffer.from(chunk,),);
          continue;
        }
        if (chunk instanceof Uint8Array) {
          chunks.push(Buffer.from(chunk,),);
          continue;
        }
        throw new Error('standard input carried a value that is no bytes and no text',);
      }
      /**
       Guest file stand-in, loaded only when a guest folder stands.
       */
      const { answerStandInGuestCommand, } = await import('./fixture.gcloud-guest-files.ts');
      await answerStandInGuestCommand({
        command,
        folder: world.guestFolder,
        input: Buffer.concat(chunks,)
          .toString('utf8',),
      },);
      return;
    }
    if (world.guestVanishesWithTheCommand === true) {
      await editWorld(function vanishWithCommand(current,) {
        return withoutAllInstances({
          current,
          operationType: world.vanishOperationType ?? 'preempted',
          project: world.project ?? DEFAULT_PROJECT,
        },);
      },);
    }
  }
  if (command.includes('systemctl halt',) && (world.guestNeverHalts !== true)) {
    if (command.includes(CLEARING_STARTED_MARKER,))
      process.stdout
        .write(`${CLEARING_STARTED_MARKER}\n`,);
    await haltGuest({
      argv,
    },);
    process.exitCode = world.haltSshExitCode ?? 0;
    return;
  }
  if (effectiveCommand.includes('mvm-run-commit-setup-phase',))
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
  if (world.guestFolder !== undefined) {
    /**
     Guest file stand-in, loaded only when a guest folder stands.
     */
    const {
      answerStandInGuestCopy,
      answerStandInGuestPush,
    } = await import('./fixture.gcloud-guest-files.ts');
    if (destination.includes(':',)) {
      await answerStandInGuestPush({
        destination,
        folder: world.guestFolder,
        source,
      },);
      return;
    }
    if (source.includes(':',)) {
      await answerStandInGuestCopy({
        destination,
        folder: world.guestFolder,
        source,
      },);
      return;
    }
  }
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
await pauseStandIn();
await record(argv,);
/**
 The world the case wrote, as it stood when this invocation began.
 */
const worldAtStart = await readWorld();
/**
 This invocation's words as one line, which the holds are matched against.
 */
const commandLine = argv.join(' ',);
if (((worldAtStart.signalledOnce ?? '') !== '') && commandLine.includes(worldAtStart.signalledOnce ?? '',)) {
  await editWorld(function clearSignalWord(current,) {
    return {
      ...current,
      signalledOnce: '',
    };
  },);
  process.kill(
    process.pid,
    'SIGKILL',
  );
}
/**
 Whether the case holds this invocation until it says go.
 */
const heldFirst = (worldAtStart.holdBefore !== undefined) && commandLine.includes(worldAtStart.holdBefore,);
if (heldFirst)
  await heldUntilReleased(stateDirectory,);
/**
 Whether this invocation is the one whose answer after its effect is lost.
 */
const lostAnswer = { after: false, };
if (((worldAtStart.lostAnswerAfterOnce ?? '') !== '') && commandLine.includes(worldAtStart.lostAnswerAfterOnce ?? '')) {
  await editWorld(function clearLostAnswerWord(current,) {
    return {
      ...current,
      lostAnswerAfterOnce: '',
    };
  },);
  lostAnswer.after = true;
}
/**
 The world this invocation answers from: read again after a hold, because the
 case may have changed it meanwhile.
 */
const world = heldFirst ? await readWorld() : worldAtStart;
/**
 Project this invocation runs in.
 */
const project = projectOf({
  argv,
  world,
},);
if ((argv[0] === 'config')
  && ((argv[1] === 'get-value') && (argv[2] === 'project'))) {
  if ((world.configGetProjectAwaits !== undefined) && (!(await seesCommand(world.configGetProjectAwaits,))))
    fail(`no one asked ${world.configGetProjectAwaits} while this question stood open`,);
  else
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
  && (argv[1] === 'operations')
  && (argv[2] === 'list')) {
  await listOperations({
    argv,
    project,
    world,
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'instances')
  && (argv[2] === 'list')) {
  await listInstances({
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
  await listDisks({
    project,
    world,
    zones: requestedZones(argv,),
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'machine-types')
  && (argv[2] === 'list')) {
  if ((world.machineTypesAwaits !== undefined) && (!(await seesCommand(world.machineTypesAwaits,))))
    fail(`no one asked ${world.machineTypesAwaits} while this question stood open`,);
  else {
    await listMachineTypes({
      fields: requestedFields(argv,),
      names: requestedNames(argv,),
      project,
      world,
      zones: requestedZones(argv,),
    },);
  }
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'instances')
  && (argv[2] === 'get-serial-port-output')) {
  await serialPortOutput({
    argv,
    world,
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
else if ((argv[0] === 'compute')
  && (argv[1] === 'routers')) {
  await routerCommand({
    argv,
    project,
    world,
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'regions')
  && (argv[2] === 'describe')) {
  describeRegion({
    argv,
    world,
  },);
}
else if ((argv[0] === 'quotas')
  && (argv[1] === 'info')
  && (argv[2] === 'describe')) {
  quotaDescribe({
    argv,
    world,
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'images')
  && (argv[2] === 'list')) {
  listImages({
    project,
    world,
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'images')
  && (argv[2] === 'create')) {
  await createImage({
    argv,
    world,
  },);
}
else if ((argv[0] === 'compute')
  && (argv[1] === 'images')
  && (argv[2] === 'delete')) {
  await deleteImage({
    argv,
    world,
  },);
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
  && (argv[1] === 'start-iap-tunnel')) {
  /**
   Tunnel guest stand-in, loaded only by a tunnel command.
   */
  const { serveStandInTunnel, } = await import('./fixture.stand-in-guest.ts');
  await serveStandInTunnel({
    name: argv[2] ?? '',
    state: stateDirectory,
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
if (lostAnswer.after || ((world.holdAfter !== undefined) && commandLine.includes(world.holdAfter,)))
  await heldUntilReleased(stateDirectory,);

//endregion Main
