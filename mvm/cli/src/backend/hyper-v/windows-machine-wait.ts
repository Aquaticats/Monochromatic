/**
 Waiting for PowerShell Direct to answer from a Windows machine under Hyper-V
 and registering the host task that ends it at its deadline.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { HYPERV_WINDOWS_DIRECT_MILLISECONDS, } from './windows-base-making.ts';
import { HYPERV_WINDOWS_GUEST_USER, } from './windows-base-facts.ts';
import {
  parseWindowsPictureLines,
  WINDOWS_MACHINE_PICTURE_FILE,
} from './windows-machine-facts.ts';
import { windowsMachineChildPath, } from './windows-machine-paths.ts';
import { windowsGuestHostScript, } from './windows-machine-scripts.ts';
import { runWindowsMachineHostScript, } from './windows-machine-host-script.ts';
import { windowsMachineDirectScript, } from './windows-machine-guest-scripts.ts';
import { parseWindowsDirectLook, } from './windows-machine-look.ts';
import { keepStallPicture, } from './windows-machine-picture.ts';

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
 Extra time given past one wait step's own bound for the host call to answer.
 */
const DEADLINE_SLACK_MILLISECONDS = 60_000;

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
  if ((!Number.isInteger(parsed,)) || (parsed <= 0))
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
   Picture lines the last look named on the host.
   */
  const pictureState: {
    picturePath: string;
    pictureFailed: string;
  } = {
    pictureFailed: '',
    picturePath: '',
  };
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
    const answer = await runWindowsMachineHostScript({
      alias,
      deadlineMs: DIRECT_WAIT_STEP_MILLISECONDS + DEADLINE_SLACK_MILLISECONDS,
      folder,
      label: 'direct',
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
      pictureState.picturePath = picture.picturePath;
    if (picture.pictureFailed !== undefined)
      pictureState.pictureFailed = picture.pictureFailed;
    if (look.kind === 'gone') {
      throw new Error(`Windows machine ${name} on host ${alias} is gone before PowerShell Direct answered: nothing of it is left on the host`,);
    }
    /**
     Lowercased computer name the look must answer with, when one is named.
     */
    const wantedName = computerName
      ?.toLowerCase();
    if (look.kind === 'ready') {
      /**
       Name Windows answered with, lowered the same way as the wanted one.
       */
      const { computer } = look;
      /**
       Answered name, lowered for the case-insensitive comparison.
       */
      const answeredName = computer.toLowerCase();
      if ((wantedName === undefined) || (answeredName === wantedName)) {
        return computer;
      }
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
  const keptPicture = await (async function keepPicture(): Promise<string> {
    if (pictureState.picturePath === '')
      return '';
    try {
      return await keepStallPicture({
        alias,
        hostPath: pictureState.picturePath,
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
      return '';
    }
  })();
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
    : `; thumbnail of the machine saved at ${keptPicture}`}${pictureState.pictureFailed === ''
    ? ''
    : `; thumbnail failed: ${pictureState.pictureFailed}`}; the machine stays recorded, so end it with mvm --backend hyper-v destroy ${name}`,);
}

//endregion Waiting for PowerShell Direct
