import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { validateName, } from '../../config.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  hostRootFolder,
  writeHostText,
} from '../hosts/host-files.ts';
import {
  beginHostMachine,
  type HostMadeMachine,
  type HostMachinePlace,
} from '../hosts/host-machine.ts';
import { durationSeconds, } from '../aws/machine-end.ts';
import {
  DEFAULT_FLOOR_MEMORY_GIB,
  DEFAULT_FLOOR_VCPUS,
} from '../size-request.ts';
import { WINDOWS_BASE_DISK_GIB, } from './windows-base-build-script.ts';
import {
  endHyperVMachine,
  hyperVMachineStates,
  hyperVHostAlias,
} from './operations.ts';
import { runWindowsMachineHostScript, } from './windows-machine-host-script.ts';
import { parseCreatedMachineId, } from './create-scripts.ts';
import { HYPER_V_DISK_FILE, } from './create-facts.ts';
import { baseFolderOf, } from './base-image-facts.ts';
import { windowsBaseOf, } from './windows-base.ts';
import { windowsCredentialsPathOf, } from './windows-base-facts.ts';
import {
  windowsMachineComputerName,
  windowsMachineMarker,
} from './windows-machine-facts.ts';
import {
  windowsMachineChildPath,
  windowsMachineFolder,
  windowsMachineMarkerPath,
} from './windows-machine-paths.ts';
import {
  windowsGuestHostScript,
  windowsMachineCreateScript,
  windowsMachineStartScript,
} from './windows-machine-scripts.ts';
import { windowsMachineRenameScript, } from './windows-machine-guest-scripts.ts';
import { registerMachineDeadline, } from './windows-machine-deadline.ts';
import { waitForWindowsMachineDirect, } from './windows-machine-wait.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;


//region Making one Windows machine

/**
 Makes one Windows machine from the read-only Windows base under Hyper-V.

 @param deleteAfter - lifetime after create start, when given

 @param host - host alias the call named, when any

 @param memoryGiB - memory in gibibytes

 @param name - machine name

 @param network - network mode the call named, when any

 @param vcpus - processor count

 @returns what the create made

 @example
 ```ts
 const made = await createWindowsHyperVMachine({ name: 'win-1' });
 ```
 */
