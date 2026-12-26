/**
 Makes one Windows machine on a Hyper-V host from the read-only Windows base:
 a differencing child disk in the attempt folder, a generation 2 machine that
 inherits the base, PowerShell Direct readiness, a unique computer name, and an
 end by time when `--delete-after` names one.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';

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
import { refuseNetworkNoneOnRentedMachine, } from '../../network-mode.ts';
import { durationSeconds, } from '../aws/machine-end.ts';
import {
  DEFAULT_FLOOR_MEMORY_GIB,
  DEFAULT_FLOOR_VCPUS,
} from '../size-request.ts';
import {
  deadlineTaskName,
  parseDeadlineTaskSettings,
  readDeadlineTaskSettingsScript,
  registerDeadlineTaskScript,
} from './scheduled-task.ts';
import {
  endHyperVMachine,
  hyperVMachineStates,
  hyperVHostAlias,
  runHostPowerShell,
} from './operations.ts';
import {
  deadlineDestroyScript,
  parseCreatedMachineId,
} from './create-scripts.ts';
import {
  HYPER_V_DESTROY_SCRIPT_FILE,
  HYPER_V_DISK_FILE,
} from './create-facts.ts';
import { baseFolderOf, } from './base-image-facts.ts';
import {
  HYPERV_WINDOWS_DIRECT_MILLISECONDS,
  windowsBaseOf,
} from './windows-base-making.ts';
import { windowsBaseOf as windowsBasePathOf, } from './windows-base.ts';
import {
  HYPERV_WINDOWS_GUEST_USER,
  windowsCredentialsPathOf,
} from './windows-base-facts.ts';
import {
  windowsMachineComputerName,
  windowsMachineMarker,
  WINDOWS_MACHINE_PICTURE_FILE,
} from './windows-machine-facts.ts';
import {
  windowsMachineChildPath,
  windowsMachineFolder,
  windowsMachineMarkerPath,
} from './windows-machine-paths.ts';
import {
  windowsGuestHostScript,
  windowsMachineCreateScript,
  windowsMachineDirectScript,
  windowsMachineRenameScript,
  windowsMachineStartScript,
} from './windows-machine-scripts.ts';
import {
  parseWindowsDirectLook,
  parseWindowsPictureLines,
} from './windows-base-making.ts';
import { keepStallPicture, } from './windows-base-making.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Environment variable moving the PowerShell Direct answer bound, for tests.
 */
export const HYPERV_WINDOWS_DIRECT_TIMEOUT_ENV = 'MVM_HYPERV_WINDOWS_DIRECT_TIMEOUT_MS';

/**
 Milliseconds between two PowerShell Direct waits of a Windows machine.
 */
const DIRECT_WAIT_PAUSE_MILLISECONDS = 500;

/**
 Milliseconds one PowerShell Direct wait script may run inside a wait.
 */
const DIRECT_WAIT_STEP_MILLISECONDS = 30_000;

//endregion Constants

//region Waiting for PowerShell Direct

/**
 Reads the PowerShell Direct wait bound from its environment override or the
 constant measured for a fresh Windows boot.

 @returns wait bound in milliseconds

 @example
 ```ts
 windowsMachineDirectBoundMilliseconds(); // 180000
 ```
 */
export function windowsMachineDirectBoundMilliseconds(): number {
  /**
   Override text, empty when unset.
   */
  const override = (process.env[HYPERV_WINDOWS_DIRECT_TIMEOUT_ENV] ?? '').trim();
  if (override === '')
    return HYPERV_WINDOWS_DIRECT_MILLISECONDS;
  /**
   Parsed whole milliseconds.
   */
  const parsed = Number(override,);
  if (!Number.isInteger(parsed,) || (parsed <= 0))
    throw new Error(`${HYPERV_WINDOWS_DIRECT_TIMEOUT_ENV} must be a whole number of milliseconds above zero`,);
  return parsed;
}

/**
 Waits until PowerShell Direct answers from a Windows machine and answers the
 guest's computer name. When no answer comes before the bound, it keeps the
 machine's thumbnail picture when the wait script saved one, and names what was
 waited for.

 @param alias - SSH alias of the host

 @param computerName - computer name the answer must carry, when one is expected

 @param credentialsPath - base credentials file on the host

 @param folder - attempt folder on the host

 @param machineId - Hyper-V identifier of the machine

 @param name - mvm machine name

 @param boundMilliseconds - longest wait in milliseconds

 @returns computer name the machine answered with

 @throws Error when the machine vanished or did not answer in time

 @example
 ```ts
 await waitForWindowsMachineDirect({
   alias: 'x13-win',
   credentialsPath: 'C:\\ProgramData\\mvm\\base\\windows-credentials.json',
   folder: 'C:\\ProgramData\\mvm\\windows-win-1',
   machineId: 'abc',
   name: 'win-1',
   boundMilliseconds: 180000,
 });
 ```
 */
