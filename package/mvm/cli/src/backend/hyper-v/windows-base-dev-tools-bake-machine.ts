/**
 Copying the plain Windows base and starting the temporary dev-tools bake
 machine on that copy, with its deadline task and PowerShell Direct wait.

 @module
 */

import {
  MS_PER_HOUR,
  MS_PER_MINUTE,
} from '@monochromatic-dev/const-core/ts';

import { writeHostText, } from '../hosts/host-files.ts';
import { hostPath, } from './base-image-facts.ts';
import { runPowerShell, } from './base-image-host.ts';
import {
  deadlineDestroyScript,
  parseCreatedMachineId,
} from './create-scripts.ts';
import { registerDeadlineTaskScript, } from './scheduled-task.ts';
import {
  WINDOWS_BASE_COMPUTER_NAME,
} from './windows-base-making.ts';
import { waitForWindowsMachineDirect, } from './windows-machine-wait.ts';
import {
  windowsToolsBakeCopyScript,
  windowsToolsBakeMachineScript,
} from './windows-base-dev-tools-scripts.ts';
import {
  WINDOWS_TOOLS_BAKE_MEMORY_GIB,
  WINDOWS_TOOLS_BAKE_VCPUS,
} from './windows-base-dev-tools-bake-constants.ts';

//region Shapes

/**
 What starting the bake machine proved.
 */
export type WindowsToolsBakeMachine = {
  /**
   Computer name PowerShell Direct answered with.
   */
  readonly answeredName: string;
  /**
   Hyper-V identifier of the bake machine.
   */
  readonly machineId: string;
};

//endregion Shapes

//region Steps

/**
 Copies the plain Windows base into the bake work folder.

 @param alias - SSH alias of the host

 @param diskPath - destination disk path inside the work folder

 @param onLine - one-line progress sink

 @param plain - plain base to copy

 @throws Error when the copy fails

 @example
 ```ts
 await copyWindowsToolsBakeDisk({ alias: 'x13-win', diskPath: 'C:\\b\\disk.vhdx', onLine, plain: { fileName: 'p.vhdx', path: 'C:\\b\\p.vhdx' } });
 ```
 */
export async function copyWindowsToolsBakeDisk({
  alias,
  diskPath,
  onLine,
  plain,
}: {
  readonly alias: string;
  readonly diskPath: string;
  readonly onLine: (line: string,) => void;
  readonly plain: {
    readonly fileName: string;
    readonly path: string;
  };
},): Promise<void> {
  onLine(`about to copy the plain Windows base ${plain.path} to ${diskPath} on host ${alias}`,);
  /**
   What the copy script answered.
   */
  const copied = await runPowerShell({
    alias,
    deadlineMs: 10 * MS_PER_MINUTE,
    script: windowsToolsBakeCopyScript({
      diskPath,
      plainPath: plain.path,
    },),
  },);
  if ((copied.status !== 0) || (!copied.stdout
    .includes('COPY_OK',)))
    throw new Error(`copying the plain Windows base ${plain.fileName} for the dev-tools bake on host ${alias} failed with status ${String(copied.status,)}: ${copied.stdout
      .trim()}`,);
}

/**
 Starts the bake machine on the copied disk, registers its deadline task, and
 waits for PowerShell Direct to answer.

 @param alias - SSH alias of the host

 @param credentialsPath - base credentials file path on the host

 @param diskPath - copied disk the bake machine runs on

 @param folder - base folder on the host

 @param machineFolder - folder holding the machine's own files

 @param now - moment the bake is named for

 @param onLine - one-line progress sink

 @param workFolder - work folder the machine and scripts live in

 @returns machine identifier and the name PowerShell Direct answered with

 @example
 ```ts
 const machine = await startWindowsToolsBakeMachine({ alias: 'x13-win', credentialsPath, diskPath, folder, machineFolder, now: Date.now(), onLine, workFolder });
 ```
 */
export async function startWindowsToolsBakeMachine({
  alias,
  credentialsPath,
  diskPath,
  folder,
  machineFolder,
  now,
  onLine,
  workFolder,
}: {
  readonly alias: string;
  readonly credentialsPath: string;
  readonly diskPath: string;
  readonly folder: string;
  readonly machineFolder: string;
  readonly now: number;
  readonly onLine: (line: string,) => void;
  readonly workFolder: string;
},): Promise<WindowsToolsBakeMachine> {
  /**
   Name Hyper-V shows for the bake machine.
   */
  const machineName = `mvm-hv-wtools-${String(now,)}`;
  onLine(`about to start the Windows dev-tools bake machine ${machineName} on ${diskPath} on host ${alias}`,);
  /**
   What the machine script answered.
   */
  const started = await runPowerShell({
    alias,
    deadlineMs: 120_000,
    script: windowsToolsBakeMachineScript({
      diskPath,
      folder: machineFolder,
      machineName,
      memoryGiB: WINDOWS_TOOLS_BAKE_MEMORY_GIB,
      vcpus: WINDOWS_TOOLS_BAKE_VCPUS,
    },),
  },);
  if (started.status !== 0)
    throw new Error(`starting the Windows dev-tools bake machine on host ${alias} failed with status ${String(started.status,)}: ${started.stdout
      .trim()}`,);
  /**
   Hyper-V identifier of the bake machine.
   */
  const machineId = parseCreatedMachineId(started.stdout,);
  onLine(`the Windows dev-tools bake machine ${machineId} runs on host ${alias}`,);
  /**
   Destroy script the deadline task runs when the bake is cut off.
   */
  const destroyPath = hostPath({
    parts: ['destroy.ps1',],
    root: workFolder,
  },);
  await writeHostText({
    alias,
    os: 'windows',
    path: destroyPath,
    text: deadlineDestroyScript({
      folder: machineFolder,
      machineId,
    },),
  },);
  /**
   Deadline instant of the bake machine, as long as the local Windows layer's
   bake unit allows its bake.
   */
  const deadlineIso = new Date(now + MS_PER_HOUR,)
    .toISOString();
  /**
   What registering the deadline task answered.
   */
  const registered = await runPowerShell({
    alias,
    deadlineMs: 120_000,
    script: registerDeadlineTaskScript({
      deadlineIso,
      destroyScriptPath: destroyPath,
      machineId,
      workingFolder: folder,
    },),
  },);
  if ((registered.status !== 0) || (!registered.stdout
    .includes('REGISTERED',)))
    throw new Error(`registering the Windows dev-tools bake deadline task on host ${alias} failed with status ${String(registered.status,)}: ${registered.stdout
      .trim()}`,);
  /**
   Computer name PowerShell Direct answered with.
   */
  const answeredName = await waitForWindowsMachineDirect({
    alias,
    computerName: WINDOWS_BASE_COMPUTER_NAME,
    credentialsPath,
    folder: machineFolder,
    machineId,
    name: 'Windows dev-tools bake',
  },);
  onLine(`the Windows dev-tools bake machine on host ${alias} answers PowerShell Direct as ${answeredName}`,);
  return {
    answeredName,
    machineId,
  };
}

//endregion Steps
