/**
 Ends one guest process a Windows machine started, when this computer's
 interrupt ends the wait for its command. A failure to end it is logged and
 never hides the interrupt's own answer.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { windowsMachineStopScript, } from './windows-machine-guest-scripts.ts';
import { windowsGuestHostScript, } from './windows-machine-scripts.ts';
import { runWindowsMachineHostScript, } from './windows-machine-host-script.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Longest the stop script's host call may take before it is reported as
 unanswered; the command's own interrupt does not wait longer than this.
 */
const STOP_SCRIPT_DEADLINE_MS = 30_000;

/**
 Ends one guest process this computer's interrupt left running, logging a
 failure without hiding the interrupt's own answer.

 @param alias - SSH alias of the host

 @param folder - machine attempt folder on the host

 @param credentialsPath - base credentials file on the host

 @param machineId - Hyper-V identifier of the machine

 @param pid - guest process identifier that was started

 @example
 ```ts
 await stopWindowsGuestProcess({ alias: 'x13-win', credentialsPath: 'C:\\b\\c.json', folder: 'C:\\b\\windows-w', machineId: 'abc', pid: 4242 });
 ```
 */
export async function stopWindowsGuestProcess({
  alias,
  credentialsPath,
  folder,
  machineId,
  pid,
}: {
  readonly alias: string;
  readonly credentialsPath: string;
  readonly folder: string;
  readonly machineId: string;
  readonly pid: number;
},): Promise<void> {
  try {
    await runWindowsMachineHostScript({
      alias,
      deadlineMs: STOP_SCRIPT_DEADLINE_MS,
      folder,
      label: 'stop',
      script: windowsGuestHostScript({
        credentialsPath,
        innerScript: windowsMachineStopScript({
          machineId,
          pid,
        },),
      },),
    },);
  }
  catch (error: unknown) {
    tagged({
      tag: stopWindowsGuestProcess.name,
      l,
    },)
      .debug(`stopping guest process ${String(pid,)} in a Windows machine failed: ${caughtValueText(error,)}`,);
  }
}