export async function createWindowsHyperVMachine({
  deleteAfter,
  diskGiB,
  host,
  memoryGiB = DEFAULT_FLOOR_MEMORY_GIB,
  name,
  network,
  vcpus = DEFAULT_FLOOR_VCPUS,
}: {
  readonly deleteAfter?: string;
  readonly diskGiB?: number;
  readonly host?: string;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly network?: 'none' | 'user';
  readonly screen?: 'off' | 'on';
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  validateName(name,);
  if ((diskGiB !== undefined) && (diskGiB < WINDOWS_BASE_DISK_GIB)) {
    throw new Error(`this windows image needs a ${String(WINDOWS_BASE_DISK_GIB,)} GiB disk and ${String(diskGiB,)} GiB was asked`,);
  }
  /**
   Moment the create began.
   */
  const createStartedAt = Date.now();
  /**
   Deadline duration in seconds, when the create named one.
   */
  const deleteAfterSeconds = (deleteAfter === undefined)
    ? undefined
    : durationSeconds(deleteAfter,);
  /**
   Host alias the machine stands on.
   */
  const alias = await hyperVHostAlias((host === undefined ? {} : { host, }),);
  /**
   Logger scoped to this create.
   */
  const rl = tagged({
    tag: createWindowsHyperVMachine.name,
    l,
  },);
  /**
   Path of the read-only Windows base, made or renewed as needed.
   */
  const baseDiskPath = await windowsBaseOf({
    host: {
      alias,
      backends: ['hyper-v',],
    },
    onLine: function say(line,) {
      rl.info(line,);
    },
  },);
  /**
   Base folder holding the base's credentials file.
   */
  const baseFolder = baseFolderOf(hostRootFolder('windows',),);
  /**
   Credentials file path on the host; its password stays on the computer.
   */
  const credentialsPath = windowsCredentialsPathOf(baseFolder,);
  /**
   Folder on the host for this machine.
   */
  const folder = windowsMachineFolder({ name, },);
  /**
   Disk path inside the folder.
   */
  const diskPath = windowsMachineChildPath({
    file: HYPER_V_DISK_FILE,
    folder,
  },);
  /**
   Unique computer name the machine takes.
   */
  const computerName = windowsMachineComputerName(name,);
  /**
   Machine name Hyper-V shows.
   */
  const machineName = `mvm-${name}`;
  /**
   What began the machine.
   */
  const made: HostMadeMachine = await beginHostMachine({
    askStates: hyperVMachineStates,
    backend: 'hyper-v',
    endMachine: endHyperVMachine,
    folder,
    ...(host === undefined ? {} : { host, }),
    memoryGiB,
    name,
    maker: async function maker({ alias: makerAlias, }: HostMachinePlace,): Promise<HostMadeMachine> {
      rl.info(`making Windows Hyper-V machine ${name} on host ${makerAlias}`,);
      await writeHostText({
        alias: makerAlias,
        os: 'windows',
        path: windowsMachineMarkerPath(folder,),
        text: JSON.stringify(windowsMachineMarker({
          computerName,
          credentialsPath,
        },),),
      },);
      /**
       What the create script printed.
       */
      const answer = await runWindowsMachineHostScript({
        alias: makerAlias,
        deadlineMs: 180_000,
        folder,
        label: 'create',
        script: windowsMachineCreateScript({
          baseDiskPath,
          computerName,
          diskPath,
          ...((diskGiB === undefined) ? {} : { diskSizeGb: diskGiB, }),
          folder,
          machineName,
          memoryGiB,
          ...(network === undefined ? {} : { network, }),
          vcpus,
        },),
      },);
      if (answer.status !== 0) {
        throw new Error(`making Windows Hyper-V machine ${name} on host ${makerAlias} failed with status ${String(answer.status,)}: ${answer.stderr
          .trim()}`,);
      }
      /**
       Hyper-V identifier of the new machine.
       */
      const machineId = parseCreatedMachineId(answer.stdout,);
      return {
        created: {
          machineKind: 'virtual-machine',
          osFamily: 'windows',
          provider: 'hyper-v',
          sizeLine: `Hyper-V Windows machine on host ${makerAlias}: ${String(vcpus,)} vCPUs, ${String(memoryGiB,)} GiB memory, a differencing child of the read-only Windows base`,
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
    await registerMachineDeadline({
      alias,
      deadlineMs,
      folder,
      machineId: made.machineId,
    },);
  }
  /**
   What starting the machine answered.
   */
  const started = await runWindowsMachineHostScript({
    alias,
    deadlineMs: 60_000,
    folder,
    label: 'start',
    script: windowsMachineStartScript({ machineId: made.machineId, },),
  },);
  if ((started.status !== 0) || (!started.stdout
    .includes('STARTED',))) {
    throw new Error(`starting Windows Hyper-V machine ${name} on host ${alias} failed with status ${String(started.status,)}: ${started.stdout
      .trim()} ${started.stderr
        .trim()}`,);
  }
  /**
   Computer name the guest answered with before the rename, the base's own.
   */
  const initialName = await waitForWindowsMachineDirect({
    alias,
    credentialsPath,
    folder,
    machineId: made.machineId,
    name,
  },);
  rl.info(`Windows Hyper-V machine ${name} on host ${alias} answers PowerShell Direct as ${initialName}`,);
  /**
   What the rename and restart script answered.
   */
  const renamed = await runWindowsMachineHostScript({
    alias,
    deadlineMs: 120_000,
    folder,
    label: 'rename',
    script: windowsGuestHostScript({
      credentialsPath,
      innerScript: windowsMachineRenameScript({
        machineId: made.machineId,
        newName: computerName,
      },),
    },),
  },);
  if ((renamed.status !== 0) || (!renamed.stdout
    .includes('RENAME_REQUESTED',))) {
    throw new Error(`renaming Windows Hyper-V machine ${name} on host ${alias} to ${computerName} failed with status ${String(renamed.status,)}: ${renamed.stderr
      .trim()} ${renamed.stdout
        .trim()}`,);
  }
  /**
   Computer name the guest answers with once the rename took effect.
   */
  const finalName = await waitForWindowsMachineDirect({
    alias,
    computerName,
    credentialsPath,
    folder,
    machineId: made.machineId,
    name,
  },);
  rl.info(`Windows Hyper-V machine ${name} on host ${alias} answers PowerShell Direct as ${finalName}`,);
  return made.created;
}

//endregion Making one Windows machine
