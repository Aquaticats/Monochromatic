/**
 Makes one Linux machine on a Hyper-V host and reads its host notes.
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { validateName, } from '../../config.ts';
import type { CreatedMachine, } from '../types.ts';
import { writeHostText, } from '../hosts/host-files.ts';
import {
  beginHostMachine,
  type HostMadeMachine,
  type HostMachinePlace,
} from '../hosts/host-machine.ts';
import { durationSeconds, } from '../aws/machine-end.ts';
import {
  DEFAULT_FLOOR_MEMORY_GIB,
  DEFAULT_FLOOR_VCPUS,
  DEFAULT_LINUX_DISK_GIB,
} from '../size-request.ts';
import {
  deadlineTaskName,
  parseDeadlineTaskSettings,
  readDeadlineTaskSettingsScript,
  registerDeadlineTaskScript,
} from './scheduled-task.ts';
import {
  endHyperVMachine,
  hyperVBaseDiskPath,
  hyperVMachineFolder,
  hyperVHostAlias,
  hyperVMachineStates,
  readHyperVNotes,
  runHostPowerShell,
} from './operations.ts';
import { waitForHyperVSshReady, } from './run-command.ts';
import {
  ensureMachineKeypair,
  seedIsoBytes,
  writeHostBinary,
} from './create-local-files.ts';
import {
  createMachineScript,
  deadlineDestroyScript,
  parseCreatedMachineId,
  parseStartedMachineMac,
  startMachineScript,
} from './create-scripts.ts';
import {
  HYPER_V_DESTROY_SCRIPT_FILE,
  HYPER_V_DISK_FILE,
  HYPER_V_SEED_FILE,
} from './create-facts.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Makes one Linux machine on a Hyper-V host.

 @param deleteAfter - lifetime after create start, when given

 @param host - host alias the call named, when any

 @param image - image word the call named, when any

 @param memoryGiB - memory in gibibytes

 @param name - machine name

 @param network - network mode the call named, when any


 @param vcpus - processor count

 @returns what the create made

 @example
 ```ts
 const made = await createHyperVMachine({
   name: 'web-1',
   memoryGiB: 2,
   vcpus: 2,
 });
 ```
 */