export async function waitForWindowsMachineDirect({
  alias,
  boundMilliseconds = windowsMachineDirectBoundMilliseconds(),
  computerName,
  credentialsPath,
  folder,
  machineId,
  name,
}: {
  readonly alias: string;
  readonly boundMilliseconds?: number;
  readonly computerName?: string;
  readonly credentialsPath: string;
  readonly folder: string;
  readonly machineId: string;
  readonly name: string;
},): Promise<string> {
  /**
   When the wait began.
   */
  const startedAt = Date.now();
  /**
   Picture path the last look named on the host, when any.
   */
  let picturePath: string | undefined;
  /**
   Picture failure reason the last look named, when any.
   */
  let pictureFailed: string | undefined;
  while ((Date.now() - startedAt) < boundMilliseconds) {
    /**
     Milliseconds left before the bound.
     */
    const remaining = boundMilliseconds - (Date.now() - startedAt);
    /**
     Whether this is the last look that may take a picture.
     */
    const lastStep = remaining <= DIRECT_WAIT_STEP_MILLISECONDS;
    /**
     Seconds this step may wait, at most the step bound and the remaining time.
     */
    const stepSeconds = Math.max(
      1,
      Math.min(
        DIRECT_WAIT_STEP_MILLISECONDS,
        remaining,
      ) / MILLISECONDS_PER_SECOND,
    );
    /**
     Inner guest script of this look.
     */
    const inner = windowsMachineDirectScript({
      machineId,
      name,
      picturePath: lastStep
        ? windowsMachineChildPath({
          file: WINDOWS_MACHINE_PICTURE_FILE,
          folder,
        },)
        : '',
      waitSeconds: stepSeconds,
    },);
    /**
     What this look answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one PowerShell Direct wait at a time
    const answer = await runHostPowerShell({
      alias,
      deadlineMs: DIRECT_WAIT_STEP_MILLISECONDS + 60_000,
      script: windowsGuestHostScript({
        credentialsPath,
        innerScript: inner,
      },),
    },);
    /**
     What the look's lines say.
     */
    const look = parseWindowsDirectLook(answer.stdout,);
    /**
     Picture and failure lines of the look.
     */
    const picture = parseWindowsPictureLines(answer.stdout,);
    if (picture.picturePath !== undefined)
      picturePath = picture.picturePath;
    if (picture.pictureFailed !== undefined)
      pictureFailed = picture.pictureFailed;
    if (look.kind === 'gone') {
      throw new Error(`Windows machine ${name} on host ${alias} is gone before PowerShell Direct answered: nothing of it is left on the host`,);
    }
    if ((look.kind === 'ready') && ((computerName === undefined) || (look.computer === computerName))) {
      return look.computer;
    }
    if (answer.status !== 0) {
      tagged({
        tag: waitForWindowsMachineDirect.name,
        l,
      },)
        .warn(`one PowerShell Direct look for machine ${name} on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
          .trim()}`,);
    }
    // oxlint-disable-next-line no-await-in-loop -- pause between two looks
    await wait(DIRECT_WAIT_PAUSE_MILLISECONDS,);
  }
  /**
   Kept local picture path, empty when none could be kept.
   */
  let keptPicture = '';
  if (picturePath !== undefined) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- picture is kept once before the error
      keptPicture = await keepStallPicture({
        alias,
        hostPath: picturePath,
        label: 'windows-machine-stall',
        moment: Date.now(),
      },);
    }
    catch (error: unknown) {
      tagged({
        tag: waitForWindowsMachineDirect.name,
        l,
      },)
        .debug(`keeping the machine's thumbnail failed: ${caughtValueText(error,)}`,);
    }
  }
  /**
   What was waited for, named in the sentence.
   */
  const waited = (computerName === undefined)
    ? `the guest's Windows to boot and answer PowerShell Direct (New-PSSession -VMId ${machineId} as ${HYPERV_WINDOWS_GUEST_USER})`
    : `the renamed Windows computer to answer as ${computerName} over PowerShell Direct (New-PSSession -VMId ${machineId} as ${HYPERV_WINDOWS_GUEST_USER})`;
  /**
   Seconds the wait took, one decimal place.
   */
  const seconds = ((Date.now() - startedAt) / MILLISECONDS_PER_SECOND)
    .toFixed(
    1,
    );
  throw new Error(`Windows machine ${name} on host ${alias} did not answer within ${seconds} s: mvm waited ${String(boundMilliseconds / MILLISECONDS_PER_SECOND,)} s for ${waited}${keptPicture === ''
    ? ''
    : `; thumbnail of the machine saved at ${keptPicture}`}${pictureFailed === undefined
    ? ''
    : `; thumbnail failed: ${pictureFailed}`}; the machine stays recorded, so end it with mvm --backend hyper-v destroy ${name}`,);
}

