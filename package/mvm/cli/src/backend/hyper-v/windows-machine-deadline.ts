/**
 Registering and checking the host task that ends a Hyper-V Windows machine at
 its deadline.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { writeHostText, } from '../hosts/host-files.ts';
import { runWindowsMachineHostScript, } from './windows-machine-host-script.ts';
import {
  deadlineTaskName,
  parseDeadlineTaskSettings,
  readDeadlineTaskSettingsScript,
  registerDeadlineTaskScript,
} from './scheduled-task.ts';
import { deadlineDestroyScript, } from './create-scripts.ts';
import { HYPER_V_DESTROY_SCRIPT_FILE, } from './create-facts.ts';
import { windowsMachineChildPath, } from './windows-machine-paths.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region The deadline task

/**
 Registers the host task that ends one machine at its deadline and checks the
 settings read back, as the Linux machine create does.

 @param alias - SSH alias of the host

 @param deadlineMs - deadline instant in milliseconds

 @param folder - attempt folder on the host

 @param machineId - Hyper-V identifier of the machine

 @throws Error when the task cannot be registered or read back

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
  const registered = await runWindowsMachineHostScript({
    alias,
    folder,
    label: 'deadline',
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
  const settingsAnswer = await runWindowsMachineHostScript({
    alias,
    folder,
    label: 'deadline-settings',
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