export async function createHyperVMachine({
  deleteAfter,
  diskGiB,
  host,
  image,
  memoryGiB = DEFAULT_FLOOR_MEMORY_GIB,
  name,
  network,
  screen,
  vcpus = DEFAULT_FLOOR_VCPUS,
}: {
  readonly deleteAfter?: string;
  readonly diskGiB?: number;
  readonly host?: string;
  readonly image?: string;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly network?: 'none' | 'user';
  readonly screen?: 'off' | 'on';
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  validateName(name,);
  if (image === 'windows') {
    /**
     Module making a Windows machine, loaded only when one is asked for.
     */
    const { createWindowsHyperVMachine, } = await import('./windows-machine.ts');
    return await createWindowsHyperVMachine({
      ...(deleteAfter === undefined ? {} : { deleteAfter, }),
      ...(diskGiB === undefined ? {} : { diskGiB, }),
      ...(host === undefined ? {} : { host, }),
      memoryGiB,
      name,
      ...(network === undefined ? {} : { network, }),
      ...(screen === undefined ? {} : { screen, }),
      vcpus,
    },);
  }
  if ((image !== undefined) && (image !== '')
    && (image !== 'ubuntu')
    && (image !== 'default')) {
    throw new Error(`the hyper-v backend boots Ubuntu 24.04 only so far: leave out --image, which named "${image}"`,);
  }
  if ((diskGiB !== undefined) && (diskGiB < DEFAULT_LINUX_DISK_GIB)) {
    throw new Error(`this linux image needs a ${String(DEFAULT_LINUX_DISK_GIB,)} GiB disk and ${String(diskGiB,)} GiB was asked`,);
  }
  if (network === 'none') {
    throw new Error('--network none on a Linux machine under Hyper-V is refused because what is missing in the kept Ubuntu base is a command and file path that uses no network device: SSH needs the Default Switch adapter and its guest address, and the base carries neither Hyper-V\'s hv_sock socket (no hv_sock kernel module or hvc client answers on it) nor the integration services\' file-copy service; make the machine without --network none, or use a base prepared with one of them',);
  }
  /**
   Moment the create began, so a deadline message can say how long the start
   had taken.
   */
  const createStartedAt = Date.now();
  /**
   Deadline duration in seconds, when the create named one.
   */
  const deleteAfterSeconds = (deleteAfter === undefined)
    ? undefined
    : durationSeconds(deleteAfter,);
  /**
   Logger scoped to this create.
   */
  const rl = tagged({
    tag: createHyperVMachine.name,
    l,
  },);
  /**
   Host alias, resolved for logging and the maker.
   */
  const alias = await hyperVHostAlias((host === undefined ? {} : { host, }),);
  /**
   Folder on the host for this machine, which its note carries.
   */
  const folder = hyperVMachineFolder({ name, },);
  /**
   Read-only base disk path on the host, from the base image maker.
   */
  const baseDiskPath = await hyperVBaseDiskPath({
    alias,
    onLine: function say(line,) {
      rl.info(line,);
    },
  },);
  /**
   Disk path inside the folder.
   */
  const diskPath = `${folder}\\${HYPER_V_DISK_FILE}`;
  /**
   Seed ISO path inside the folder.
   */
  const seedPath = `${folder}\\${HYPER_V_SEED_FILE}`;
  /**
   Machine name Hyper-V shows.
   */
  const machineName = `mvm-${name}`;
  /**
   Host option passed to the shared host step when a host was named.
   */
  const hostPlacement = (host === undefined) ? {} : { host, };
  /**
   What began the machine.
   */
  const made: HostMadeMachine = await beginHostMachine({
    askStates: hyperVMachineStates,
    backend: 'hyper-v',
    endMachine: endHyperVMachine,
    folder,
    ...hostPlacement,
    memoryGiB,
    name,
    maker: async function maker({ alias: makerAlias, }: HostMachinePlace,): Promise<HostMadeMachine> {
      rl.info(`making Hyper-V machine ${name} on host ${makerAlias}`,);
      /**
       Public key line of this machine's own key.
       */
      const publicKey = await ensureMachineKeypair(name,);
      /**
       Seed ISO bytes carrying that key.
       */
      const seed = seedIsoBytes({
        hostname: machineName,
        publicKey,
      },);
      await writeHostBinary({
        alias: makerAlias,
        bytes: seed,
        path: seedPath,
      },);
      /**
       What the create script printed.
       */
      const answer = await runHostPowerShell({
        alias: makerAlias,
        deadlineMs: 180_000,
        script: createMachineScript({
          baseDiskPath,
          diskPath,
          ...((diskGiB === undefined) ? {} : { diskSizeGb: diskGiB, }),
          folder,
          machineName,
          memoryGiB,
          seedPath,
          vcpus,
        },),
      },);
      if (answer.status !== 0) {
        throw new Error(`making Hyper-V machine ${name} on host ${makerAlias} failed with status ${String(answer.status,)}: ${answer.stderr
          .trim()}`,);
      }
      /**
       Hyper-V identifier of the new machine.
       */
      const machineId = parseCreatedMachineId(answer.stdout,);
      return {
        created: {
          machineKind: 'virtual-machine',
          osFamily: 'linux',
          provider: 'hyper-v',
          sizeLine: `Hyper-V machine on host ${makerAlias}: ${String(vcpus,)} vCPUs, ${String(memoryGiB,)} GiB memory`,
        },
        machineId,
      };
    },
  },);
  /**
   Marker when the create named no deadline.
   */
  const deadlineMark = Symbol('the create named no deadline');
  /**
   Deadline instant in milliseconds since the epoch, or the marker when none was named.
   */
  const deadlineMs = (deleteAfterSeconds === undefined)
    ? deadlineMark
    : createStartedAt + (deleteAfterSeconds * MILLISECONDS_PER_SECOND);
  if (deadlineMs !== deadlineMark) {
    /**
     Deadline instant in UTC.
     */
    const deadlineIso = new Date(deadlineMs,)
      .toISOString();
    /**
     Path of the destroy script on the host.
     */
    const destroyScriptPath = `${folder}\\${HYPER_V_DESTROY_SCRIPT_FILE}`;
    await writeHostText({
      alias,
      os: 'windows',
      path: destroyScriptPath,
      text: deadlineDestroyScript({
        folder,
        machineId: made.machineId,
      },),
    },);
    /**
     What task registration answered.
     */
    const registered = await runHostPowerShell({
      alias,
      script: registerDeadlineTaskScript({
        deadlineIso,
        destroyScriptPath,
        machineId: made.machineId,
        workingFolder: folder.slice(
          0,
          folder.lastIndexOf('\\',)
        ),
      },),
    },);
    if ((registered.status !== 0) || (!registered.stdout
      .includes('REGISTERED',))) {
      throw new Error(`registering the deadline task ${deadlineTaskName(made.machineId,)} on host ${alias} failed: ${registered.stderr
        .trim()}${registered.stdout
          .trim()}`,);
    }
    /**
     Settings as the scheduled task read back.
     */
    const settingsAnswer = await runHostPowerShell({
      alias,
      script: readDeadlineTaskSettingsScript({ machineId: made.machineId, },),
    },);
    if (settingsAnswer.status !== 0) {
      throw new Error(`reading the deadline task settings on host ${alias} failed: ${settingsAnswer.stderr
        .trim()}`,);
    }
    /**
     Parsed settings, requiring the task to run on battery and catch up.
     */
    const settings = parseDeadlineTaskSettings(settingsAnswer.stdout,);
    if ((!settings.allowStartIfOnBatteries) || (!settings.dontStopIfGoingOnBatteries)
      || (!settings.startWhenAvailable)) {
      throw new Error(`the deadline task ${deadlineTaskName(made.machineId,)} on host ${alias} did not keep its battery and catch-up settings: ${settingsAnswer.stdout
        .trim()}`,);
    }
    rl.info(`deadline task ${deadlineTaskName(made.machineId,)} on host ${alias} fires at ${deadlineIso}`,);
  }
  /**
   What starting the machine answered, including its hardware address.
   */
  const started = await runHostPowerShell({
    alias,
    deadlineMs: 60_000,
    script: startMachineScript({ machineId: made.machineId, },),
  },);
  if (started.status !== 0) {
    throw new Error(`starting Hyper-V machine ${name} on host ${alias} failed with status ${String(started.status,)}: ${started.stdout
      .trim()} ${started.stderr
        .trim()}`,);
  }
  /**
   Hardware address of the machine's network adapter.
   */
  const machineMac = parseStartedMachineMac(started.stdout,);
  /**
   Whether the machine answered SSH before the readiness bound.

 @returns result of the call
   */
  await waitForHyperVSshReady({
    alias,
    ...((deadlineMs === deadlineMark) ? {} : { deadlineMs, }),
    folder,
    machineId: made.machineId,
    machineMac,
    name,
    startedAt: createStartedAt,
  },);
  rl.info(`Hyper-V machine ${name} on host ${alias} answers SSH`,);
  return made.created;
}

/**
 Notes on a host for tests and callers outside this module.

 @param alias - SSH alias of the host

 @returns notes standing on the host

 @example
 ```ts
 const notes = await hyperVNotesOnHost('x13-win');
 ```
 */
export async function hyperVNotesOnHost(alias: string,): Promise<Awaited<ReturnType<typeof readHyperVNotes>>> {
  return await readHyperVNotes(alias,);
}