//endregion Waiting for PowerShell Direct

//region The deadline task

/**
 Registers the host task that ends one machine at its deadline and checks the
 settings read back, as the Linux machine create does.

 @param alias - SSH alias of the host

 @param deadlineMs - deadline instant in milliseconds

 @param folder - attempt folder on the host

 @param machineId - Hyper-V identifier of the machine

 @returns nothing, throws when the task cannot be registered or read back

 @example
 ```ts
 await registerMachineDeadline({ alias: 'x13-win', deadlineMs: Date.now() + 60000, folder: 'C:\\m\\win', machineId: 'abc' });
 ```
 */
export async function registerMachineDeadline({
  alias,
  deadlineMs,
  folder,
  machineId,
}: {
  readonly alias: string;
  readonly deadlineMs: number;
  readonly folder: string;
  readonly machineId: string;
},): Promise<void> {
  /**
   Deadline instant in UTC.
   */
  const deadlineIso = new Date(deadlineMs,)
    .toISOString();
  /**
   Path of the destroy script on the host.
   */
  const destroyScriptPath = windowsMachineChildPath({
    file: HYPER_V_DESTROY_SCRIPT_FILE,
    folder,
  },);
  await writeHostText({
    alias,
    os: 'windows',
    path: destroyScriptPath,
    text: deadlineDestroyScript({
      folder,
      machineId,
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
      machineId,
      workingFolder: folder.slice(
        0,
        Math.max(
          folder.lastIndexOf('\\',),
          folder.lastIndexOf('/',),
        ),
      ),
    },),
  },);
  if ((registered.status !== 0) || (!registered.stdout
    .includes('REGISTERED',))) {
    throw new Error(`registering the deadline task ${deadlineTaskName(machineId,)} on host ${alias} failed: ${registered.stderr
      .trim()}${registered.stdout
        .trim()}`,);
  }
  /**
   Settings as the scheduled task read back.
   */
  const settingsAnswer = await runHostPowerShell({
    alias,
    script: readDeadlineTaskSettingsScript({ machineId, },),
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
    throw new Error(`the deadline task ${deadlineTaskName(machineId,)} on host ${alias} did not keep its battery and catch-up settings: ${settingsAnswer.stdout
      .trim()}`,);
  }
  tagged({
    tag: registerMachineDeadline.name,
    l,
  },)
    .info(`deadline task ${deadlineTaskName(machineId,)} on host ${alias} fires at ${deadlineIso}`,);
}

//endregion The deadline task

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
  host,
  memoryGiB = DEFAULT_FLOOR_MEMORY_GIB,
  name,
  network,
  vcpus = DEFAULT_FLOOR_VCPUS,
}: {
  readonly deleteAfter?: string;
  readonly host?: string;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly network?: 'none' | 'user';
  readonly screen?: 'off' | 'on';
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  validateName(name,);
  refuseNetworkNoneOnRentedMachine({
    backend: 'hyper-v',
    ...(network === undefined ? {} : { network, }),
  },);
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
  const baseDiskPath = await windowsBasePathOf({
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
        text: JSON.stringify(windowsMachineMarker({ computerName, credentialsPath, },),),
      },);
      /**
       What the create script printed.
       */
      const answer = await runHostPowerShell({
        alias: makerAlias,
        deadlineMs: 180_000,
        script: windowsMachineCreateScript({
          baseDiskPath,
          computerName,
          diskPath,
          folder,
          machineName,
          memoryGiB,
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
  const started = await runHostPowerShell({
    alias,
    deadlineMs: 60_000,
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
  const renamed = await runHostPowerShell({
    alias,
    deadlineMs: 120_000,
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
